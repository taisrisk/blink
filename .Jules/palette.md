## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.

## 2024-06-27 - Actionable Empty States
**Learning:** Replaced a plain-text empty state in `Dashboard.tsx` with an actionable `Link` component. Users facing an empty mesh are now directly guided to the marketplace via a focused call-to-action button, reducing friction.
**Action:** Always provide actionable calls-to-action in empty states rather than static informational text, and ensure such interactive elements use explicit keyboard accessibility styles (e.g., `focus-visible:ring-2`).
