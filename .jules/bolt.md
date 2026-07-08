## 2024-05-18 - Missing memoization for ChatMessage rendering
**Learning:** `App.tsx` directly renders a list of chat messages inside the `chatLog.map` loop. Since `chatLog` can grow dynamically, every keypress in the `prompt` input or any other state change in `App.tsx` will cause all chat messages to unnecessarily re-render, creating a performance bottleneck for long chat histories.
**Action:** Extract the chat message rendering into a separate component wrapped with `React.memo` to ensure individual messages only re-render if their props change, protecting them from unrelated state updates in the parent component.

## 2024-05-18 - [Optimize Zustand React Component Subscriptions]
 **Learning:** Standard destructuring of the Zustand store `const { stateA, stateB } = useStore()` causes the React component to subscribe to all state changes within the store, leading to unnecessary re-renders whenever unrelated state changes occur.
 **Action:** Always use atomic selectors `const stateA = useStore(state => state.stateA)` when using Zustand to ensure the component only re-renders when its specific dependencies change.
