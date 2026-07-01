## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.

## 2026-07-01 - Inline Destructive Confirmation
**Learning:** Implementing inline double-verification for destructive actions (like data deletion) preserves user context better than standard browser alerts and is well-suited for high-stakes actions in this app.
**Action:** Use local state (e.g., `confirmDelete`) to toggle a button's label and style, requiring a second click to execute, and an `onBlur` handler to safely reset the state if the user clicks away.
