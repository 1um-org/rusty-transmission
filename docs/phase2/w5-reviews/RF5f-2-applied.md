# RF5f-2 applied (review fixes for the 5f reviews, D-121 items (a), (b), (f))

Scope: crates/libtransmission/src/rpcimpl.rs, DEVIATIONS.md. No `//|` or `//@` line was changed, added, dropped or reordered (checked by script: the 3043 `//|`/`//@` lines are identical before and after, in order). No test or assertion changed. torrent.rs untouched (no signature that torrent.rs calls changed).

## (a) layout (R5f-2 1, 2, 3)

Every block-form function of the whole file was re-laid out per RULEBOOK 1.2: Rust head right after the `//|` line holding `{`, each statement after its own last `//|` line, `}` after `//| }`, `else` chains as `} else {` after the `//| {` of the else. The Rust code did not change: a script compared the non-comment Rust lines before and after (same sequence, same count 2013, only the two moves below differ). The scan of the whole file (runs of code-bearing `//|` lines without Rust) found no function left in block form; the remaining multi-statement `//|` runs are struct/enum definitions (Rust at class end, R4.2), `if (init; cond)` head lines and field lists.

Functions changed (rs line after the change in parentheses where it is useful): `to_string` (199), `build_data`, `build`, `is_valid_id`, `build_response`, `tr_rpc_idle_done`, `getTorrents`, `notifyBatchQueueChange`, `queueMoveTop`, `queueMoveUp`, `queueMoveDown`, `queueMoveBottom`, `torrentStart`, `torrentStartNow`, `torrentStop`, `torrentRemove`, `torrentReannounce`, `torrentVerify`, `make_torrent_field` (switch arms one by one), `make_torrent_info_map`, `make_torrent_info_vec`, `make_torrent_info`, `torrentGet` (1737; it was chunked per compound statement, now per statement), `make_labels`, `set_labels`, `get_file_indices`, `set_file_priorities`, `set_sequential_download_from_piece`, `set_file_dls`, `add_tracker_urls`, `replace_trackers`, `remove_trackers`, `torrentSet`, `torrentSetLocation`, `torrentRenamePathDone`, `torrentRenamePath`, `onPortTested`, `portTest`, `onBlocklistFetched` (2728), `blocklistUpdate`. Also the three constants `RecentlyActiveSeconds`/`RpcVersion`/`RpcVersionMin` (each Rust line after its own `//|` line).
Not changed (already per-statement): everything from `add_torrent_impl` on (the head Rust placed before the `//| {` line there is the file's existing form for those functions, not block form).

Placement decisions that are not mechanical:
- Rust statements that translate one C++ head/statement are kept together at its position: `let` helpers before an `if`/`switch` head go with that head (`let index = val.index();` in `is_valid_id`, `let addr`/`let has_ip_protocol` plus the nested `if !has_ip_protocol { if let Some(addr) = .. {` in `onPortTested`, `let ids_iter` in `getTorrents`, `let idx` in `get_file_indices`, `let priority` in `torrentSet`, the two nested `if let Some(key)` of `torrentGet`); `let msg = bformat!(..)` stays right before the `tr_rpc_idle_done(.., fmt::format(..))` statement it feeds.
- `std::iota` loop in `get_file_indices`, `std::transform` in `torrentGet`, the `unsafe { .. }` that holds three C++ statements in `torrentRenamePathDone` (the `unsafe {` after the first, `}` after the third) follow the same rule.
- Switch arms of `onBlocklistFetched` with block bodies are split per statement; trailing `break;` of a case gets the D-043 tag `[no-equivalent: trailing break; the match arm ends the case]` (2 sites).
- `using namespace X;`: `[no-equivalent: using-directive]` right after the line (R5f-2 3), at every one of the 25 sites incl. the two file-level lines (186-187: one tag each). The old ad-hoc trailing comment `// [no-equivalent: namespace flattened]` on the Rust fn line of the functions that had it was replaced by this tag (comment text only). `make_torrent_field` keeps its `use make_torrent_field_helpers::*;` as the Rust of its using line (no tag).
- Two tags added because the `//|` line had no Rust and no tag after the re-lay: `delete data;` in `tr_rpc_idle_done` (`[no-equivalent: delete; the Box taken at the top of this function is dropped at scope end]`) and `files.reserve(n_files);` in `get_file_indices` (`[no-equivalent: folded into Vec::with_capacity above]`). One stale tag removed: `[no-equivalent: using-directive]` above `blocklistUpdate`, whose C++ has no `using namespace` line.
- R5f-2 1 (moved items): `BlocklistTmpSuffix` is now a function-local `const` inside `onBlocklistFetched` after the `tr_pathbuf` line (rs 2869); the libdeflate guard struct, its `impl` and `impl Drop` are local items in the `for(;;)` body at the `unique_ptr` declaration (rs 2783). DEV rpcimpl.253 and .254 rewritten (no "part-relative" wording, new position described); tags `[deviation: rpcimpl.253/.254]` kept on the moved lines.
- R5f-2 9 (`let mut torrents` in `torrentRenamePath`): NOT applied, as RF5f-1 found: `(*torrents[0]).rename_path(..)` picks `IndexMut`, `let torrents` gives E0596; the only fix would add a statement upstream does not have. Kept `let mut`.

## (b) aliasing

- R5f-3 3, R5f-4 1, 2 (`session_accessors`): APPLIED. `session_accessors()` (rs 3674) returns `*mut BTreeMap<tr_quark, SessionAccessors>`; `Global::get`'s `&mut` is turned into the raw pointer at once; the fill keeps a local `let map = unsafe { &mut *map_ptr }` that is dead before the pointer is returned (upstream statement order and the 58 `map.entry` sites unchanged). `get_session_fields` (rs 4795) takes a shared place access; `sessionSet` (4826) and `sessionGet` (4872) take short-lived `(*accessors).get_mut(..)` entries; `get_session_fields` is evaluated before the loop with only the raw pointer live. The closures stay `Box<dyn FnMut>`. R5f-3 2 (static name): the static could not keep the name `map`: the fill code uses a local `map` and a `let` cannot shadow a static (E0530), so it stays `MAP_STORAGE` with the new DEV rpcimpl.501 (`max_size_map` to `BTreeMap` and `Global` are rule forms, no DEV for those).
- R5f-2 10 (torrentSet `&mut *tor` across observer emits): APPLIED. SAFETY notes rewritten at rs 2242, 2251 (`set_file_dls`: `files_wanted_changed_`, torrent.rs:2461), 2269, 2278, 2288 (`set_file_priorities`: `priority_changed_`, torrent.rs:6620), 2305 (`set_sequential_download`: `sequential_download_changed_`, torrent.rs:1542), 2314 (`set_sequential_download_from_piece`: `sequential_download_from_piece_changed_`, torrent.rs:1576). Each names the emit and states the observers reach the torrent again through the session's raw pointers (D-112 C1/W2 class). The wrong "lives for this call only" / "no callback can re-enter" wording is gone at these seven sites. (`set_labels`, `add_tracker_urls`, `replace_trackers` do not emit; left as is.)
- R5f-2 8 (`remove_trackers` raw `tor`): APPLIED. `remove_trackers(tor: &mut tr_torrent, ..)` (rs 2146) like its siblings (R4.13 row 3); body uses `tor.announce_list()`/`tor.set_announce_list(ann)`; the call site (2411) passes `unsafe { &mut *tor }` with a SAFETY note (no emit, as the siblings). No raw form needed.
- R5f-2 D (`rename_path` through `run_in_session_thread`): accepted per D-112 C2, nothing to do.

## (f) DEV locators

`regen.py rpcimpl torrent` re-derived every locator from the `[deviation: id]` tags after the changes. Rows 253/254 rewritten, new row rpcimpl.501 (next free after 500, DEV ids 500-549 range). No row deleted, no id changed (diff: 21 rows changed in place, 1 added). rpcimpl.253/.254 locators are now the lines of the moved tags (2868, 2782).

devcheck `rpcimpl torrent`: checked 102, bad 1; the 1 is `NOFILE torrents.001 crates/libtransmission/src/stubs/torrents.rs` (pre-existing). 0 mismatches for rpcimpl and torrent rows.

## Phase 4 Miri list additions (this task)

rpcimpl.rs `torrentSet` sites: `set_file_dls` x2 (2242, 2251), `set_file_priorities` x3 (2269, 2278, 2288), `set_sequential_download` (2305), `set_sequential_download_from_piece` (2314). `session_accessors` / `sessionSet` / `sessionGet` entry `&mut` across the setter/getter call (4826, 4872) as a low-risk site (raw-pointer form, no overlapping reference known).

## Evidence

- line-check `--upstream upstream` on rpcimpl.rs: OK (2 sections, 3041 lines); torrent.rs not touched.
- `//|`/`//@` sequence identical to the pre-edit file (script); Rust code identical except the two moves, the `remove_trackers` signature, and the `session_accessors` raw-pointer edit.
- `scripts/dev.sh timeout 1500 cargo build --workspace --all-targets`: Finished. clippy `-D warnings`: Finished, no errors. `cargo fmt --all -- --check`: clean.
- `scripts/dev.sh timeout 1500 cargo test --workspace`: 618 passed / 0 failed / 9 ignored (target 618/0/9).
- CI: `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` printed `CI PASSED`; log ci-logs/ci-run-p2w5-RF5f-2.log.
- `scripts/count-unsafe.sh`: MISSING 0 (total unsafe 3507, SAFETY 3501).
- Builds ran under the D-064 lock, foreground, released after each run.
- The re-layout was done with a script kept in the scratchpad (`rf2/relay.py`: merges the unchanged `//|` stream and the unchanged Rust stream); every function was then checked by the invariants above, and torrentSet, torrentGet, onBlocklistFetched, onPortTested, torrentRenamePath were read after the merge.
