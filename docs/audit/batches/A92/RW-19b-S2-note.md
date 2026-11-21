# RW-19b S2: cache and inout re-entry, items 26b, 26e, 26f, R0, 26b' (A92, coder 92-C2)

Design: `RW-19b-design.md` r3, sec. 3.3 (26b, 26e, 26f, R0, 26b'), sec. 5 row 2, sec. 6 S2 ranges, sec. 10 N2, N3, N4,
N9. Base b322833d (S1 + S0 code review). Files: `cache.rs`, `inout.rs`, `session.rs` (the three flush/close fns,
base 8065-8099 = design 8033-8067 + 32 from S1), `torrent.rs` (the seven call lines of sec. 6 only), `peer_msgs.rs`
(4755-4771), `tests/cache_test.rs` (:35-36), `tests/cache_session_thread_test.rs` (:45-46), plus the record rows in
`DEVIATIONS.md`. No edit outside the list was forced (`cargo check --workspace --tests` rc 0, no warnings).
Lines below are of this commit, `crates/libtransmission/src/` unless named.

## Form
cache.rs:
- `write_span(&mut self, reg, span, own: Option<&tr_torrent>)` (:107). First today's cache.007 registry test, now on
  the raw entry only: `if reg.get(tor_id).is_null() { log "Dropping cached blocks of removed torrent"; return Ok(()) }`
  (no reference formed; r3 N3). Then the bytes are collected as before. When `own` is the span's torrent
  (`own.filter(|t| t.id() == tor_id)`), `loc` comes from `own` and the IO is `tr_ioWrite_io(own, ..)`; only if the
  returned error is set, `torrent_of(reg, id)` (`&mut`) runs `tr_ioWrite_failed` (error path, sec. 3.3 "Residual", S8).
  Without `own`: `torrent_of` + `tr_ioWrite`, as base. Then the err test and the stats, as base.
- `flush_range(.., own)` (:150); `read` (:242) passes `Some(tor)`, `flush_file_in` (:169) `Some(tor)`,
  `flush_torrent_in` (:159, unchanged signature, r3 N2) and `flush_biggest` (:194) `None`.
- New `pub(crate) fn flush_torrent_own(&mut self, reg, tor: &tr_torrent) -> i32` (:165) =
  `errno_of(self.flush_range(reg, tor.id(), 0..=MAX, Some(tor)))`, used only by the 26f fns. `flush_torrent`,
  `read`, `read_block_slice`, `flush_file`, `write_block_in`, `set_limit` unchanged; `torrent_of` stays the one funnel.

inout.rs:
- `tr_ioWrite` (:543) keeps its signature and `//|` lines: `let error = tr_ioWrite_io(tor, loc, writeme);
  tr_ioWrite_failed(tor, &error); return error.code();` Helpers after it: `pub(crate) fn tr_ioWrite_io(&tr_torrent, loc,
  writeme) -> tr_error` (:565, the `read_or_write_piece(.., Write ..)` call) and `pub(crate) fn tr_ioWrite_failed(&mut
  tr_torrent, &tr_error)` (:574, today's if-block: set_local_error, `stop_mut`). Same statements, same order
  (`[deviation: inout.013]`).
- 26e: `struct IoSession<'a> { open_files: &mut tr_open_files, preallocation, incomplete_naming: bool, stats: &mut
  tr_stats }` (:302). `read_or_write_piece` builds it in its one existing block (:424) from the places
  `(*s).open_files_`, `(*s).settings_.preallocation_mode`, `(*s).settings_.is_incomplete_file_naming_enabled`,
  `(*s).session_stats_`; `get_fd` (:206) and `read_or_write_bytes` (:329) take `&mut IoSession` (`openFiles()` ->
  `open_files`, `preallocationMode()` -> `preallocation`, `isIncompleteFileNamingEnabled()` -> `incomplete_naming`,
  `add_file_created()` -> `stats.add_file_created()`; the getters return exactly these places). The two settings are
  read once per call: no write between, same thread. recalculate_hash's SAFETY text (:481) corrected (it said "nothing
  is held across tr_ioRead's own session access", wrong at base).

session.rs (26f, C10): `pub(crate) fn flush_torrent_files(this: *mut tr_session, tor: &tr_torrent)` (:8072),
`close_torrent_files(this, tor)` (:8083), `close_torrent_file(this, tor, file_num)` (:8102); one block each over
`(*this).cache.as_deref_mut()` (the existing `.unwrap()` stays), `&(*this).torrents_`, `(*this).open_files_`;
`flush_torrent_files`/`close_torrent_files` call `flush_torrent_own(.., tor)`, `close_torrent_file` keeps `flush_file`.
The session.453 anchor text reworded (r3 N5).

torrent.rs: :1552, :5258, :6649, :7250, :7284 are safe calls `tr_session::f(self.session, self[, file])` (blocks and
SAFETY lines removed); :4478 (`stop_now`) and :4511 (`tr_torrentRemoveInSessionThread`) keep their block and pass
`&*this` / `&*tor`. R0: :4338 `(*session_p.get()).torrents_.get(id)` (shared retag of the field).
peer_msgs.rs (26b'): :4761 `let s = self.base.base.session;`, then in the one existing block
`(*s).cache.as_deref_mut().unwrap().read_block_slice(&(*s).torrents_, tor_ref, ..)`; `tor_ref` unchanged.

## Trace (after S2)
| item | path | base | after |
|---|---|---|---|
| 26b (i) | peer read peer_msgs.rs:4761 -> `read_block_slice` -> `read` (`tor` protected) -> `flush_range` -> `write_span` | `torrent_of` `&mut` of the same torrent under `tor` (UB on a crossing read with a cached block) | the span goes through `own` = `tor` (`tr_ioWrite_io(&tr_torrent)`); no torrent `&mut` on success |
| 26b (ii) | `on_file_completed(&mut self)` :7250 -> `close_torrent_file(s, self, f)` -> `flush_file` -> `flush_file_in(Some(tor))` | as (i) | as (i) |
| 26b (iii) | `on_piece_completed`/`set_sequential_download` :7284/:1552 -> `flush_torrent_files(s, self)` -> `flush_torrent_own` | as (i) | as (i) |
| 26e | every `tr_ioRead`/`tr_ioWrite` from the Cache, under the protected `reg: &tr_torrents` (= `&(*s).torrents_`) | `&mut *tor.session` (inout.rs:413) write-retags the whole session incl. `torrents_` | `IoSession` borrows only `open_files_`, `session_stats_` (`&mut`) and copies two `settings_` values: disjoint from `torrents_` and from the boxed Cache |
| 26f | `flush_torrent_files`/`close_torrent_files`/`close_torrent_file` (`&mut self` protected across the flush) | the IO's session access is foreign to the protected session `&mut` | raw receiver; place borrows of `cache`, `torrents_`, `open_files_` only |
| R0 | `run_for_torrent_with` lookup | `torrents()` (`&mut self`) write-retags the whole session | `torrents_.get(id)`: shared retag of one field |
| 26b' | peer read | local whole-session `&mut` | place borrows `cache`, `&torrents_` |
The `None` paths (`trim`/`flush_biggest`, the write-through branch of `write`, `flush_torrent_in`) still form a torrent
`&mut` through `torrent_of` on success, sound as no caller holds that torrent (sec. 3.3: `client_got_block` raw,
webseed by id, `tr_sessionSetCacheLimit_MB` none). Grep of the diff: the only torrent `&mut` formed on the own paths is
`torrent_of` inside `if error.operator_bool()` (cache.rs:120-124); no `&mut *tor.session` is left in inout.rs.

Order of effects unchanged: registry test (and its log) -> collect -> `block_loc` -> write -> (on error) set_local_error
-> stop -> err -> stats; the close path still flushes, logs/discards on failure, then closes the fds. G26b and every
golden pass unchanged.

## Error paths
- Own path, write error: `torrent_of` (`&mut`) + `tr_ioWrite_failed` (set_local_error if not already a local error,
  then `stop_mut`) run while the caller's `&tr_torrent` is protected (`read`'s `tor`, `flush_file_in`'s `tor`,
  `recalculate_hash`'s `tor`, `close_torrent_file`'s `tor`, the new 26f `tor` incl. the frames torrent.rs:4478 and
  :4511). Same effects as base, same UB class as base (base's `tr_ioWrite(tor: &mut)` is protected across
  `stop_mut`, item 28); listed for S8 (sec. 3.6, r3 N4). Not changed here.
- Torrent left the registry: span dropped with the cache.007 log, `Ok(())`, as base (both paths).
- A failed read flush still maps to `EIO` (`read`); a failed close flush still logs and discards (session.459).

## Site mutation (S2): killed 1/1
M26c: in `Cache::read` (cache.rs:255) the flush range `first..=last` -> `last..=last`. Run
`scripts/dev.sh cargo test -p libtransmission --lib -- rw19b` in the Linux dev container; file restored from its saved
copy (`cmp` checked) after the run. Log `ci-logs/A92-S2-mutations.log`.
| M | mutation | killed by (assert line) | snapshot under the mutation |
|---|---|---|---|
| M26c | `read`: `first..=last` -> `last..=last` | G26b rw18_regress.rs:1527 | `Some((0, 0, 0, [0 x8, 0x5A x8], 1))`: block 0 stays cached, the disk holds a hole there |
The kill is the one the design states (sec. 4). Run rc 101; the other 10 `rw19b` tests passed.

## Miri
None for S2 (sec. 4: the cache needs a registered torrent, i.e. a session; C7 makes table pointers invalid until S5).
The S2 provenance claim rests on the trace and the diff grep above; G26b and the cache tests pin behaviour.

## Tests
- Filters (sec. 5 plus the S2 extras): `rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache inout move c37
  tb17 rw19b peer_msgs bug38c cache_session_thread p6_uc verify open_files`, one libtest binary
  (`scripts/dev.sh cargo test -p libtransmission --lib -- <filters>`; summed over binaries = this one):
  - before (b322833d): `test result: ok. 355 passed; 0 failed; 0 ignored; 0 measured; 1344 filtered out`
    (`ci-logs/A92-S2-before.log`)
  - after: `test result: ok. 355 passed; 0 failed; 0 ignored; 0 measured; 1344 filtered out` (`ci-logs/A92-S2-after.log`)
  - in both: rw19b 11 ok (G26b and G32a-d among them), cache_test 18, cache_session_thread 1, verify 9, open_files 10.
- `cargo check --workspace --tests` rc 0 (no warnings); `cargo fmt --all --check` rc 0; `python3 -I
  tools/devcheck/devcheck.py <worktree>` rc 0 (1853 DEV rows, findings 0); `scripts/count-unsafe.sh` rc 0.
- No tracked log was overwritten by these runs (`git status`).

## Unsafe (scripts/count-unsafe.sh, b322833d -> this commit; rc 0 both)
| file | before | after | Δ |
|---|---|---|---|
| session.rs | 266 | 269 | +3 (the three 26f blocks) |
| torrent.rs | 177 | 172 | -5 (blocks moved into the 3 C10 fns; D-685: removed 0, moved 5 -> 3) |
| tests/cache_test.rs | 9 | 8 | -1 |
| tests/cache_session_thread_test.rs | 7 | 6 | -1 |
| cache.rs, inout.rs, peer_msgs.rs | - | - | 0 (inout and peer_msgs blocks rewritten in place) |
D-685: production removed 0, moved 5 into 3 helper blocks, net -2; tests removed 0, moved 2 (now inside the C10 fns),
net -2. (Code review S2 F1: the cell record and the LEDGER row of RW-19b count these 4 as moved, not removed.)
TOTAL unsafe 1843 -> 1839, SAFETY 1901 -> 1897. Production Δp -2 (booked 0, measured -2 as designed), Δt -2 (booked
0, measured -2).

## Records
- `DEV inout.013` (p6-refactor, new id): tr_ioWrite split.
- `CORRECTION inout.004`, `inout.008`, `inout.011` (IoSession; DEVIATIONS.md is append-only, so rewording is a
  CORRECTION row), `CORRECTION session.453`, `session.459` (raw receiver, torrent by reference, flush_torrent_own).
- devcheck rc 0.

## Changed lines of existing tests (D-697)
| file:line (base) | change | reason |
|---|---|---|
| tests/cache_test.rs:35-36 | `// SAFETY: ..` + `unsafe { (*session).close_torrent_file(tor, f) };` -> `tr_session::close_torrent_file(session, tor, f);` | forced by the 26f raw receiver (sec. 3.3 Form 26f); same call, same arguments |
| tests/cache_session_thread_test.rs:45-46 | `// SAFETY: ..` + `unsafe { (*session).close_torrent_file(tor, f as tr_file_index_t) };` -> `tr_session::close_torrent_file(session, tor, f as tr_file_index_t);` | as above |
No assert line and no other test line changed; no test removed.

## Code review S2 fixes (coder 92-C2b; review `RW-19b-code-review-S2.md`, FIX, 4 findings)
- F1 (D-685 booking): the torrent.rs row and the line under the Unsafe table above; the CORRECTION session.453 row
  carries the same split.
- F2 (own-path write-error goldens): `rw19b_own_flush_error_{read,flush_file,stop}` appended to
  `tests/rw18_regress.rs` (additions only; helpers `rw19b_two_file_torrent`, `rw19b_own_flush_error_case`,
  `rw19b_err_log`, `rw19b_err_open`). Root-safe: a two-file torrent `D` and a regular file at `<download_dir>/D`, so
  every write fails with ENOTDIR (20) in `tr_open_files::get` ("Couldn't create '<dir>/D': File is in the way"), no
  file permission involved. Snapshot and order as the review states; the observed open message is the create-dir one
  (the review's `chmod` run saw "Couldn't open"). The queued log list is filtered to this torrent's records (name `D`,
  its dir, or its id in the two flush messages), since the queue is process-global.
  - `scripts/dev.sh cargo test -p libtransmission --lib -- rw19b_own_flush_error --test-threads=1`, 3 passed each on:
    head 761c16f7 (`ci-logs/A92-S2-errpath-goldens-head.log`), the S2 code 5191ec48 (session.rs and
    session_alt_speeds.rs checked out from it; `-s2.log`), and the S2 parent b322833d (the 8 crate files S2 and S3a
    touch checked out from it; `-base.log`). Sources restored with `git checkout HEAD -- <paths>`.
  - Mutation MF2 (Linux container): cache.rs `write_span` own branch `if error.operator_bool() {` -> `if false &&
    error.operator_bool() {` (own-path error step skipped). Killed 3/3, rc 101: read `(0, 5, 1, 0, "", ..)`, flush_file
    `(0, 20, 1, 0, "", ..)`, stop `(0, 0, 0, 0, "", ..)` with one close-flush only (`ci-logs/A92-S2-errpath-mutation.log`).
    cache.rs restored with `git checkout HEAD --`.
  - Unsafe: +2 test blocks (the two session-thread closures, each with its SAFETY line); `scripts/count-unsafe.sh`
    rc 0, TOTAL unsafe 1841, SAFETY 1899 (761c16f7: 1839/1897).
- After the fixes: `scripts/dev.sh cargo test -p libtransmission --lib -- rw19b cache inout`: 37 passed, 0 failed
  (`ci-logs/A92-S2-fix-filter.log`); `cargo fmt --all --check` rc 0; devcheck rc 0.
- F3: DEV inout.013 upstream range -> `libtransmission/inout.cc:256-269`.
- F4: finding for the COORD below (not fixed, as ruled).

## Finding for the COORD (F4, pre-existing, same on base and upstream): a write to an existing path that cannot be opened is dropped silently
- Where: `get_fd` found branch, inout.rs:229-233 (`return session.open_files.get__2(..)` with `error` untouched), then
  `read_or_write_bytes` inout.rs:352-354 (`if fd.is_none() || error.operator_bool() { return; }`) returns with no
  error; `read_or_write_piece` goes on, `tr_ioWrite` returns 0, and the Cache counts the span as written and drops it.
  Only the `tr_open_files::get` log "Couldn't open '<path>': .." remains; no local error, no stop, data lost.
- Repro (`ci-logs/A92-S2-F4-repro.log`, scratch edit of the F2 fixture, reverted): `<dir>/D/a` a directory instead of
  the file. flush_file: `(w0 0, rc 0, cache len 0, error type 0, "")`, log only "Couldn't open '<dir>/D/a': Is a
  directory (21)". read: the flush drops block 0 silently, then the disk read fails, rc 21 ("Couldn't read 'D/a'"),
  still no local error.
- Upstream (upstream/libtransmission/inout.cc:93-96, :146-149; open-files.cc:190-198): identical. `get_fd` returns
  `open_files.get(..)` from the found branch without setting `error`; `tr_open_files::get` on a failed
  `tr_sys_file_open` only logs "Couldn't open" with its own local `tr_error` and returns `{}`; `read_or_write_bytes`
  returns on `!fd` with no error. Only the create branch (not found) sets "Couldn't get '{path}'". So it is an
  upstream bug faithfully ported.
- Home: an UPSTREAM_BUGS entry and a BUG unit (OWNER to place). Not an S2 blocker.
