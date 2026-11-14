# VR4: verification of RFD (commit 1ca0a7a, final review-fix for VR1/VR2/VR3)

Verifier VR4 (role R, verification) at HEAD 1ca0a7a. Scope: the findings in VR1.md, VR2.md, VR3.md and the RFD-applied.md record, checked against upstream (`upstream/libtransmission/`, `upstream/tests/libtransmission/`), RULEBOOK.md core 1.3 (item 16 as amended), DECISIONS.md D-058 and bugs-deviations.md. Cargo not run. Nothing edited except this file.

## Checks run

- `git show 1ca0a7a | grep '^[-+] *//|'`: empty. No `//|` line was added, removed or changed in the commit.
- `target/host/debug/line-check --upstream upstream <touched .rs files>`: `OK` for all eight translated files. The shim file has no `//@` section, as expected.
- `scripts/count-unsafe.sh <repo>`: exit 0, no `MISSING` line (855 `unsafe`, 842 `SAFETY:` lines, repo-wide).
- Every `+` line in the commit that contains `unsafe` (net.rs 2170, 2289, 2312; torrent_files.rs 1021) has a `// SAFETY:` line directly above it. The 8 SAFETY lines added to announce_list_test.rs sit directly above their `unsafe` lines.
- `shim::copy_n`, `shim::transform`, `shim::slice_from_raw_parts` are `pub unsafe fn` (shim/iter.rs:61, 84; shim/slice.rs:20), so the new `unsafe` blocks are required. `*mut T` implements `OutputIt<T>` (shim/iter.rs:26), `BackInserter<tr_strbuf<u8,N>>` implements `OutputIt<u8>` (iter.rs:50). `tr_pathbuf::new()` exists (tr_strbuf.rs:49).

## shim AsyncFuture and the makemeta site

- Upstream `makemeta.h:42-52`: `make_checksums()` returns `std::async(std::launch::async, [this]{ ... })`. The `//|` lines are unchanged and the translation keeps the same shape.
- `shim::async_launch` spawns the task at once (as `std::launch::async` does). `AsyncFuture::get(mut self)` takes the handle, joins it and returns the value (a task panic is rethrown by `unwrap`, the closest equivalent of C++ rethrow). `Drop` joins an unjoined handle and discards a task panic, as a C++ future destructor does not rethrow. After `get`, `handle` is `None`, so `Drop` does not join twice. No unsafe code in conc.rs. `Send`/`'static` bounds are satisfied by `tr_error` (`Vec<u8>` and `i32`) and by the `AssertSend` capture.
- Drop order at a caller is the same as in C++: a future declared after the builder is dropped first and joins before the builder goes away. VR2's latent use-after-free is closed.
- Verdict: sound and matches D-058. The shim has no `wait()`/`valid()`. D-058 says to add them only where used; makemeta does not use them. `create.rs` (not yet translated) will need `is_finished()` for `wait_for`, as VR2 noted.

## Per-finding status (VR1, VR2, VR3, RFD-applied)

| Source | Finding | Status | VR4 judgement |
|---|---|---|---|
| VR1 #1 | torrent_files.rs std::transform index loop | applied | Correct. In-place `std::transform` becomes `shim::transform` into a fresh buffer, then `in_upper = upper`. Same bytes. The SAFETY note is partly stale (finding F-1). |
| VR1 #2 | net.rs:1166-1171 net.023 tag | applied | Correct. DEV net.023 exists (DEVIATIONS.md:315). The tag sits above the hasher line. |
| VR1 #3 | net.rs from_compact `copy_n` | applied | Correct. Matches the `//|` lines (`std::copy_n(compact, PortLen, ...)`) and RULEBOOK 1.3 item 2. Each SAFETY note states the actual bound. |
| VR2 latent | makemeta std::async drop semantics | applied per D-058 | Correct (see above). |
| VR2 | announce_list.rs:550 `wrapping_add` | applied | Correct (R4.18.3). |
| VR2 | api_compat.rs:1566 `0usize.wrapping_add(1)` | applied | Correct (R4.18.3). |
| VR2 | DEVIATIONS announce_list.001 / makemeta.001 `<line>` stale | not applied: `<line>` is informational | Accepted. bugs-deviations.md:42 says `<line>` is informational and the anchor is the tag. |
| VR3 #1 | announce_list_test 8 `unsafe` without SAFETY | applied | Correct. 26 unsafe lines, all covered. Wording slightly off (F-4). |
| VR3 #2 | remove_test.rs:353 tr_strbuf cast, no DEV/tag | applied as DEV remove_test.001 (category `test`) | Accepted as a recorded non-direct translation (§8). RB-3 (no rule row, no glue) is still open. Category wording: see F-3. |
| VR3 #3 | json_test.rs:58, 88 dropped base-class calls | applied (tag changed to `[gap]`) | Accepted with a cosmetic note (F-2). |
| VR3 #4 | json_test.rs:101 `std_locale` vs `shim::locale` | not applied (open naming question RB-2) | Accepted. `std_locale` is the shim's shared export (shim/mod.rs:42). |
| VR3 item 18 | torrent_metainfo enumerator consts | not in this commit | Out of scope here. |
| RFD tooling | ci-inner.sh step [f] | applied | Correct. `set -euo pipefail` is kept; `|| rc=$?` and `grep -q '^MISSING'` are correct. |

## Verdicts (files the commit touched)

| File | Verdict | Findings |
|---|---|---|
| `crates/libtransmission/src/announce_list.rs` | sign-off | 0 |
| `crates/libtransmission/src/api_compat.rs` | sign-off | 0 |
| `crates/libtransmission/src/makemeta.rs` | sign-off | 0 |
| `crates/libtransmission/src/net.rs` | sign-off | 0 |
| `crates/libtransmission/src/torrent_files.rs` | sign-off | 1 cosmetic (F-1) |
| `crates/libtransmission/src/shim/conc.rs` | sign-off (shim, not translated code) | 0 |
| `crates/libtransmission/src/shim/mod.rs` | sign-off | 0 |
| `crates/libtransmission/src/tests/announce_list_test.rs` | sign-off | 1 cosmetic (F-4) |
| `crates/libtransmission/src/tests/json_test.rs` | sign-off | 1 cosmetic (F-2) |
| `crates/libtransmission/src/tests/remove_test.rs` | sign-off | 1 cosmetic (F-3) |
| `DEVIATIONS.md` | sign-off | 0 (remove_test.001 well-formed; line 354 is the tagged Rust line) |
| `RULEBOOK.md`, `docs/rulebook/history.md`, `docs/rulebook/shim.md`, `docs/rulebook/strings-containers.md` | sign-off | 0 (item 16 amendment matches D-058 and the shim) |
| `scripts/ci-inner.sh` | sign-off | 0 |
| `docs/phase2/w2-reviews/RFD-applied.md` | sign-off (record) | 0 (the record matches the diff) |
| `ci-logs/*` | not reviewed (logs) | n/a |

## Findings

Severity: wrong-behaviour / rule-violation / cosmetic. No finding in this commit is a wrong-behaviour or a rule-violation.

- F-1 `crates/libtransmission/src/torrent_files.rs:1020-1021` — §7 (SAFETY states why) — the note "toupper is a pure libc function that takes a plain int" justifies the `libc::toupper` call in the closure, but not the `unsafe` on `shim::transform` (the `OutputIt::put` contract). Suggested wording: the note should cover both, for example "shim::transform writes into a fresh local buffer through its back-inserter, and toupper is a pure libc function taking a plain int." — cosmetic
- F-2 `crates/libtransmission/src/tests/json_test.rs:58, 88` — §1.1 (tag form) — the original lines `::testing::TestWithParam<char const*>::SetUp();` and `::TearDown();` have no Rust, so §1.1 gives `// [no-equivalent: <reason>]`. The RFD changed them to `[gap: …]`, which implies missing translated code. Behaviour is unchanged (gtest's base SetUp/TearDown are empty). Either tag is defensible, but the §1.1 form for a no-op with no Rust is `no-equivalent`. — cosmetic
- F-3 `crates/libtransmission/src/tests/remove_test.rs:354` / `DEVIATIONS.md:324` — §8 (category) — DEV remove_test.001 is category `test`. The same cast in strbuf_test.001 and strbuf_test.002 (DEVIATIONS.md:227-228) is category `compile`. Use one category for one construct. — cosmetic
- F-4 `crates/libtransmission/src/tests/announce_list_test.rs:72, 74, 120, 122, 124, 132, 134, 136` — §7 (SAFETY states why) — the notes say the parsed host/authority points into "the announce URL owned by the tracker". `announce_list.h:29` shows that `announce` is a `tr_interned_string`; the bytes belong to the interned string, not to the tracker. The validity claim (alive for this assertion) still holds. Suggested wording: "points into the interned announce string that the tracker holds, which is alive for this assertion." — cosmetic

## Remaining findings outside this commit (pre-existing, for the orchestrator)

- `crates/libtransmission/src/tests/copy_test.rs:50, 63` and `crates/libtransmission/src/tests/test_fixtures.rs:832` — §8 — the same `tr_pathbuf` `*const u8` cast for a `char const*` argument has no `[deviation: …]` tag and no DEV entry. DEV remove_test.001 covers one site only. Either tag each site or add one DEV entry that names all of them. Not introduced by 1ca0a7a; not in its file set. — rule-violation (pre-existing)
- RB-3 (open, not a finding): no rule row covers a `tr_strbuf` argument with a C-string pointer; a `*const c_char` glue impl would collide with `*const u8` where c_char is u8 (arm64). The DEV entry is the honest record until a row or glue note exists.
- RB-2 (open): R4.15 `shim::locale` vs the shim's `std_locale` (VR3 #4).
- Latent checker weakness (no current instance, not a finding): `scripts/count-unsafe.sh` walks upward through every line starting with `//`, including `//|` marker lines, so a `// SAFETY:` note separated from its `unsafe` by `//|` lines would pass. A scan of the current tree found none. The rule requires the note "directly above"; the script should stop at `//|` lines.

## Commit

Only this file: `git commit -m "P2W2 VR4: verification of RFD (1ca0a7a) ..." -- docs/phase2/w2-reviews/VR4.md`.
