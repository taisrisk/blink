## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.
## 2024-06-22 - Destructive Action Inline Confirmation
**Learning:** For destructive actions like purging the database, using standard browser `alert` or `confirm` breaks the application's clean design system flow. Users prefer inline, double-verification states right in the form.
**Action:** When implementing potentially destructive UX paths, replace traditional browser dialogs with an inline toggle state (e.g. `confirmPurge`) that expands to show a warning and specific action buttons using existing Tailwind color matrices.
