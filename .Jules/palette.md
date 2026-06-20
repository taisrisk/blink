## 2024-03-01 - Inline Double-Verification for Destructive Actions
**Learning:** Replaced standard browser alerts with inline double-verification UI to preserve context for destructive actions (like database purge) and provide better UX. Ensures that the interface feels embedded and cohesive.
**Action:** Use inline verification patterns with cancel/confirm buttons in the same component layout, and always apply `focus-visible` styles to these buttons for accessibility, rather than using `window.alert` or `window.confirm`.
