# VR5j: verification of RF5j-1 (fe84f9c) against D-133, with evidence

Role verifier (V). Base for the diff: 7cbe067 (the commit before RF5j-1). fe84f9c touches resume_test.rs, rename_test.rs, handshake_test.rs, torrent.rs (comment lines only), RF5j-1-applied.md and two ci-logs; DEVIATIONS.md and serializer_tests.rs are unchanged in it. Evidence under the D-064 lock (scratchpad/cargo.lock), foreground, released after the cargo runs; container test commands under `scripts/dev.sh timeout 1500`. Files edited: this report and ci-logs/*-p2w5-5j-final.log only. No sub-agent. Line numbers are in the fe84f9c tree.

## Verdicts

| Item | Verdict | Wrong-behaviour | Rule-violation | Cosmetic |
|---|---|---|---|---|
| D-133(a) `res` aliasing, handshake_test.rs 501-515 (6 tests: 501, 558, 613, 668, 762, 850) | SIGN-OFF (open item 1) | 0 | 0 | 0 |
| D-133(a) `error` aliasing, rename_test.rs 229-245 | **REJECT**: SAFETY at 223 and 244 is untrue on the timeout path | 1 (latent, failure path only) | 0 | 0 |
| D-133(b) wrapping ops: rename_test.rs 487, 600, 638, 670, 695, 723, 794, 826, 864, 882; handshake_test.rs 700, 794, 874, 933 | SIGN-OFF | 0 | 0 | 0 |
| D-133(c) F1 two sites hoisted (handshake_test.rs 323-326, 355-358) | SIGN-OFF (open item 3) | 0 | 0 | 0 |
| D-133(c) F1 K1 scope: unsafe inside macro arguments still inline, 39 lines (handshake 18, rename 21, resume 0) | **REJECT** (scope of the D-133 K1 ruling, §7 item 36) | 0 | 1 | 0 |
| D-133(c) F4 emplace, 5 sites (handshake_test.rs 477, 543, 598, 659, 841) | SIGN-OFF | 0 | 0 | 0 |
| D-133(c) F5 `shim::copy_n` (handshake_test.rs 219-221) | SIGN-OFF (open item 2) | 0 | 0 | 0 |
| D-133(c) F6 `&mut self` on 4 members (handshake_test.rs 253, 284, 318, 350) and copy-arg callers | SIGN-OFF | 0 | 0 | 0 |
| D-133(c) F7 `tr_handshake__DH::KeySize` (handshake_test.rs 702, 796, 876) | SIGN-OFF | 0 | 0 | 0 |
| D-133(c) F8 `pub` members (handshake_test.rs 451-453) | SIGN-OFF | 0 | 0 | 0 |
| D-133(c) F9 `const _: () = assert!(...)` (handshake_test.rs 258) | SIGN-OFF | 0 | 0 | 0 |
| D-133(d) R5j-1 1 closing-namespace tag (resume_test.rs 818) | SIGN-OFF | 0 | 0 | 0 |
| D-133(d) R5j-1 2 hoisted unsafe local removed (resume_test.rs 304-306) | SIGN-OFF | 0 | 0 | 0 |
| D-133(d) R5j-1 3 `*const tr_torrent` (resume_test.rs 796) | SIGN-OFF | 0 | 0 | 0 |
| D-133(d) R5j-2 4 `char const*` + adjacent literals (rename_test.rs 136; the three calls 278, 465, 747) | SIGN-OFF | 0 | 0 | 0 |
| D-133(d) R5j-2 6 `if (init; cond)` form (rename_test.rs 173-182) | SIGN-OFF | 0 | 0 | 0 |
| D-133(d) R5j-2 7 `let mut` (rename_test.rs 271, 278, 804) | SIGN-OFF | 0 | 0 | 0 |
| D-133(e) torrent.rs cache-refresh tags (1020, 4904) and torrent.352 locators | SIGN-OFF | 0 | 0 | 0 |
| `//|` and `//@` streams unchanged (4 files) | SIGN-OFF | 0 | 0 | 0 |
| No assertion changed, weakened, removed or reordered (EXPECT/ASSERT lines) | SIGN-OFF | 0 | 0 | 0 |
| DEVIATIONS.md unchanged by fe84f9c | SIGN-OFF | 0 | 0 | 0 |

Verdict for RF5j-1: **REJECT**, 1 wrong-behaviour (latent), 1 rule-violation, 0 cosmetic. Sub-wave 5j is not closed until the two rejects are fixed or the COORD rules on the K1 scope (open item 4). The evidence run is green (below): every check passes, and the rejects are not caught by CI because CI counts lines, not SAFETY truth or macro-argument hoisting.

## Item 1: per-item checks

**(a) aliasing, handshake_test.rs (`res`, 6 tests).** Each test declares `let mut res` (501, 558, 613, 668, 762, 850), then `let res_p: *mut Option<...> = &mut res;`. The only uses of `res` after that are through `res_p` as a short place expression: `unsafe { &mut *res_p }` as the argument to `startHandshake` (503, 560, 615, 670, 764, 852), `unsafe { (*res_p).is_some() }` in each waitFor closure (507, 564, 619, 716, 810, 962), `unsafe { (*res_p).is_some() }` for `has_value` (511-513) and `unsafe { (*res_p).take() }` (515, 572, 627, 724, 818, 970). The shadowing `let res = ...` after the take (same lines) is a new binding of the moved value, not a plain read of the old one. `startHandshake` (handshake_test.rs 425-446) keeps its `&mut` parameter and creates `result__p` from it (440). SAFETY at 440 is true: `res` is declared before `handshake`, so it outlives the Box (the Box is dropped first). The callback runs on the session thread, as the note says. SAFETY at 511-514 is true because `ASSERT_TRUE!(has_value)` returns before the `take()` when the value is absent. No plain-path read of `res` overlaps a write: checked by grep of `\bres\b` in the file (only the upstream `//|` lines and the shadowing binding remain). Accepted, with open item 1 on the cross-thread access.

**(a) aliasing, rename_test.rs (`error`).** Lines 229-245. One raw pointer `error_p` (231) is handed to `tr_torrentRenamePath` (232); the callback writes through `user_data` (223-224), which is `error_p`; the wait closure reads `unsafe { *error_p }` (238); the function returns `unsafe { *error_p }` (245). No plain access to `error` exists after line 231 (grep `\berror\b`: lines 229 and 231 only). The aliasing form matches D-070..D-072.

But the SAFETY notes are not true on every path:
- Line 223 says "the test waits for this callback before error goes out of scope". Line 242 is `EXPECT_TRUE!(waitFor__2(&mut test, Self::MaxWaitMsec))`, which does not abort, so the function can return after a timeout with the callback still pending.
- Line 244 says "the callback has finished writing it (the wait returned)". A returned wait is not a finished callback when the wait returned false.
On that path (timeout), line 245 reads a value that may not be written yet, and the callback can later write through `error_p` into the dead stack local `error`. That is a latent use-after-scope, reachable only when the test is already failing. The port mirrors upstream (`[&error]` capture, rename-test.cc), but D-133(a) requires a true SAFETY reason. **Finding RN-1 (wrong-behaviour, latent, failure path).** Fix options for RF5j-2: keep `error` alive past the function (e.g. `Box::leak` or an `Arc<AtomicI32>` cell, which is also the open-item-1 fix), or state the real reason and mark the path as a known upstream hazard in DEVIATIONS-free form (test-only, no DEV row needed if the note is exact).

**(b) wrapping ops.** Rename: 8 `i += 1` sites (487, 600, 638, 670, 695, 723, 864, 882) are `i = i.wrapping_add(1)`; 794 is a three-term `wrapping_add` chain (the `const` form is still const); 826 is `.have.wrapping_add(...)`. Handshake: 4 `n_read +=` sites (700, 794, 874, 933) are `wrapping_add`. A grep for ` + `, ` - `, `+=`, `-=`, `++`, `--` (outside `//|` lines) in the three files finds no other unsigned arithmetic (the remaining hits are string literals, `usize` consts, pointer `add`, and `len.wrapping_sub` already present). Accepted.

**(c) F1, handshake_test.rs 323-326 and 355-358.** The two `unsafe` blocks are hoisted to separate `let` lines with their own SAFETY lines (322, 324; 354, 356). The SAFETY reasons are true. Note (not a finding): the streamed message is now computed eagerly; upstream's `<<` is evaluated only on failure. `tr_strerror` (utils.rs:874) calls `libc::strerror` with no side effect; the outcome of every EXPECT is unchanged. The "read at once" wording at 324 and 356 is loose (the `&[u8]` lives to the EXPECT on the next line, with no intervening call); cosmetic.

**(c) F1 K1 scope: REJECT.** D-133(c) states the F1 rule as "an `unsafe` inside macro arguments is hoisted to a `let` line with its own SAFETY line", and its K1 clause says "both rules stand". RULEBOOK §7 and the item 36 text (docs/rulebook/ffi-unsafe.md:74) say the same. RF5j-1 hoisted the two F1 sites only and left the others inline (RF5j-1 table row R5j-3 F1: "the other inline unsafe blocks in macro arguments (K1 ...) are not findings and are unchanged"). That reading is not what D-133 states. Counting `unsafe` tokens inside the argument span of any EXPECT_*/ASSERT_* macro (TEST_F bodies excluded) on the current tree:
- handshake_test.rs: 18 lines: 329, 332, 361, 364, 528, 583, 640, 643, 698, 737, 740, 792, 825, 872, 928, 935, 983, 986.
- rename_test.rs: 21 lines: 147, 207, 285, 474, 477, 485, 547, 554, 577, 584, 596, 649, 656, 668, 807, 810, 813, 816, 819, 822, 862.
- resume_test.rs: 0 lines (RF5j-1 hoisted all its sites: `let set`, `let saved`, `let checked`).
So the same two files that RF5j-1 touched keep 39 macro-argument `unsafe` lines, while resume_test.rs follows the rule. **Finding HS-1 (rule-violation).** Either RF5j-2 hoists these 39 lines (with the `let` + SAFETY form, closure-body lines inside `ASSERT_TRUE!(waitFor__2(...))` hoisted inside the closure), or COORD rules that D-133(c) applies to the F1 sites only. The 15 other test files with the same pattern (K1) are a repo-wide COORD item and are not part of this rejection.

**(c) F4.** Five `insert` sites (477, 543, 598, 659, 841) are now `if !mediator.torrents.contains_key(&k) { mediator.torrents.insert(k, v); }`, the strings-containers.md:148-150 form. Accepted.

**(c) F5.** `unsafe { shim::copy_n(&str, str.len(), self.private_key_.as_mut_ptr()) };` (221) with a SAFETY line (220). The SAFETY reason depends on TR_ASSERT (line 219's assert), which is active only under `cfg(debug_assertions)` (tr_assert.rs:33 vs :50). Under release the length equality is not enforced; the claim is true for test builds (open item 2). Accepted.

**(c) F6.** `&mut self` on sendToClient (253), sendB64ToClient (284), createIncomingIo (318), createOutgoingIo (350). Callers pass `&{ this.X.info_hash }` (copy of a 20-byte digest, same value) where a borrow of a fixture field would overlap `&mut this` (E0502). Value-equal; accepted as the R4.3 consequence.

**(c) F7, F8, F9.** `tr_handshake__DH::KeySize` at 702, 796, 876 (no `tr_handshake::DH` left in the Rust); `pub` on DefaultPeerSockAddr, TorrentWeAreSeeding, UbuntuTorrent (451-453); `const _: () = assert!(std::mem::size_of::<u8>() == 1);` (258) for the `static_assert(sizeof(*walk) == 1)`. Accepted.

**(d) R5j-1.** Closing namespace tag `// [no-equivalent: namespace flattened]` directly after `//| } // namespace libtransmission::test` (resume_test.rs 818, after the marker line). The `resume_dir` hoist is gone: `filename` at 305-306 is one `unsafe` block with one SAFETY line covering both derefs. `let tor: *const tr_torrent` (796) matches the upstream `auto const* const tor` (resume-test.cc savedMtimes). Accepted.

**(d) R5j-2 4.** `createTorrentFromBase64Metainfo(ctor, benc_base64: *const c_char)` (136) decodes via `cstr_to_sv` (139-140, SAFETY true: the caller passes a `'static` C literal). The three calls (278, 465, 747) pass `c"…".as_ptr()`. Checked by script: the concatenation of the upstream `sv!` pieces of 7cbe067 equals the `c"…"` literal byte for byte in all three calls (4, 8, 8 pieces). The rule form is strings-containers.md:15 (`char const*` → `*const c_char`, literal `c"x".as_ptr()`). Accepted.

**(d) R5j-2 6.** `{ let found = unsafe { (*tor).find_file(file_index) }; if found.is_some() {` (173) with the closing `} }` at 182 and `found.as_ref().unwrap()` at the two uses (176, 181). Matches the R4.10 if-init form. Accepted.

**(d) R5j-2 7.** `let mut ctor` (271) and `let mut tor` (278, 804). Accepted.

**(e) torrent.rs.** Tags at 1020 (before `if let Some(slot) = self.file_subpath_c_…`) and 4904 (before `self.comment_c_ = …`) carry `[deviation: torrent.352]` with the text "the refresh restores upstream behaviour (D-093(a)), its locator is in the torrent.352 row". DEVIATIONS.md torrent.352 (line 996) lists 1020 and 4904 among its locators. D-133(e) prescribes exactly this combination (restore upstream behaviour, keep the deviation tag of the row that introduced the caches), so the wording is the D-133 form. The DEV row is not changed. Accepted.

**Other checks.**
- `//|`/`//@` streams: `git diff -U0 7cbe067 fe84f9c` shows 0 changed marker lines. Marker-line counts before and after: handshake_test.rs 524/524, rename_test.rs 498/498, resume_test.rs 473/473, torrent.rs 4173/4173 (identical sequences).
- Assertions: EXPECT/ASSERT/SCOPED_TRACE line counts equal before and after in all files (resume 18/18, torrent 0/0; handshake 51/51; rename 118/118). The changed assertion lines are receiver or operand rewrites only: `found.filename()` → `found.as_ref().unwrap().filename()`; `have + PieceSize` → `have.wrapping_add(...)`; the handshake `ASSERT_TRUE!(res.is_some())` → `ASSERT_TRUE!(has_value)` where `has_value = (*res_p).is_some()` is read at the same point; the handshake socketpair EXPECT split into a `let` (see above). No assertion weakened, removed or reordered.
- DEVIATIONS.md: `git diff --stat 7cbe067 fe84f9c -- DEVIATIONS.md` empty. serializer_tests.rs: empty.

## Item 2: evidence

All logs are in ci-logs/ with the `-p2w5-5j-final` suffix.

| Step | Command | Result | Log |
|---|---|---|---|
| fmt | `scripts/dev.sh timeout 1500 cargo fmt --all --check` | rc=0 | fmt-p2w5-5j-final.log |
| build | `scripts/dev.sh timeout 1500 cargo build --workspace --all-targets` | rc=0, Finished | build-p2w5-5j-final.log |
| clippy | `scripts/dev.sh timeout 1500 cargo clippy --workspace --all-targets -- -D warnings` | rc=0, Finished | clippy-p2w5-5j-final.log |
| cargo test | `scripts/dev.sh timeout 1500 cargo test --workspace` | rc=0; **689 passed / 0 failed / 11 ignored** (sum of the `test result` lines) | cargo-test-p2w5-5j-final.log |
| line-check | `target/host/debug/line-check --upstream upstream` over the **147** translated .rs files (grep rule of ci-inner.sh [e]) | 147 OK, 0 non-OK; self-test good.rs rc 0, altered.rs rc 1 | line-check-p2w5-5j-final.log |
| pass-compare | `tools/pass-compare/pass_compare.py --cargo-log ci-logs/cargo-test-p2w5-5j-final.log --upstream upstream` over **50** translated test .cc | **TOTAL 513 expected / 512 passed / 0 failed / 1 missing / 9 extra**; the missing case is `TorrentsPieceSpanTest_exposesFilePieceSpan` (D-110) | pass-compare-p2w5-5j-final.log |
| count-unsafe | `scripts/count-unsafe.sh .` | **MISSING 0**; unsafe 3849 / SAFETY 3842; per file: handshake_test.rs 56/56, rename_test.rs 44/44, resume_test.rs 24/24, torrent.rs 318/318 | count-unsafe-p2w5-5j-final.log |
| count-stubs | `scripts/count-stubs.sh .` | 0 stub files, 0 forward-stub items | count-stubs-p2w5-5j-final.log |
| devcheck | `python3 -I .../scratchpad/tools/devcheck.py . resume_test rename_test handshake_test torrent resume` | checked 93, bad 1 = `torrents.001` (WITHDRAWN row, short form not parsed; expected, as RF5i-1 C-a / RF5j-1) | devcheck-p2w5-5j-final.log |

Notes on the evidence:
- The 3 test files ran: HandshakeTest 6/6, RenameTest 3/3, ResumeTest 13/13 (22 `ok` lines in the cargo log).
- The SAFETY total differs from the 5i log (3725/3718); RF5j-1 reports the same 3849/3842 figure for this tree, and this run reproduces it. The surplus of 7 unsafe over SAFETY lines is the pre-existing offset (webseed.rs 92/91, rpcimpl.rs 117/118, web_utils.rs 27/27); it is not a MISSING line.
- The host has no `timeout` binary; only container commands use it. Host-side line-check and devcheck run without it.
- pass-compare per file: handshake-test.cc 6/6, rename-test.cc 3/3, resume-test.cc 13/13, torrents-test.cc 4/5 (the one missing case, D-110).

## Open items

1. **Cross-thread hand-off (handshake_test.rs 501-515 in six tests; rename_test.rs 231-245).** The handshake callback (session thread) writes the `Option`/`i32` while the test thread polls it through the raw pointer with no synchronisation. The SAFETY notes say so honestly (440, 506, 511). Pointer discipline (D-133(a)) does not make this a data race-free access; under the Rust memory model it is a race. Miri (Phase 4 list) cannot cover the session thread in CI. For COORD: an `AtomicBool`/`AtomicI32` or a `Mutex` cell is the fix, or accept the mirror of upstream's `std::optional` / `int error`. Not a finding under D-133 as written; it does interact with RN-1.
2. **copy_n SAFETY depends on a debug-only assert** (handshake_test.rs 219-221). The length equality is asserted only under `cfg(debug_assertions)` (tr_assert.rs:33 vs :50). Test builds are debug; the note is true for them. Cosmetic.
3. **Eager error message and loose wording** (handshake_test.rs 324-326, 356-358). The streamed `tr_strerror(errno)` is evaluated on every call, not only on failure; no outcome changes. The "read at once" wording is loose. Cosmetic.
4. **K1 scope** (see HS-1). Repo-wide, 15 other test files carry the same macro-argument `unsafe` pattern (rename-test C2 cites announce_list_test 25, web_utils_test 53, variant_test 18). COORD must say whether D-133(c) covers the whole repo (a sweep) or the 5j files only. This verdict assumes the D-133 text as written.
5. **handshake drop semantics.** `Drop for tr_handshake` (handshake.rs:174-179) does not detach io callbacks. The test-side SAFETY at 440 ("res outlives the handshake") is true; whether a late `on_done` can reach `result__p` after the test's Box is dropped is a handshake.rs question, not covered here.
6. **devcheck WITHDRAWN short form** (torrents.001). Unchanged from RF5i-1 C-a.
7. **Trailer.** This report's commit uses `Co-Authored-By: Claude <noreply@anthropic.com>` only, as the task requires (D-096). The session attribution reminder asks for a model-specific line; the task's explicit instruction governs.

## Summary

RF5j-1 applies D-133 (a)-(e) largely as ruled: the raw-pointer form is in all six handshake tests and in rename_test; wrapping ops, F4-F9, R5j-1 1-3, R5j-2 4/6/7 and the torrent.rs tags are in place and checked; no `//|`/`//@` line changed; no assertion changed; DEVIATIONS.md unchanged. Two items are rejected: RN-1 (rename_test.rs 223 and 244: the SAFETY reason is untrue on the timeout path, a latent use-after-scope on a failing test) and HS-1 (39 macro-argument `unsafe` lines in handshake_test.rs and rename_test.rs stay inline, against the D-133 K1 ruling and RULEBOOK §7 item 36). Evidence: fmt, build and clippy clean; cargo test 689/0/11; line-check 147/147 OK; pass-compare 512/513 (1 missing per D-110); unsafe MISSING 0 (3849 unsafe / 3842 SAFETY); stubs 0/0; devcheck 1 expected withdrawn-row mismatch.
