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
