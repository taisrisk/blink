## 2024-06-21 - Keyboard Accessibility Enhancements
**Learning:** Found multiple interactive elements in the main App component missing clear focus states, breaking keyboard accessibility.
**Action:** Always include `focus-visible:ring-1 focus-visible:ring-[#fffdc7] focus-visible:outline-none` or similar focus indicators on buttons and custom toggle switches.
