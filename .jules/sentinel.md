## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.
## 2025-03-09 - Fix SSRF Vulnerability in proxy_vast_api
**Vulnerability:** URL validation in `proxy_vast_api` was using `starts_with` which allowed SSRF bypasses via `@` character (e.g., `https://console.vast.ai@attacker.com/`).
**Learning:** String prefix checks for URLs are inherently insecure because `reqwest::Url` parsing logic interprets parts differently (e.g., as username/password) than simple string matching does.
**Prevention:** Always use a proper URL parser like `reqwest::Url::parse` and validate explicitly against `host_str()` and `scheme()` to ensure the final destination is trusted.
