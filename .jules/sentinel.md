## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.

## 2024-05-24 - [SSRF Bypass in proxy_vast_api]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation using string prefix checks (`starts_with`). This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints if they were prefixed correctly but routed elsewhere (e.g., `https://console.vast.ai@evil.com/`).
**Learning:** Checking for string prefixes (`starts_with`) for URL validation is insecure as it fails to account for URI parsing rules like user info or parameter abuse, which can lead to SSRF vulnerabilities.
**Prevention:** Always use proper URL parsing libraries (like `reqwest::Url::parse`) to strictly validate both the `scheme()` (e.g., `https`) and exact `host_str()` (e.g., `console.vast.ai`) rather than trusting arbitrary string comparisons.
