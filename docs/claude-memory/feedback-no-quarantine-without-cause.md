---
name: feedback-no-quarantine-without-cause
description: Owner approved 2026-12-04 — never quarantine a flaky test before looping and probing it the same day; an unexplained quarantine blocks the next release (RELEASING L12)
metadata:
  node_type: memory
  type: feedback
  originSessionId: 40a1fb1a-ea1d-4fa9-9c11-ecc1ca5f0a41
  modified: 2026-12-05T02:58:39.859Z
---

The owner approved this rule on 2026-12-04: **no test is quarantined until its cause has been hunted the same day**.

1. Loop the test, at least 30 runs:
   - alone;
   - with its whole binary;
   - with `--test-threads=1`, since order alone can cause it;
   - on Windows and in WSL.
2. Probe the writes: the caller (`#[track_caller]`), the thread, and a backtrace. Build only that crate with line tables: `--config 'profile.test.package.<crate>.debug="line-tables-only"'`.
3. Quarantine only as a last resort:
   - date it and say what was tried;
   - the next release does not ship with it unless the owner accepts it in writing in the preflight.

It is written in `docs/RELEASING.md` L12, the PREFLIGHT template and CLAUDE.md, on r44/integration e063f1106 (reaches master after beta.20's tag).

**Why:** beta.18's macOS quarantine of owner_look_e2e hid a real user bug for two releases. The picker's thumbnail warm-up wrote default settings over the user's settings.json. Looping and probing found it in 1.5 h.

**How to apply:** at the first intermittent failure, loop and probe it before anything else. Never mark a test macOS-only, `#[ignore]` or quarantined to get a release out. See [[feedback-release-lessons]] and [[round-44-polish]].
