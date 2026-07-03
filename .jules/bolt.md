## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.
## 2025-05-18 - Zustand store atomic selectors
**Learning:** Destructuring the Zustand store (`const { apiKey } = useAppStore()^`) triggers a re-render of the component every time *any* value in the store changes (like the `nodes` array). This was occurring in `Marketplace.tsx` and `Settings.tsx`.
**Action:** Always use atomic selectors (`const apiKey = useAppStore(state => state.apiKey)`) instead of destructuring the entire store to prevent unnecessary re-renders when unrelated store properties change.
