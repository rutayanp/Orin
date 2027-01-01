#!/usr/bin/env bash
set -euo pipefail
state=$(mktemp -d)
trap 'rm -rf "$state"' EXIT
queue() { target/debug/orin-reminders "$state/db" home "$@"; }
echo '{"id":"tea","message":"synthetic","due":1}' > "$state/approval"
queue schedule "$state/approval" < "$state/approval"
queue claim | jq -e '.reminder.id == "tea" and .attempt == 1'
queue claim | jq -e '. == null'
queue ack tea 1
queue schedule "$state/approval" < "$state/approval"
queue claim | jq -e '. == null'
echo 'Verified reminder recovery boundaries across CLI processes'
