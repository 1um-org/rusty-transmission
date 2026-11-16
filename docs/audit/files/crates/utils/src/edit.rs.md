# crates/utils/src/edit.rs
lines: 833 | unsafe: 3

## BUG?
- crates/utils/src/edit.rs:403,418 — with an empty `oldval` (`-r "" new` on a torrent with an announce URL, which makes `tr_strv_contains` true at L473), `find` returns 0 so `str` never shrinks and `ret` grows without bound; upstream `edit.cc:178-186` has the same loop, so this is a faithful but unguarded hang/OOM.
- crates/utils/src/edit.rs:564,590,602 — latent lifetime hazard: `announce` is a view obtained from `metainfo` (L564) that is still read at L602 after `dict_add_list` mutates `metainfo` (L590); the view is unbound from the `&mut` borrow, so this is sound only because the `announce` string is a heap `Vec<u8>` and its key is not overwritten.
- crates/utils/src/edit.rs:85-91,62-68 — `optarg_sv` returns `&'static [u8]` into argv owned by `main`'s `args` (L829), sound only because `tr_main` finishes before `process::exit`; same pattern as create.rs:180.
- crates/utils/src/edit.rs:783,802 — intentional divergence from upstream `changed = addURL(...)` / `changed = setSource(...)` (edit.cc ~779, ~798); the `|=` is the documented UB-edit-301 fix, so no action.
- crates/utils/src/edit.rs:368 — intentional divergence from upstream reading the erased announce-list entry (UB-edit-300); the re-lookup matches the documented fix, so no action.

## UNSAFE
- crates/utils/src/edit.rs:90 — removable-with-refactor (convert the raw optarg once in a typed `getopt` wrapper that returns `Option<&CStr>`, so `optarg_sv` needs no unsafe) — dereferences the raw optarg pointer via `shim::cstr_to_sv`.
- crates/utils/src/edit.rs:97 — FFI-required — calls the C `tr_getopt` with the C option table, Usage string, and argv pointer.
- crates/utils/src/edit.rs:105 — removable-with-refactor (have the tr_variant list/dict accessors at libtransmission variant.rs (`tr_variantListChild`, `tr_variantDictFindList`, `tr_variantDictAddList`, `tr_variantListAddList`) return `Option<&mut tr_variant>` instead of `*mut tr_variant`) — `child.as_mut()` turns the raw pointer returned by those C-shaped accessors into a borrow.

## RUSTIFY
- crates/utils/src/edit.rs:164-258 — `parseCommandLine` uses out-params (`&mut app_options`, `&mut *const c_char`), integer option codes (`97`, `100`, `114`, `115`, `86` at L184,192,208,223,231) instead of an enum, and `return 1` as the error channel (L213,249).
- crates/utils/src/edit.rs:272,303,362,376 — `tr_variantDictFindStrView`/`tr_variantGetStrView` are called with the C-style out-param `Some(&mut sv)`; returning `Option<&[u8]>` would remove the mutable `sv` temporaries in `removeURL`, `replaceURL` and `addURL`.
- crates/utils/src/edit.rs:293-341,300-319,462-496,527-542 — index-driven walks with `i32` counters (`tierIndex`, `nodeIndex`, `tierCount`, `nodeCount`) and `while let Some(x) = list_child(idx)`; removal-while-indexing (L308,L330) is error-prone and could collect indices then remove, or iterate.
- crates/utils/src/edit.rs:397-425 — `replaceSubstr` is a hand-rolled find/copy loop returning `Vec<u8>`; since tracker URLs are UTF-8, `str::replace` on `&str` (or a single named helper) would replace the manual `pos`/`npos` handling.
- crates/utils/src/edit.rs:560,566 — `let mut announce_list: Option<&mut tr_variant>;` is declared uninitialised and assigned one line later; bind it once with `let announce_list = dict_find_list(...)`.
- crates/utils/src/edit.rs:754-766 — `parse_file` returns `Option` while the error is stored on the side in `serde.error_` (L760), then `otop.unwrap()` (L766) follows an `is_none` check (L757); `let Some(mut top) = otop else { ...; continue }` removes the unwrap and the sidecar error read is unchanged.
- crates/utils/src/edit.rs:676-694,705,721,737,823,832 — `tr_main` returns `i32` exit codes (`libc::EXIT_FAILURE`/`EXIT_SUCCESS`) and `main` calls `std::process::exit(code)`; returning `ExitCode` from `main` would drop the C-style codes.

## DRY / YAGNI / KISS
- crates/utils/src/edit.rs:293-341,462-496,519-546 — three copies of the same nested tier/node traversal (`removeURL`, `replaceURL`, `announce_list_has_url`) differ only in the per-node action; one helper taking a closure would remove the duplicated loop scaffolding.
- crates/utils/src/edit.rs:102-133 — `child_of` plus four one-line wrappers (`list_child`, `dict_find_list`, `dict_add_list`, `list_add_list`) each restate the null-to-`Option` convention; all four have production callers, so keep, but the indirection exists only to adapt the raw-pointer API.
- crates/utils/src/edit.rs:530-537 — the `{ let mut sv ... }` block around the `if` in `announce_list_has_url` is a redundant scope.
- crates/utils/src/edit.rs:135-136 — the `Arg` alias for `tr_option__Arg` is used once per option row (L140-150); keep.
- none — no dead or test-only functions found in this file (every helper and `Options` row has a production caller; no TEST-ONLY items).

## COMPLEXITY
- crates/utils/src/edit.rs:164 `parseCommandLine` — about 10 branches (loop, `TR_OPT_DONE` check, 7 match arms incl. guard and default, nested `c != TR_OPT_UNK` check), nesting depth 3.
- crates/utils/src/edit.rs:262 `removeURL` — about 13 branches, nesting depth 5 (if-let, while-let, while-let, if/else, tier-empty check).
- crates/utils/src/edit.rs:429 `replaceURL` — about 11 branches, nesting depth 5.
- crates/utils/src/edit.rs:507 `announce_list_has_url` — about 5 branches, nesting depth 4.
- crates/utils/src/edit.rs:556 `addURL` — about 8 branches, nesting depth 4.
- crates/utils/src/edit.rs:678 `tr_main` — about 15 branches (for loop, four early-exit ifs with `||`/`&&` chain at L727, four option ifs, `changed` check), nesting depth 3 inside the file loop.

## REWRITE?
yes — the three announce-list walkers and the C-style getopt code/out-param plumbing could collapse into one iterator and a typed option enum; the file is a line-by-line port and the logic is small enough to restate idiomatically.
