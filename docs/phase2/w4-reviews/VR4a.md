# VR4a: verification of RF4a-1 (7bbb158) and RF4a-2 (26850c2), and sub-wave 4a evidence

Verifier: VR4a (role R). Read-only on sources; this report and the logs in Part 2 are the only files written. Inputs: `OPERATING_RULES.md`, `docs/phase1/briefs.md` (role R), `docs/phase2/w1-briefs.md`..`w4-briefs.md`, `DECISIONS.md` D-073..D-076, `RULEBOOK.md` (R4.7, R4.10, R4.16, §3.1, §3.2, item 36), `docs/rulebook/bugs-deviations.md`, `docs/phase2/w4-reviews/R4a-1.md`, `R4a-2.md`, `RF4a-1-applied.md`, `RF4a-2-applied.md`. Example format: `docs/phase2/w3-reviews/VR3d.md`.

HEAD at start of verification: 003191a (D-076 and wip commit on top of 26850c2; no source change after 26850c2). The 4a code diff is `git diff 62561b0 HEAD -- crates/`.

## Part 1: verdicts

| file | verdict | residuals |
|---|---|---|
| `crates/libtransmission/src/session_id.rs` | **sign-off** | none new (RF4a-1 items 1-3 correct; item 4 not-applied reason holds) |
| `crates/libtransmission/src/stats.rs` | **sign-off** | none |
| `crates/libtransmission/src/torrent_queue.rs` | **sign-off** | 1 cosmetic (no-op `drain` after `retain`) |
| `crates/libtransmission/src/torrents.rs` | **sign-off** | none |
| `crates/libtransmission/src/completion.rs` | **sign-off** | none |
| `crates/libtransmission/src/crypto_utils.rs` (`tr_rand_obj` bound, crypto_utils.006) | **sign-off with residual** | 1 minor (latent soundness of a safe generic fn) |
| `crates/libtransmission/src/tests/completion_test.rs` | **sign-off** | 1 cosmetic-for-COORD (tree-wide `#[repr(C)]`, not a 4a defect) |
| `crates/libtransmission/src/session_alt_speeds.rs` | **sign-off with residuals** | 1 minor (outer `&mut self` frames, Stacked Borrows), 2 cosmetic |
| `crates/libtransmission/src/tests/session_alt_speeds_test.rs` | **sign-off** | 1 cosmetic (protected `ChangeReason` alias left `pub`; no effect) |

No wrong-behaviour finding and no rule-violation remains open in the 4a files. The residuals below are recorded for COORD; none blocks sub-wave 4a sign-off.

### RF4a-1 (R4a-1 and R4a-2 findings on session_id, stats, torrent_queue, torrents, completion, completion_test, crypto_utils)

Checked against upstream (`upstream/libtransmission/session-id.h:52-58`, `stats.h:81-88`, `completion.h` (no copy/move declarations), `torrent-queue.cc:42`, `crypto-utils.h:139`) and against the diff.

- **session_id.rs, R4a-1 #1 (`let mut lockfile_fd`), #2 (`tr_rand_obj` restored, session_id.005 withdrawn), #3 (fields reversed, gap tag on the struct):** correct. Reversed order equals upstream declaration order reversed (get_current_time_, current_value_, previous_value_, current_lock_file_, previous_lock_file_, expires_at_). The destructor reads fields, so R4.7 applies. Struct literal stays in upstream order (valid Rust).
- **session_id.rs, R4a-1 #4 (`format_to` to `bwrite!`): not applied, reason holds.** `shim/strings.rs:82` expands `bwrite!` to `$v.extend_from_slice(..)`; `tr_strbuf.rs` defines neither `extend_from_slice` nor a Deref impl (grep over `crates/`). `bformat!` + `append__2` gives the same bytes. DEV session_id.001 stands. Note for COORD: the §5.1 table row `format_to`→`bwrite!` cannot target `tr_pathbuf`.
- **stats.rs, R4a-1 #1-#3:** `let mut file`, `let mut oldfile` (R4.10). Reversed fields (is_dirty_, persist_, old_, single_, start_time_, config_dir_) equal upstream `stats.h:81-88` reversed. Correct.
- **torrent_queue.rs, R4a-1 #1-#3:** `let mut n_cache`, `let mut it`, `let mut file`. Correct.
- **torrent_queue.rs, R4a-1 #4 (`std::remove` + `erase` to `retain`, gap tag):** behaviour equal (retain keeps the non-matching elements in order, as remove+erase). The following `drain(remove_it..)` is a no-op because `remove_it` equals the new length (cosmetic; not worth a change).
- **torrents.rs, R4a-1 #1:** `let mut pred` was already in place at 62561b0. The reviewer's "compile change with no DEV" is correct, and DEV torrents.002 plus the tag at `torrents.rs:184` now record it. `let mut` is required (the closure calls the boxed FnMut). Correct.
- **completion.rs, R4a-2 #1 (gap tag on `tr_completion`):** correct. Upstream `completion.h` has no copy/move declarations and `torrent.h:1357` holds it by value, so upstream is implicitly copyable; `Box<dyn FnMut>` cannot derive `Clone`, so R4.16 gap is right.
- **completion_test.rs, R4a-2 #1 (`TestTorrent` module-private), #2 (`#[repr(C)]` on this struct), #3 (`c_void` import removed; no remaining use, CI compiles):** correct. `completion_test.001` withdrawn, `tr_rand_obj::<[u8; 65]>()` as upstream (`completion-test.cc:340`), `let mut buf` correct.
- **crypto_utils.rs `tr_rand_obj<T: Copy>` (crypto_utils.006):** the bound change is what D-075(b) asked for, and every caller passes an integer, a `[u8; N]` or a `[u8; 20]` alias (`tr_lpd.rs:219`, `session_id.rs:287`, `peer_mse.rs:419`, `crypto_utils.rs:664`, `tr_dht.rs:1138` (`tr_dht_impl__Id = [u8; 20]`, `tr_dht.rs:432`), `completion_test.rs:598`, `clients_test.rs:151,209`, `dht_test.rs:283,1400`, `buffer_test.rs:128-134`). Behaviour equal to upstream `T{}` plus `tr_rand_buffer`. Residual, see below.

### RF4a-2 (R4a-2 findings on session_alt_speeds.rs and session_alt_speeds_test.rs)

Checked against `upstream/libtransmission/session-alt-speeds.h:182-192` (private section: update_scheduler, update_minutes, set_active, is_active_minute), `session-alt-speeds.cc:75-82` and `session-alt-speeds-test.cc:19-58`.

- **Visibility (R4a-1 #1-#4; R4a-2 #4-#6):** `update_minutes`, `update_scheduler`, `set_active__2`, `is_active_minute` now private; `MockMediator`, `ArbitraryTimestamp1`, `midnightSundayMorning` now `pub(crate)`. Matches the upstream `private:`/`protected:` sections. Correct.
- **`Copy` derive on `tr_session_alt_speeds` (R4a-1 #5):** correct; upstream class has no `= delete`, all fields are Copy (`settings_` derives Copy, `minutes_` is an array of bool, `mediator_` is a raw pointer).
- **`#[repr(C)]` on the three test structs (R4a-2 #1-#3):** correct.
- **UB-session_alt_speeds-001 and null check (R4a-1 #6, D-075(d)):** the entry is at `UPSTREAM_BUGS.md` (appended), `upstream: session-alt-speeds.cc:82` is correct, the anchor `// [upstream-bug: UB-session_alt_speeds-001]` is at `session_alt_speeds.rs:664`. The `assert!(!tm_ptr.is_null())` before `*tm_ptr` is the §3.1 panicking form. No DEV entry is needed for it. Correct, with the format note below.
- **`tgt` alias removed in `set_active__2` (R4a-1 #7):** `tgt` is used only as `settings_.is_active` (write, then mediator argument). Replacing it with the field place expressions is value-equal. The mediator argument is evaluated before the call, as `tgt` was.
- **`set_active__2(this: *mut Self, ..)` (D-075(e)):** the inner frame is correct: field place expressions only, the mediator reached via `(*(*this).mediator_)`, no `&mut` to the object in that frame. Callers `load` (`:551`) and `set_active` (`:454`) pass a raw pointer in tail position. Item 36 order (deviation tag, SAFETY, code) holds at `:641-646`.
- **Residual of the aliasing fix (minor):** the entry points `load(&mut self)` (`:551`), `set_active(&mut self)` (`:454`) and `check_scheduler(&mut self)` (`:612`) still hold a `&mut self` argument for the whole call, so the mediator callback runs while that protected `&mut` is live. Under Stacked Borrows a re-entrant write through another pointer during the call would be UB even though `set_active__2` itself is raw. The SAFETY text at `:643-644` and the DEV session_alt_speeds.004 entry say "no `&mut` to the whole object is live across the mediator call"; that holds only for `set_active__2`'s own frame. This is the same class as the port_forwarding entry points accepted in VR3d (minor, Miri item). Required: list it in RULEBOOK §12 (Miri) and correct the wording, or make the three entry points take `*mut Self`. Severity minor.
- **session_alt_speeds_test.rs (R4a-2 #1-#6):** all six applied. `TEST_F` 3/3, `EXPECT_*` 15/15, `ASSERT_*` 3/3 (upstream counts); no assertion changed. Correct.

### Residuals (file:line — rule — what — severity)

1. `crates/libtransmission/src/crypto_utils.rs:302-304` — §7 (SAFETY, soundness of safe API), DEV crypto_utils.006 — `pub fn tr_rand_obj<T: Copy>()` creates the value with `mem::zeroed()` and writes random bytes into it. `T: Copy` admits `&U`, fn pointers, and `bool`/`char` (zero-valid but not for random bytes), so a safe call such as `tr_rand_obj::<&u8>()` compiles and is UB. The SAFETY note says "callers pass POD", which the signature does not enforce. Current callers are safe (grep above). Fix: `unsafe fn`, or a sealed POD trait implemented for the integer types and byte arrays. — **minor** (latent; no current instantiation is UB)
2. `crates/libtransmission/src/session_alt_speeds.rs:454`, `:551`, `:612` — §7 / D-075(e) / §12 Miri — `&mut self` entry points keep a protected `&mut` across the mediator callback (see RF4a-2 above). Required: §12 Miri entry, or raw entry points, plus SAFETY wording at `:643-644` and DEV session_alt_speeds.004. — **minor**
3. `UPSTREAM_BUGS.md` UB-session_alt_speeds-001 — §3.2 format — `translated-as: panics (null check with assert)`; the format field is `panics`. Move the parenthesis to `what`/`why-bug`. — **cosmetic**
4. `crates/libtransmission/src/session_alt_speeds.rs:143` — gap-tag consistency — the `[gap: constexpr Field(Key) ...]` tag was kept (reworded) while `stats.rs` uses the same form untagged, as R4a-1 noted. Pick one. — **cosmetic**
5. `crates/libtransmission/src/tests/completion_test.rs:63` and `session_alt_speeds_test.rs:98-170` — R4.2.1 — tree-wide: about 10 other test structs still lack `#[repr(C)]` (grep estimate; R4a-2 counted about 14). Not a 4a defect; for COORD (RF4a-1 already reported it). — **cosmetic (tree)**
6. `crates/libtransmission/src/tests/session_alt_speeds_test.rs` (`pub type SessionAltSpeedsTest__ChangeReason`) — §2.3 — still `pub`, though protected upstream. Not in R4a-2's list; no effect. — **cosmetic**
7. `crates/libtransmission/src/torrent_queue.rs` (the `retain` then `drain(remove_it..)` pair) — no-op drain. — **cosmetic**

### Rule and log checks run on the 4a files

- R4.10 (`let mut` for every non-const `auto`): scripted scan of the nine 4a source/test files for `//|` lines with a non-const `auto` declaration. All hits resolved as compliant on inspection (range-for binding, `auto*` loops, and `auto t`/`auto state`/`auto tmdate` whose code line is `let mut`). No violation.
- Item 36 and SAFETY: `count-unsafe` reports MISSING 0 (see Part 2), so every `unsafe` has a SAFETY line directly above it.
- Deviation and upstream-bug anchors: every `[deviation: <id>]` and `[upstream-bug: <id>]` anchor in `crates/` has a DEV or UB definition; no anchored-but-undefined id. DEV entries defined without an anchor in 4a: `session_id.005`, `completion_test.001`, `torrents.001`, `crypto_utils.001` (each has a matching `WITHDRAWN` line and no code tag, as the convention requires).
- Line-check: CI step [e] line-checks all 114 translated files, including all 4a files; only the designed `tools/line-check/samples/altered.rs` self-test fails, as expected.
- Include tags: `#include <utility>` now reads `[no-equivalent: #include of C++ standard library]`, the RULEBOOK table text for C++ std headers (`RULEBOOK.md:26`). Correct.

## Part 2: evidence for sub-wave 4a (HEAD 003191a plus this commit)

- `scripts/ci.sh` (foreground, cargo lock D-064) → `ci-logs/ci-run-p2w4-4a.log`: **CI PASSED** (exit 0). `unsafe=1522 SAFETY=1509`.
- `scripts/dev.sh cargo test --workspace -- --test-threads=1` → `ci-logs/cargo-test-p2w4-4a.log`: 47 binaries, **470 passed, 0 failed, 9 ignored** (W3 end 451/0/9; +19 = completion 16 + session-alt-speeds 3).
- pass-compare (`tools/pass-compare/pass_compare.py`, the 33 files of BF4a/RF4a-2 with `--cargo-log ci-logs/cargo-test-p2w4-4a.log`) → `ci-logs/pass-compare-p2w4-4a.log`: **293 expected, 293 passed, 0 failed, 0 missing, 7 extra** (timer-test 4, watchdir-test 2, ip-cache-test 1: upstream `DISABLED_`/skip cases that Rust runs as ordinary tests; same as BF4a and RF4a-2). Per-file rows identical to `ci-logs/pass-compare-p2w4-RF4a-2.log`.
- `scripts/count-unsafe.sh` → `ci-logs/count-unsafe-p2w4-4a.txt`: **unsafe 1522, SAFETY 1509, MISSING 0**. The 13 excess `unsafe` tokens are multi-site notes, as in W3 (1471/1458).
- `scripts/count-stubs.sh` → `ci-logs/count-stubs-p2w4-4a.txt`: **7 stub files, 261 forward-stub items** (W3 end: 8 files, 259). `stubs/torrents.rs` deleted (BF4a); `stubs/torrent.rs` gained the 4a members (torrent.003).
- DEV/UB ids: DEVIATIONS.md 502 `DEV` lines (0 duplicate DEV ids), 40 `WITHDRAWN`, 53 `CORRECTION`; UPSTREAM_BUGS.md **56 UB entries, 0 duplicate ids**. Anchors in `crates/`: 458 distinct DEV ids and the UB anchors; none undefined.
- Line-check: OK for all 4a files (CI step [e]).
- `unimplemented!` / `todo!` outside `crates/libtransmission/src/stubs/`: **none**.
- `git status --short` before this report: clean (only the five evidence logs were untracked during the run).

## Blockers

None for sub-wave 4a sign-off. Residuals 1 and 2 are minor and need a COORD entry (RULEBOOK §12 Miri list for session_alt_speeds, and a decision whether `tr_rand_obj` becomes `unsafe fn` or a sealed trait, for example in RF4a-3 or in the 4b review-fix).

## Commit

Pathspec commit of this report and the five logs in Part 2 (`ci-logs/ci-run-p2w4-4a.log`, `cargo-test-p2w4-4a.log`, `pass-compare-p2w4-4a.log`, `count-unsafe-p2w4-4a.txt`, `count-stubs-p2w4-4a.txt`). Message "P2W4 VR4a: verify RF4a-1/RF4a-2, sub-wave 4a evidence". Trailer per w4-briefs.md and D-076: `Co-Authored-By: Claude <noreply@anthropic.com>`.
