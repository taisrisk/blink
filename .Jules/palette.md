## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.
## 2026-06-24 - Inline Destructive Action Confirmation
**Learning:** Relying purely on standard browser alerts for destructive actions disrupts user flow and context. Inline double-verification confirmation patterns provide a much safer and context-preserving experience within the app's native UI.
**Action:** When implementing destructive UI actions (like data deletion), use inline double-verification confirmation dialogs or states rather than standard browser window alerts.
