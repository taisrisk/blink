## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.

## 2025-06-15 - [SSRF bypass via string prefix matching]
**Vulnerability:** The native proxy function validated allowed URLs using simple `url.starts_with("https://console.vast.ai/")`. This is vulnerable to trivial SSRF bypasses via domain prefixing or path tricks (e.g. `https://console.vast.ai.evil.com/`).
**Learning:** Never use string manipulation (`starts_with`) for URL security boundary checks. It fails to account for URI parsing semantics.
**Prevention:** Always parse the URL strictly (e.g. `reqwest::Url::parse`) and individually assert `scheme() == "https"` and exactly match `host_str()`.
