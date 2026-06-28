## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.
## 2026-06-28 - [Fix SSRF bypass in Vast AI Proxy]
**Vulnerability:** Found a Server-Side Request Forgery (SSRF) vulnerability in `blink/apps/desktop/src-tauri/src/main.rs`. The `proxy_vast_api` command checked external URLs using `url.starts_with("https://console.vast.ai/")`.
**Learning:** Prefix checks for URL validation are insecure and can be bypassed easily by attackers (e.g., `https://console.vast.ai.evil.com/`).
**Prevention:** Always validate external URLs using strict parsing (like `reqwest::Url::parse`), explicitly verifying both the URL `scheme()` and `host_str()`.
