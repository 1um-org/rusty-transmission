# Phase 6 review R2: p6-u1, p6-ub, p6-ud, p6-ue

Reviewed with `git diff $(git merge-base port p6-<u>)..p6-<u>`; line numbers are on the branch named in each finding. p6-u1 is already on `port` as e5a3149 (log.rs, tr_getopt.rs, daemon.rs identical to the branch).
Method: full diff read for all four branches; upstream `log.cc`, `tr-getopt.cc`, `session-alt-speeds.cc`, `rpcimpl.cc`, `utils/edit.cc`, `utils.cc`, `makemeta.cc` consulted; `//|` line sequence compared base vs branch for every touched .rs file (log.rs, tr_getopt.rs, daemon.rs, rpcimpl.rs, session_alt_speeds.rs, variant_json.rs, edit.rs, utils.rs, makemeta.rs): identical in all nine, so line mapping is kept. Tests were not re-run; the before/after failures in each unit doc were checked by reading the code and tests (notes below where a test does not discriminate).

Totals: p6-u1 0 high / 1 medium / 3 low; p6-ub 0 high / 1 medium / 2 low; p6-ud 0 high / 0 medium / 2 low; p6-ue 0 high / 0 medium / 2 low.

## p6-ub (UB-rpc-400, -401, -402)

### UB-1 MEDIUM: the clamp to 1439 changes the schedule for `alt_speed_time_end = 1440` (and begin = 1440), a value that worked before
`crates/libtransmission/src/session_alt_speeds.rs:579-584` (branch p6-ub)

Upstream accepts any size_t and the loop `for i in begin..end` is bounded for every value up to a few thousand. With `end = 1440` (midnight, "24:00"; the rpc-spec only says "minutes after midnight" and nothing rejects 1440; hand-edited settings.json or a third-party client can write it) upstream marks minutes `begin..1439`, i.e. up to and including 23:59. After the fix `minute_end_c = 1439`, so minute 1439 is no longer in the schedule, and for `begin = 0, end = 1440` (whole day) the last minute of every day falls outside the alt-speed window. This is a behaviour change for a valid-looking input, not just for the bug (the unit doc acknowledges it as "a judgement call" but the clamp is not needed for termination). `begin = 1440` changes too (`begin` becomes 1439, `end` and the wrap logic shift). The GTK/Qt/web UIs only produce 0..1439 (web: 15-minute steps up to 1425), so GUIs are unaffected.

Fix: clamp to `MinutesPerDay` (1440) instead of `MinutesPerDay - 1`. The loop is then bounded by 2880 iterations, and every value in 0..=1440 behaves exactly as upstream; only out-of-range values (> 1440) change, which is the bug. `.min(tr_session_alt_speeds::MinutesPerDay as usize)` on both lines; update the doc text ("`[0, 1440]`"). Add to the regression test an assertion that with `(540, 1440)` the schedule still contains minute 1439 of an enabled day (call `is_active`/`check_scheduler` via the mediator time, or inspect `minutes_`); with the current 1439 clamp that assertion fails, which shows the difference.

### UB-2 LOW: regression test for UB-rpc-400 discriminates in only one of its four cases and does not check the schedule
`crates/libtransmission/src/tests/phase6_regress.rs:27`

Before the fix only `(540, usize::MAX)` hangs: `(MAX, 1020)` has `begin >= end` so the loop body never runs, `(MAX, MAX)` gives `end = MAX + 1440` wrapped to 1439 < begin, and `(540, 1440)` is a bounded loop. The doc table says the test fails "for begin=540 end=18446744073709551615", which is right; the other three are harmless. Not weakened, but add the content assertion described in UB-1 so a clamp that changes valid inputs fails the test.

### UB-3 LOW: DEV row categories
`docs/phase6/ub.md` rows use category `compile`; the DEVIATIONS.md header (and the integrator brief) define `p6-fix` for Phase 6 bug fixes. Use `p6-fix` in the three rows.

Checked, no finding:
- UB-rpc-401: `tr_rpc_request_exec_batch` empty-batch branch calls the callback exactly once with a -32600 response built by the same `build_response`/`Error__2::build_data` pattern as the other early errors (`callback.as_mut().unwrap()` is the existing idiom in the file, not a new panic path); non-empty batches are untouched (the branch returns before `make_shared`). Test fails before ("Expected 1, actual 0").
- UB-rpc-402: only non-finite doubles change; the single `unsafe` keeps its SAFETY note; finite values go through the same `Double()` call. Test fails before (invalid JSON). The JSON writer is the only double serializer (benc is integer-only).
- Settings round-trip: `settings_.minute_begin/minute_end` keep the raw value; `start_minute()/end_minute()` return it (the test asserts this).
- Differential list in the doc (empty batch x2, `hang-alt_speed_time_end-*`, `seed_ratio_limit` after 1e57/1e100/1e308) is complete to the extent the request corpus can be inspected from here. With the UB-1 fix the `hang-alt_speed_time_end-1/-60` conclusion still holds (-1 is 2^64-1, 60 never hung).

## p6-ud (UB-edit-300, UB-edit-301, UB-utils-004)

### UD-1 LOW: expected-difference list for UB-edit-301 is too narrow
`docs/phase6/ud.md` section G3, `crates/utils/src/edit.rs:770,790`

The `=` to `|=` change affects every earlier-changing option followed by a no-op `-a` or `-s`: `-a Y -s S` (add changed, source already S), `-r A B -s S`, and `-d X -r ... -a`/`-s` chains, not only `-d X -a/-s`. The doc says no `lib-programs.sh` case has `-d` with `-a`/`-s`, which is right, but `combo-thor` (`-a ... -s S -r ...`) is a differing case if the Thor torrent already has source `S` (then `setSource` returns false and the old code dropped the `-a` change). Fix: state the general rule in the doc and confirm that Thor has no `source` field (the old output "Changed 1 files" implies it does not, since `setSource` returned true).

### UD-2 LOW: DEV row category
Rows use `bug-fix`; the DEVIATIONS.md header defines `p6-fix`. Use that.

Checked, no finding:
- UB-edit-300: the re-lookup (`edit.rs:329-330`) returns the same pointer as before whenever `announce-list` was not erased (it is looked up after the `announce` removal in the original too), and null when erased, so the "use the next tracker as announce" block is skipped. SAFETY note updated and correct. No `unsafe` added. Test input `d8:announce5:udp:A13:announce-listll5:udp:Aee5:nodes...e` is valid bencode with sorted keys and the expected output `d5:nodes...e` is exactly the expected result; it fails before because `nodes` is read as the tier list.
- UB-edit-301: `|=` only differs from `=` when an earlier option set `changed`; the `-a`/`-s` alone paths are unchanged. Tests `edit_remove_then_noop_add_still_saves` / `..._source_...` fail before ("Changed 0 files").
- UB-utils-004: `if i == range.high { break; }` before `i += 1` keeps `low > high` empty, `low == high` single value, ordinary ranges unchanged; for `high == i32::MAX` terminates. The `1-2147483647` OOM remains by design as stated. Test uses a thread plus deadline; in debug builds it also fails before by overflow panic.

## p6-ue (UB-makemeta-001, -002)

### UE-1 LOW: new failure mode when a read is interrupted by a signal (EINTR)
`crates/libtransmission/src/makemeta.rs:819-827` (branch p6-ue)

`tr_sys_file_read` (file_posix.rs:1012) does not retry on EINTR; on `-1` it leaves `n_read = 0`. Before the fix the loop silently retried (and also spun forever on a persistent error); now any `n_this_pass > 0 && n_read == 0` aborts hashing with an error. For a regular file `read()` practically never returns EINTR (and the same read error would otherwise loop forever), so this is acceptable, but it is a behaviour change that the doc does not mention. Fix: mention it in the DEV row, or retry once when the error is EINTR (`error` code check) before failing.

### UE-2 LOW: stale comment on the Ord glue
`crates/libtransmission/src/makemeta.rs:518`

The comment above the impls still says "equality and ordering come from operator_lt only"; after UB-makemeta-002 `cmp` and therefore `==` also use `subpath_`. Update the sentence (it is a non-mapped comment, so editing it is allowed).

Checked, no finding:
- UB-makemeta-001: guard `n_this_pass > 0` keeps zero-length files working (they take the `off == file_size` branch); on failure the fd is closed, `error` is set to EIO only if the failed read left it unset, `false` is returned and no `piece_hashes_` are stored; no `unsafe` added; line mapping kept (the added block sits between `//|` lines). Test fails before (timeout) and passes after.
- UB-makemeta-002: only the tie case of `cmp` changes (previously `Equal`), so the order of non-colliding names is unchanged, and the order stays a valid total order (lowercase, then exact bytes). `operator_lt` is untouched. On a case-insensitive file system the test returns early, as documented (real check on Linux only).
- Differential claim: `tools/difftest/gen_lib_payload.py` has no two names that differ only by case and no truncation, so `difftest-lib` is not expected to differ. Complete.
- UB-web_utils-001 left as LEAVE: the argument (only caller `tr_urlParse` rejects non-ASCII hosts; libpsl ASCII path lowercases in place) holds; the characterization test passes before and after (no code change), which is what the doc states.

## p6-u1 (log.rs, tr_getopt.rs refactor)

### U1-1 MEDIUM: the queue refactor has no permanent test
`crates/libtransmission/src/log.rs:309` (`queue()`), `:537` (`tr_logGetQueue`), `logAddImpl` queue block

The intrusive list became a `VecDeque` converted back to a `tr_log_message` list in `tr_logGetQueue` (order, the 10000 cap, free). The unit doc says this was checked by a temporary test that was then removed because `torrents_test::invalidArgsAreLogged` counts queued messages process-wide. Reasoning for the refactor is sound (oldest first, `into_iter().rev()` builds the chain correctly, the cap pops the front, locks are always taken `message_mutex_` then `queue_`), but a future change would have no safety net. Fix: add the test in its own integration-test binary (a `[[test]]` under `crates/libtransmission/tests/`, one process, so no interference): enable the queue, log 10005 messages through `tr_logAddMessage`/`logAddImpl`, `tr_logGetQueue`, assert 10000 messages starting at message 5 in order, then `tr_logFreeQueue`, and a second `tr_logGetQueue` is null.

### U1-2 LOW: documented null-input handling is not what the code does for `argv`
`crates/libtransmission/src/tr_getopt.rs:495,519,574` and `argv_slice`

The doc says "a null `opts` or `argv` is treated as empty instead of a null dereference". For null `opts` that is true (`opt_table` returns `&[]`). For null `argv` with `argc > 1`, `args` is empty and `args[i]` / `args[optind_get() as usize]` panics with index out of bounds; likewise a negative `tr_optind` (`as usize` wraps) panics where upstream is UB. Both are invalid inputs, and a panic is better than UB, but the claim in the doc is wrong and `tr_getopt` is public. Fix: either correct the doc ("panics on null argv with argc > 1 or on negative tr_optind") or return `TR_OPT_DONE` when `args.len() < argc as usize` at the top of `tr_getopt`.

### U1-3 LOW: private safe helpers carry unsafe preconditions
`crates/libtransmission/src/tr_getopt.rs:76` (`opt_sv`), `:84` (`opt_table`), `:92` (`argv_slice`), `:100` (`c_printf`)

They are safe `fn`s that dereference raw pointers and return `&'static`/unbounded-lifetime slices, so every caller is trusted to uphold the precondition; the SAFETY notes are correct and accurate, but the invariant is now documented at the helper, not enforced by the type. This is the accepted trade-off of the unit (private, same invariants as upstream), so low. Fix if desired: mark the four helpers `unsafe fn` (the call sites then regain their own `unsafe`, which is what the count reduction wanted to avoid), or add a `// not pub: callers pass pointers from the public tr_getopt contract` note.

### U1-4 LOW: `localtime` removal drops its implicit `tzset`
`crates/libtransmission/src/log.rs:601` (`tr_logGetTimeStr`)

The dropped `libc::localtime` call re-reads `TZ` on every call (POSIX: "as if by tzset"; glibc re-checks each call), while the remaining `localtime_r` in `fmt_strftime` only initialises the zone once on glibc. A process that changes `TZ` without calling `tzset` would now log with the old zone. Negligible for the daemon, and the test module calls `tzset` itself, so it is not observable in the test suite. Fix: add one line in the doc noting this next to the UB-log-002 "no longer reproducible" row, or call `libc::tzset()` once in `tr_logGetTimeStr` (one `unsafe`, FFI-only).

Checked, no finding:
- Line mapping kept (`//|` sequence identical in log.rs, tr_getopt.rs, daemon.rs); removed upstream lines have `[no-equivalent: ...]` notes; `[upstream-bug: UB-log-001/002]` anchors kept.
- log.rs behaviour: queue order, cap, `tr_logFreeQueue` contract (list now allocated in `tr_logGetQueue`, freed once by `Box::from_raw`), counts map (guard scoped to the `if` block, not held across `logAddImpl`), poisoned mutexes recovered with `into_inner`, no lock-order inversion (`message_mutex_` then `queue_`; `drop(old)` runs no logging), `format_to_n` truncation reproduced by `min(buf.len())`. SAFETY notes on the four remaining `unsafe` in log.rs are correct.
- tr_getopt.rs equivalence of `findOption`: `strncmp(str + 2, longName, len) == 0` equals `sv.get(2..len + 2) == Some(long_name)` (a shorter `str` hits its NUL and differs in C, gives `None` here), `at(i)` reproduces reads that stop at the NUL, `arg` offsets are the same, `-h`/`--help` check, optind updates, and `TR_OPT_*` returns are unchanged. `std::process::exit(0)` ends in libc `exit`, which flushes the C stdio buffer that `bprint!` and `c_printf` use, so usage output is unchanged. `c_printf(c"\n\nOptions:\n", null)` passes an unused vararg, harmless.
- daemon.rs caller change is the call-form only; `tr_optind` stays `Global<i32>`.
- Differential: no expected differences, agreed. The only observable differences are for invalid inputs (U1-2).
