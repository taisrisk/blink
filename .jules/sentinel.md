## 2025-02-27 - URL Validation with reqwest::Url
**Vulnerability:** Weak URL validation relying on string prefix matching (`url.starts_with()`), which is generally fragile and an anti-pattern.
**Learning:** Even though the original code happened to be secure because it included trailing slashes, string-based URL validation is prone to errors. An attacker could potentially find bypasses using obfuscated characters, URL encoding, or user-info segments (`@`).
**Prevention:** Always use a robust, standardized URL parser like `reqwest::Url::parse` to extract and validate the `host_str()` and `scheme()` explicitly. Avoid relying on simple string matching operations for sensitive URL routing or proxying.
