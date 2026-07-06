## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.
## 2024-05-24 - [SSRF Bypass via String Prefix Matching]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted URLs by verifying only their string prefix using `.starts_with("https://console.vast.ai/")`. This allowed bypasses by formulating URLs like `https://console.vast.ai@malicious.com/`.
**Learning:** String matching on URLs is inherently brittle and vulnerable to SSRF bypasses via basic URL structure tricks, such as using the trusted prefix as basic auth credentials before an `@` symbol.
**Prevention:** Always use proper URL parsing libraries (like `reqwest::Url::parse`) to strictly validate the `.scheme()` and `.host_str()` explicitly before performing external backend requests.
