# RW-19c S0 note: golden tests (B101, worker 101-T1)

Base: 520bd0f3 code (branch B101-D). Spec: RW-19c-design.md r2 sec. 4. Files: new `crates/libtransmission/src/tests/rw19c_regress.rs`,
one line `pub mod rw19c_regress;` in `tests/mod.rs` (after `rw18_regress`). No production line changed.

## Tests (12)
G1 `rw19c_queue_file_lists_store_filenames_in_queue_order`, G2 `rw19c_queue_order_restored_on_load` (F-B, plain `#[test]`),
G3 `rw19c_announce_external_ip_sets_global_address`, G4 `rw19c_announce_done_finds_torrent_by_hash`,
G5 `rw19c_scrape_rows_matched_by_hash`, G6 `rw19c_upkeep_scrapes_due_tier`, G7 `rw19c_fetch_bad_url_completes_inline_on_session_thread`,
G8 `rw19c_fetch_curl_thread_done_runs_on_session_thread`, G10 `rw19c_alt_speed_callback_sees_alt_limit`,
G11 `rw19c_lpd_mediator_session_side`, G12 `rw19c_lpd_drops_its_mediator_once` (F-A `TEST_F!(SessionTest, ..)`, so the libtest
names carry the prefix `SessionTest_`), G9 `rw19c_web_reads_user_agent_cookie_and_proxy` (F-B). Per-test setup and assertions as in sec. 4.2.

## Base runs (inside the container, `scripts/dev.sh cargo test -p libtransmission --lib tests::rw19c_regress`)
Run 1, 2: default threads; run 3: `--test-threads=1`. Each: 12 passed, 0 failed (ci-logs/rw19c-base1..3.log; rc 0).

## Mutations (23; each applied alone, its golden run, reverted with `git checkout -- <file>`; logs ci-logs/rw19c-<id>.log)
All 23 killed. Production tree clean afterwards (`git status`: only mod.rs and the new file).
| id | golden | edit (file:line of 520bd0f3) | result |
|---|---|---|---|
| M1a | G1 | session.rs:4212 store_filename -> Vec::new() | killed (q1 == [[],[]]) |
| M1b | G1 | session.rs:568 configDir -> resumeDir | killed (q1 assertion) |
| M1c | G1 | session.rs:6740 delete | killed (close assertion q2) |
| M1d | G1 | session.rs:5248 delete | killed (q1 assertion) |
| M2 | G2 | session.rs:7046 queue_order empty | killed (position assertion) |
| M3a | G3 | announcer.rs:2628 delete | killed |
| M3b | G3 | session.rs:3016 `return true;` | killed |
| M4a | G4 | announcer.rs:2433 get__2(&[0;20]) | killed |
| M4b | G4 | announcer.rs:782 get(tor_id + 1) | killed |
| M4c | G4 | announcer.rs:1516 get(self.tor_id + 1) | killed (panic at announcer.rs:1521 on S, non-unwinding abort of the test process, in the container) |
| M5 | G5 | announcer.rs:3123 get__2(&[0;20]) | killed |
| M6 | G6 | announcer.rs:3584 .take(0) | killed |
| M7a | G7 | session.rs:4442 queue_session_thread | killed |
| M7b | G7 | session.rs:3126 is_none | killed |
| M8 | G8 | session.rs:4442 inline call | killed (ThreadId(3) vs ThreadId(4)) |
| M9a | G9 | session.rs:4426 None | killed (status 0 instead of 200) |
| M9b | G9 | session.rs:4357 None | killed (no User-Agent header) |
| M9c | G9 | session.rs:4339 `if true {` | killed (no Cookie header) |
| M10b | G10 | session.rs:6251-6252 moved below 6269 | killed ([(true,true,false)]) |
| M11a | G11 | session.rs:4314 get__2(&[0;20]) | killed (after 0, listed Some(0)) |
| M11b | G11 | session.rs:4294 announce_after = 0 | killed (listed Some(0)) |
| M11c | G11 | session.rs:4257 false | killed (found false) |
| M12 | G12 | tr_lpd.rs:632 delete | killed (after 0) |

## Unsafe in the new file
`grep -c '\bunsafe\b'` = 32 (design: +19, range +17..+23). Over the range: the closures run on S and each entry call keeps its
own block with its own SAFETY text (tracker/hash reads, `onAnnounceDone` twice in G3, `tr_ctorNew(&*s)`, `global_address` reads, ...).
No production unsafe; the COORD decides whether to merge blocks or to take the pre-existing `bug23_ref` helper for the plain derefs.

## Deviations
- G1-G12 names: the F-A tests carry the `SessionTest_` prefix of the `TEST_F!` macro.
- Imports: `crate::crypto_utils::tr_sha1_from_string`, `crate::shim::time::seconds`, `crate::tr_lpd::{tr_lpd__Mediator, tr_lpd__Mediator__TorrentInfo}` as the compiler requires.
- G1 step 3: the queue move is run through `rw19c_on_s` with a raw torrent address (`t1 as usize`), as T2 requires.
- G3-G6, G11: no `tr_torrentRemove` at the end (the fixture's teardown closes the session; no leak assertion).
- M7a: `queue_session_thread` (session.rs:1944) used as the spec says; M4a compiles because `&[0u8; 20]` coerces to the digest type.
