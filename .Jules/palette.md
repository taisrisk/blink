## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.
## 2025-02-28 - Danger Zone Destructive Actions
**Learning:** Destructive actions like 'Purge Local RAG Database' need inline double-verification UI to preserve user context and prevent accidental deletion instead of standard browser alerts, as specified in memory guidelines.
**Action:** When creating destructive action buttons, utilize `useState` to handle confirmation states directly within the button component structure, ensuring keyboard accessibility (`focus-visible`) and cancelability.
