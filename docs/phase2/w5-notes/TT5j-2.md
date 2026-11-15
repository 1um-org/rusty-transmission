# TT5j-2 notes (Phase 2 Wave 5, sub-wave 5j, test translator)

Files:
- `crates/libtransmission/parts/resume_test.cc.02.rs.part`: upstream `tests/libtransmission/resume-test.cc` lines 298-472 (the remaining 8 TEST_F, then the closing `} // namespace libtransmission::test`). Part .01 (TT5j-1) holds lines 1-297 and the fixture; this part uses its names exactly and does not edit it.

Verification: 175 `//|` lines (= range length 298-472), 0 `//@` lines. Assembled `cat resume_test.cc.01.rs.part resume_test.cc.02.rs.part` into scratch `TT5j-2/assembled.rs`: `line-check --upstream upstream` prints `OK (1 sections, 472 lines)`. No cargo run. No `lib.rs`, `tests/mod.rs` or module edits.

Part .02 has no `fmt` / `std::string` call in its range, so no DEV rows were appended to DEVIATIONS.md and no `[deviation: ...]` tags are used. No `[gap:` tags, no `[no-equivalent:` tags except the closing namespace line (no tag, as file_test.rs:2323).

## Counts vs upstream (298-472)

| Item | Upstream | Rust part |
|---|---|---|
| TEST_F | 8 | 8 (`ResumeTest_savedFilenamesFullLengthListWithDuplicate`, `..EntryCollidingWithUnlistedFile`, `..UnusableEntry`, `savedDndAndPrioritiesFullLengthLists`, `..ListsWrittenWithoutZeroLengthFiles`, `..ShortListsWithoutZeroLengthFiles`, `..ListsOfUnusableLength`, `savedMtimesListWrittenWithoutZeroLengthFiles`) |
| TEST_F total with part .01 | 13 | 13 (5 + 8) |
| EXPECT_*/ASSERT_* | 4 (3 EXPECT_FALSE, 1 EXPECT_TRUE) | 4 (3 EXPECT_FALSE!, 1 EXPECT_TRUE!) |
| ASSERT_* / EXPECT_EQ / EXPECT_NE | 0 | 0 |
| SCOPED_TRACE | 1 | 1 (`let _trace = SCOPED_TRACE!(shim::B(name));`) |
| `<<` streamed messages | 0 | 0 |
| `unsafe` / `// SAFETY:` | n/a | 11 / 11 |

Gaps (`[gap:`): none. Test deviations (`[deviation: test]`): none. DEV ids used: none (range 050-099 unused by this part). UB ids: none.

## Non-rule forms (no tag)

- `expectSubpaths` / `expectWantedAndPriorities` are associated fns: `ResumeTest::expectSubpaths(unsafe { &*this.torrentInit(...) }, &expected)`. Each call carries a SAFETY line above it (torrentInit returns the torrent it just added; the session keeps it alive until the test ends). Braced lists become `&vec![...]`.
- `createFiles` is `&self`: `this.createFiles(&file_sizes)` returns `Vec<i64>` (the time_t values), `mtimes.back()` is `*mtimes.last().unwrap()`.
- `auto const* const tor = torrentInit(...)` (upstream 465) is `let tor: *mut tr_torrent = this.torrentInit(&file_sizes, map);` (TT5j-1 call form). Each of the four `tor->is_piece_checked(N)` is `let checked = unsafe { &*tor }.is_piece_checked(N);` with its own SAFETY line, then `EXPECT_FALSE!(checked);` / `EXPECT_TRUE!(checked);`. `is_piece_checked` is `&self` only (torrent.rs:737; upstream torrent.h:343 has the const form only), so no overload choice.
- `std::vector<std::string>{ "root/..." }` is `vec![b"root/...".to_vec(), ...]` (`Vec<Vec<u8>>`); `expected[0] = "..."` is `expected[0] = b"...".to_vec();`.
- `list.emplace_back("root/renamed")` is an owned string per upstream variant.h:272-274 (assignment of `std::string_view` copies), so `list.push(tr_variant::new__2(b"root/renamed".to_vec()))` (Val for Vec<u8>, variant.rs:628). `list.emplace_back(int64_t{ 0 })` is `tr_variant::new__2(0i64)` (variant.rs:614).
- `tr_variant::Map{ 1U }` / `{ 3U }` is `tr_variant__Map::new__2(1)` / `(3)` (variant.rs:103). `std::move(list)` into `try_emplace` is `list` (by value; Val for `tr_variant__Vector`, variant.rs:629).
- `tr_variant::unmanaged_string("all"sv)` is `tr_variant::unmanaged_string(sv!("all"))` (variant.rs:538, `&[u8]`).
- `for (auto const& [name, file_sizes] : layouts())` with `SCOPED_TRACE(name)` is `for Layout { name, file_sizes } in layouts().iter()` (name is `&&[u8]`, `shim::B(name)` coerces).
- `for (auto const file_size : file_sizes)` is `for file_size in file_sizes.iter().copied()`. `dnd.push_back(x)` is `push`. `dnd.back() = true;` is `*dnd.last_mut().unwrap() = true;`.
- `std::vector<bool>(n, true)` / `std::vector<tr_priority_t>(n, TR_PRI_NORMAL)` are `vec![true; n]` / `vec![TR_PRI_NORMAL; n]` (`tr_priority_t` is Clone + Copy, transmission.rs:162).
- `for (size_t i = n; i > 0U; --i)` with a `break` is `{ let mut i: usize = n; while i > 0 { ... i = i.wrapping_sub(1); } }` (R4.10, R4.18). The `break` leaves before the decrement, as upstream.
- `file_sizes[i - 1U]` / `expected_wanted[i - 1U]` are `[i.wrapping_sub(1)]` (R4.18).
- `int64_t{ mtimes.back() }` is `tr_variant::new__2(*mtimes.last().unwrap())`.
- `PieceSize` (u32) in a `vec![u64]` is `PieceSize as u64` (R4.18 cast).

## Signatures used (Rust definition file:line)

- `tr_torrent::is_piece_checked(&self, piece: tr_piece_index_t) -> bool` (torrent.rs:737).
- `tr_variant::unmanaged_string(val: &[u8]) -> tr_variant` (variant.rs:538); `tr_variant::new__2<Val>(value: Val)` (variant.rs:471); `tr_variant__Map::new__2(n_reserve: usize)` (variant.rs:103); `try_emplace<Val>(&mut self, key: tr_quark, val: Val)` (variant.rs:319).
- Val impls used: `i64` (variant.rs:614), `Vec<u8>` (628), `tr_variant__Vector` (629), `tr_variant__Map` (630), `tr_variant` (632).
- Quark keys: `TR_KEY_files` (quark.rs:365), `TR_KEY_dnd` (265), `TR_KEY_priority` (837), `TR_KEY_mtimes` (683), `TR_KEY_pieces` (811), `TR_KEY_blocks` (171), `TR_KEY_progress` (853).
- Priorities: `TR_PRI_NORMAL: tr_priority_t` (transmission.rs:157); `TR_PRI_HIGH`, `TR_PRI_LOW` in the same block; `tr_priority_t(pub i8)` (transmission.rs:163).
- `sv!` (shim/strings.rs:9), `shim::B` (shim/strings.rs:21), `SCOPED_TRACE!` (shim/gtest.rs:568), `EXPECT_TRUE!` / `EXPECT_FALSE!` (shim/gtest.rs:322-400), `TEST_F!` (closure form `|this|`).
- Part .01 helpers (names as written there): `layouts()`, `savedFilenames`, `legacySubpaths`, `canonicalSubpaths`, `dndList`, `priorityList`, `torrentInit`, `createFiles`, `expectSubpaths`, `expectWantedAndPriorities`, `ResumeTest` (struct with `pub base: SessionTest`).

## DEV rows

None (no fmt call in 298-472; DEVIATIONS.md untouched by this part).

## Build-fix reconcile points

- `unsafe { &*tor }.is_piece_checked(N)`: the literal `N` takes the type of `tr_piece_index_t`; if that alias is not an integer type the literal needs a cast.
- `let mut map = savedFilenames(...)` then `map.try_emplace(...)`: the `(&mut tr_variant, bool)` result is discarded (as in part .01); a `must_use` warning at most.
- Shadowed `let checked` in the mtimes test is intended (one name per upstream EXPECT line).
- Part .01 names must match exactly: `ResumeTest::expectSubpaths`, `ResumeTest::expectWantedAndPriorities` (associated, no receiver), `this.torrentInit` / `this.createFiles` (`&self`).
