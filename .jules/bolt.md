## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.
## 2024-03-24 - [Minimize Connection Setup Latency in Tauri Proxy]
 **Learning:** Instantiating a new `reqwest::Client` on every request prevents HTTP connection pooling, adding significant overhead for local loopback calls (like to the Ollama loopback on `127.0.0.1:11434`).
 **Action:** Always initialize `reqwest::Client` once and store it in application state (`AppState`), using its internal `Arc` for cheap cloning across request handlers to maintain connection pools.
