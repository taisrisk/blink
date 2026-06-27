## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.

## 2024-06-27 - Reuse reqwest::Client across request handlers to enable HTTP connection pooling
**Learning:** Instantiating `reqwest::Client::new()` per request inside hyper service handlers causes high latency by resetting connection pooling and repeatedly forcing new TCP/TLS handshakes to external services like Ollama/Vast.ai API. Reusing a single cloned client via shared state resolves this.
**Action:** When using `reqwest::Client` in rust web servers, always initialize it once in `main()` and clone it across request handlers instead of calling `new()`.
