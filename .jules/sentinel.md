## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.

## 2025-06-15 - [Bypassing SSRF using URL Parsing]
**Vulnerability:** The native Tauri command `proxy_vast_api` relied on `starts_with("https://console.vast.ai/")` to validate URLs and prevent Server-Side Request Forgery (SSRF). However, string prefix checks are inherently brittle and can be bypassed using tricks like `https://console.vast.ai@malicious.com/`.
**Learning:** Never rely on string operations for URL validation in proxy commands. A URL prefix check with a trailing slash is slightly better than without, but it's still fundamentally flawed as the frontend could craft confusing URLs that parse differently than expected.
**Prevention:** Always use robust URL parsing mechanisms (like `reqwest::Url::parse`) to strictly validate the URL structure, including extracting and verifying the exact `scheme()` (e.g., `https`) and `host_str()` against an allowlist before making outbound HTTP requests.
