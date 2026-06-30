## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.
## 2025-02-14 - SSRF Bypass via Starts-With URL Validation
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend if it passed a `starts_with` check. This allowed SSRF bypasses via subdomains (e.g., `https://console.vast.ai.attacker.com`).
**Learning:** Using string prefix checks like `starts_with()` for URLs is insufficient and prone to domain hijacking bypasses.
**Prevention:** Always use proper URL parsing libraries (like `reqwest::Url::parse()`) and independently verify both the `scheme()` and `host_str()` for security checks.
