## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.
## 2024-11-28 - Avoid Per-Request reqwest::Client
**Learning:** Creating a `reqwest::Client::new()` per request discards HTTP connection pooling and incurs expensive TLS/TCP overhead for each connection to the local Ollama loopback.
**Action:** Always initialize `reqwest::Client` once globally and share it across request handlers (e.g., using `Arc<Mutex<AppState>>`) to maintain an active connection pool.
