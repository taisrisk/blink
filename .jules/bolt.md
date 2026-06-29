## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.

## 2026-06-29 - Zustand Selective State Subscriptions
**Learning:** Components subscribing to a Zustand store using `const { state1, state2 } = useAppStore()` will re-render whenever ANY state in the store changes, not just the destructured ones. This causes unnecessary re-renders in components that don't depend on the changing state (like `Marketplace.tsx` and `Settings.tsx` re-rendering when `nodes` array changes).
**Action:** Always use atomic selectors like `const state1 = useAppStore(state => state.state1);` to ensure components only re-render when the specific state they need changes.
