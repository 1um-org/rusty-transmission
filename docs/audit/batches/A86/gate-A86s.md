# A86s gate (branch A86s head 405eade0 = A86 on C84f 4a091ef4), GATE RUNNER 86-G3
Date 2026-11-20. Heavy slot heavyA2 taken 19:53, released after the failed G0. upstream/ rsynced without .git. Disk 72 GiB free.

## Result: STOPPED at G0 step [a], cargo fmt --all --check fails (rc 1)
- ci-logs/A86s-prechecks.log: fmt rc 1, devcheck rc 0 (findings 0). ci-logs/ci-A86s.log: ci.sh fails at "[a] cargo fmt", .rc 1.
- Cause: crates/libtransmission/src/tests/mod.rs line ~410. `pub mod rs03_peer_wire_golden;` (A85) sits before `pub mod port02c_net_regress;` (C84f); rustfmt wants rs03_peer_wire_golden after port02c_net_regress (alphabetical). Textual stacking artefact: each side was fmt-clean alone. Fix is a one-line reorder (code change; not made, gate tree must not change).
- Not run: G0 tests, unsafe count, full ASan, rw15 checks (all need a fmt-clean head).

## Load (ci-logs/A86s-load.txt)
- Prechecks 19:53 load 16.83; G0 start 19:53 load about 16.8 (below 20).
