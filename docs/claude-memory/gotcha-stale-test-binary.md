---
name: gotcha-stale-test-binary
description: "Windows cargo once kept a cantus-ui test binary holding the old Chorda voicing after the DSP changed; verify a binary holds the change before trusting its numbers"
metadata:
  type: feedback
---

On 2026-12-03 `preset_render` on Windows (r44/chorda-law) "passed" with candidate 19, but its .exe
held candidate 18: no c19 spec string inside, while `chorda_c19_e2e`'s exe had it. Cargo called it
fresh. `touch` on the voicing sources forced the rebuild and the test then failed, as Linux did.

**Why:** a wrong "passes" went into the round doc and to the owner; Linux found it a day later.
**How to apply:** when a measured number is meant to show a DSP change (levels, hashes, renders),
check that the binary holds it, e.g. `grep -ac '<new spec string>' target/debug/deps/<test>-*.exe`.
If in doubt, touch the changed sources and rebuild. Compare against a second platform when one
exists. Related: [[chorda-dynamic-law]], [[feedback-release-lessons]].
