use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server, Method, StatusCode};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};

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

            Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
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
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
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

    println!("blink-daemon listening strictly on http://{}", addr);

    if let Err(e) = server.await {
        eprintln!("server error: {}", e);
    }
}
