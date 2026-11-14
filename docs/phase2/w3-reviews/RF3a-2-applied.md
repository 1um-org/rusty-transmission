# RF3a-2 applied: review-fix for tr_buffer, ip_cache, subprocess, and sub-wave 3a tests

Scope: `tr_buffer.rs` (R06), `ip_cache.rs` (R12), `subprocess_posix.rs` and `subprocess.rs` (R14), `tests/buffer_test.rs` (R09), `tests/ip_cache_test.rs` (R09), `tests/serializer_tests.rs` (R10), `tests/subprocess_test.rs` and `tests/subprocess_test_program.rs` (R19). Task B (comment-only SAFETY notes) is in `blocklist.rs`, `tr_dht.rs`, `tr_lpd.rs`, `verify.rs`, `watchdir_inotify.rs`. Rulebook: RULEBOOK 1.4 items (3, 4, 17, 22, 28, 36) and the "Not rulebook" A–K instructions.

Findings outside this scope, not applied (not in RF3a-2's files): R06 `watchdir_base.rs`, `watchdir_generic.rs`; R14 `port_forwarding_upnp.rs`; R09 `web_test.rs`.

## R06 (tr_buffer.rs)
- 1 (`starts_with`, `add__2`, `push_back` need `where Self: Sized`) → applied: item 4 (R4.5/R4.6), `where Self: Sized` on the three generic provided methods.
- 2 (`add_address` copies of the union fields) → applied: the field address is taken with `std::ptr::addr_of!` in an `unsafe` block with SAFETY (Not rulebook G); the pointer is the direct translation, so no DEV entry.
- 3 (trait bodies tagged `body emitted in trait ... at class end`) → not applied: no standard tag for trait bodies emitted at class end exists in §1.1 (rulebook gap, reported to COORD).
- 4 (`if let Some(error)` vs `is_some()`) → not applied: the `if let` binds `error` for `set`; the R4.13 row 2 form.
- 5 (`TR_CONSTEXPR20` on the `starts_with` head untagged) → not applied: R4.20 says a use as a specifier is ignored; only the macro definitions are tagged.
- Also: gap tags `[gap: generic contiguous container ...]` at the two generic sites retracted (item 28, item 17), replaced by the `AsRef<[u8]>` mapping.

## R12 (ip_cache.rs)
- 1 (wrong-behaviour: `make_shared_esft(*tr_ip_cache::new(...))` dangles `this_ptr`) → applied: at HEAD `new` no longer moves a box out. It now builds the object with `SharedPtr::from_box(Box::new(...))` (item 3, D-065; `from_box` landed in a7e5648) and sets `weak_this` as `make_shared_esft` did. `this_ptr` is taken from the SharedPtr after the move. DEV `ip_cache.013` CORRECTION.
- 2 (wrong-behaviour: source guard live across whole-struct `&mut` in `unset_addr`) → applied: the global side is `unset_global_addr_fields(&self.global_addr_mutex_, &mut self.global_addr_, type)` (DEV `ip_cache.015`, compile), so `unset_addr` takes the source lock with a safe borrow and no raw pointer. DEV `ip_cache.011` CORRECTION.
- 3 (`settings_bind_addr` must be `&mut self`) → applied: trait, bind_addr caller unchanged (raw mediator pointer), test mocks changed; DEV `ip_cache_test.003` CORRECTION.
- 4 (`fmt::format` untagged) → applied: DEV `ip_cache.014` (replaced-library) with tag above the `bformat!` line.
- 5 (drop order with a Drop body that reads fields) → applied: fields reversed to the C++ destruction order, `// [gap: drop order]` on the struct (R4.7).
- 6 (SAFETY placement, bare `{`) → already conforms at HEAD: the SAFETY line sits directly above the `unsafe` line.
- 7 (non-standard tags on the trait body) → applied in part: tags on the untagged `//|` lines and the standard item 7 text on the body lines. Not applied: line 75 (`pure virtual declaration; see trait ...`, the wording used across the crate; item 7's wording differs, flagged to COORD) and the two `reference alias` tags (no §1.1 row exists; item 22's place-expression form is already in use, DEV `ip_cache.002`/`.005`).
- 8 (UB not logged: lock-order inversion in `unset_addr`) → applied: `UB-ip_cache-001` in UPSTREAM_BUGS.md, anchor above `fn unset_addr`.
- 9 (`is_updating_t` newtype not `pub`) → applied (R4.23).
- 10 (stale gap on `weak_this.clone()`) → applied: tag removed (item 17).
- 11 (arity gap wording) → applied: tag kept, now says it is the shim arity limit.
- 12 (DEV tags 003/006 above the `let` instead of the code) → applied: tags moved directly above the logging call.
- 13 (duplicate `use crate::shim::*;`) → applied: second occurrence removed.

## R14 (subprocess_posix.rs, subprocess.rs)
- subprocess.rs: no findings; unchanged.
- subprocess_posix 1 (`chdir` in the `if` head uncovered) → already conforms at HEAD (SAFETY directly above the `unsafe` line).
- subprocess_posix 2 (`handle_sigchld` should be `unsafe extern "C" fn`) → applied (R6.3).
- Item 36 (not a review finding): the `unsafe` inside `bformat!` arguments at the `strerror` error path is hoisted to a `let` with its own SAFETY line.

## R09 (buffer_test.rs, ip_cache_test.rs)
- buffer_test 1 (`b"Hello!"` must keep the NUL) → applied (item 28, both literals now `b"Hello!\0"`).
- ip_cache_test 1 (stray `}` after `stop()`) → already conforms (BFA fix; DEV `ip_cache_test.001`).
- ip_cache_test 2 (`LocalMockMediator` emitted at its opening line, untagged field lines) → applied for the bindAddr and onResponseIPQuery structs: the struct is emitted after the impl at its class end and the field lines carry the field tag. (The globalSourceIPv4/IPv6 structs have no field lines and were left unchanged.)
- ip_cache_test 3 (`for` loop in setGlobalAddr not in `while` form) → applied (R4.10 / §4 loop form).
- ip_cache_test 4 (`FetchResponse` field `error` for upstream's `primary_ip`) → already conforms: the translation uses `primary_ip`.
- ip_cache_test 5 (local `T&` aliases as copies, untagged) → applied (item 22): the loops use `mediator.address_type`, `mediator.http_code`, `mediator.k_` directly.
- ip_cache_test 6 (cosmetic `&mut response` for `FetchResponse const&`) → applied (`&response`). Also removed a whitespace-only line in the same literal.
- web_test findings: not in RF3a-2's scope (RF3a-1).

## R10 (serializer_tests.rs)
- `std::list` → `VecDeque` (rule-violation, strings-containers.md R4.15): already applied in the working tree (`LinkedList`, no gap tag at the sites). Verified; no further change.

## R19 (subprocess_test.rs, subprocess_test_program.rs)
- 1 (anonymous namespace tags) → applied: the anonymous namespace opening and closing carry `anonymous namespace; items are private`.
- 2 (new helpers `ifstream_open`, `getline` with gap tags) → applied: file streams are replaced-library uses with a DEV entry (`subprocess_test.002`), gap tags removed (RULEBOOK 1.4 item 12, item 13).
- 3 (`getline` clears `line` before the stream check) → applied: the clear follows the not-usable check, as C++ `getline` only erases after the sentry.
- 4 (protected fields need `pub(crate)`) → applied.
- 5 (`#[repr(C)]` on `SubprocessTest`) → applied (R4.2.1).
- 6 (`auto args` non-const → `let mut args`) → applied to the two named sites (R4.10).
- 7 (gap tag on the streamed `char const*` message) → applied: tag removed; the message form stays.
- 8 (`strerror(errno)` gap via `std::io::Error`) → applied at the four sites: `libc::strerror` through `cstr_to_sv`, the unsafe call hoisted to a `let` with SAFETY (R4.24, item 36).
- 9 (SAFETY note "single-threaded here" is false) → applied: the note now says what holds (`setenv` copies the literals; no synchronisation with other test threads, as upstream).
- 10 (`let mut test`, cosmetic) → not applied: `mut` is needed for `waitFor__2(&mut test, ...)`.
- 11 (`' '` literal in the streamed message, cosmetic) → not applied: the bytes printed are identical, no change made.
- subprocess_test_program.rs: sign-off in R19; unchanged.

## Counts (in scope)
- Applied: 29 (R06 2, R12 12 incl. partial 7, R14 1 + item 36 hoist, R09 buffer 1 + ip_cache_test 4, R19 9).
- Not applied: 5 (R06 3, R19 2).
- Already conforming: 5 (R12 6, R14 subprocess_posix 1, R09 ip_cache_test 1 and 4, R10).
- Out-of-scope findings: R06 watchdir_base/watchdir_generic, R14 port_forwarding_upnp, R09 web_test.

## Rulebook problems noticed (for COORD)
- Item 7 wording `[no-equivalent: pure virtual; implemented in <Type>]` differs from the `pure virtual declaration; see trait X below` text used across the crate.
- No standard tag for trait bodies emitted at class end on lines with no Rust (R06 #3).
- No §1.1 row for `reference alias` (R12 #7).

## Correction after COORD check (aa3deb1)
- The first commit broke the line checker: `ip_cache.rs:910` (upstream ip-cache.cc:374), because the `unset_global_addr` wrapper's `//| }` sat between the upstream `//| {` and the helper body's `//|` lines. Fixed by moving the wrapper after the helper's closing `//| }`; the `//|` text is unchanged. `line-check` now prints OK for ip_cache.rs.
- Why the earlier CI check missed it: my report said `scripts/ci.sh` exited 0, but the wrapper recorded the status of its own `echo`, not of `ci.sh`. The log did contain the line-check error (ci-logs/ci-run-p2w3-RF3a-2.log, line-check step). The earlier report was wrong; the CI result is the re-run below.
