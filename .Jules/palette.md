## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.

## 2026-06-26 - Keyboard Focus Visibility
**Learning:** The application's custom interactive components lacked clear keyboard focus indicators, which made keyboard navigation difficult and created an accessibility barrier.
**Action:** Add `focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#fffdc7]` (plus appropriate ring offsets where necessary) to all interactive elements to ensure visual feedback during keyboard navigation.
