# Orin

Local-first household assistant targeting Jetson Orin Nano 8GB. See [architecture](ARCHITECTURE.md), [engineering program](program.md) and [DSH decision](docs/adr/0002-dsh.md).

## DSH text adapter

Run `bash scripts/ci.sh` on Linux with Docker to build and test the pinned SDK against a synthetic streaming model with external networking disabled. No key or weights required.

For a local model, start a trusted inference container named orin-model with `--network none`, serving OpenAI-compatible chat completions at 127.0.0.1:8080/v1 with model alias orin-local. After building the test image, run

```sh
printf '%s\n' 'What is 2 plus 2?' | docker run --rm -i --network container:orin-model \
  --cap-drop ALL --security-opt no-new-privileges --read-only --tmpfs /tmp:exec,nosuid,nodev,mode=1777 \
  orin-dsh python adapter.py
```

Each invocation uses a fresh workspace and session. Use synthetic inputs only until hardware and privacy checks are complete. This prototype has no household tools or persistent conversation history.

## Local household integration

Run `cargo +1.85.1 build --workspace --all-targets` and then `ORIN_REAL=1 bash scripts/ci.sh` on an isolated Linux test machine with Docker, jq, curl, zstd and tar. Hosted CI runs both. Setup downloads dependencies, Lean and a SHA-256 checked Qwen2.5 1.5B Instruct GGUF. Model execution uses a network namespace with loopback only. No model weights are committed.

For a trusted synthetic test, use the llama.cpp settings from scripts/real.sh with the household grammar. Pass the running model container name to `bash scripts/propose.sh NAME` and supply one request on stdin. The result is an untrusted JSON proposal. Supported operations are add, list, complete and clarify. Clarification never writes. The grammar currently covers simple English labels only.

The Rust process reads that proposal on stdin. Its separate positional arguments are a private database path, authorized scope, request ID, expected list revision and optional approval file. A trusted caller must supply the authenticated scope and independently confirmed action. Never copy model output into an approval automatically. Only the isolated test supplies fixture approvals. Use a private directory and umask 077. The local CLI has no network service or authentication layer.

Reads return pending items and the current revision. Mutations require an exact approval and current revision. Replaying the same request returns the original receipt. After a conflict, read again and reconfirm. Completing an item removes it from the active list. The unencrypted test database includes event history and snapshots. Use synthetic data only.

Lean checks the abstract revision rule. Rust tests separately exercise transaction behavior. CPU integration does not establish Jetson speed, model accuracy on general requests, or production readiness.

### Contextual list operations

The trusted CLI accepts `complete_except` with the item to keep and `undo` with the latest mutation request ID in the item field. Both require independent approval against the displayed revision. A missing exception fails without clearing anything. Undo restores the previous snapshot as a new revision and preserves the audit history. These operations are outside the model grammar.

### One-shot reminder queue

Use `orin-reminders DATABASE SCOPE schedule APPROVAL_FILE` with a JSON object on stdin such as `{"id":"tea","message":"Check tea","due":1893456000}`. Supply a separately confirmed copy through the approval file. Times are UTC Unix seconds. Reusing an ID with different content fails.

A trusted worker calls `orin-reminders DATABASE SCOPE claim` to poll. It receives null or one due reminder with an attempt number. After successful delivery, call `orin-reminders DATABASE SCOPE ack ID ATTEMPT` within 30 seconds. A missed lease allows redelivery, including after restart. Deduplicate by scope and ID at the receiver. Run `orin-reminders DATABASE SCOPE watch` as an independently supervised foreground worker instead of polling manually. It checks every 250 ms when idle and writes one JSON line per claim to a private pipe. Treat stdout as sensitive, never as a log. A consumer must use a separate ack command after successful delivery. A disconnected consumer can cause repeat attempts. No device transport or natural-language date parser is included.
