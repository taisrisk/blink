## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.
## 2024-05-18 - Avoid per-request reqwest::Client overhead
**Learning:** Instantiating `reqwest::Client::new()` on every request in `hyper` services bypasses connection pooling, causing significant performance bottlenecks due to expensive TCP connection establishment and TLS handshakes for each external API call.
**Action:** Always initialize `reqwest::Client` once at startup and share it across request handlers via `std::sync::Arc<AppState>`. `client.clone()` is a cheap operation that shares the underlying connection pool.
