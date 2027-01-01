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

# Start the real worker before scheduling. No DSH or model is running.
python3 - "$state" <<'PY'
import json
import pathlib
import select
import subprocess
import sys
import time

state = pathlib.Path(sys.argv[1])
base = ["target/debug/orin-reminders", str(state / "db"), "home"]
worker = subprocess.Popen(base + ["watch"], stdout=subprocess.PIPE)
try:
    time.sleep(0.35)
    assert worker.poll() is None
    due = int(time.time()) + 2
    job = {"id": "watch-test", "message": "synthetic", "due": due}
    approval = state / "worker-approval"
    approval.write_text(json.dumps(job))
    subprocess.run(base + ["schedule", str(approval)], input=json.dumps(job), text=True, check=True)
    assert select.select([worker.stdout], [], [], 8)[0], "worker timeout"
    record = json.loads(worker.stdout.readline())
    assert time.time() >= due and record == {"reminder": job, "attempt": 1}
    subprocess.run(base + ["ack", job["id"], "1"], check=True)
    assert not select.select([worker.stdout], [], [], 0.6)[0], "unexpected second delivery"
    print("Verified live reminder worker and separate acknowledgement")
finally:
    worker.terminate()
    worker.wait(timeout=5)
PY
