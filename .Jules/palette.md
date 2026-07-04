## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.
## 2024-07-04 - Focus Visible Accessibility on Custom Tailwind Controls
**Learning:** Custom styled interactive elements in Tailwind often lose their native focus indicators, making the UI inaccessible to keyboard users unless explicitly redefined.
**Action:** Always append focus-visible utility classes (like `focus-visible:ring-1 focus-visible:ring-[#fffdc7]`) to custom interactive elements to ensure accessible keyboard navigation.
