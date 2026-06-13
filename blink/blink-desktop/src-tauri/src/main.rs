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
use tauri::State;

struct AppState {
    db_conn: Mutex<Option<Connection>>,
    symmetric_cipher: Mutex<Option<ChaCha20Poly1305>>,
}

#[derive(Serialize)]
struct HandshakeRequest {
    public_key: String,
}

#[derive(Deserialize)]
struct HandshakeResponse {
    public_key: String,
}

#[tauri::command]
fn init_db(state: State<'_, AppState>) -> Result<String, String> {
    let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;

    // Generate secure dynamic key for SQLCipher
    let mut key_bytes = [0u8; 32];
    OsRng.fill_bytes(&mut key_bytes);
    let key_hex = hex::encode(key_bytes);
    conn.execute(&format!("PRAGMA key = '{}';", key_hex), []).map_err(|e| e.to_string())?;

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
    Ok("SQLCipher Database schema initialized securely".to_string())
}

#[tauri::command]
async fn execute_handshake(token: String, ip: String, state: State<'_, AppState>) -> Result<String, String> {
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

        Ok(format!("Connected securely to {} via Rust. ECDH handshake complete.", ip))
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

// Cosine similarity for Float32 vectors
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
fn calculate_similarity(target: Vec<f32>, top_k: usize, state: State<'_, AppState>) -> Result<Vec<(String, f32)>, String> {
    // In a full app, we would query the db, decrypt the vectors, and sort by cosine similarity.
    // For this demonstration, we query the SQLCipher db directly.
    let guard = state.db_conn.lock().unwrap();
    let conn = guard.as_ref().ok_or("Database not initialized")?;

    let mut stmt = conn.prepare("SELECT id, embedding_array FROM table_vectors").map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;

    let mut results = Vec::new();
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let id: String = row.get(0).map_err(|e| e.to_string())?;
        let blob: Vec<u8> = row.get(1).map_err(|e| e.to_string())?;

        // Convert blob back to Vec<f32> securely
        let vec_len = blob.len() / 4;
        let mut float_vec = Vec::with_capacity(vec_len);
        for i in 0..vec_len {
            let mut bytes = [0u8; 4];
            bytes.copy_from_slice(&blob[i*4..(i+1)*4]);
            float_vec.push(f32::from_ne_bytes(bytes));
        }

        let similarity = cosine_similarity(&target, &float_vec);
        results.push((id, similarity));
    }

    results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    results.truncate(top_k);

    Ok(results)
}

fn main() {
    tauri::Builder::default()
        .manage(AppState {
            db_conn: Mutex::new(None),
            symmetric_cipher: Mutex::new(None)
        })
        .plugin(tauri_plugin_log::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![execute_handshake, proxy_vast_api, init_db, calculate_similarity])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
