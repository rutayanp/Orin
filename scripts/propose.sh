#!/usr/bin/env bash
# Read a prompt from stdin. This process has no database or approval mount.
set -euo pipefail
name=${1:?expected isolated llama.cpp container name}
[[ $(docker inspect -f '{{.HostConfig.NetworkMode}}' "$name") == none ]] || {
  echo 'Refusing model with external networking' >&2
  exit 1
}
timeout 90 docker run --rm -i --network "container:$name" \
  --cap-drop ALL --security-opt no-new-privileges --read-only --tmpfs /tmp:exec,nosuid,nodev,mode=1777 \
  --pids-limit 128 --memory 1536m orin-dsh python adapter.py --household
