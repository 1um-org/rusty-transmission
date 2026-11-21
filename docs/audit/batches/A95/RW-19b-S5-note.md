# RW-19b S5: item 30 (A95, coder 95-S5)

Design: `../A92/RW-19b-design.md` r3, sec. 1 (C7, C10), sec. 2 row 30, sec. 3.4, sec. 4 row G30, sec. 5 row 5, sec. 7
R1 (S5). OWNER ruling D-19045: soundness first, lowest count that keeps the order of effects; budget +4 booked (+3
measured). Base e0d5c7b0 (branch A95-RW). Files: `crates/libtransmission/src/torrent.rs`,
`crates/libtransmission/src/tests/rw18_regress.rs` (G30 appended, additions only). No other file forced
(`scripts/dev.sh cargo check --workspace --tests` rc 0, no warnings: `ci-logs/A95-S5-check.log`).

## Form (sec. 3.4; lines of this commit)
- `init_dirs_(&mut self, ctor)` (torrent.rs:4833) ends after `set_labels`, returning `(lock, now_sec)` as before. Its
  former tail (the two `bytes_*` asserts, `mark_changed`, `date_added_`, `set_sequential_download`) is
  `init_dirs_tail_(&mut self, now_sec)` (:4890). The `//| session->addTorrent(this);` line stays in place between the two,
  with a `[deviation: torrent.590]` comment naming where the call now runs (line-check: OK, torrent.rs).
- `pub unsafe fn init(this: *mut tr_torrent, ctor: &tr_ctor) -> bool` (:5108), one block: `init_dirs_` ->
  `tr_session::addTorrent((*this).session, this)` (the root) -> `init_dirs_tail_` -> `init_load_resume_` ->
  `init_announcer_register_` -> `init_start_decision_(this, ..)`. The three `&mut self` steps stay `&mut self`,
  statement-scoped on `(*this)`. The lock guard is taken in `init_dirs_` and dropped at the end of `init`, as before.
- `unsafe fn init_start_decision_(this: *mut tr_torrent, ..) -> bool` (:5060), one body block; every former `self.`
  is a statement-scoped `(*this).` (`set_local_error_if_files_disappeared(&mut *this, ..)`); the BUG-86 early return
  is unchanged.
- tr_torrentNew (:5240): `tr_torrent::init(tor, ctor)` with the `Box::into_raw` root; its callers unchanged.
- Same calls, same order: dirs head, addTorrent, dirs tail, resume, announcer, start decision; the session pointer
  passed to addTorrent is `(*this).session`, the value `init_dirs_` stored (base: the local copy of the same field).

## SAFETY reasoning per site
- `init` (contract, `# Safety` doc): `this` is the live torrent just leaked from its Box, not yet in the session, no
  other reference live; session thread or session lock. Block: each `(*this)` step is a reborrow that ends with its
  statement, so no `&mut tr_torrent` is protected while addTorrent stores `this` (C7: the table, queue and swarm now
  hold the root itself, not a pointer derived from a protected `&mut self` that the next root write would pop) and
  while the start decision runs.
- `init_start_decision_` (fn: the caller passes the live, unreferenced torrent; block: statement-scoped reborrows, no
  access after a removing callback). BUG-86: the free by `tr_torrentRemove` in a completeness callback no longer runs
  under `init`'s or `init_start_decision_`'s protector, nor under tr_torrentNew's former `(*tor).init` `&mut`. The
  remaining protector over that free is `on_metainfo_completed(&mut self)` (and `start(&mut self)`), item 24, S7.
- `addTorrent` block in `init_dirs_` removed: the call moved into `init`'s block (moved unsafe, D-685).
- tr_torrentNew block: unchanged count, SAFETY text updated (root, no reference live).

## Mutations (`ci-logs/A95-S5-mutations.log`; Linux dev container; filter `rw19b_add_torrent_from_new_registers_root`)
| run | tree | result |
|---|---|---|
| G30 base | e0d5c7b0 + G30 | ok (`ci-logs/A95-S5-before.log`) |
| M30a base | addTorrent call removed from `init_dirs_`, inserted after `init_load_resume_` in `init` | killed: `assertion failed: !self.swarm_ptr().is_null()` (torrent.rs:491, `add_pex` from the resume load), SIGABRT, rc 101 |
| G30 S5 | this commit | ok (`ci-logs/A95-S5-after.log`) |
| M30a S5 | in `init` the addTorrent line moved below `init_load_resume_` | killed: same assert, SIGABRT, rc 101 |
Base mutation reverted with `git checkout -- torrent.rs`; the S5 mutation from a saved copy (the stage was not yet
committed), `cmp` equal after. The kill is the design's cause (the resume `add_pex` runs before the swarm exists); the
`TR_ASSERT` in `add_pex` fires before the `expect` in tr_peerMgrAddPex that the design names.

## Golden G30 (`rw19b_add_torrent_from_new_registers_root`, rw18_regress.rs:1940)
One session-thread closure: builds the ctor (64 KiB four-piece torrent, paused), writes its resume file holding only
`peers2` (1.2.3.4:51413, 5.6.7.8:6881) via `tr_variant_serde::benc().to_file`, calls tr_torrentNew, and returns
(resume written, metainfo set, returned pointer, `torrents_.get(id)`, swarm non-null, queue position, the swarm's
connectable pool through `tr_peerMgrGetPeers(.., TR_PEERS_INTERESTING, ..)`, sorted). No unwrap or assert in the
closure. Asserts on the test thread: table pointer == returned pointer, swarm present, position 0, both resume peers.

## Tests
`scripts/dev.sh cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist
cache inout move c37 tb17 resume torrents` (one libtest binary, Linux dev container):
- before (e0d5c7b0 + G30): `test result: ok. 359 passed; 0 failed; 1 ignored; 0 measured; 1558 filtered out`
  (`ci-logs/A95-S5-before.log`); base without G30 = 358 passed, 1 ignored (G30 is the only added test).
- after (this commit): `test result: ok. 359 passed; 0 failed; 1 ignored; 0 measured; 1558 filtered out`
  (`ci-logs/A95-S5-after.log`). Sorted name lists (ok + ignored) identical, 359 each.

## Checks
`cargo fmt --all --check` rc 0 (`ci-logs/A95-S5-fmt.log`; one `cargo fmt --all` re-wrapped G30 lines only);
`python3 -I tools/devcheck/devcheck.py <worktree>` rc 0 (`checked 1876 DEV rows, 295 WITHDRAWN, active 1581, findings 0`);
`scripts/count-unsafe.sh` rc 0; line-check torrent.rs OK. Output: `ci-logs/A95-S5-checks.log`.

## Unsafe (scripts/count-unsafe.sh, e0d5c7b0 -> this commit; tests = crates/*/src/tests/**)
- torrent.rs 172 -> 175 (SAFETY 167 -> 170): `init` fn +1, its block +1, `init_start_decision_` fn +1, its block +1,
  the `init_dirs_` addTorrent block -1 (moved into `init`'s block). Production 1164 -> 1167: **+3 measured, +4
  booked** (design sec. 3.4, F15), within D-19045.
- rw18_regress.rs 69 -> 70: G30's one closure block (design books Δt 0 for S5; the golden adds +1, as the S0 goldens
  did). Tests 648 -> 649. TOTAL 1812 -> 1816 (SAFETY 1869 -> 1873).

## Records
- No DEVIATIONS row: the design names none for S5. The record is the `CORRECTION torrent.590` line (DEVIATIONS.md, added
  per review F1, 95-RS5). The changed sites carry the existing `[deviation: torrent.590]` tag
  (RW-27 init split, BUG-86), whose comments were extended with "RW-19b item 30"; devcheck clean.
- No DECISIONS line (COORD).

## Changed lines of existing tests (D-697)
None. rw18_regress.rs gets additions only (after its last line); no test removed.
