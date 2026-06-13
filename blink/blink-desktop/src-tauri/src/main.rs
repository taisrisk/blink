// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use reqwest;
use serde::{Deserialize, Serialize};
use base64::{engine::general_purpose::STANDARD, Engine};

#[derive(Serialize)]
struct HandshakeRequest {
    public_key: String,
}

#[derive(Deserialize)]
struct HandshakeResponse {
    public_key: String,
}

#[tauri::command]
async fn execute_handshake(token: String, ip: String) -> Result<String, String> {
    // We send a valid length (32-byte) mock client public key, encoded in base64
    let mock_client_key_bytes = [1u8; 32];
    let client_pub_key_b64 = STANDARD.encode(&mock_client_key_bytes);

    let req = HandshakeRequest {
        public_key: client_pub_key_b64
    };

    let client = reqwest::Client::new();
    // Connect to the actual instance IP instead of 127.0.0.1
    let url = format!("http://{}:3000/handshake", ip);
    let res = client.post(&url)
        .json(&req)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if res.status().is_success() {
        let response_data: HandshakeResponse = res.json().await.map_err(|e| e.to_string())?;
        Ok(format!("Connected securely to {} via Rust. Token: {}. Daemon pub key: {}", ip, token, response_data.public_key))
    } else {
        Err(format!("Handshake failed with status: {}", res.status()))
    }
}

#[tauri::command]
async fn proxy_vast_api(url: String, method: String, token: String, body: Option<String>) -> Result<String, String> {
    let client = reqwest::Client::new();
    let mut builder = match method.as_str() {
        "GET" => client.get(&url),
        "POST" => client.post(&url),
        "PUT" => client.put(&url),
        "DELETE" => client.delete(&url),
        _ => return Err("Invalid method".to_string()),
    };

    builder = builder.header("Authorization", format!("Bearer {}", token))
                     .header("Accept", "application/json");

    if let Some(body_str) = body {
        builder = builder.header("Content-Type", "application/json")
                         .body(body_str);
    }

    let res = builder.send().await.map_err(|e| e.to_string())?;

    if res.status().is_success() {
         res.text().await.map_err(|e| e.to_string())
    } else {
         Err(format!("Vast API Error: {}", res.status()))
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![execute_handshake, proxy_vast_api])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
