## 2025-06-15 - [SSRF in Native Tauri Backend proxy commands]
**Vulnerability:** A native Tauri proxy command (`proxy_vast_api` in `main.rs`) designed to bypass CORS restrictions blindly accepted and fetched any arbitrary URL passed from the frontend without sanitization or validation. This allowed the frontend to force the backend to perform GET/POST/PUT/DELETE requests to arbitrary endpoints.
**Learning:** Native cross-origin proxy utilities must strictly lock down permissible destinations via hardcoded URL prefix allow-lists, otherwise they act as a trivial SSRF vector.
**Prevention:** Hardcode or tightly validate base API URLs within the native backend code before making the outbound HTTP request. Do not trust URLs constructed entirely by the frontend client.
## 2025-03-05 - Prevent SSRF via URL Prefix Bypass
**Vulnerability:** The \`proxy_vast_api\` Tauri command validated external URLs using simple string prefix checks (\`starts_with("https://console.vast.ai/")\`).
**Learning:** Using \`starts_with\` for URL validation allows basic bypasses (like trailing \`@\` or crafting subdomains).
**Prevention:** Always use \`reqwest::Url::parse\` and verify both the \`scheme()\` (e.g., strictly \`https\`) and the exact \`host_str()\` instead of relying on string prefix checks.
