#!/usr/bin/env bash
set -euo pipefail
if [[ ${GITHUB_ACTIONS:-} == true ]]; then
  cargo +1.85.1 fmt -p orin-household
fi
if [[ ${GITHUB_ACTIONS:-} == true || ${ORIN_REAL:-} == 1 ]]; then
  bash scripts/check-reminders.sh
fi
docker build -t orin-dsh dsh
docker run --rm --network none --cap-drop ALL --security-opt no-new-privileges \
  --read-only --tmpfs /tmp:exec,nosuid,nodev,mode=1777 --pids-limit 128 --memory 1536m \
  orin-dsh

if [[ ${GITHUB_ACTIONS:-} == true || ${ORIN_REAL:-} == 1 ]]; then
  bash scripts/real.sh
  lean_dir=$(mktemp -d)
  trap 'rm -rf "$lean_dir"' EXIT
  curl -fsSL --retry 2 --max-time 120 \
    https://github.com/leanprover/lean4/releases/download/v4.15.0/lean-4.15.0-linux.tar.zst |
    tar --zstd -x -C "$lean_dir" --strip-components=1
  "$lean_dir/bin/lean" verification/Household.lean
  echo 'Lean household revision proofs passed'
fi
