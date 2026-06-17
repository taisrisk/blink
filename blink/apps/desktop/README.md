# blink-desktop

The Tauri + React client for the `blink` zero-knowledge inference mesh.

## Development

```bash
npm install
npm run dev # Note: The webview requires Tauri IPC to function. Use `npm run tauri dev`.
npm run tauri dev
```

## Security Note
This client handles your local SQLCipher database and generates dynamic session keys. Do not expose your Vast.ai API tokens in environment variables or hardcode them into the UI.
