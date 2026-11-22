# RS-17 design: remaining test DRY (tests only), base 3d05d338 (A91 head)

All paths below are under `crates/libtransmission/src/tests/` unless a full path is given. Line numbers are at 3d05d338.
Rules for every package: no test removed, renamed, weakened or reordered; every `//|` line kept byte for byte and in order
(line-check checks only `//|` lines; a `//|` line may be left with no Rust line under it, put a `// [folded: <helper>]`
comment there); no new `unsafe` anywhere unless booked below; helpers go in the file that uses them (one cross-file helper
only, in test_fixtures.rs, owned by P1); no edit to tests/mod.rs.

## (a) Exclusions (not touched by RS-17)

| Files | Reason |
|---|---|
| dht_test.rs, session_test.rs, mod.rs, a91_r3_bandwidth_share.rs, rw19c_regress.rs | changed by track A / B101 since port (`git diff port 3d05d338 --stat`); dht_test also has BUG-96's new test and C100 line 57 |
| peer_mgr_wishlist_test.rs, tr_peer_info_test.rs, torrent_test.rs, torrent_queue_test.rs, torrent_files_test.rs, torrent_metainfo_test.rs, torrent_magnet_test.rs, torrents_test.rs, c30_tor_regress.rs | track A RS-02 / RS-04 / R3 (inflight-A: peer_mgr tests, torrent*_test.rs, torrents.rs) |
| rw31c_*.rs, rw31d_*.rs, rw31f_*.rs (and new ones), port02c_*.rs, p02b/p02d/p02f/p02g_*.rs, uns22/uns24 oracles | D-697 migrations / PORT-02 ports (bodies untouched); also C100 lines (port02c_timer_regress:25, port02c_ev_adapter:5, rw31c_bridge_io:12, rw31c_listener:17, rw31c_peer_io:23, rw31d_conn_core:20) |
| rs03_peer_wire_golden.rs, bug83_regress.rs, lpd_test.rs, watchdir_test.rs | C100 test lines (19, 14, 217, 37/220); the files are small gains, left whole; rs03 has two raw `into_raw_fd` sites, not touched |
| rpc_test.rs, api_compat_test.rs, variant_test.rs, utils_test.rs, p6_*/file/crypto/bitfield/net-web tests already done by RS-06, RS-09, RS-11, RS-13 | covered earlier (B83 `exec_sync`; B65 skip list says "net_test predicate table (track C)": taken here, P3) |
| strbuf_test.rs, phase4_regress.rs, p6_u16_regress.rs, getopt_test.rs (except P5 consts), announce_list_test.rs, web_utils_test.rs, announcer_test.rs, json_test.rs, file_test.rs | named in the plan entry; a repeated-4-line scan (`/scratchpad dup.py`, 4 consecutive non-comment lines >= 3 times) finds no site >= 3 in strbuf/phase4/p6_u16; announce_list/web_utils/announcer_test repeats are per-test assertion runs that mirror upstream and differ in values (a table would reorder `//|` lines) |
| handshake_test.rs | C100 line 45; the `res` wait/take run (6 sites: 515, 567, 617, 709, 798, 944) needs an early-return ASSERT in a helper: gain 3 lines per site, not worth the risk |
| rw18_regress.rs, peer_io / rw31c_peer_io (harness-test leaks 14 and 136 in asan-A98g-full.log) | not homed to RS-17 by D-19010; migrated or other units. Open question Q1 |
| everything under `tests/` dirs of other crates, tools/*, scripts/ | RS-17 is `crates/libtransmission/src/tests` |

## (b) Per-file helpers and tables

### P3 net_test.rs: one predicate checker (25 sites, -100 lines, unsafe 0)
Sites (the `for &(presentation, expected) in Tests.iter() {` line): 361 421 479 539 599 657 709 761 813 865 917 969 1021 1073
1125 1177 1229 1281 1355 1429 1503 1577 1651 1725 1799. Each is the same five Rust lines (for / `let address` / `ASSERT_TRUE!` /
`EXPECT_EQ!(expected, address.as_ref().unwrap().is_X(); presentation)` / `}`), differing only in `is_X` (25 distinct predicates).
Before (under the `//| for (auto const& ...)` line):
```rust
    for &(presentation, expected) in Tests.iter() {
        let address = tr_address::from_string(presentation);
        ASSERT_TRUE!(address.is_some());
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_global_unicast(); presentation);
    }
```
After: one module-level helper `fn check_address_predicate(tests: &[(&[u8], bool)], pred: fn(&tr_address) -> bool)` containing the
loop (same `ASSERT_TRUE!` and `EXPECT_EQ!` with the `presentation` message, same order), and at each site
`check_address_predicate(&Tests, tr_address::is_global_unicast);`; the other `//|` loop lines stay with `// [folded: check_address_predicate]`.
The `Tests` tables (and their `//|` mirrors) are not touched. Fatal `ASSERT_TRUE!` in the helper returns from the helper; nothing
follows the loop in any of the 25 bodies, so the effective behaviour is the same (checked by the fixer by reading each body end).
If a table type is not `&[(&[u8], bool)]` (e.g. 19-entry arrays: `Tests.as_slice()`), use the exact element type found.

### P4 announcer_udp_test.rs: mock + announcer setup (13 sites, -26 lines, unsafe 0)
Sites (`let mediator = AnnouncerUdpTest__MockMediator::new();`, then `let mediator_handle = mediator.handle();`, then
`let announcer_shared = AnnouncerUdpTest__SharedAnnouncer::new(<dyn tr_announcer_udp>::create(Box::new(mediator_handle) as Box<dyn ...Mediator>));`):
860/864, 955/959, 989/993, 1117/1121, 1201/1205, 1258/1262, 1409/1413, 1565/1569, 1756/1760, 1956/1960, 2159/2163, 2341/2345, 2450/2453.
(846 `canInstantiate` uses `create` directly: untouched.) After: `AnnouncerUdpTest::mock_and_shared_announcer() -> (AnnouncerUdpTest__MockMediator, AnnouncerUdpTest__SharedAnnouncer)`
in the existing `impl AnnouncerUdpTest` (line 794), `let (mediator, announcer_shared) = ...` under the first `//|` line; the
UNS-17a comment moves into the helper. Line 52 (C100) not touched.

### P4 timer_test.rs: counting callback (7 sites, -14 lines, unsafe 0)
Sites (`let n_calls = std::rc::Rc::new(std::cell::Cell::new(0usize));` + `let n_calls__p = n_calls.clone();` + `let callback = move || { n_calls__p.set(n_calls__p.get().wrapping_add(1)); };`):
295, 348, 403, 463, 537, 587, 640. Helper `TimerTest::counting_callback() -> (Rc<Cell<usize>>, impl FnMut() + 'static)` (same wrapping_add);
`let (n_calls, callback) = TimerTest::counting_callback();` under the `auto n_calls` `//|` line, the callback `//|` lines left bare.
Sites 708 and 725 use `+ 1` and a different body: untouched. Line 16 (C100) and lines 932, 1119 (raw fds of the C100 adapter) untouched.

### P5 block_info_test.rs: shared constants (8 sites, -24 lines, unsafe 0)
`const ExpectedBlockSize: u64 = 1024 * 16;`, `const ExpectedBlocksPerPiece: u64 = 4;`, `const PieceSize: u64 = ...` repeated at 72 102 126 150 190 243 304 388
(line 29 `fieldsAreSet` is the 9th with PieceCount 4; the fixer checks the values equal and includes it if so). Hoist the three consts to
file scope under the same names; delete the local Rust lines (the `//|` lines stay; `PieceCount`/`TotalSize` stay local, they differ).
### P5 getopt_test.rs: shared expectation consts (8 sites, -24 lines, unsafe 0)
`const ExpectedN: i32 = 1; const ExpectedC: [i32; 1] = [b'o' as i32]; const ExpectedOptArg: [Option<&CStr>; 1] = [Some(c"/tmp/outfile")];`
at 171, 187, 203, 219 (four required-arg tests; hoist as `OUTFILE_N/OUTFILE_C/OUTFILE_ARG`, the `runTest` Rust line passes them)
and `ExpectedN`/`ExpectedC = [994]` at 316 332 348 364. Only if the fixer confirms each run of lines is identical; otherwise leave.

### P1 BUG-06 raw fds in test socket pairs (D-1801), 5 sites, unsafe 0
Identical shape `UnixStream::pair()` + `theirs.set_nonblocking(true)` + `theirs.into_raw_fd()`: rw15b_regress.rs:130-132, rw15c_regress.rs:192-194,
rw15f_regress.rs:73-83 (returns the fd), cache_session_thread_test.rs:273-275 (`as usize`), peer_msgs_test.rs:273-275. See (c).

### P2 blocklist_test.rs raw `session_` (UNS-14 rest, D-19027), 15 sites, unsafe -15. See (c).

## (c) The four homed items plus zeroTorrentInit, BUG-06, blocklist

### D-19010: leaks made in test bodies
`docs/audit/asan-allow.txt` has one row only (`BUG-75-unrun ip_cache ip_cache.rs:495`); the four test-body leaks have NO allow row (class `harness-test` is
reported, accepted, per HK-19), so no row is removed and none is added. Success = the group's class line loses `harness-test`
(`scripts/asan-leaks.py` on the group output). Evidence of the latest run: `ci-logs/asan-A98g-full.log` lines 65, 119, 129 (bug40_regress `harness-test:1`,
move_test `harness,harness-test:10`, resume_test `harness,harness-test:1`; rename_test shows `harness` only). The remaining `harness` count (gtest `TestInfo`
at shim/gtest.rs) keeps rc=1 for the groups; that is the known harness leak, not this item.

| Test body | Leak site (3d05d338) | Fix |
|---|---|---|
| resume_test.rs:896 `oversizedBlocksBlobNeedsVerify` | `Box::leak(vec![0xFFu8; 2].into_boxed_slice())` (the 2 B site in asan-A29 logs) | `const BLOB: [u8; 2] = [0xFF; 2];` then `let blob: &'static [u8] = &BLOB;`; assertions unchanged; unsafe 0 |
| bug40_regress.rs:169 `uns06_leak_unrun_never_drops_unrun_state` | the `LeakUnrun::new(Guard(drops.clone()))` moved to another thread: `Drop` forgets the state, which holds an `Arc<AtomicUsize>` (1 object). The sibling `uns06_unrun_announce_state...` was fixed by A68 (BUG-76) | make `Guard` count into a function-local `static DROPS: AtomicUsize` (a `&'static` field), no heap in the forgotten value; the same `assert_eq!(drops.load(..), 0 / 1)` lines; start value 0 so the asserts are unchanged; unsafe 0 |
| move_test.rs:362 (state_p in the move test) | `Box::leak(Box::new(AtomicI32::new(-1)))` | function-local `static STATE: AtomicI32 = AtomicI32::new(-1);` `let state_p: &'static AtomicI32 = &STATE;` (late session-thread write stays safe); unsafe 0 |
| move_test.rs:222 `incompleteDir` body (`data`, with its `buf`, 3 objects) | `Box::leak(Box::new(TestIncompleteDirData {..}))` kept to survive a timed-out wait (UB-move_test-201) | `Box::into_raw`; after the block loop (all `ASSERT_TRUE!(waitFor__2(..))` returned, so every callback stored `done` as its last access) free it with one `drop(unsafe { Box::from_raw(data_p) })`; on an assert failure the body returns early and the pointer stays leaked, as today. Unsafe +1 (SAFETY comment names the last-access argument) |
| move_test.rs:172 completeness callback arg | `Arc::into_raw(Arc::clone(&completeness))` handed to the callback and never reclaimed (the callback reads it through `ManuallyDrop`) | keep the raw pointer in a local, and after the existing `tr_sessionSetCompletenessCallback(.., None, null)` line (the unregister, ~284) `drop(unsafe { Arc::from_raw(p) })`; unsafe +1; an early assert return still leaks, as today |
| rename_test.rs | none found: no `Box::leak`/`into_raw`/`forget` in the file; asan-A98g-full.log line 128 shows `harness` only (B74's 23 objects are gone, A92 typed rename callback) | no change; the fixer confirms with one ASan group run (`tests::rename_test`) and records it |

Fixer must run ASan for the four groups (`scripts/asan.sh test tests::bug40_regress tests::move_test tests::rename_test tests::resume_test` in the container) before and
after, save the group outputs, run `scripts/asan-leaks.py` on them, and put both class lines in the note. If move_test shows a leak not listed here, trace it with the
symbolized output before editing (the committed `.leaks` files for these groups are old and unsymbolized; no per-site file exists for A98).

### zeroTorrentInit (test_fixtures.rs:780-878; D-1801 deferred list, schedule-3.md:158)
The inner `while j < file_size { ... tr_sys_file_write(fd, &[ch], None, None) ...}` writes 1 byte per syscall (3 files: 1 MiB + 4 KiB + 512 B).
After (Rust lines only; the `//| for (uint64_t j ...)`, `//| auto const ch ...`, `//| tr_sys_file_write(fd, &ch, 1, nullptr);` lines stay):
```rust
let mut buf = vec![0u8; file_size as usize];
if partial { let n = file_size.min(metainfo.piece_size() as u64) as usize; buf[..n].fill(1); }   // same bytes as ch
let mut off = 0usize;
while off < buf.len() { let mut n = 0u64; assert!(tr_sys_file_write(fd, &buf[off..], Some(&mut n), None), "fixture: cannot write file"); off += n as usize; }
```
Same file bytes (1 for `j < piece_size` in the partial file, else 0), same assert message; loops until written (short-write safe). Unsafe 0. Line 33 (C100) untouched.
Gate: tests using Partial/Complete (cache_test, move_test, resume path, bug72/88, rw10) pass; byte identity can be checked by a `cmp` of the fixture files before/after in the note.

### BUG-06 (D-1801): raw fds in test socket pairs
Add to test_fixtures.rs: `pub(crate) fn peer_socket_pair() -> (UnixStream, OwnedFd)` = `UnixStream::pair().unwrap()`, `theirs.set_nonblocking(true).unwrap()`, `(ours, theirs.into())`.
At the 5 sites replace the three lines by one call and carry the `OwnedFd` (it is `Send`) into the `on_session(move || ..)` closure; call `.into_raw_fd()` only on the line that hands it to
`tr_peer_socket::new__2(.., fd)` (so a closure that never runs, or a panic, closes the fd instead of leaking it; today the raw int is unowned from creation). rw15f's helper returns `(Remote, OwnedFd)`; its callers
and the cache_session_thread `as usize` carry (`fd.into_raw_fd() as usize`) adapt. Unsafe 0; saves 2 lines per site. Not done: rs03_peer_wire_golden, rw31c_peer_io (excluded files), handshake_test sockpair (upstream-mirrored `//|` block with a deliberate C-shaped `sockpair` array).

### blocklist_test.rs raw `session_` (UNS-14 rest, D-19027)
`SessionTest::session()` exists (test_fixtures.rs:1238, safe `&tr_session`). Replace the 15 sites that deref the raw field inside `unsafe` with safe calls:
66 `(*self.base.session_).blocklist()` -> `self.base.session().blocklist()`; 93, 174, 233 `(*this.base.session_).configDir()` -> `this.base.session().configDir()`;
88, 101, 104, 109, 115, 179, 189, 199, 209, 219, 238 `unsafe { &*this.base.session_ }` -> `this.base.session()`. The 8 calls to the `unsafe fn`s
`tr_sessionReloadBlocklists`/`tr_blocklistSetEnabled` (98, 112, 186, 196, 206, 216, 236, 240) keep `unsafe` and their SAFETY comments (they take `*mut`; no
`session_mut()` needed: it would borrow `this.base` mutably while other args read it, so keep the raw field there). Remove the now-unneeded SAFETY comment lines of the 15 sites. Unsafe 23 -> 8 (-15). Result: `session_` appears only in the 8 `*mut` calls.

## Unsafe booking (count-unsafe counts tests)
P1 0, P2 -15 (blocklist) +2 (move_test) = -13, P3 0, P4 0, P5 0. Net -13. `scripts/count-unsafe.sh` before/after in each package note; a package must not rise on its own (P2 nets -13).

## (d) Work packages (disjoint files)
| Pkg | Files | Items | Acceptance (its own groups; names identical) |
|---|---|---|---|
| P1 | test_fixtures.rs, rw15b_regress.rs, rw15c_regress.rs, rw15f_regress.rs, cache_session_thread_test.rs, peer_msgs_test.rs | zeroTorrentInit, BUG-06 | `cargo test -p libtransmission --lib tests::{rw15b_regress,rw15c_regress,rw15f_regress,cache_session_thread_test,peer_msgs_test,cache_test,move_test,remove_test,rename_test,resume_test,bug72_regress,bug88_regress,rw10_webseed_golden,announcer_test}` pass; per-test list diff empty; fixture bytes `cmp` equal |
| P2 | bug40_regress.rs, move_test.rs, resume_test.rs, rename_test.rs (verify only), blocklist_test.rs | D-19010, blocklist `session_` | the 5 groups pass; ASan before/after for the four groups with `asan-leaks.py` class lines; count-unsafe net -13; `rg 'session_' blocklist_test.rs` shows only the 8 `*mut` call lines (and `//|`) |
| P3 | net_test.rs | predicate checker | `tests::net_test` pass (31 tests); line-check on the file |
| P4 | announcer_udp_test.rs, timer_test.rs | mock/announcer setup, counting callback | `tests::announcer_udp_test`, `tests::timer_test` pass; line-check |
| P5 | block_info_test.rs, getopt_test.rs | shared consts | `tests::block_info_test`, `tests::getopt_test` pass (41 getopt tests); line-check |
P1 must land first only for test_fixtures.rs; P2..P5 do not use the new helper, so all five run in parallel and merge in any order (no shared file). Each worker: pre/post per-test name list
(`cargo test -p libtransmission --lib <group> -- --list` equal before and after), line-check (`target/debug/line-check` / the scripts line-check step) on its files, own tests only (gate is the COORD's). Estimated -230 lines, 88 sites (P1 6, P2 20, P3 25, P4 20, P5 17 includes optional line 29).

## (e) Exact file list for inflight-B.txt
`crates/libtransmission/src/tests/{test_fixtures,rw15b_regress,rw15c_regress,rw15f_regress,cache_session_thread_test,peer_msgs_test,bug40_regress,move_test,resume_test,rename_test,blocklist_test,net_test,announcer_udp_test,timer_test,block_info_test,getopt_test}.rs`
with line limits on shared files: timer_test.rs not lines 1-30, 932, 1119; announcer_udp_test.rs not line 52; test_fixtures.rs not line 33 (C100) and nothing outside 780-880 and the new helper appended after line 1257 end of the `impl SessionTest` / file;
records `docs/audit/batches/B103/RS-17-*`.

## (f) Risks
- line-check: only `//|` lines are compared; the rule above (never edit, move or delete a `//|` line; leave a bare `//|` with a `// [folded: ..]` comment) keeps it. Run line-check per file after every edit.
- ASan allow rows: none exist for these groups, so nothing to delete; the new move_test frees must not introduce a use after free (late callback after a timed-out wait leaves the pointer leaked by the early return, never freed). Run the group under ASan, not only normal tests.
- bug40_regress `static DROPS`: libtest runs each test once per process; if the test were ever repeated in-process the `0` assertion would break. Use `Arc`-free per-call counter only if the fixer prefers a fresh `static` per call site (two `uns06_*` tests each have their own function-local static).
- Miri: none of the touched modules is in docs/phase4/miri-list.md; the fd changes use no raw pointers. The move_test `Box::into_raw`/`from_raw` pair follows the pointer provenance already used by `data_p` (derive `data` from the raw pointer, not from a `&mut` taken earlier).
- Parallel safety: P3 helper takes a `fn` pointer, so each `is_X` must be `fn(&tr_address) -> bool` (no closures capturing); if a predicate takes `&mut` or another receiver, keep that site inline and list it.
- C100 rebase: C100 edits the single lines named in (a); the edits above never touch them, but the P1 helper append in test_fixtures.rs must be placed before the final `}` region the C100 line 33 change does not reach (the fixer checks with `git diff port...` before commit).
- Gates: G0 (test count and names identical, per-test pass diff empty), line-check, count-unsafe, ASan for P2's groups, `git diff --stat` shows only the listed files.
