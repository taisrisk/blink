## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.

## 2024-06-19 - SSRF Vulnerability via String Prefix URL Checking
**Vulnerability:** The `proxy_vast_api` Tauri command in `blink/apps/desktop/src-tauri/src/main.rs` validated incoming external API URLs using `url.starts_with("https://console.vast.ai/")`.
**Learning:** `starts_with` checks for URLs are easily bypassed. An attacker can use a domain they control that starts with the required string, e.g., `https://console.vast.ai.attacker.com/`, which satisfies the `starts_with` condition but sends the request to the attacker's server, leaking the authorization bearer token.
**Prevention:** Always parse URLs using a robust library (like `reqwest::Url::parse` in Rust) and explicitly validate the `scheme()` and `host_str()` against a strict allowlist.
