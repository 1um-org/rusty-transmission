# VR3a-2: verification of RF3a-2 (commit aa3deb1)

Reviewer: VR3a-2 (role R). Scope: review-fix commit `aa3deb1` (report `docs/phase2/w3-reviews/RF3a-2-applied.md`) for `tr_buffer.rs`, `ip_cache.rs`, `subprocess.rs`, `subprocess_posix.rs`, `tests/buffer_test.rs`, `tests/ip_cache_test.rs`, `tests/serializer_tests.rs`, `tests/subprocess_test.rs`, `tests/subprocess_test_program.rs`; plus BFA (`3dfc318`) changes in these files. HEAD moved to `1ebfe00` (wip commit, touches only `handover/phase-2-wave-3-wip.md`); all checks below are against `aa3deb1` content, which is identical for these files at `1ebfe00`.

## Method

- `git show aa3deb1 -- <files>` read in full; `git show 3dfc318 -- <files>` read for the BFA changes.
- `//|` lines: compared the sequence of `//|` lines before/after `aa3deb1` per file.
- Host line checker run on the in-scope files: `target/host/debug/line-check --upstream upstream <files>` (the binary already built by the CI; no cargo build run).
- Assertion counts (`EXPECT_`/`ASSERT_` lines) and `unsafe` counts before/after per file.
- New `unsafe` sites checked for a `// SAFETY:` line directly above the `unsafe` line (item 36, Not rulebook B).
- DEV tags checked against `DEVIATIONS.md` for every id in scope.
- Rule sources: `docs/rulebook/strings-containers.md` (R4.15 mapping), `docs/rulebook/libraries.md` (item 12), `docs/phase2/rulebook-1.4-candidates.md` "Not rulebook" A–K.
- Upstream read: `upstream/libtransmission/tr-buffer.h:51` (starts_with uses std::size/std::data of the needle), `upstream/libtransmission/ip-cache.h:48` (settings_bind_addr is non-const), `upstream/libtransmission/ip-cache.cc:374` (unset_global_addr body).

## Blocking finding

1. `crates/libtransmission/src/ip_cache.rs:903-914` — **line-check failure, regression introduced by aa3deb1** — the split of `unset_global_addr` into a wrapper plus `unset_global_addr_fields` (DEV `ip_cache.015`) places the upstream closing `//| }` of the wrapper (line 909) before the body's `//|` mirror lines (`//|     auto const lock = ...`, line 910). The host line checker reports `crates/libtransmission/src/ip_cache.rs:910: section libtransmission/ip-cache.cc: upstream line 374 differs: expected "    auto const lock = std::scoped_lock{ global_addr_mutex_[type] };", found "}" (41 differing lines)`. The same error is in the RF3a-2 CI log (`ci-logs/ci-run-p2w3-RF3a-2.log:827`). The `//|` lines of the upstream body must stay in upstream order (the `//| }` must follow the body's mirror lines). Rule: §1 line-check (`ci-inner.sh` step [e], D-005/D-015). Severity: blocking. BFA's version did not have this error (single body, no split).

## Per-file verdict

### tr_buffer.rs — SIGN-OFF (with residuals)

- R06 #1 (`where Self: Sized` on `starts_with`, `add__2`, `push_back`; item 4, R4.5/R4.6): resolved.
- R06 #2 (`add_address` union-field copies): resolved. `std::ptr::addr_of!` in `unsafe` with SAFETY is the same operation as the `&raw const` form named in Not rulebook G; the fix is a direct field-address translation, so no DEV entry is needed. Sizes checked: `size_of::<u32>()` for `s_addr`, `size_of::<[u8; 16]>()` for `s6_addr`, same as before.
- R06 #3 (trait bodies emitted at class end, untagged): not applied, reason "no standard tag exists". Not acceptable as stated: `ip_cache.rs` (same aa3deb1 commit) applied non-standard `[no-equivalent: trait member; body in trait ... at class end]` tags to the same kind of lines. Residual: one form for both files, or raise it to COORD as a rule gap. Severity: minor.
- R06 #4 (`if let Some(error)`), #5 (`TR_CONSTEXPR20` on the head): not applied with R4.13 row 2 / R4.20 reasons. Accepted.
- New `unsafe` (`addr_of!` blocks): SAFETY directly above each `unsafe` line. Conforms.
- `//|` sequence: unchanged. Gap tags at the two generic sites removed (item 17/28): correct.
- BFA `tr_buffer.002` (`?Sized`) and `tr_buffer.003` (`AsRef` impl for `StackBuffer<N,u8>`): tags present, DEV entries present, SAFETY present.

### ip_cache.rs — REJECT

- Blocking: line-check failure (see above).
- R12 #1 (dangling `this_ptr` in `new`): resolved. `SharedPtr::from_box(Box::new(...))`, `weak_this` set via `downgrade()`, `this_ptr` taken after the move; DEV `ip_cache.013` corrected. The `unsafe { *(*sp.get()).weak_this_mut() = ... }` line has its SAFETY directly above.
- R12 #2 (source guard live across whole-struct `&mut`): resolved for `unset_addr`; no raw pointer left in that path; DEV `ip_cache.011` / `ip_cache.015` correct. Lock-order inversion logged as `UB-ip_cache-001` (anchor directly above `fn unset_addr`).
- R12 #3 (`settings_bind_addr` `&mut self`): resolved; matches upstream `ip-cache.h:48`.
- R12 #4 (`fmt::format` untagged): resolved (`ip_cache.014`, tag directly above the `bformat!` line).
- R12 #5 (drop order): resolved as a reorder plus `[gap: drop order]`.
- R12 #6 (SAFETY placement on the `unsafe` block): already conforms; confirmed.
- R12 #7 (trait-body tags, `reference alias`): partly applied. Residual: the trait-body tags are a non-standard form (see R06 #3); the `reference alias` tags are retained with no §1.1 row. Severity: minor.
- R12 #8 (UB unlogged): resolved (`UB-ip_cache-001`).
- R12 #9–#13: resolved.
- Residual (minor): the new `impl EnableSharedFromThis for tr_ip_cache` (BFA `3dfc318`, line 483) has no tag above it, though it is a Rust-only item. Residual (cosmetic): the SAFETY comment at the `let this_ptr: *mut tr_ip_cache = sp.get();` line sits above a line with no `unsafe`.
- Counts: no test assertions in this file. `unsafe` 15 → 14 (the `unset_addr` raw guard removed).

### subprocess.rs — SIGN-OFF

- No change in aa3deb1. `//|` sequence unchanged; line checker OK; no `unsafe`.

### subprocess_posix.rs — SIGN-OFF

- R14 subprocess_posix 1 (`chdir` in the `if` head): already conforms. The SAFETY line (`:128`) sits directly above the `unsafe` line (`:129`).
- R14 subprocess_posix 2 (`handle_sigchld` as `unsafe extern "C" fn`, R6.3): resolved.
- `set_system_error` (item 36 hoist): the `unsafe` is hoisted to `let strerror_text = unsafe { ... }` with a SAFETY line directly above. Conforms; `error.unwrap().set(...)` behaviour unchanged (same order of evaluation).
- BFA `subprocess_posix.001` (`execvp` cast): tag present, DEV entry present.
- `//|` sequence unchanged; line checker OK.

### tests/buffer_test.rs — SIGN-OFF

- R09 buffer_test 1 (`b"Hello!"` must keep the NUL): resolved. Upstream `starts_with` (`tr-buffer.h:51-54`) uses `std::size`/`std::data` of the array argument, which includes the NUL. Both literals now `b"Hello!\0"`, at both sites.
- Assertions: 60 → 60. `//|` sequence unchanged. BFA gap tags on `add__2` removed (AsRef mapping): conforms.

### tests/ip_cache_test.rs — SIGN-OFF (with residuals)

- R09 ip_cache_test 1 (stray `}`): already conforms; the brace removal is logged as `DEV ip_cache_test.001` in `DEVIATIONS.md:424`, but no `[deviation: ip_cache_test.001]` tag exists in the file. Residual: minor (§8, tag the code or drop the entry).
- R09 ip_cache_test 2 (`LocalMockMediator` emitted after the impl; field tags): resolved.
- R09 ip_cache_test 3 (`for` → `while`): resolved. The increment `i = i.wrapping_add(1)` sits after the body; no `continue` in the body (checked), so the increment cannot be skipped.
- R09 ip_cache_test 4 (`primary_ip`): already conforms.
- R09 ip_cache_test 5 (local `T&` aliases): resolved (item 22; `mediator.address_type`, `mediator.http_code`, `mediator.k_` used directly; increments at `:598`, `:601`, `:604`).
- R09 ip_cache_test 6 (`&response`): resolved. Residual (cosmetic): `let mut response` at `:517` is now never mutated; check for an unused-`mut` warning.
- `settings_bind_addr(&mut self)` in the trait and mocks: matches upstream; DEV `ip_cache_test.003` corrected.
- Assertions: 16 → 16. `//|` sequence unchanged. Line checker OK.
- CI pass-compare (`ci-logs/pass-compare-p2w3-RF3a-2.txt`) reports `ip-cache-test.cc: expected 4, passed 4, extra 1`, while upstream has 5 `TEST_F` and the Rust file has 5. The report does not explain this. Residual: minor, explain or fix the count in the compare script.

### tests/serializer_tests.rs — SIGN-OFF

- R10 (`std::list` as VecDeque): the finding's premise is wrong. `docs/rulebook/strings-containers.md:48` (R4.15) maps `std::list<T>` to `std::collections::LinkedList<T>`, and the file now uses `LinkedList` (`:304`, `:322`), with the gap tag removed. The change was made in BFA `3dfc318`, not in aa3deb1.
- RF3a-2 wording ("already applied in the working tree") is inaccurate: it is committed in `3dfc318`. Residual: correct the wording (cosmetic).
- Assertions: 138 → 138. `//|` sequence unchanged.
- Other gap tags in this file (`:561`, `:612`, `:624`) are outside RF3a-2 scope.

### tests/subprocess_test.rs — SIGN-OFF (with residuals)

- R19 1 (anonymous namespace tags): resolved.
- R19 2 (`ifstream_open`, `getline` helpers): resolved as a replaced-library use with `DEV subprocess_test.002` (`DEVIATIONS.md:463`), tag `[deviation: subprocess_test.002]` above each helper.
- R19 3 (`line.clear()` order): resolved; clear now follows the usable check, matching `std::getline`'s sentry behaviour.
- R19 4 (`pub(crate)` fields), R19 5 (`#[repr(C)]`), R19 6 (`let mut args`): resolved.
- R19 7 (gap tag on the streamed message): resolved (tag removed).
- R19 8 (`strerror(errno)`): resolved at four sites with `libc::strerror` through `cstr_to_sv`; SAFETY directly above each `let ... = unsafe` line. Residual (minor): the `strerror` call is evaluated eagerly, before the `in_.is_some()` check; C++ `<<` is evaluated only on failure. No effect on the result; note only.
- R19 9 (SAFETY wording on `setenv`): resolved.
- R19 10 (`let mut test`): not applied, reason valid (`&mut` needed by `waitFor__2`). Accepted.
- R19 11 (`' '` literal): not applied, no output change. Cosmetic residual (R4.1 form `B(b" ")`); accepted as cosmetic.
- BFA `subprocess_test.001` (helper walking up to the profile dir): tagged and logged; test-only, accepted.
- Assertions: 98 → 98. `unsafe` 2 → 6 (the four new sites all have SAFETY). `//|` sequence unchanged.

### tests/subprocess_test_program.rs — SIGN-OFF

- No change in aa3deb1. BFA `subprocess_test_program.001` tags present on the `use` lines and DEV entry present. `//|` sequence unchanged; line checker OK.

## Not-applied / residual summary

| # | Location | Rule | Issue | Severity |
|---|----------|------|-------|----------|
| 1 | ip_cache.rs:903-914 | line-check (ci-inner [e]) | `//| }` placed before the body mirror lines; checker fails | blocking |
| 2 | tr_buffer.rs:252-254, ip_cache.rs:(trait body) | item 7 / §1.1 | two different tag forms for trait-body lines; R06 #3 rejected with a wrong reason | minor |
| 3 | ip_cache.rs:483 | Rust-only glue needs a tag | `impl EnableSharedFromThis` untagged | minor |
| 4 | ip_cache.rs:(this_ptr line) | cosmetic | SAFETY line above a non-unsafe line | cosmetic |
| 5 | ip_cache_test.rs:77 / DEVIATIONS.md:424 | §8 | `ip_cache_test.001` DEV entry with no code tag | minor |
| 6 | ip_cache_test.rs:517 | cosmetic | `let mut response` may now be unused-mut | cosmetic |
| 7 | ci-logs/pass-compare-p2w3-RF3a-2.txt | count | ip-cache-test 4 expected vs 5 upstream tests, unexplained | minor |
| 8 | subprocess_test.rs (strerror sites) | behaviour (no effect) | eager `strerror` evaluation | minor |
| 9 | subprocess_test.rs:288 (R19 11) | R4.1 | `' '` literal form | cosmetic |
| 10 | RF3a-2 report | accuracy | serializer R10 "working tree" wording; ip_cache count and R06 #3 reasoning | cosmetic |

Counts: blocking 1; minor 5; cosmetic 4. Assertion counts unchanged in every test file (buffer 60/60, ip_cache 16/16, serializer 138/138, subprocess 98/98). No `//|` line changed in any in-scope file (only the one added `//| }` in ip_cache.rs, residual 1). No new `unsafe` without a SAFETY line directly above it.

## Verdicts

- tr_buffer.rs: sign-off (residual 2).
- ip_cache.rs: **reject** (blocking 1; residuals 2, 3, 4).
- subprocess.rs: sign-off.
- subprocess_posix.rs: sign-off.
- tests/buffer_test.rs: sign-off.
- tests/ip_cache_test.rs: sign-off (residuals 5, 6, 7).
- tests/serializer_tests.rs: sign-off (residual 10).
- tests/subprocess_test.rs: sign-off (residuals 8, 9).
- tests/subprocess_test_program.rs: sign-off.

## Rulebook problems noticed

- Trait-body lines emitted at class end have no single standard tag form (R06 #3; ip_cache.rs uses a different text). Raise to COORD.
- `reference alias` has no §1.1 row (R12 #7, already reported).
