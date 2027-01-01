#!/usr/bin/env bash
set -euo pipefail
docker build -t orin-dsh dsh
docker run --rm --network none --cap-drop ALL --security-opt no-new-privileges \
  --read-only --tmpfs /tmp:exec,nosuid,nodev,mode=1777 --pids-limit 128 --memory 1536m \
  orin-dsh
