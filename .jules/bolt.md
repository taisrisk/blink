## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.
## 2026-07-05 - Atomic Zustand Selectors
**Learning:** Destructuring a Zustand store (e.g., `const { a, b } = useStore()`) causes the component to re-render whenever ANY value in the store changes, even those not destructured. This is a common performance bottleneck in React applications using Zustand.
**Action:** Always use atomic selectors (e.g., `const a = useStore(state => state.a)`) for each specific state piece needed to prevent unnecessary re-renders.
