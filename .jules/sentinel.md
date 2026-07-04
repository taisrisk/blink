## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.
## 2026-07-04 - SSRF Vulnerability via URL Prefix Check in Proxy Command
**Vulnerability:** The `proxy_vast_api` Tauri proxy command validated external destination URLs using `.starts_with("https://console.vast.ai/")`. This is brittle and could potentially be bypassed by clever URL construction or encoding, leading to Server-Side Request Forgery (SSRF).
**Learning:** String matching on URLs is generally unsafe for security boundaries because the URL specification is complex (e.g. basic auth components like `https://console.vast.ai@evil.com`).
**Prevention:** Always use a dedicated URL parsing library (like `reqwest::Url::parse`) to destructure the URL and explicitly validate the `scheme()` and exact `host_str()` before proceeding with requests in proxy commands.
