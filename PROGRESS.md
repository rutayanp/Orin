# Orin progress

Owner notification policy: completion only. Update this dashboard after each engineering iteration; report actual evidence, not estimated completion percentages.

| Milestone | Status | Evidence |
|---|---|---|
| Architecture approval | Sealed by owner | program.md; architecture document reconciliation pending |
| Autonomous development mandate | Committed | fcc2ab593286c3c7332c5e9e59ac131f5eb28cd8 |
| Rust and Lean foundation | Pending verification | No verified build or proof results yet |
| CI | Bootstrap committed | Application test results not verified |
| Domain and persistence | Pending verification | No acceptance evidence yet |
| Agent and speech | Pending verification | No acceptance evidence yet |
| iPhone and deployment | Pending verification | No acceptance evidence yet |

Next: reconcile sealed documentation with Rust-first mandate, establish protected verification harness, implement and test lifecycle primitives. Record experiment outcomes and links here. Hardware and iOS acceptance must be measured, not assumed.

## DSH text adapter

[Run 53066509440](https://github.com/rutayanp/Orin/actions/runs/53066509440) passed on hosted Linux with SDK 0.3.0rc2 and a synthetic loopback model. The adapter runs independently with external networking disabled. Local model behavior, ARM64, domain tool dispatch and speech remain unverified.

## Real local inference and household lists

[Hosted Linux run 53067738013](https://github.com/rutayanp/Orin/actions/runs/53067738013) verified two synthetic requests through DSH and llama.cpp with Qwen2.5 1.5B Instruct Q4_K_M. The 0.5B model failed the second request. Keep the larger model for this test. The first proposal took about six seconds including adapter startup, with the model already loaded. This is one observation on a hosted CPU.

Rust accepts separate, trusted approval for changes. Tests cover scoped lists, completion, stale writes, concurrent writers, replay and opening SQLite from separate processes. Lean proves only the abstract approval and revision rule. Real inference covered additions. Reading and completing used typed inputs. Authentication, encrypted storage, speech, undo, scheduling, ARM64, iPhone and hardware validation remain open.

## Household operations and one-shot reminders

- [List run](https://github.com/rutayanp/Orin/actions/runs/53069316408) verified approved exception handling and revision-safe undo.
- [Queue run](https://github.com/rutayanp/Orin/actions/runs/53069642191) verified claim contention, recovery after restart, stale receipts and scope separation.
- [Worker run](https://github.com/rutayanp/Orin/actions/runs/53069895475) verified a live reminder emitted to a pipe and acknowledged by another process. Nine Rust tests, Lean specifications and two Qwen additions passed.

These are trusted local interfaces for synthetic inputs. The model grammar still excludes bulk changes, undo and reminders. Device delivery, authentication, encrypted storage, voice and Jetson acceptance remain open.
