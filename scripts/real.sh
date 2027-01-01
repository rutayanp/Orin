#!/usr/bin/env bash
set -euo pipefail
work=$(mktemp -d)
name=orin-model-$$
trap 'docker rm -f "$name" >/dev/null 2>&1 || true; rm -rf "$work"' EXIT
curl -fsSL --retry 3 --max-time 120 -o "$work/model.gguf" \
  https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/qwen2.5-1.5b-instruct-q4_k_m.gguf
echo "6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e  $work/model.gguf" | sha256sum -c -
cp dsh/household.gbnf "$work/"
chmod 755 "$work"
chmod 644 "$work"/*
docker run -d --name "$name" --network none --cap-drop ALL --security-opt no-new-privileges \
  -v "$work:/models:ro" ghcr.io/ggml-org/llama.cpp@sha256:70418097fb0c345b461a32359a2ac0273e7bf455180037ee4ebc0952dbe220c2 \
  -m /models/model.gguf --alias orin-local --host 127.0.0.1 --port 8080 \
  --grammar-file /models/household.gbnf --temp 0 --seed 42 -c 4096 -np 1 -t 2
for attempt in {1..45}; do
  if docker run --rm --network "container:$name" orin-dsh python -c 'import urllib.request; urllib.request.urlopen("http://127.0.0.1:8080/health", timeout=2)' 2>/dev/null; then break; fi
  if [[ $(docker inspect -f '{{.State.Running}}' "$name") != true || $attempt == 45 ]]; then
    docker logs "$name"; exit 1
  fi
  sleep 1
done
propose() {
  printf '%s\n' "$1" | bash scripts/propose.sh "$name"
}
start=$SECONDS
proposal=$(propose "Add milk to my shopping list")
echo "Synthetic proposal in $((SECONDS-start))s: $proposal"
jq -e '. == {"op":"add","list":"shopping","item":"milk"}' <<< "$proposal"

# Only this synthetic test supplies an automatic, independent approval.
# Keep data outside the model's bind mount.
state=$(mktemp -d)
trap 'docker rm -f "$name" >/dev/null 2>&1 || true; rm -rf "$work" "$state"' EXIT
tool=target/debug/orin-household
echo '{"op":"add","list":"shopping","item":"milk"}' > "$state/approved"
if "$tool" "$state/db" home req1 0 <<< "$proposal"; then exit 1; fi
for replay in 1 2; do
  "$tool" "$state/db" home req1 0 "$state/approved" <<< "$proposal" |
    jq -e '. == {"revision":1,"items":["milk"]}'
done
echo '{"op":"list","list":"shopping","item":""}' |
  "$tool" "$state/db" home read 0 | jq -e '. == {"revision":1,"items":["milk"]}'
task=$(propose "Add laundry to my todo list")
echo "Synthetic task proposal: $task"
echo '{"op":"add","list":"todo","item":"laundry"}' > "$state/task"
"$tool" "$state/db" home req2 0 "$state/task" <<< "$task" |
  jq -e '. == {"revision":1,"items":["laundry"]}'
echo '{"op":"complete","list":"todo","item":"laundry"}' > "$state/done"
"$tool" "$state/db" home req3 1 "$state/done" < "$state/done" |
  jq -e '. == {"revision":2,"items":[]}'
echo 'Verified approval, persistence, replay, and separate shopping and todo lists'
