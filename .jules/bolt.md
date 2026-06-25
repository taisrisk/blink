## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.
## 2024-06-25 - Backend Connection Pooling
**Learning:** Initializing `reqwest::Client::new()` inside of a Rust Hyper request handler prevents HTTP connection reuse, which requires the application to perform a new TLS handshake and establish a new TCP socket per API request, significantly increasing server overhead.
**Action:** Always instantiate `reqwest::Client` once at application start and store it in shared state (e.g., using `Arc` or passing a cloned instance into service closures) to properly enable HTTP keep-alive connection pooling.
