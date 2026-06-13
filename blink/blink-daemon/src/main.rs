use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server, Method, StatusCode};
use hyper::header::{HeaderValue, CONTENT_TYPE};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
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

struct AppState {
    crypto: Option<CryptoState>,
    symmetric_cipher: Option<chacha20poly1305::ChaCha20Poly1305>,
}

async fn handle_request(
    req: Request<Body>,
    state: Arc<Mutex<AppState>>
) -> Result<Response<Body>, Infallible> {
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

                let nonce_bytes = STANDARD.decode(&prompt_req.nonce).unwrap();
                let mut nonce_arr = [0u8; 12];
                nonce_arr.copy_from_slice(&nonce_bytes);
                let ciphertext = STANDARD.decode(&prompt_req.ciphertext).unwrap();

                let decrypted = crypto::decrypt_payload_in_ram(cipher, nonce_arr, &ciphertext).unwrap();
                String::from_utf8(decrypted).unwrap()
            };

            let client = reqwest::Client::new();

            // 1. Call local Ollama for text response
            let ollama_payload = serde_json::json!({
                "model": "llama3",
                "prompt": decrypted_str,
                "stream": false
            });

            let ollama_res = client.post("http://127.0.0.1:11434/api/generate")
                .json(&ollama_payload)
                .send()
                .await;

            let response_text = match ollama_res {
                Ok(res) => {
                    if res.status().is_success() {
                        let data: OllamaResponse = res.json().await.unwrap();
                        data.response
                    } else {
                        "Error from Ollama".to_string()
                    }
                }
                Err(_) => "Ollama not reachable".to_string()
            };

            // 2. Extract Graph (Entity-Relationship) using a prompt
            let graph_prompt = format!("Extract Subject, Predicate, Object from the following text and return as JSON: {}", response_text);
            let graph_payload = serde_json::json!({
                "model": "llama3",
                "prompt": graph_prompt,
                "stream": false,
                "format": "json"
            });
            let graph_res = client.post("http://127.0.0.1:11434/api/generate")
                .json(&graph_payload)
                .send()
                .await;

            let graph_data = match graph_res {
                 Ok(res) => if res.status().is_success() { res.json::<OllamaResponse>().await.unwrap().response } else { "{}".to_string() },
                 Err(_) => "{}".to_string()
            };

            // 3. Extract Vector Embeddings
            let embed_payload = serde_json::json!({
                "model": "all-minilm",
                "prompt": response_text
            });

            let embed_res = client.post("http://127.0.0.1:11434/api/embeddings")
                .json(&embed_payload)
                .send()
                .await;

            #[derive(Deserialize)]
            struct EmbeddingResponse {
                embedding: Vec<f32>
            }

            let vector_data = match embed_res {
                Ok(res) => if res.status().is_success() { res.json::<EmbeddingResponse>().await.unwrap().embedding } else { vec![] },
                Err(_) => vec![]
            };

            let combined_payload = serde_json::json!({
                "response": response_text,
                "graph": graph_data,
                "vector": vector_data
            }).to_string();

            // Encrypt and send SSE stream using a properly generated secure nonce
            let encrypted_payload = {
                let state_lock = state.lock().unwrap();
                let cipher = state_lock.symmetric_cipher.as_ref().unwrap();

                let mut nonce_arr = [0u8; 12];
                OsRng.fill_bytes(&mut nonce_arr);

                let encrypted = crypto::encrypt_payload_in_ram(cipher, nonce_arr, combined_payload.as_bytes()).unwrap();

                SSEResponsePayload {
                    nonce: STANDARD.encode(&nonce_arr),
                    ciphertext: STANDARD.encode(&encrypted)
                }
            };

            let sse_str = format!("data: {}\n\n", serde_json::to_string(&encrypted_payload).unwrap());

            // To stream, we use hyper Body::wrap_stream
            let stream = stream::iter(vec![Ok::<_, Infallible>(sse_str.into_bytes())]);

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

#[tokio::main]
async fn main() {
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let state = Arc::new(Mutex::new(AppState {
        crypto: None,
        symmetric_cipher: None,
    }));

    let make_svc = make_service_fn(move |_conn| {
        let state = Arc::clone(&state);
        async move {
            Ok::<_, Infallible>(service_fn(move |req| {
                handle_request(req, Arc::clone(&state))
            }))
        }
    });

    let server = Server::bind(&addr).serve(make_svc);

    println!("blink-daemon listening broadly on http://{}", addr);

    if let Err(e) = server.await {
        eprintln!("server error: {}", e);
    }
}
