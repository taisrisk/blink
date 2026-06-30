## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.
## 2024-05-18 - Inline Double-Verification for Destructive Actions
**Learning:** Standard browser window alerts for destructive actions break user context and are often instinctively dismissed. Using inline double-verification UI within the component itself provides better context and reduces accidental destructive operations.
**Action:** Use conditional inline UI (like an "Are you sure?" state swapping out the initial button) for critical destructive actions instead of standard alerts.
