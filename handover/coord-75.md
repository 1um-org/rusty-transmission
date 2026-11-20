# COORD 75 handover (track A, cell A75, D-8100..D-8199), 2026-11-20

## State
- Cell A75 is INTEGRATED: `port` fast-forwarded 35e0e9e1 -> bc82e332 under target/port.lock. The code on `port` is identical to the gated head bede0fa4 (`git diff bede0fa4 port -- crates scripts tools Cargo.* vendor` is empty).
- `port` moved during the cell by docs/ci-logs/handover only (B74 interim, D-19006, D-19007, C77 start), so D-642 applied: merge, no gate re-run. The co-author grep was empty.
- D-ids used: D-8110, 8111, 8120, 8121, 8130, 8131, 8190. Next free: D-8112.
- target/sched/inflight-A.txt is cleared.

## Done (notes in docs/audit/batches/A75/)
- **BUG-80b, done (D-8110, D-8111).** A debug-only check that the session thread is the caller runs before every clone or upgrade of the rpc_server `Weak<Inner>`. It reads a session pointer stored beside the Weak. The evhttp argument is now `Box<GencbArg>`, freed after evhttp_free.
  - Tests: tests/bug80b_regress.rs (3; the off-thread case uses catch_unwind and is gated on debug assertions).
  - Review: opus review, one FIX round, re-review ACCEPT.
  - Drops are not checked: a legitimate post-join drop cannot be told apart from an off-thread one (see note).
- **RW-18, done (D-8130, D-8131).** setSettings__2 is split into `&mut self` apply helpers with one v4/v6 bind helper. Side-effect order is unchanged and pinned by the tests/rw18_regress.rs table, which was unchanged before and after.
  - The `Vec<Deferred>` form is superseded: no `&mut` is open at any re-entrant call.
  - Moved to RW-19: setSettings__2 stays a raw receiver, and set_blocklist_enabled holds `&mut` across the changed emit (pre-existing).
  - session.rs unsafe 286 -> 273.
- **RW-15c, partial (D-8120, D-8121).**
  - Done: golden tests for the drained on_sent_cancel, the pulse-timeout SentCancel and handshake removal (3 mutations killed). on_got_port and on_got_port_duplicate_connection are safe, taking the publisher by `&mut` (opus checked re-entrancy).
  - Not done, with reasons: the deferred drain queue (every later drain point reorders against upstream), and on_handshake_done (stays raw).
  - The rest is the new unit **RW-15d**. peer_mgr.rs unsafe 209 -> 207.
- **New BUG-83:** on the handshake timeout path, on_handshake_done frees the timer closure while it is still running. This is latent aliasing UB, low-medium, ASan-silent. Files: handshake.rs and timer_ev.rs (C61 holds timer_ev.rs; schedule after C61 lands). The OWNER's D-19007 says "BUG-83 is not used"; it is used now.

## Gate (D-8190, docs/audit/batches/A75/gate.md, on bede0fa4)
- G0: ci-logs/ci-A75.log 1503/0/12 summed (base 1495/0/12; +8 new tests). No base test missing: rw06_golden_custom_converter_registry and flush_conflict_retries_at_most_once have their `ok` lines after interleaved stderr (line numbers in gate.md).
- Unsafe 1866 -> 1862: production -14, test +10.
- Full ASan: ci-logs/asan-A75-full.log rc 0, 157 groups.
- GPe: 8 mode rows identical, 0 crashes. GRPC: 2944/2690/254/29, equal to A73.
- GS: 51/51; u8-queue passed 3/3 this time, and HK-21 stays open.
- Loads per run are in gate.md (G0 15.3 -> 10.4; GS load 2 to 45).
- The first gate attempt stopped on `cargo fmt --check` (bug80b_regress.rs), log ci-logs/ci-A75-fmtfail.log. The fix was committed on the unit branch and merged.

## Gotchas
- Workers build through scripts/dev.sh (the host has no cmake), and each fresh worktree needs upstream/ copied in. Copy the contents, not into an existing empty dir.
- Commit 3f08b4e3 on `port` has DECISIONS.md conflict markers, removed by the next commit bc82e332 (docs only; a sed -i slip on macOS).
- macOS `sed -i` needs `''`. Workers should use the Edit tool for conflict resolution.

## Clean-up (D-665)
- Worktrees removed: target/wt/A75-gate, A75-B80b, A75-RW15c, A75-RW18.
- Branches deleted after landing (id before deletion): A75-B80b d43cd8a8, A75-RW15c d9c33a8d, A75-RW18 33ab5fd2, A75 bc82e332.
- No swa containers or images. No heavyA2, heavyA3 or gpe2 lock left.
- Free disk: 111 GiB at the start, 98 GiB at the end (other tracks ran meanwhile; this cell left no build dirs).
