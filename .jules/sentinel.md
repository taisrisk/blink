## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.
## 2025-02-14 - Fix SSRF Vulnerability in proxy_vast_api

**Vulnerability:** The native Tauri command `proxy_vast_api` validated URLs using a naive string `starts_with` check. An attacker could bypass this by using a crafted URL like `https://console.vast.ai.attacker.com/`.

**Learning:** String prefix checks are insufficient for URL validation and can lead to Server-Side Request Forgery (SSRF) bypasses because they don't properly parse the domain and path components.

**Prevention:** Always use a proper URL parsing library (like `reqwest::Url::parse` or `url::Url`) to strictly validate the `scheme` and exactly match the `host_str` to an allowed list when writing proxy functions.
