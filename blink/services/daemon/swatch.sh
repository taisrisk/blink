#!/bin/sh
# Hard execution context for terminal daemon self-elimination
# This script monitors a ram-disk heartbeat and executes scorched earth if down.

# Redirect all stdout and stderr to /dev/null per strict privacy requirements
exec >/dev/null 2>&1

# 1. Terminate processing workloads instantly to wipe operational registers
pkill -9 ollama
pkill -9 blink-daemon

# 2. Flush standard system kernel pagecaches, dentries, and inodes from host RAM
echo 3 > /proc/sys/vm/drop_caches

# 3. Securely overwrite, zero-out, and deallocate all session tokens and crypto keys
# Fail gracefully if directories don't exist yet
shred -u -n 3 -z /dev/shm/* || true
shred -u -n 3 -z /app/crypto/* || true

# 4. Fire the local in-memory billing kill-switch directly to marketplace API endpoints
# Reads the API key directly out of volatile RAM-backed file
if [ -f "/dev/shm/vast_token" ] && [ -f "/dev/shm/vast_instance_id" ]; then
    VAST_TOKEN=$(cat /dev/shm/vast_token)
    INSTANCE_ID=$(cat /dev/shm/vast_instance_id)
    curl -s --request DELETE \
      --url "https://console.vast.ai/api/v0/instances/${INSTANCE_ID}/" \
      --header "Authorization: Bearer ${VAST_TOKEN}"
fi

# 5. Crash container runtime environment immediately
kill -9 1 || true
