## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.

## 2026-06-28 - Inline Confirmation Dialogs & Form Accessibility
**Learning:** Implementing destructive UI actions (like purging databases) using standard browser window alerts breaks user flow. Forms must also have explicitly linked `<label htmlFor>` and `<input id>` pairs for screen reader accessibility.
**Action:** Use inline double-verification UI components for destructive actions to preserve context, and always explicitly link form labels to inputs.
