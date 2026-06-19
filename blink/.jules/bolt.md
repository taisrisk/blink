## 2024-05-24 - Optimize HTTP Connection Pooling for Local Loopback
**Learning:** Re-instantiating `reqwest::Client` on every request destroys connection pooling. For local loopback APIs like Ollama, where connection setup overhead (TCP handshake) becomes a dominant factor in latency, reusing a single `Client` is crucial for performance.
**Action:** Store `reqwest::Client` in a shared application state (e.g., `Arc<Mutex<AppState>>`) and reuse it across request handlers instead of calling `reqwest::Client::new()` repeatedly.
