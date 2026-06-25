use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server, Method, StatusCode};
use hyper::header::{HeaderValue, CONTENT_TYPE};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use std::fs;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use rand_core::{OsRng, RngCore};
use futures_util::stream;

mod crypto;
use crypto::CryptoState;

#[derive(Deserialize)]
struct HandshakeRequest {
    public_key: String,
}

#[derive(Serialize)]
struct HandshakeResponse {
    public_key: String,
}

#[derive(Deserialize)]
struct PromptRequest {
    nonce: String,
    ciphertext: String,
}

#[derive(Serialize)]
struct SSEResponsePayload {
    nonce: String,
    ciphertext: String,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

#[derive(Deserialize)]
struct OllamaEmbeddingResponse {
    embedding: Vec<f32>,
}

#[derive(Deserialize)]
struct DecryptedEnvelope {
    #[serde(rename = "type")]
    msg_type: String,
    #[allow(dead_code)]
    session_id: String,
    payload: String,
}

#[derive(Deserialize)]
struct Phase3Payload {
    context: String,
    prompt: String,
    mode: String,
}

#[derive(Deserialize)]
struct CredentialPayload {
    vast_token: String,
    vast_instance_id: String,
}

struct AppState {
    crypto: Option<CryptoState>,
    symmetric_cipher: Option<chacha20poly1305::ChaCha20Poly1305>,
    last_heartbeat: AtomicU64,
    http_client: reqwest::Client,
}

async fn handle_request(
    req: Request<Body>,
    state: Arc<Mutex<AppState>>
) -> Result<Response<Body>, Infallible> {

    // Update heartbeat on every request
    {
        let st = state.lock().unwrap();
        st.last_heartbeat.store(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(), Ordering::Relaxed);
    }

    match (req.method(), req.uri().path()) {
        (&Method::POST, "/handshake") => {
            let body_bytes = match hyper::body::to_bytes(req.into_body()).await {
                Ok(bytes) => bytes,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid body")).unwrap()),
            };

            let handshake_req: HandshakeRequest = match serde_json::from_slice(&body_bytes) {
                Ok(req) => req,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid JSON")).unwrap()),
            };

            let client_pub_key_bytes = match STANDARD.decode(&handshake_req.public_key) {
                Ok(bytes) => bytes,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid base64")).unwrap()),
            };

            if client_pub_key_bytes.len() != 32 {
                return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid key length")).unwrap());
            }

            let mut client_pub_key_arr = [0u8; 32];
            client_pub_key_arr.copy_from_slice(&client_pub_key_bytes);

            let mut state_lock = state.lock().unwrap();
            let (new_crypto, secret) = CryptoState::new();

            let daemon_pub_key_b64 = STANDARD.encode(new_crypto.public_key.as_bytes());

            let cipher = CryptoState::derive_symmetric_cipher(secret, client_pub_key_arr);
            state_lock.symmetric_cipher = Some(cipher);
            state_lock.crypto = Some(new_crypto);

            let res = HandshakeResponse {
                public_key: daemon_pub_key_b64,
            };

            let mut response = Response::new(Body::from(serde_json::to_string(&res).unwrap()));
            response.headers_mut().insert(hyper::header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
            Ok(response)
        },
        (&Method::OPTIONS, "/handshake") | (&Method::OPTIONS, "/stream") => {
            let mut response = Response::new(Body::empty());
            response.headers_mut().insert(hyper::header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
            response.headers_mut().insert(hyper::header::ACCESS_CONTROL_ALLOW_METHODS, HeaderValue::from_static("POST, OPTIONS"));
            response.headers_mut().insert(hyper::header::ACCESS_CONTROL_ALLOW_HEADERS, HeaderValue::from_static("Content-Type"));
            Ok(response)
        },
        (&Method::POST, "/stream") => {
            let body_bytes = match hyper::body::to_bytes(req.into_body()).await {
                Ok(bytes) => bytes,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid body")).unwrap()),
            };
            let prompt_req: PromptRequest = match serde_json::from_slice(&body_bytes) {
                Ok(req) => req,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid JSON")).unwrap()),
            };

            let decrypted_str = {
                let state_lock = state.lock().unwrap();
                let cipher = match &state_lock.symmetric_cipher {
                    Some(c) => c,
                    None => return Ok(Response::builder().status(StatusCode::UNAUTHORIZED).body(Body::from("No secure tunnel established")).unwrap())
                };

                let nonce_bytes = match STANDARD.decode(&prompt_req.nonce) {
                    Ok(b) => b,
                    Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid nonce")).unwrap())
                };
                if nonce_bytes.len() != 12 {
                    return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid nonce length")).unwrap());
                }

                let mut nonce_arr = [0u8; 12];
                nonce_arr.copy_from_slice(&nonce_bytes);

                let ciphertext = match STANDARD.decode(&prompt_req.ciphertext) {
                    Ok(b) => b,
                    Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid ciphertext")).unwrap())
                };

                let decrypted = match crypto::decrypt_payload_in_ram(cipher, nonce_arr, &ciphertext) {
                    Ok(d) => d,
                    Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Decryption failed")).unwrap())
                };

                match String::from_utf8(decrypted) {
                    Ok(s) => s,
                    Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid UTF-8")).unwrap())
                }
            };

            let envelope: DecryptedEnvelope = match serde_json::from_str(&decrypted_str) {
                Ok(env) => env,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid payload schema")).unwrap())
            };

            if envelope.msg_type == "TEARDOWN" {
                let _ = std::process::Command::new("sh")
                    .arg("/app/swatch.sh")
                    .spawn();

                let mut response = Response::new(Body::from("Teardown Initiated"));
                response.headers_mut().insert(hyper::header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
                return Ok(response);
            }

            if envelope.msg_type == "CREDENTIAL_INJECTION" {
                let creds: CredentialPayload = match serde_json::from_str(&envelope.payload) {
                    Ok(p) => p,
                    Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid credentials payload")).unwrap())
                };

                if !creds.vast_token.is_empty() {
                    let _ = fs::write("/dev/shm/vast_token", creds.vast_token);
                    let _ = fs::write("/dev/shm/vast_instance_id", creds.vast_instance_id);
                }

                let mut response = Response::new(Body::from("Credentials securely injected to RAM"));
                response.headers_mut().insert(hyper::header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
                return Ok(response);
            }

            if envelope.msg_type == "EMBEDDING_REQUEST" {
                // Return vectors for the client RAG local comparisons

                // ⚡ Bolt: connection pooling optimization
                // Cloning the shared reqwest::Client instead of creating a new one per request.
                // Impact: Reuses existing TCP/TLS connections to the Ollama loopback.
                // Reduces per-request overhead (connection setup latency) to ~0ms.
                let client = {
                    let state_lock = state.lock().unwrap();
                    state_lock.http_client.clone()
                };
                let embed_payload = serde_json::json!({
                    "model": "nomic-embed-text",
                    "prompt": envelope.payload
                });

                let embed_res = client.post("http://127.0.0.1:11434/api/embeddings")
                    .json(&embed_payload)
                    .send()
                    .await;

                let vector_data = match embed_res {
                    Ok(res) => {
                        if res.status().is_success() {
                            if let Ok(data) = res.json::<OllamaEmbeddingResponse>().await {
                                data.embedding
                            } else {
                                return Ok(Response::builder().status(StatusCode::INTERNAL_SERVER_ERROR).body(Body::from("Parse embedding fail")).unwrap());
                            }
                        } else {
                            return Ok(Response::builder().status(StatusCode::INTERNAL_SERVER_ERROR).body(Body::from("Ollama embedding fail")).unwrap());
                        }
                    },
                    Err(_) => return Ok(Response::builder().status(StatusCode::INTERNAL_SERVER_ERROR).body(Body::from("Ollama unreachable")).unwrap())
                };

                let encrypted_payload = {
                    let state_lock = state.lock().unwrap();
                    let cipher = state_lock.symmetric_cipher.as_ref().unwrap();
                    let mut nonce_arr = [0u8; 12];
                    OsRng.fill_bytes(&mut nonce_arr);
                    let json_str = serde_json::json!({"vector": vector_data}).to_string();
                    let encrypted = crypto::encrypt_payload_in_ram(cipher, nonce_arr, json_str.as_bytes()).unwrap();
                    SSEResponsePayload {
                        nonce: STANDARD.encode(&nonce_arr),
                        ciphertext: STANDARD.encode(&encrypted)
                    }
                };

                let mut response = Response::new(Body::from(serde_json::to_string(&encrypted_payload).unwrap()));
                response.headers_mut().insert(hyper::header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
                return Ok(response);
            }

            if envelope.msg_type != "PROMPT_EXECUTION" {
                return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Unknown msg_type")).unwrap());
            }

            let phase3_payload: Phase3Payload = match serde_json::from_str(&envelope.payload) {
                Ok(p) => p,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid internal payload schema")).unwrap())
            };

            // ⚡ Bolt: connection pooling optimization
            // Cloning the shared reqwest::Client instead of creating a new one per request.
            // Impact: Reuses existing TCP/TLS connections to the Ollama loopback.
            // Avoids expensive socket creation and tear down on every LLM generation prompt.
            let client = {
                let state_lock = state.lock().unwrap();
                state_lock.http_client.clone()
            };
            let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<Result<hyper::body::Bytes, Infallible>>();
            let state_clone = Arc::clone(&state);

            tokio::spawn(async move {
                let send_msg = |data: &str| {
                    let encrypted_payload = {
                        let state_lock = state_clone.lock().unwrap();
                        if let Some(cipher) = &state_lock.symmetric_cipher {
                            let mut nonce_arr = [0u8; 12];
                            OsRng.fill_bytes(&mut nonce_arr);

                            if let Ok(encrypted) = crypto::encrypt_payload_in_ram(cipher, nonce_arr, data.as_bytes()) {
                                let payload = SSEResponsePayload {
                                    nonce: STANDARD.encode(&nonce_arr),
                                    ciphertext: STANDARD.encode(&encrypted)
                                };
                                format!("data: {}\n\n", serde_json::to_string(&payload).unwrap())
                            } else {
                                "".to_string()
                            }
                        } else {
                            "".to_string()
                        }
                    };
                    if !encrypted_payload.is_empty() {
                         let _ = tx.send(Ok(hyper::body::Bytes::from(encrypted_payload)));
                    }
                };

                let ollama_model = "hf.co/UnfilteredAI/DAN-L3-R1-8B";
                let embed_model = "nomic-embed-text";

                let compiled_prompt = if phase3_payload.mode == "multi-agent" {
                     send_msg("{\"status\": \"[Orchestrator] Executing parallel Persona paths...\"}");
                     format!("System: You are an orchestrator managing multiple personas. Synthesize a unified answer. Context: {}. User Request: {}", phase3_payload.context, phase3_payload.prompt)
                } else {
                     send_msg("{\"status\": \"[Single Agent] Standard Execution...\"}");
                     format!("Context: {}. User Request: {}", phase3_payload.context, phase3_payload.prompt)
                };

                let ollama_payload = serde_json::json!({
                    "model": ollama_model,
                    "prompt": compiled_prompt,
                    "stream": false
                });

                let ollama_res = client.post("http://127.0.0.1:11434/api/generate")
                    .json(&ollama_payload)
                    .send()
                    .await;

                let response_text = match ollama_res {
                    Ok(res) => {
                        if res.status().is_success() {
                            if let Ok(data) = res.json::<OllamaResponse>().await {
                                data.response
                            } else {
                                send_msg("{\"status\": \"Error parsing Ollama json\"}");
                                return;
                            }
                        } else {
                            send_msg("{\"status\": \"Error from local Ollama loopback\"}");
                            return;
                        }
                    }
                    Err(_) => {
                         send_msg("{\"status\": \"Local daemon response error. Cannot reach Ollama instance.\"}");
                         return;
                    }
                };

                send_msg("{\"status\": \"Extracting metadata...\"}");

                let graph_prompt = format!("Extract Subject, Predicate, Object from the following text and return as JSON: {}", response_text);
                let graph_payload = serde_json::json!({
                    "model": ollama_model,
                    "prompt": graph_prompt,
                    "stream": false,
                    "format": "json"
                });
                let graph_res = client.post("http://127.0.0.1:11434/api/generate")
                    .json(&graph_payload)
                    .send()
                    .await;

                let graph_data = match graph_res {
                     Ok(res) => if res.status().is_success() {
                         if let Ok(data) = res.json::<OllamaResponse>().await {
                             data.response
                         } else {
                             "{}".to_string()
                         }
                     } else { "{}".to_string() },
                     Err(_) => "{}".to_string()
                };

                let embed_payload = serde_json::json!({
                    "model": embed_model,
                    "prompt": response_text
                });

                let embed_res = client.post("http://127.0.0.1:11434/api/embeddings")
                    .json(&embed_payload)
                    .send()
                    .await;

                let vector_data = match embed_res {
                    Ok(res) => if res.status().is_success() {
                        if let Ok(data) = res.json::<OllamaEmbeddingResponse>().await {
                            data.embedding
                        } else {
                            vec![]
                        }
                    } else { vec![] },
                    Err(_) => vec![]
                };

                let combined_payload = serde_json::json!({
                    "response": response_text,
                    "graph": graph_data,
                    "vector": vector_data
                }).to_string();

                send_msg(&combined_payload);
            });

            let stream = stream::unfold(rx, |mut rx| async {
                match rx.recv().await {
                    Some(val) => Some((val, rx)),
                    None => None,
                }
            });

            let mut response = Response::new(Body::wrap_stream(stream));
            response.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
            response.headers_mut().insert(hyper::header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));

            Ok(response)
        },
        _ => {
            let mut not_found = Response::default();
            *not_found.status_mut() = StatusCode::NOT_FOUND;
            Ok(not_found)
        }
    }
}

async fn run_heartbeat_monitor(state: Arc<Mutex<AppState>>) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(10));
    loop {
        interval.tick().await;
        let last_hb = {
            let st = state.lock().unwrap();
            st.last_heartbeat.load(Ordering::Relaxed)
        };

        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();

        if last_hb > 0 && now > last_hb && (now - last_hb) > 60 {
            #[cfg(debug_assertions)]
            println!("HEARTBEAT FAILED: Executing Scorched Earth!");

            let _ = std::process::Command::new("sh")
                .arg("/app/swatch.sh")
                .spawn();

            break;
        }
    }
}

#[tokio::main]
async fn main() {
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let state = Arc::new(Mutex::new(AppState {
        crypto: None,
        symmetric_cipher: None,
        last_heartbeat: AtomicU64::new(0),
        http_client: reqwest::Client::new(),
    }));

    tokio::spawn(run_heartbeat_monitor(Arc::clone(&state)));

    let make_svc = make_service_fn(move |_conn| {
        let state = Arc::clone(&state);
        async move {
            Ok::<_, Infallible>(service_fn(move |req| {
                handle_request(req, Arc::clone(&state))
            }))
        }
    });

    let server = Server::bind(&addr).serve(make_svc);

    #[cfg(debug_assertions)]
    println!("blink-daemon listening broadly on http://{}", addr);

    if let Err(_e) = server.await {
        #[cfg(debug_assertions)]
        eprintln!("server error: {}", _e);
    }
}
