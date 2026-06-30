## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.
## 2024-06-30 - Connection Pooling for reqwest::Client
**Learning:** Instantiating `reqwest::Client::new()` per request is extremely inefficient in Rust because it sets up a new TCP/TLS connection every time, ignoring connection pooling.
**Action:** Always initialize `reqwest::Client` once and share it (e.g. via `Arc` in `AppState` or passing clones since `reqwest::Client` uses `Arc` internally) across request handlers.
