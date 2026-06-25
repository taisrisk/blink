## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.

## 2024-06-25 - Inline Double Verification
**Learning:** Implementing inline double-verification for destructive actions like data deletion keeps the user in-context without resorting to native browser alerts, reducing friction.
**Action:** Prioritize inline component replacement over global modals or window.alerts for localized destructive form actions, ensuring proper keyboard focus management during the transition.
