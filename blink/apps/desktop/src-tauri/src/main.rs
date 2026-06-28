// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use reqwest;
use serde::{Deserialize, Serialize};
use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::Connection;
use rand_core::{OsRng, RngCore};
use x25519_dalek::{EphemeralSecret, PublicKey};
use hkdf::Hkdf;
use sha2::Sha256;
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use chacha20poly1305::aead::{Aead, KeyInit};
use std::sync::Mutex;
use tauri::{State, AppHandle, Manager, Emitter};
use futures_util::stream::StreamExt;
use std::time::{SystemTime, UNIX_EPOCH};
use std::io::{BufRead, BufReader};

struct AppState {
    db_conn: Mutex<Option<Connection>>,
    symmetric_cipher: Mutex<Option<ChaCha20Poly1305>>,
    afk_last_activity: Mutex<u64>,
}

#[derive(Serialize)]
struct HandshakeRequest {
    public_key: String,
}

#[derive(Deserialize)]
struct HandshakeResponse {
    public_key: String,
}

#[derive(Serialize)]
struct PromptRequest {
    nonce: String,
    ciphertext: String,
}

#[derive(Deserialize)]
struct SSEResponsePayload {
    nonce: String,
    ciphertext: String,
}

#[tauri::command]
fn init_db(app: AppHandle, key_hex: String, state: State<'_, AppState>) -> Result<String, String> {
    let mut db_path = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&db_path).map_err(|e| e.to_string())?;
    db_path.push("blink_secure.db");

    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;

    conn.pragma_update(None, "key", &key_hex).map_err(|e| e.to_string())?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS table_nodes (
            id TEXT PRIMARY KEY,
            encrypted_entity_data TEXT,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    ).map_err(|e| e.to_string())?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS table_edges (
            id TEXT PRIMARY KEY,
            source_id TEXT,
            target_id TEXT,
            encrypted_relationship TEXT
        )",
        [],
    ).map_err(|e| e.to_string())?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS table_vectors (
            id TEXT PRIMARY KEY,
            node_id TEXT,
            encrypted_chunk_text TEXT,
            embedding_array BLOB
        )",
        [],
    ).map_err(|e| e.to_string())?;

    *state.db_conn.lock().unwrap() = Some(conn);
    Ok(format!("SQLCipher initialized securely"))
}

#[tauri::command]
async fn execute_handshake(ip: String, vast_token: String, vast_instance_id: String, state: State<'_, AppState>) -> Result<String, String> {
    let secret = EphemeralSecret::random_from_rng(OsRng);
    let public_key = PublicKey::from(&secret);

    let req = HandshakeRequest {
        public_key: STANDARD.encode(public_key.as_bytes())
    };

    let client = reqwest::Client::new();
    let url = format!("http://{}:3000/handshake", ip);
    let res = client.post(&url)
        .json(&req)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if res.status().is_success() {
        let response_data: HandshakeResponse = res.json().await.map_err(|e| e.to_string())?;
        let daemon_pub_key_bytes = STANDARD.decode(&response_data.public_key).map_err(|e| e.to_string())?;

        let mut daemon_pub_key_arr = [0u8; 32];
        daemon_pub_key_arr.copy_from_slice(&daemon_pub_key_bytes);
        let daemon_pub_key = PublicKey::from(daemon_pub_key_arr);

        let shared_secret = secret.diffie_hellman(&daemon_pub_key);

        let hkdf = Hkdf::<Sha256>::new(None, shared_secret.as_bytes());
        let mut okm = [0u8; 32];
        hkdf.expand(b"blink-ephemeral-key", &mut okm).map_err(|e| e.to_string())?;

        let cipher = ChaCha20Poly1305::new(&okm.into());
        *state.symmetric_cipher.lock().unwrap() = Some(cipher);

        // Phase 4: Securely inject credentials over newly established E2EE stream
        let cred_payload = serde_json::json!({
            "type": "CREDENTIAL_INJECTION",
            "session_id": "session-1",
            "payload": serde_json::json!({
                "vast_token": vast_token,
                "vast_instance_id": vast_instance_id
            }).to_string()
        }).to_string();

        let (nonce_b64, ciphertext_b64) = {
            let guard = state.symmetric_cipher.lock().unwrap();
            let current_cipher = guard.as_ref().unwrap();
            let mut nonce_arr = [0u8; 12];
            OsRng.fill_bytes(&mut nonce_arr);
            let nonce = Nonce::from(nonce_arr);
            let encrypted = current_cipher.encrypt(&nonce, cred_payload.as_bytes()).map_err(|e| e.to_string())?;
            (STANDARD.encode(&nonce_arr), STANDARD.encode(&encrypted))
        };

        let cred_req = PromptRequest {
            nonce: nonce_b64,
            ciphertext: ciphertext_b64
        };

        let stream_url = format!("http://{}:3000/stream", ip);
        client.post(&stream_url).json(&cred_req).send().await.map_err(|e| e.to_string())?;

        Ok(format!("Connected securely via E2EE Tunnel. Credentials injected to RAM."))
    } else {
        Err(format!("Handshake failed with status: {}", res.status()))
    }
}

// Emits stream events back to the frontend using proper line-buffering
#[tauri::command]
async fn send_prompt_stream(app: AppHandle, ip: String, prompt: String, state: State<'_, AppState>) -> Result<(), String> {
    let payload = serde_json::json!({
        "type": "PROMPT_EXECUTION",
        "session_id": "session-1",
        "payload": prompt
    }).to_string();

    let (nonce_b64, ciphertext_b64) = {
        let guard = state.symmetric_cipher.lock().unwrap();
        let cipher = guard.as_ref().ok_or("No cipher available.")?;
        let mut nonce_arr = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_arr);
        let nonce = Nonce::from(nonce_arr);
        let encrypted = cipher.encrypt(&nonce, payload.as_bytes()).map_err(|e| e.to_string())?;
        (STANDARD.encode(&nonce_arr), STANDARD.encode(&encrypted))
    };

    let req = PromptRequest { nonce: nonce_b64, ciphertext: ciphertext_b64 };
    let client = reqwest::Client::new();
    let url = format!("http://{}:3000/stream", ip);
    let mut res = client.post(&url)
        .json(&req)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    // Improved SSE streaming using a loop without buffering entire chunks poorly
    let mut buffer = String::new();
    while let Some(chunk) = res.chunk().await.map_err(|e| e.to_string())? {
        buffer.push_str(&String::from_utf8_lossy(&chunk));

        while let Some(idx) = buffer.find("\n\n") {
            let message = buffer[..idx].to_string();
            buffer = buffer[idx + 2..].to_string();

            if message.starts_with("data: ") {
                let data_str = message.trim_start_matches("data: ").trim();
                if data_str.is_empty() { continue; }

                if let Ok(sse_payload) = serde_json::from_str::<SSEResponsePayload>(data_str) {
                    let guard = state.symmetric_cipher.lock().unwrap();
                    if let Some(cipher) = guard.as_ref() {
                        if let Ok(nonce_bytes) = STANDARD.decode(&sse_payload.nonce) {
                            if let Ok(ciphertext) = STANDARD.decode(&sse_payload.ciphertext) {
                                let mut nonce_arr = [0u8; 12];
                                if nonce_bytes.len() == 12 {
                                    nonce_arr.copy_from_slice(&nonce_bytes);
                                    let nonce = Nonce::from(nonce_arr);
                                    if let Ok(decrypted) = cipher.decrypt(&nonce, ciphertext.as_ref()) {
                                        if let Ok(text) = String::from_utf8(decrypted) {
                                            app.emit("stream_event", text).unwrap();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    app.emit("stream_event", "STREAM_DONE").unwrap();
    Ok(())
}

#[tauri::command]
async fn send_teardown(ip: String, state: State<'_, AppState>) -> Result<(), String> {
    let payload = serde_json::json!({
        "type": "TEARDOWN",
        "session_id": "session-1",
        "payload": ""
    }).to_string();

    let (nonce_b64, ciphertext_b64) = {
        let guard = state.symmetric_cipher.lock().unwrap();
        let cipher = guard.as_ref().ok_or("No cipher available.")?;
        let mut nonce_arr = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_arr);
        let nonce = Nonce::from(nonce_arr);
        let encrypted = cipher.encrypt(&nonce, payload.as_bytes()).map_err(|e| e.to_string())?;
        (STANDARD.encode(&nonce_arr), STANDARD.encode(&encrypted))
    };

    let req = PromptRequest { nonce: nonce_b64, ciphertext: ciphertext_b64 };
    let client = reqwest::Client::new();
    let url = format!("http://{}:3000/stream", ip);
    let _res = client.post(&url)
        .json(&req)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
async fn proxy_vast_api(url: String, method: String, token: String, body: Option<String>) -> Result<String, String> {
    // SECURITY: Prevent Server-Side Request Forgery (SSRF) bypasses.
    // Use strict URL parsing to verify the exact scheme and host,
    // avoiding prefix checks which could be bypassed (e.g., https://console.vast.ai.evil.com/).
    let parsed_url = reqwest::Url::parse(&url).map_err(|_| "Invalid URL format".to_string())?;

    if parsed_url.scheme() != "https" {
        return Err("SSRF Security Violation: HTTPS is strictly required".to_string());
    }

    let host = parsed_url.host_str().unwrap_or("");
    if host != "console.vast.ai" && host != "api.runpod.io" {
        return Err("SSRF Security Violation: Untrusted external URL provided to internal proxy helper".to_string());
    }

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

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }
    dot_product / (norm_a * norm_b)
}

#[tauri::command]
fn calculate_similarity(target: Vec<f32>, top_k: usize, state: State<'_, AppState>) -> Result<Vec<(String, String, f32)>, String> {
    let guard = state.db_conn.lock().unwrap();
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let mut stmt = conn.prepare("SELECT id, encrypted_chunk_text, embedding_array FROM table_vectors").map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;

    let mut results = Vec::new();
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let id: String = row.get(0).map_err(|e| e.to_string())?;
        let text: String = row.get(1).map_err(|e| e.to_string())?;
        let blob: Vec<u8> = row.get(2).map_err(|e| e.to_string())?;

        let vec_len = blob.len() / 4;
        let mut float_vec = Vec::with_capacity(vec_len);
        for i in 0..vec_len {
            let mut bytes = [0u8; 4];
            bytes.copy_from_slice(&blob[i*4..(i+1)*4]);
            float_vec.push(f32::from_ne_bytes(bytes));
        }

        let similarity = cosine_similarity(&target, &float_vec);
        results.push((id, text, similarity));
    }

    results.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    results.truncate(top_k);

    Ok(results)
}

#[tauri::command]
fn save_rag_data(id: String, text: String, vector: Vec<f32>, state: State<'_, AppState>) -> Result<(), String> {
    let guard = state.db_conn.lock().unwrap();
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let mut blob = Vec::with_capacity(vector.len() * 4);
    for v in vector {
        blob.extend_from_slice(&v.to_ne_bytes());
    }

    conn.execute(
        "INSERT INTO table_vectors (id, node_id, encrypted_chunk_text, embedding_array) VALUES (?1, ?2, ?3, ?4)",
        (id.clone(), id, text, blob),
    ).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn start_afk_monitor(state: State<'_, AppState>) {
    let mut timer = state.afk_last_activity.lock().unwrap();
    *timer = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
}

#[tauri::command]
fn reset_afk_timer(state: State<'_, AppState>) {
    let mut timer = state.afk_last_activity.lock().unwrap();
    *timer = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
}

fn main() {
    let builder = tauri::Builder::default()
        .manage(AppState {
            db_conn: Mutex::new(None),
            symmetric_cipher: Mutex::new(None),
            afk_last_activity: Mutex::new(0)
        });

    builder.plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            execute_handshake,
            proxy_vast_api,
            init_db,
            calculate_similarity,
            send_prompt_stream,
            save_rag_data,
            start_afk_monitor,
            reset_afk_timer,
            send_teardown
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
