# RW-19b S9 note (A98, coder 98-10 opus): webseed root cell, form W2

Base: 91609e5c (worktree head 3630c62f, which adds the design docs). Design: `RW-19b-S9-design.md` r1 plus its "r2 (review applied)" section.
Rulings: D-19045, D-19050 (the earlier citation of D-10402 is replaced, F8).

## Commits (branch A98-S9)
| commit | content |
|---|---|
| 541ce27e | goldens G9a and G9b, appended to `src/tests/rw10_webseed_golden.rs`, plus the base run and base mutation logs |
| b49c3b13 | the code (`webseed.rs`), MS9a, one rustfmt wrap of a G9 line, the miri-list row M-38, the S9 mutation and Miri logs |
| (this) | this note, and design r2 |

## What changed (webseed.rs at b49c3b13; peer_mgr.rs and bug72_regress.rs untouched, as designed, K5)
- `RootCell<T>(Rc<UnsafeCell<T>>)` (:334). It has `new` and `as_ptr` (safe), `get` (+1 unsafe) and `get_mut` (+1 unsafe). It has
  no `Clone`. The SAFETY texts name every address path, as F2 asks.
- `tr_webseed_impl::new` (:371) returns `Self`. It takes `&*tor_in` and `&*session` instead of `&mut` (T5, at 0 cost), and it no
  longer stores the address. `tr_webseed::new(&tr_torrent)`.
- `make_handle` (:408) moves the object into the cell, then stores `as_ptr()` in `Core.peer`.
- `create` returns `Box::new(make_handle(new(..))) as Box<dyn tr_webseed__virtual>`. `create_for_swarm` is unchanged.
- The `bug72_create` seam uses `make_handle`. Its signature is unchanged.
- `impl tr_webseed__virtual` moved from the object to `RootCell<tr_webseed_impl>` (:666).
- New `impl tr_peer__virtual for RootCell<tr_webseed_impl>` (:681). It forwards the 8 required methods, each
  statement-scoped. `maybe_cancel_block_request` keeps its default (F7).
- The object's own `impl tr_peer__virtual` stays: the published `*mut dyn tr_peer__virtual` is the object.
- Comment-only changes:
  - the file header;
  - the with_peer doc and SAFETY (F2(b), F9);
  - the on_idle SAFETY, which gains "reached through its root cell";
  - the Q3/F3 doc on `tr_peer_callback_webseed` (:40);
  - the anchor `// [upstream-bug: UB-webseed-001]` in `on_data_received` (:641, F8).
- Not touched: `on_block` and its cache write (S8, F5), `Drop`, the method bodies, peer_mgr.rs, bug72_regress.rs.

## Changed existing test lines (D-697)
None in tests that existed before this unit. The only edit to a committed test line is in this unit's own G9 helper
`ws_snapshot` (commit 541ce27e). b49c3b13 lets rustfmt wrap the line `(tor.has_all(), ...is_downloading)` over 4
lines. The wrap is formatting only, with the same expression. No test was removed or weakened.

## Mutations (each one killed; logs in `ci-logs/A98-S9-mutations.log`, run in the Linux dev container; each reverted; the S9 section shows each diff and the revert check, while the base section (M9a, M9c, M9d) has labels and results only, because `git` was not available in the container; its diffs were regenerated on the host at the end of the log, F4)
| mutation | where | golden | evidence (assert left vs expected right) |
|---|---|---|---|
| M9a (base) | `on_idle`: `with_peer(request_spans)` -> `None::<Steps>` | G9a | `(false, false, true)` vs `(true, true, true)`, rc 101 |
| M9c (base) | peer_mgr `on_got_bad_piece` webseed `maybe_add_strike` removed | G9b | `(139976, false, false)` vs `(2, true, true)`, rc 101 |
| M9d (base) | `ban`: `is_banned_ = true` removed | G9b | `(139434, false, false)` vs `(2, true, true)`, rc 101 |
| M9b (S9) | `make_handle` without the store | G9a | `(false, false, true)`, rc 101 |
| M9e (S9) | handle `base`/`base_mut` return their own fresh `tr_peer` | G9b | `(115819, false, false)`, rc 101 |
| M9f (S9) | handle `ban` forwards to nothing | G9b | `(137189, false, false)`, rc 101 |

- **Base.** G9a and G9b both pass on base 91609e5c (`ci-logs/A98-S9-goldens-base.log`, 2 passed). G9b observed 2 ranges,
  as F1 predicts.
- **MS9a (UB evidence on the base shape), deviation from the order asked.** MS9a needs `RootCell`, which does not exist
  on the base, so it could not be committed with the goldens. It is in the code commit instead. The base-UB evidence is the
  design's scratch control: the same steps with the object inside the owning `Box`, and `p` taken before the moves. The
  control was not committed. It ran in the same Miri pass as MS9a (`ci-logs/A98-S9-miri.log`):
  - SB: `attempting a read access using <163332> ... but that tag does not exist in the borrow stack` at `(*p).x += 1`.
  - TB: `read access through <161340> ... is forbidden ... state Disabled`.
  - MS9a is `clean` under SB and under TB (`MIRI_ONLY=rw19b_s9_miri scripts/miri.sh rw10_webseed_golden`, without and
    with `MIRI_TREE=1`). miri.sh exits 1 only because of the control row.

## Tests after (`cargo test -p libtransmission --lib <filter>`, Linux container, all pass)
| filter | after | new in S9 | before (derived) |
|---|---|---|---|
| rw19b_s9 | 3 | 3 | 0 |
| webseed | 15 | 3 | 12 |
| rw10 | 13 | 3 | 10 |
| bug72 | 1 | 0 | 1 |
| peer_mgr | 43 | 0 | 43 |
| rw15 | 24 | 0 | 24 |
| rw19 | 46 | 3 | 43 |
| torrent | 94 | 1 (G9a) | 93 |
| cache | 23 | 0 | 23 |
| peer_msgs | 35 | 0 | 35 |

- The run counts include the scratch control in `webseed` and `rw10` (16 and 14 were run). The table subtracts it.
- The lib test total is 1939 after (it was 1936 on the base).
- `cargo fmt --all --check` rc 0, and the build has no warnings.

## Unsafe (`scripts/count-unsafe.sh`; production = not under `/tests/` and not `tests.rs`)
| | base 91609e5c | after b49c3b13 |
|---|---|---|
| TOTAL | 1948 | 1952 |
| production | 1190 | 1192 (+2, booked +2, so no stop) |
| tests | 758 | 760 (+2; the design booked +5, see r2) |
| webseed.rs | 11 | 13 |
| peer_mgr.rs | 178 | 178 |
| rw10_webseed_golden.rs | 4 | 6 |
| bug72_regress.rs | 3 | 3 |

count-unsafe rc 0 (every unsafe has its SAFETY line).

## T9 residual (not fixed in S9)
- **Where.** The GotPieceData arm (peer_mgr `on_client_got_piece_data`) runs on the curl thread under the session lock.
  It writes `tor->bytes_downloaded_`, then `set_date_active(&mut self)` (a whole-torrent `&mut`), then the session's
  `add_downloaded(&mut self)`. It also reads `(*s).tor`.
- **Why it is unsound.** Timer callbacks run with no lock, so `on_idle` on the session thread can hold `&mut tr_swarm`
  and `&tr_torrent` (`tr_peerMgrGetNextRequests_raw`) at the same time. Under SB that is cross-thread aliasing. It is a
  data race wherever an unlocked session-thread path reads the same fields.
- **Scope.** It is the same before and after W2, and the same upstream. It does not involve the webseed object.
- **Action.** The COORD opens a UNS-06b follow-up. UNS-06b (d) closes only for the webseed object, and only once P8
  holds (F5).

## Open condition P8 (S8) [CLOSED by RW-19b S8a: the cache write is `Step::CacheWrite`, run from `run_steps` after `with_peer` returned; see RW-19b-code-review-S8a.md F4]
- W2 is sound given P8: nothing reached from `on_block`'s cache write (`write_block_in`, under the protected `&mut`)
  touches this webseed or drops its swarm.
- S8 owns those lines, through its `Step::CacheWrite` form or a proof.
- Until S8 lands, the S9 gate names P8 as open.

## Record text for paperwork (not written by S9)
- **DEVIATIONS, new webseed.014 (p6-fix).** The tag `// [deviation: webseed.014]` was left out of the code, because
  devcheck fails on a tag without its row. Paperwork adds the tag above `pub(crate) struct RootCell` (webseed.rs:334)
  with the row. Row text:

  "The swarm's `unique_ptr<tr_webseed>` is a Box of a `RootCell` handle. The object lives in its own `Rc<UnsafeCell>`
  allocation, whose address `Core` keeps (RW-19b S9, UNS-06b (d)). The peer address in the webseed's events is the
  object's address, while the swarm's `&**webseed` is the handle's. Nothing compares the two: the only comparison that
  sees the webseed's address is the cancel walk in peer_mgr.rs (`maybe_send_cancel_request`, `addr_eq` with `muted`),
  which compares it with BitTorrent peers and never matched before either. `tr_webseed__virtual` is implemented on the
  handle, and a new `tr_peer__virtual` impl on the handle forwards the eight required methods to the object
  (statement-scoped). `tr_webseed::new` takes `&tr_torrent`, and `tr_webseed_impl::new`
  returns the value (the upstream ctor). `make_unique` is `create` + `make_handle`."
- **DEVIATIONS, CORRECTION for webseed.013.** "webseed.rs:608 (`impl Drop for tr_webseed_impl` :606; second tag :625).
  `Drop` is unchanged. Since RW-19b S9, `Rc` runs it when the swarm drops the webseed's `RootCell` handle, as the Box
  did."
- **UPSTREAM_BUGS, UB-webseed-001.**
  - upstream: `libtransmission/webseed.cc:410`;
  - kind: race;
  - what: `tr_webseed_task::on_data_received` reads `dead` (a plain bool that `stop()` writes at :240 on the session
    thread) on the curl thread before it takes the session lock (:415);
  - why-bug: this is a data race on `dead`. It also leaves a check-then-lock window: `~tr_webseed_impl` can run `stop()`
    and free the webseed between :410 and :415, and :416 `webseed_->got_piece_data` then uses freed memory. A locking
    destructor (BUG-72) does not close the window, because the check is not repeated under the lock;
  - translated-as: "not affected: liveness is checked under the session lock, the lock `stop` and `Drop` clear `live`
    under (test `ub_webseed_001_data_received_checks_liveness_under_the_session_lock`, F3). Differs from upstream only
    in the race case.";
  - rust: `crates/libtransmission/src/webseed.rs` (anchor: `// [upstream-bug: UB-webseed-001]`, in `on_data_received`);
  - status: open;
  - see also BUG-72.
- **PLAN RW-19b.** The D-9702 add closes. UNS-06b (d) closes for the webseed object, subject to P8.
- **Residual.** A UNS-06b follow-up for T9.

## Review fixes (RW-19b-code-review-S9.md, worker 98-15)
| finding | status |
|---|---|
| F1 | `RootCell::get` / `get_mut` SAFETY texts replaced with the review's texts (webseed.rs). 0 unsafe change. |
| F2 | `with_peer` SAFETY clause replaced (names `f`'s window and P8 for `on_block`'s cache write). 0 unsafe change. |
| F3 | test `ub_webseed_001_data_received_checks_liveness_under_the_session_lock` added in `mod rw10_slab_tests` (0 unsafe). M9g (check before lock, the upstream order) kills it: `left: 0, right: i64::MAX`, diff and output in `ci-logs/A98-S9-mutations.log`, reverted with cmp. |
| F4 | note text above changed as specified; the base diffs M9a/M9c/M9d were regenerated with host `git diff` at the end of the mutation log. |
| F5 | webseed.014 row text replaced (above). |
| F6 | webseed.013 CORRECTION text replaced (above). |
| F7 | UB-webseed-001 entry has `rust:`, `status: open` and the extended translated-as (above). |
| F8 | ruling citation changed to D-19045 / D-19050 (the paperwork worker writes the DECISIONS/DEVIATIONS/UPSTREAM_BUGS rows); the next Miri log should name the clean row, no change now. |

No existing test line changed. The new test is session-free; it is also a Miri candidate.

## Process notes
- **Build dir kept for the reviewer.** `target/wt/A98-S9/target` is 2.9 GB: `linux/` holds the test build and
  `linux-nightly/` the Miri build. Scripts and logs are in `target/s9/`.
- **Shared scratch directory.** The first unsafe count used session scratch directories named `base/` and `after/`.
  Another agent's files were present there, the first numbers were wrong, and my archive may have overwritten files in
  `base/`. I recounted from fresh directories (`scratchpad/w98-10/`), and the numbers above come from that recount.
