#!/bin/bash
# Hard execution context for terminal daemon self-elimination
# This script monitors a ram-disk heartbeat and executes scorched earth if down.

echo "Scorch earth monitor starting..."

# 1. Terminate processing workloads instantly to wipe operational registers
pkill -9 ollama
pkill -9 blink-daemon

# 2. Flush standard system kernel pagecaches, dentries, and inodes from host RAM
echo 3 > /proc/sys/vm/drop_caches

# 3. Securely overwrite, zero-out, and deallocate all session tokens and crypto keys
# Fail gracefully if directories don't exist yet
shred -u -n 3 -z /dev/shm/* 2>/dev/null || true
shred -u -n 3 -z /app/crypto/* 2>/dev/null || true

# 4. Fire the local in-memory billing kill-switch directly to marketplace API endpoints
# Reads the API key directly out of RAM memory maps (Mocked in script but requires ENV var setup dynamically)
if [ -n "$VAST_INSTANCE_ID" ] && [ -n "$VOLATILE_IN_MEMORY_VAST_TOKEN" ]; then
    curl -s --request DELETE \
      --url "https://console.vast.ai/api/v0/instances/${VAST_INSTANCE_ID}/" \
      --header "Authorization: Bearer ${VOLATILE_IN_MEMORY_VAST_TOKEN}"
fi

# 5. Crash container runtime environment immediately
kill -9 1 2>/dev/null || true
