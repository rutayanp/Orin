"""One isolated text turn through the official DeepSeek Harness SDK."""
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from uuid import uuid4

from deepseek_harness import DeepSeekHarness


def reply(prompt: str) -> str:
    prompt = prompt.strip()
    if not prompt or len(prompt) > 4096 or prompt.startswith("/"):
        raise ValueError("expected 1–4096 characters of plain text")

    with TemporaryDirectory() as root:
        work = Path(root) / "work"
        work.mkdir()
        with DeepSeekHarness(
            profile="sdk-minimal",
            provider="orin",
            model="orin-local",
            max_tokens=512,
            cwd=str(work),
            runtime_cwd=str(work),
            dsh_home=str(Path(root) / "home"),
            patches=(str(Path(__file__).with_name("local.yml").resolve()),),
            request_timeout_seconds=45,
            env={
                "ORIN_LOCAL_KEY": "loopback-only",
                "DSH_SYSTEM_PROMPT": "You are Orin. Answer concisely. You cannot perform actions.",
            },
        ) as harness:
            result = harness.run(prompt, session_id=uuid4().hex)
            if result.finish_reason == "error" or not result.final_response.strip():
                raise RuntimeError("DSH did not return a usable response")
            return result.final_response


if __name__ == "__main__":
    print(reply(sys.stdin.read(4098)))
