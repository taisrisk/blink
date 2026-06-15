# blink

**P2P Private, Stateless, Zero-Knowledge Ephemeral Inference Mesh**

**blink** is a decentralized, zero-knowledge, ephemeral AI platform designed to completely unburden client hardware by offloading computational inference, embedding operations, and multi-agent routing to untrusted, bottom-dollar marketplace cloud GPUs (e.g., Vast.ai).

The core architectural requirement assumes that **all remote hosting providers are compromised and hostile**. To achieve absolute privacy, **blink** utilizes client-side end-to-end encryption (E2EE) ciphers (ECDH + ChaCha20Poly1305), in-memory volatile execution spaces (`/dev/shm`), zero local logging on remote instances, and an automatic platform-specific dead-man's switch that executes a hard cryptographic scorched-earth self-destruct cycle the moment a user disconnects or goes AFK.

## Features

- **End-to-End Cryptography:** Every network packet is wrapped in a uniform, high-entropy cipher. Keys are negotiated via ECDH, and symmetrical payloads use ChaCha20Poly1305.
- **Zero-Disk Footprint Daemon:** The Rust-based daemon runs completely in memory. It never writes prompt logs, API tokens, or history to a physical block.
- **Scorched-Earth Protocol:** A parallel asynchronous monitor (`swatch.sh`) continuously checks an active heartbeat. If dropped, it forcefully kills all workloads, flushes the kernel cache, safely shreds the in-memory keys, and sends a self-destruct API call directly to the marketplace provider to terminate billing.
- **Out-of-Band Fallback:** If the daemon fails to trigger its own destruction, the client issues a secondary out-of-band kill command directly to the marketplace API.
- **Resruption Mode (Zero-State Node Failover):** If a compute node dies mid-inference, the client transparently spins up a fallback node, renegotiates the E2EE handshake, and seamlessly streams local context to resume execution without data loss.

## Tech Stack

- **Desktop Client:** Tauri, React, TypeScript, TailwindCSS. (Requires Tauri native context).
- **Backend/Daemon:** Rust, Tokio, Hyper, pure memory allocation mappings.
- **Mobile Client:** Native Swift + SwiftUI + CryptoKit.
- **Local Storage:** SQLite ciphering for isolated client-side RAG storage.
- **Deployment:** Vast.ai API integrated dynamic provisioning.

## Getting Started

### 1. The Daemon

The blink-daemon acts as the execution layer on the hostile marketplace node.

```bash
cd blink-daemon
cargo build --release
```
*Note: In production, the daemon is automatically built and injected into the container dynamically by the desktop client via the `onstart` deployment script to ensure zero external dependency contamination.*

### 2. The Desktop App

The primary interface. Note that this requires native execution context; it *will not* function properly via web-browser `localhost:1420` due to native filesystem and IPC requirements.

```bash
cd blink-desktop
npm install
npm run tauri dev
```

### 3. The iOS App

Native mobile client implementing the same strict cryptographic guarantees via `CryptoKit`.

```bash
cd blink-ios
# Open with Xcode
```

## Security Posture

- **Memory Locking:** The default provisioning payload pins Docker containers using `--memory-swappiness=0` and hard swap ceilings to ensure hostile hosts cannot extract keys from disk paginations.
- **Volatile Token Injection:** API credentials provided by the user are never sent in plaintext. They are passed encrypted during the Handshake Phase (`CREDENTIAL_INJECTION`), decrypted directly into `/dev/shm` on the remote node, and used solely by the self-destruct mechanism.

## License

MIT
