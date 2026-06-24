## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.
## 2026-06-24 - [SSRF Bypass via String Prefix Matching]
**Vulnerability:** The `proxy_vast_api` command in the Rust backend previously validated URLs using `.starts_with("https://console.vast.ai/")` and `.starts_with("https://api.runpod.io/")`.
**Learning:** Checking URL validity by prefix allows attackers to bypass domain restrictions by crafting URLs like `https://console.vast.ai.attacker.com`.
**Prevention:** Use a proper URL parser (like `reqwest::Url::parse`) and explicitly validate the `.scheme()` and `.host_str()` for exact matches.
