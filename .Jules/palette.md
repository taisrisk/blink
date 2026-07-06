## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.

## 2026-07-06 - Inline Double Verification for Destructive Actions
**Learning:** Implementing inline double-verification instead of standard browser alerts for destructive actions (like purging databases) preserves user context and prevents accidental clicks more effectively.
**Action:** Use inline confirmation states within the component for all high-risk actions to maintain flow and safety.
