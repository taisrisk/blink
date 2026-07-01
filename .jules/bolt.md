## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.
## 2024-07-01 - Connection Pooling in Rust Services
**Learning:** Rust backend services lose significant performance and scalability by constantly instantiating `reqwest::Client::new()` on each incoming request, as it skips HTTP connection pooling and initiates a costly TCP/TLS handshake every time.
**Action:** Always instantiate `reqwest::Client` exactly once during application initialization and share it across handlers using connection pooling, leveraging state management wrappers (e.g. `Arc<Mutex<AppState>>` or passing it directly in `service_fn`).
