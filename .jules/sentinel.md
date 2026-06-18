## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.

## 2025-06-15 - [SSRF Bypass via String Prefix Checks]
**Vulnerability:** The native Tauri proxy command `proxy_vast_api` validated URLs using a naive string `starts_with()` check (`url.starts_with("https://console.vast.ai/")`). This is vulnerable to SSRF bypasses, as an attacker could supply a URL like `https://console.vast.ai.attacker.com/` which passes the prefix check but resolves to an attacker-controlled domain.
**Learning:** String prefix checks are insufficient and dangerous for URL validation because they do not correctly parse the URL structure, allowing attackers to exploit subdomains or path traversal tricks.
**Prevention:** Always use a proper URL parsing library (like `reqwest::Url::parse` in Rust) to decompose the URL. Explicitly verify the `scheme()` and `host_str()` against an exact allowlist before making any outbound HTTP requests.
