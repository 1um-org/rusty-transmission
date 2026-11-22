# RW-01 design review (`tr_strbuf`)

Reviewer: worker 99-4 (opus), COORD 99, 2026-11-21. Subject: `docs/audit/batches/B99/RW-01-design.md` at 35c41ac5 (base d88ae31f). Read-only review: grep and reading only, no cargo, no docker.
Checked against: plan entry `### RW-01` and the RW gate preamble (`docs/audit/PLAN-units-rewrites.md:1-17`), RULEBOOK-OPS (migrations, wide units, D-685, D-695), `crates/libtransmission/src/tr_strbuf.rs` at d88ae31f and its callers, `upstream/libtransmission/tr-strbuf.h`.

## Verdict: ACCEPT WITH CHANGES

The core design is sound: storing the NUL inside the Vec gives `c_str() -> &CStr` with no `unsafe`. The file list is missing 3 files, and one of them is a W3 file. The design also contradicts COORD ruling (1): it removes the test-only methods and changes the signature of `at`. Both must be fixed in the design note before implementation starts. Counts: **2 MUST-FIX, 4 SHOULD-FIX, 9 NOTE**.

## Soundness of the NUL-inside-Vec form (checked; no finding)

- The invariant `buf == content ++ [0]` is structural. `buf` is private, and every value comes from `new()`: `Default`, `mem::take`, `from_parts` and `Clone` all go through it. Each mutator in design:43-57 pops the NUL, edits and pushes it back: `append`, `resize`, `clear`, `assign` and `popdir` (popdir works through `resize`/`assign`). Exactly one trailing NUL stays after each mutation.
- `c_str()` is `CStr::from_bytes_until_nul(&buf)` over initialised, owned bytes, so it needs no unsafe. `impl Default for &CStr` exists, so `unwrap_or_default()` needs no unwrap. Content with an interior NUL (G7, `resize` growth, the `utils.rs:1669` getenv key) yields the same prefix that a C callee reads through today's raw pointer. Today's sv()/size() already include interior NULs, and that does not change.
- `len()` (through Deref), `size()`, `sv()`, `AsRef` and `PartialEq` all work on `&buf[..size]`, which excludes the NUL. `Display` and `HasCStr` work on `sv()` (tr_strbuf.rs:711, :738), unchanged.
- Moved-from state: `mem::take` leaves `new()` behind, so the source is empty, terminated and keeps one 8-byte allocation. That is the same as today's `other.ensure_sz()` (tr_strbuf.rs:102, :121).
- `grow_to`: today the heap switch happens in `ensure_sz -> grow_to(n+1)` (tr_strbuf.rs:638) once `n+1 > N`, with `len <= N && cap <= N`. The new form calls `grow_to(size+len+1)` against `buf.len() = size+1`. I traced `Sb<8>` byte by byte on both forms. Both stay inline through size 7 and both switch at size 8, when a new block is allocated while the old one is still alive. G4 is therefore deterministic on correct code, plain or ASan.
- `popdir`: `parent_is_in_place` becomes `parent.as_ptr() == self.buf.as_ptr()`, with the same in-place `resize` or copy `assign`.
- Writers through `data()` (makemeta.rs:570, torrent.rs:3849, tests/file_test.rs:1689, tests/makemeta_test.rs:97/99) write inside the content. The pointer now covers an initialised NUL inside `len`. Today it covers spare capacity that was written through `MaybeUninit`. This is an improvement.
- Removing `#[repr(C)]` is safe. No `*const/*mut tr_strbuf|tr_pathbuf|tr_urlbuf|tr_sha*_string` and no `size_of::<…strbuf>` exist in `crates/`.

## MUST-FIX

**MF-1. The file list misses 3 files (8 lines), one of them W3.** The grep in §2 followed `tr_pathbuf`/`tr_urlbuf`/`tr_strbuf` tokens but not the aliases `tr_sha1_string`/`tr_sha256_string` (crypto_utils.rs:372, :387). It also did not follow the functions that return strbuf values (`info_hash_string()` torrent.rs:1193 / magnet_metainfo.rs:107, `info_hash2_string()` magnet_metainfo.rs:117, `tr_sha1_to_string`/`tr_sha256_to_string` crypto_utils.rs:932/949). These call sites use the removed `operator_string_view()` and are not in the list:
- `crates/libtransmission/src/resume.rs:513` (**W3**): `t.info_hash_string().operator_string_view()` -> `.sv()`
- `crates/libtransmission/src/tests/crypto_test.rs:212, 218, 224, 334, 379`: `tr_sha*_to_string(..).operator_string_view()`
- `crates/libtransmission/src/tests/a44_ub_regress.rs:63, 68`: same

Fix:
- Add the rows.
- W3 becomes **7 files / 33 lines**: design:144, the W3 column, and the C4 file list in design:227 change accordingly.
- Add a rebase-list row: `crates/libtransmission/src/resume.rs | 513 | sv | t.info_hash_string().operator_string_view()`.
- Totals become 59 code files / 411 call-site lines. Update DECISIONS D-10520 (DECISIONS.md:997), which repeats "56 … W3 6 files 32 lines".
- State the grep method: alias types plus strbuf-returning functions and fields. The fields are `FoundFile::filename()` torrent_files.rs:249, `file_subpath` torrent_metainfo.rs:713, `tr_lock_file::filename_` lock_file.rs:123 and `info_hash*_str_` magnet_metainfo.rs:153-154.

I re-checked the other W3 files: peer_mgr.rs, peer_msgs.rs, web.rs, cache.rs, torrent_ctor.rs (only `.empty()` at :925, which is kept), rpcimpl.rs (:1380, :1624 already listed; :781 `.sv()` is kept), and tests rw18_regress, cache_test, cache_session_thread_test, c37_regress, bug38c_regress, rw10_webseed_golden and bug72_regress. They have no other strbuf call lines. `bug91_regress.rs` does not exist at d88ae31f. webseed.rs:818-825 (UNS-03 seam) uses only `new()`/`sv()`, which are kept.

**MF-2. Reconcile the design with COORD ruling (1): test-only methods stay.** The design removes them (design:67, §4.3 design:192, open question design:274). It also gives `at` a new signature, from today's `at(&mut self, pos) -> &mut Char` (tr_strbuf.rs:189) to `at(&self, pos) -> u8` (design:50), and adds `at_mut`. Grep at d88ae31f finds no production caller of `begin`, `end`, `begin__2`, `end__2`, `at`, `at__2`, `operator_index`, `operator_index__2`, `starts_with{,__2,__3}`, `ends_with{,__2,__3}` or `new_move` on a strbuf. Their only callers are in tests/strbuf_test.rs.

Fix:
- Keep these methods with their current names and signatures, re-implemented over the new `buf`, so that the existing upstream-translated test lines stay byte-identical. That covers strbuf_test.rs:182, 195, 214-237, 274-346, 356-363, 371, 374-377, 384.
- Drop the new `at`/`at_mut` pair (the old `at` is the mutable accessor and `at__2` the const one), or give the new pair names that do not collide.
- `operator_move_assign` becomes test-only after C3 converts torrent_metainfo.rs:923/997/1000. I recommend keeping it as well, which leaves strbuf_test.rs:81, 133, 138, 392 unchanged; COORD decides.
- Consequences the design must state:
  - §4.3 shrinks to the lines that really change. Those are the removed non-test-only APIs (`new__2`, `append__2`, `operator_assign`), the `c_str` lines 263/388/396 and the `tr_strbuf::<u8, 10>` spelling at :151.
  - DEV tr_strbuf.001-.004, .007 and .008 are not WITHDRAWN. Their anchors stay (devcheck c-anchor, tools/devcheck/devcheck.py:100-108).
  - Mutation M15 targets the kept accessors (`at`, `at__2`, `operator_index`, `operator_index__2`).
  - The inherent `starts_with(&u8)`/`ends_with(&u8)` shadow `[u8]::starts_with/ends_with` reached through `Deref`. A future `buf.starts_with(b"x")` then fails to compile; that is a compile error, not a silent change, and the `Deref` doc comment should say so.

## SHOULD-FIX

**SF-1. Golden and mutation gaps.** Name and add these tests:
- **G6b `rw01_strbuf_part_and_append_strbuf`**: a strbuf used as a part, `from_parts(&[&other, b".added"])`, the daemon.rs:360 pattern, and `append(&other)`. This is the `Deref`/`AsRef` coercion path that the new `Clone` (`from_parts(&[self])`) also relies on. Through the adapter it runs on the old API too. Add **M18** "`Deref` (or `AsRef`) over `&buf`, NUL included", killed by G6b and G8.
- **G9 `rw01_hascstr_matches_sv`**: `shim::HasCStr::c_str(&b).to_bytes() == b.sv()` and `b.len() == b.size()` (old API: `b.sv().len()` in the adapter). The generic callers file.rs:283, 320, 381, 404 and 631 use HasCStr. Add **M19** "`AsRef` includes the NUL", killed by G9.
- **`rw01_overwritten_terminator_cstr_empty`**: a new-code-only test added in C2 that pins B1/DEV .023. On the old code this would read past the buffer, so it cannot be a C1 golden. Write a non-zero byte through `at(size())` and assert `c_str() == c""` with `sv()` unchanged. Add **M20** "`from_bytes_until_nul(..).unwrap()`" (panics), killed by this test. Today no test pins the new deviation row.

**SF-2. Missing behaviour-difference rows.** None of these changes a test result, but they belong in §3:
- (a) `c_str()` cost goes from O(1) to an O(n) `memchr` per call, n ≤ 4096. The hot-ish callers are open_files.rs:447, :454, :498, :504 (per file open) and the URL builders. This is negligible next to the syscall; state it as "none".
- (b) `clone_from` no longer reuses the destination buffer: the derived default allocates. Grep finds no `.clone_from(` in `crates/`.
- (c) B1 is also reachable through raw writes via `data()`. Today's writers (native_separators, mkstemp templates) never write the NUL slot. Extend the B1 text.
- (d) The `Debug` row (design:155) also shows in the derived `Debug` of `tr_magnet_metainfo` (magnet_metainfo.rs:147), `tr_torrent_files__FoundFile` (torrent_files.rs:288) and `tr_lock_file` (lock_file.rs:121). No golden or test prints these with `{:?}` (grep), so "none" holds, but name them.

**SF-3. Anchors and stale test comments.** State which `// [deviation: tr_strbuf.NNN]` anchors remain in the rewritten module, so devcheck passes. Every active DEV row needs one; .019 must survive in `grow_to`, .016 in `popdir` and .018 in `Display`. Keep the two `[upstream-bug: UB-tr_strbuf-001/002]` anchors that UPSTREAM_BUGS.md:33/:137 point at. WITHDRAWN strbuf_test.003 removes the anchor at strbuf_test.rs:261. That is a changed test line and must be listed. The Rust-only phase-6 test comments at strbuf_test.rs:351-352 and :367-368 describe "spare capacity" and "an empty Vec with no capacity", which is false after RW-01. Either list them as changed lines or leave them and add a CORRECTION row.

**SF-4. Fix §1.1 completeness.** The §1.1 table claims every strbuf call line holding `unsafe`. tests/file_test.rs:1689 (`unsafe { cstr_to_sv(native_separators(buf.data() ..)) }`) is a strbuf `data()` line with `unsafe` and is missing. It is unchanged by RW-01, so the unsafe delta is unaffected; add it as "unchanged" so the table is complete.

## NOTE

- N-1. COORD rulings (2), (3), (4) and (5): agree. On (2): there is no unsafe, a missed re-termination is a logic error instead of UB, and the plan-text deviation is recorded in D-10520. On (3): KISS; `append_all(&[&[u8]])` covers the variadic form, because rustc coerces array-literal elements to the expected slice element type (deref and unsize coercion of `&tr_strbuf`, `&Vec<u8>` and `&[u8; K]` to `&[u8]`). On (4): C1 (goldens on the old API) must stay its own building commit before the squashed code commit, and the rebase list must carry the resume.rs:513 row from MF-1. On (5): no conflict beyond the three shim/iter.rs lines (:60, :62, :141).
- N-2. Unsafe delta verified: tr_strbuf.rs has 0 code `unsafe`; strbuf_test.rs:263, :388 and :396 are the only unsafe that depend on the raw `c_str`. There are no production removals: announcer_udp.rs:1808, watchdir_inotify.rs:193 and session.rs:4335 keep theirs. No `cstr_to_sv(..c_str())` or `CStr::from_ptr(..c_str())` remains elsewhere (grep). The C1 adapter's +1/-1 is correct. D-685 is satisfied: nothing is moved into a helper.
- N-3. `size()` is `buf.len() - 1`. It panics in debug, and wraps then panics on the slice in release, only if the invariant is broken. The invariant cannot be broken from outside the module, so no change is needed.
- N-4. M11's kill depends on glibc `realloc` growing the 8-byte chunk in place. This is acknowledged in design:194. If the plain-container run does not kill it, record it as a survivor with the reason; do not drop it.
- N-5. eq rows: `newpath.sv() == name` at torrent.rs:7715, where `name: &Vec<u8>`, has no `PartialEq<&Vec<u8>> for &[u8]`. Write `&name[..]` there. `cargo check` catches it, but the rebase-list rewrite should be right the first time.
- N-6. Temporaries: the `c_str().as_ptr()` lifetimes are unchanged. Temporaries appear only in call arguments (daemon.rs:360, test_fixtures.rs:570). torrent.rs:6037 stores the pointer in `tr_torrent_view` and keeps pointing into the same heap block as today.
- N-7. torrent_metainfo.rs:923, :997 and :1000: `x = std::mem::take(&mut hex)` can simply be `x = hex`, because the local is not used again. Either form is fine.
- N-8. design:21 is right that the 7-tuple is missing (tr_strbuf.rs:692-699 has 0..=6 and 8), and the rewrite closes it.
- N-9. Plan-text deviations beyond NUL placement: `From`, `Extend`, `fmt::Write` and `append_all!` are not built. Add a PLAN status line saying so, so that the RW-01 plan entry is not read as unfinished later.
