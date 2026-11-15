# RF5j-1 applied (D-133): resume_test.rs, rename_test.rs, handshake_test.rs, torrent.rs (tags only)

Files: crates/libtransmission/src/tests/resume_test.rs, rename_test.rs, handshake_test.rs, crates/libtransmission/src/torrent.rs (two comment lines), ci-logs/cargo-test-p2w5-RF5j-1.log, ci-logs/ci-run-p2w5-RF5j-1.log.
No `//|` or `//@` line changed (`git diff -U0`: 0 such lines). No assertion changed, weakened, removed or reordered (EXPECT/ASSERT macro counts per kind identical to HEAD in all three files). DEVIATIONS.md unchanged: no row appended, rewritten or relocated (no tagged line moved; torrent.352 locators 1020 and 4904 still equal the tag lines).

## Findings

| Finding | Site (pre-edit rs) | Action | Evidence |
|---|---|---|---|
| R5j-1 1 (closing namespace tag) | resume_test.rs 819 | Applied: `// [no-equivalent: namespace flattened]` appended after the last `//|` line, as handshake_test/rename_test. | line-check OK |
| R5j-1 2 (hoisted `unsafe` local, D-130(d)3) | resume_test.rs 305 | Applied: `resume_dir` local removed; `(*self.base.session_).resumeDir()` is an argument inside the one `unsafe` block of `filename`, with one SAFETY line naming both reasons. The `torrent_dir` hoist at 296 stays (inside `EXPECT_TRUE!`, §7). | build OK |
| R5j-1 3 (R4.13 constness) | resume_test.rs 798 | Applied: `let tor: *const tr_torrent` (upstream `auto const* const tor`). Site 311 (`auto* const`) stays `*mut`. | 1 site |
| R5j-1 COORD 1 / D-133(e) | torrent.rs 1020, 4904 | Applied: the tag stays `[deviation: torrent.352]` (the row that introduced the `*_c_` caches, locators 1020 and 4904 already in it); the mixed wording "a translation-error fix (D-093(a)): the row already lists this refresh" is replaced by "the refresh restores upstream behaviour (D-093(a)), its locator is in the torrent.352 row." No row text changed, no new row. | 2 lines |
| R5j-1 COORD 2 (repo-wide closing-namespace tag, file_test.rs:2323) | tests/ | Not applied: outside the three files of this task; left for COORD (grep of `//| } // namespace` in tests/ with -A1). | - |
| R5j-2 1 (R4.18 `i += 1` on `tr_file_index_t`) | rename_test.rs 483, 596, 634, 666, 691, 719, 860, 878 | Applied: `i = i.wrapping_add(1);` (8 sites). | 8 |
| R5j-2 2 (R4.18 `+` on u64) | rename_test.rs 790 | Applied: `(Length[0] as u64).wrapping_add(Length[1] as u64).wrapping_add(Length[2] as u64)` (const fn, still a `const`). | 1 |
| R5j-2 3 (R4.18 `+` on u64) | rename_test.rs 822 | Applied: `tr_torrentFile(tor, 0).have.wrapping_add(PieceSize as u64)`. | 1 |
| R5j-2 4 (`char const*` parameter, adjacent literals) | rename_test.rs 136 (signature), calls 274, 461, 743 | Applied: rule form. `benc_base64: *const c_char`, `tr_base64_decode(unsafe { cstr_to_sv(benc_base64) })` with a SAFETY line; each call passes one literal `c"…".as_ptr()` made of the adjacent upstream literals (R4.15 item 9). No `[deviation: test]` tag needed (rule form). Literal bytes identical (concatenation of the same pieces). | 3 call sites + 1 helper |
| R5j-2 5 / D-133(a) (test-side aliasing of `error`) | rename_test.rs 220-235 | Applied: `let error_p: *mut i32 = &mut error;` handed to `tr_torrentRenamePath`; the wait closure reads `unsafe { *error_p }` and the function returns `unsafe { *error_p }`; the callback SAFETY note states that `user_data` is `error_p` and the test waits for the callback before `error` goes out of scope; the two other SAFETY lines state that the session thread writes through the same pointer and no plain access to `error` is made. | 2 new unsafe, 2 SAFETY |
| R5j-2 6 (R4.10 `if (init; cond)`) | rename_test.rs 172 | Applied: `{ let found = …; if found.is_some() { … } }` (outer `}` after the `//| }`), `found.as_ref().unwrap()` for `found->`. | 2 uses |
| R5j-2 7 (`let mut` per R4.10) | rename_test.rs 267 (ctor), 274 (tor), 800 (tor) | Applied (`let mut`; `unused_mut` is allowed crate-wide). Multifile sites 450/461 were already `let mut`. | 3 |
| R5j-2 C1-C4 | rename_test.rs | Not applied: COORD items, not findings (C1 `let mut test`, C2 inline `unsafe` in macro args across the repo, C3 `pub const MaxWaitMsec`, C4 thin SAFETY at the `set_file_subpath` call). | - |
| R5j-3 F1 (two unsafe blocks, one SAFETY line) | handshake_test.rs 322, 351 | Applied per D-133(c)/§7: the `evutil_socketpair` call is hoisted to `let socketpair_result` and the streamed `cstr_to_sv(tr_strerror(errno))` to `let strerror_msg`, each with its own SAFETY line; `EXPECT_EQ!(0, socketpair_result; shim::B(strerror_msg))`. The other inline `unsafe` blocks in macro arguments (K1: 325, 328, 354, 357, 515, 564, 615, 618, 706, 709, 788, 940, 943) are not findings and are unchanged. | 2 sites |
| R5j-3 F2 / D-133(a) (latent aliasing of `res`) | handshake_test.rs 433 and the 6 tests | Applied: each test takes `let res_p: *mut Option<tr_handshake__Result> = &mut res;`, passes `unsafe { &mut *res_p }` to `startHandshake`, reads in the waitFor closure `unsafe { (*res_p).is_some() }`, and after the wait uses hoisted `has_value` for the ASSERT and `unsafe { (*res_p).take() }.unwrap()` for the R4.10 `let res = …`. No plain access to `res` remains after `res_p` is taken. The `startHandshake` callback SAFETY now says `result__p` is derived from the caller's `res_p`, `res` outlives the handshake (declared before it), and the callback runs on the session thread while the test polls through `res_p` (unsynchronised hand-off as upstream's `std::optional`). The wrong sentence "when no other borrow of res is live" is removed. `startHandshake` keeps its `&mut Option<..>` parameter (R4.13). | 6 tests, 6x(1+1+1+1) unsafe lines with SAFETY |
| R5j-3 F3 (R4.18 `n_read +=`) | handshake_test.rs 673, 761, 835, 894 | Applied: `n_read = n_read.wrapping_add(ret as usize);`. | 4 |
| R5j-3 F4 (`emplace`) | handshake_test.rs 470, 530, 579, 634, 804 | Applied: `if !mediator.torrents.contains_key(&k) { mediator.torrents.insert(k, v); }` (strings-containers.md item 31). | 5 |
| R5j-3 F5 (`copy_n`) | handshake_test.rs 219-220 | Applied: `unsafe { shim::copy_n(&str, str.len(), self.private_key_.as_mut_ptr()) }` with SAFETY (length equals the asserted array length). | 1 |
| R5j-3 F6 (non-const members) | handshake_test.rs 252, 283, 317, 346 | Applied: `&mut self` on `sendToClient`, `sendB64ToClient`, `createIncomingIo`, `createOutgoingIo`. Four callers pass a fixture field by reference while the receiver is `&mut this` (E0502), so the digest argument is a copy: `&{ this.TorrentWeAreSeeding.info_hash }` / `&{ this.UbuntuTorrent.info_hash }` (2 `sendToClient`, 2 `createOutgoingIo` calls). This is a rule consequence (R4.3), not a DEV row (as RF5i-1's `unwrap` consequence). | 4 fns, 4 callers |
| R5j-3 F7 (alias name) | handshake_test.rs 675, 763, 837 | Applied: `tr_handshake__DH::KeySize`. | 3 |
| R5j-3 F8 (public members) | handshake_test.rs 444-446 | Applied: `pub` on `DefaultPeerSockAddr`, `TorrentWeAreSeeding`, `UbuntuTorrent`. | 3 |
| R5j-3 F9 (R4.20) | handshake_test.rs 257 | Applied: `const _: () = assert!(std::mem::size_of::<u8>() == 1);` replaces the `[no-equivalent: static_assert]` tag (`*walk` is a `u8`). | 1 |
| R5j-3 K1-K5 | - | Not applied (COORD items). K1: only the F1 sites were hoisted; K3 gap tag accepted by the reviewer; K5 trailer below. | - |

## Verification

- `target/host/debug/line-check --upstream upstream` on resume_test.rs, rename_test.rs, handshake_test.rs, torrent.rs: `OK (1 sections, 472 lines)`, `OK (1 sections, 497 lines)`, `OK (1 sections, 523 lines)`, `OK (2 sections, 4171 lines)`.
- `cargo fmt --all --check`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: Finished, exit 0.
- `cargo test --workspace` (D-064 lock, `scripts/dev.sh timeout 1500`): 689 passed / 0 failed / 11 ignored (sum of all `test result` lines), log ci-logs/cargo-test-p2w5-RF5j-1.log. The 6 HandshakeTest, 3 RenameTest and the ResumeTest tests ran and passed.
- `python3 -I .../scratchpad/tools/devcheck.py . resume_test rename_test handshake_test torrent`: `checked 84 bad 1`; the one entry is `NOFILE torrents.001 stubs/torrents.rs`, a WITHDRAWN row that devcheck does not parse (the RF5i-1 COORD C-a short-form WITHDRAWN issue), unrelated to these files. 0 mismatches for active rows.
- `scripts/count-unsafe.sh`: per file unsafe = SAFETY in all three test files (handshake_test 56/56, rename_test 44/44, resume_test 24/24); repo totals unchanged by this task (3849/3842 are the pre-existing webseed.rs and other counts that CI accepts).
- `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` (lock released after): `CI PASSED`, log ci-logs/ci-run-p2w5-RF5j-1.log, test totals 689 / 0 / 11 (lib 640 + others).

## DEV rows

None appended, none changed.

## COORD items

- Phase 4 Miri list candidates added by this task's aliasing form: rename_test.rs `torrentRenameAndWait` (`error_p` written by the session thread, read by the test thread) and handshake_test.rs `res_p` in the six tests (callback write vs waitFor read); both are unsynchronised hand-offs mirrored from upstream. DECISIONS.md is COORD-owned, so the list is not edited here.
- R5j-1 COORD 2 and the K1 residual (inline `unsafe` in macro arguments elsewhere in the three files and in other test files).
- devcheck WITHDRAWN short form (as RF5i-1 C-a).
- Attribution: trailer is `Co-Authored-By: Claude <noreply@anthropic.com>` as D-096 and this task require, not the model-specific line of the session reminder.
