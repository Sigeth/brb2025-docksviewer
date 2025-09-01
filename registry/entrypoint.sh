#!/usr/bin/env bash
set -euo pipefail
set -x

cleanup() {
  echo "Caught interrupt. Stopping registry..."
  if [[ -n "$REG_PID" ]] && kill -0 "$REG_PID" 2>/dev/null; then
    kill "$REG_PID"
    wait "$REG_PID" || true
  fi
  exit 0
}

# Trap Ctrl+C (SIGINT) and termination signals
trap cleanup SIGINT SIGTERM

# Start the registry in background (call the binary directly)
registry serve /etc/distribution/config.yml &
REG_PID=$!

# Wait for it to come up (up to ~10s)
for i in {1..50}; do
  if curl -fsS http://127.0.0.1/v2/_catalog >/dev/null; then
    break
  fi
  # If the registry died, surface its exit
  if ! kill -0 "$REG_PID" 2>/dev/null; then
    echo "Registry process exited early"
    wait "$REG_PID"
  fi
  sleep 0.2
done

# Preload tarballs if present
if [ -f /docker-images/docksviewer.tar ]; then
  skopeo copy --insecure-policy --dest-tls-verify=false \
    docker-archive:/docker-images/docksviewer.tar \
    docker://127.0.0.1/docksviewer:latest
fi

if [ -f /docker-images/boats.tar ]; then
  skopeo copy --insecure-policy --dest-tls-verify=false \
    docker-archive:/docker-images/boats.tar \
    docker://127.0.0.1/boats:latest
fi

# Keep the registry in the foreground
wait "$REG_PID"
