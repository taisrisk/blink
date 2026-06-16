## 2024-06-15 - Tauri Mock Context Limitations
**Learning:** When developing locally in the browser (without Tauri native APIs via `npm run tauri dev`), the application cannot advance past the "idle" connection phase because the Vast provider relies on mocked `safeInvoke` calls that don't replicate the actual state required to reach the "chat" view.
**Action:** When performing Playwright UI testing/verification on the browser dev server (`localhost:1420`), only test components visible in the initial "idle" state (like the Vast API input and Multi-Agent switch). Do not attempt to script journeys into the chat view unless testing inside the native Tauri window.

## 2026-06-16 - Tailwind Ring Focus Offset for Dark Backgrounds
**Learning:** Adding a focus ring to elements like custom switches with dark backgrounds (like `#000000` or `#050505`) without an offset makes the focus state invisible because it blends with the dark UI components.
**Action:** Use `focus-visible:ring-offset-2 focus-visible:ring-offset-[#050505]` in combination with the ring color (e.g. `focus-visible:ring-[#fffdc7]`) to ensure the focus state is clearly separated from the background and highly visible.
