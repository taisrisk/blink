# Blink Architecture

Blink is a Zero-Trust decentralized inference mesh.

## Components
- **Desktop/Mobile Apps:** Client-side RAG, secure UI, marketplace orchestrator.
- **Daemon:** Rust-based in-memory execution layer.
- **Marketplace Manager:** Automated GPU deployment.

## Cryptography
All payloads are E2E encrypted using X25519 ECDH + ChaCha20Poly1305.
