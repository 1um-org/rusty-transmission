# A07 metainfo: area review

Reviewer: opus, read-only, branch `port`. Modules: torrent_metainfo, torrent_magnet, magnet_metainfo, torrent_files, file_piece_map, verify, makemeta, resume, block_info, and their tests. All paths below are under `crates/libtransmission/src/` unless stated. The A16 ledger (`docs/audit/review/ledger-bugs.md`) already lists the ledger bugs of these modules; they are cited by id here, not repeated.

## Summary

- Confirmed new bugs: 11 (critical 0, high 2, medium 1, low 8). A07-B11 is a test-only bug.
- Ledger bugs in the area that are still present (A16 ids, not counted above): UB-file_piece_map-001, UB-torrent_metainfo-001, UB-torrent_metainfo-003, UB-torrent_files-001, UB-torrent_files-002, UB-magnet_metainfo-001, UB-makemeta-003, TORRENT-XTHREAD (the verify side; this review's verify.rs:255 finding belongs to it) and X-DEBUG-ASSERTS (`block_info.rs:354`). A16 says these are already fixed: UB-torrent_metainfo-002, UB-makemeta-001, UB-makemeta-002, UB-verify-001, UB-torrent_magnet-001, UB-resume-150. A16 rated UB-makemeta-004 and UB-magnet_metainfo-002 not-a-bug, and I agree. A07-B8 is a separate defect next to UB-magnet_metainfo-002.
- Haiku BUG? claims: 33 rejected with reasoning. Another 9 entries in the rejected list are not rejections: they were merged into an A07 bug or point to a ledger id.
- `unsafe` in the area today: 213 keyword uses. That is 170 in production (torrent_metainfo 54, resume 83, torrent_magnet 7, magnet_metainfo 7, file_piece_map 5, verify 5, makemeta 5, torrent_files 4, block_info 0) and 43 in tests (resume_test 24, torrent_magnet_test 10, torrent_metainfo_test 7, torrent_files_test 1, magnet_metainfo_test 1).
- Estimated removable: about 200 of 213 (about 160 production, about 40 test). About 30 of these depend on another area: the benc context (A08), the torrent ownership (torrent area), the session thread, or web_utils (A10). No item in the area is an `extern "C"` export; the only FFI-required site is `torrent_files.rs:465` (readdir name).
- Rewrite candidates: 3 (MetainfoHandler, the makemeta checksum worker, resume.rs load/save). magnet_metainfo is a borderline 4th and is listed under Rustification.

## Confirmed bugs

| id | sev | where | what | fix sketch | regression test idea | upstream-inherited |
|---|---|---|---|---|---|---|
| A07-B1 | high | `torrent_metainfo.rs:876-877` (`file_length_ = value`), `:933-934` (`length_ = value`), `:1356`, `:1496` (`as u64`); `torrent_files.rs:199` (`total_size_.wrapping_add`) | A negative bencoded `length` is cast to a huge u64, and the sum of file sizes wraps silently. A crafted .torrent, or info dict fetched for a magnet, can make `total_size()` small enough to match a short `pieces` string while single files are ~2^64 bytes. Example: `length -1` with piece length 2^31 gives 0 pieces and an accepted torrent. The file_piece_map spans then wrap (`file_piece_map.rs:362,388`), and file sizes disagree with the block count, so later code panics or works on inconsistent state. | In the Int64 handler, reject `length`/`files[].length` < 0 with EINVAL. In `finish`, sum the sizes with `checked_add` and fail on overflow; `tr_torrent_files::add` keeps a debug_assert. Record as a p6-fix deviation. | Parse benc with `length -1`, with `files` lengths `[i64::MAX, i64::MAX]`, and with `[1000, -1]`: all fail with EINVAL. Also a differential check that the reference parser shows the bug. | y |
| A07-B2 | high | `torrent_magnet.rs:59-61` (`is_valid_metadata_size` only checks `size > 0`), `:288` (`metadata_.resize(size)`), `:236` (`pieces_needed_` of size/16 KiB nodes); reached from `peer_msgs.rs:2969-2981` | A remote peer's LTEP handshake `metadata_size` (any i64 > 0) is allocated at once for any magnet torrent that has no metadata yet. Sending 2^40 aborts the daemon on allocation failure, so any peer can crash it remotely. | Give `is_valid_metadata_size` an upper bound (a named constant such as 64 MiB, far above any real info dict). The peer path already rejects invalid sizes at `peer_msgs.rs:2973`. | Unit test: `is_valid_metadata_size(1 << 40)` is false. Peer_msgs test: an LTEP handshake with `metadata_size` 2^40 starts no transfer and allocates nothing. | y |
| A07-B3 | medium | `block_info.rs:370,372` (`n_pieces_`/`n_blocks_` `as u32`), `:195,197` (byte to block/piece `as u32`) | When a torrent's total size exceeds 2^32 blocks (64 TiB), `n_blocks_` truncates. Large piece lengths are legal since the UB-torrent_metainfo-002 fix (up to u32::MAX), so a short .torrent with 4 GiB pieces can declare 100 TiB. Block indexes then wrap, and completion/bitfield sizes stop matching byte positions. | In `MetainfoHandler::finish`, after building `block_info_`, reject when `(total + BlockSize - 1) / BlockSize > u32::MAX` (piece count is already tied to the hash count). In `init_sizes`, use `u32::try_from(..)` with a debug_assert. | Parse a torrent with total 2^46+1 bytes and a matching piece count: rejected. `tr_block_info::new__2` at the limit does not truncate. | y |
| A07-B4 | low | `resume.rs:1231-1239` | For a legacy (2.20-3.00) `time_checked` per-piece list, `time_checked` starts at `i64::MAX`. The loop stops at `n_ll`, so a list shorter than the file's piece count, or a base-only list, marks the file as checked at any mtime. Pieces that the list never covered skip re-verification. `base + offset` at `:1238` is unchecked i64 addition: it panics in debug and wraps in release. | If the loop ends because `i >= n_ll` while `i <= n_pieces`, set `time_checked = 0` (untested). Use `base.checked_add(offset).unwrap_or(0)`. | Extend `ResumeTest.p6TimeCheckedEmptyListLoads` (`tests/resume_test.rs:824`) to assert `!is_piece_checked(..)`. Add a list with 1 offset for a 3-piece file (pieces 1-2 unchecked) and a list with `base = i64::MAX, offset = 1` (no panic). | y |
| A07-B5 | low | `resume.rs:606` (priority `as i8`), `:780` (ratio mode `as u8`), `:807` (idle minutes `as u16`), `:816` (idle mode `as u8`), `:1438,1484,1500` (counters `as u64`), `:1516` (max_peers `as u16`), `:1620` (bandwidth priority `as i8` before `tr_isPriority`), `:1654` (piece `as u32`) | Values from the .resume file are narrowed with `as`, so out-of-range values wrap to valid-looking ones: priority 257 becomes 1, ratio mode 257 becomes SINGLE, max_peers 65537 becomes 1, a negative `uploaded` becomes ~2^64. An invalid mode trips `TR_ASSERT` in `torrent.rs:1703/1789` (debug abort). | Read through `i8::try_from` / `u16::try_from` / `u64::try_from` and skip the field (leave it unloaded) when it is out of range. One helper does this for all 10 sites. | A resume file with each out-of-range value: the field keeps its default, there is no debug abort, and `fields_loaded` lacks the bit. | y |
| A07-B6 | low | `resume.rs:1060` (`raw_to_bitfield`), `:1327` (legacy `bitfield`) into `bitfield.rs:769-796` | The stored blocks blob is accepted at any length. A longer blob keeps its excess bytes in `flags_`, and `rebuild_true_count` counts them, so `true_count` can reach `bit_count` (`has_all()`) while real blocks are missing. A corrupt resume file can then mark an incomplete torrent complete. | In resume, treat a raw blob whose length differs from `(block_count + 7) / 8` as "needs verify" (the `err` path at `:1313`). Separately (A12), make `tr_bitfield::set_raw` truncate to the bytes needed. | Resume with a blob 1 byte too long and all bits set: the torrent is not complete and is queued for verify. | y |
| A07-B7 | low | `makemeta.rs:1144-1146` with `benc` returning an empty Vec on error at `:958-962` | `save` writes the result of `benc()` even when `benc` failed. The result is an empty `.torrent` and a `true` return, with `error` set by `benc`. | `let b = self.benc(error.as_deref_mut()); if b.is_empty() { return false; }` (or make `benc` return `Result`). | Builder over an empty file, `save()` without checksums: returns false and creates no file. | y |
| A07-B8 | low | `magnet_metainfo.rs:615-620`, `:634` | For a `urn:btmh:1220` xt, `parseMagnet` sets `info_hash2_` but never `info_hash2_str_`, so `info_hash2_string()` disagrees with `info_hash2()` (empty versus set). Today's only reader is `utils/show.rs:423` for torrent files, so this is latent. | After the loop, `if self.info_hash2_ != [0; 32] { self.info_hash2_str_ = tr_sha256_to_string(&self.info_hash2_) }`, the same as `torrent_metainfo.rs:1469`. | `MagnetMetainfoTest`: a hybrid link has `info_hash2_string() == tr_sha256_to_string(info_hash2())`. | y |
| A07-B9 | low | Safe `pub fn`s that dereference caller raw pointers: `file_piece_map.rs:174` and `:671` (`new(fpm: *const _)`, deref at 207/673), `:573,691` (`set__2(ptr, n)`); `torrent_files.rs:604,648` (`find`/`has_any_local_data(*const &[u8], n)`); `torrent_magnet.rs:637,701` (`set_metadata_piece(*const c_void, len)`, null checked only by `TR_ASSERT`), `:843,852` (`tr_torrentGetMagnetLink(ToBuf)`); `resume.rs:1884,1909` (`pub fn load/save(tor: *mut tr_torrent)`) | Unsound API: safe code can cause UB by passing a dangling, null or short pointer. Every current caller passes valid pointers, so nothing misbehaves today; this is a safety defect in the API itself. | Take slices or references: `&[tr_file_index_t]`, `&[&[u8]]`, `&[u8]`, `&tr_torrent`, `&mut tr_torrent`. For file_piece_map, see Unsafe removal U3. Where a C-shaped signature must stay, mark it `unsafe fn` with a `# Safety` section. | Compile-time: these become safe signatures. Existing tests (`file_piece_map_test`, `torrent_files_test`, `torrent_magnet_test`, `resume_test`) keep passing on the new signatures. | n |
| A07-B10 | low | `makemeta.rs:69-87` (`make_checksums`: `AssertSend(self as *mut Self)` moved into the worker; the returned future borrows nothing) | The worker writes through a raw pointer to the builder. Dropping or moving the builder while the future is pending is a use-after-free that safe code can trigger. This is the lifetime half of UB-makemeta-003 (A16 covers the data race). | Part of rewrite R2: state shared through `Arc`, and the future/handle owns its inputs. Fix in the same unit as UB-makemeta-003. | Start `make_checksums`, drop the builder and resolve the future under Miri: no UB. | y (C++ has the same `[this]` capture) |
| A07-B11 | low (test) | `tests/torrent_magnet_test.rs:157-180` | The SAFETY comment at `:167` claims `run_in_session_thread` blocks. Off the session thread it only queues (`session_thread.rs:567-580`). The test thread then reads `has_metainfo`, `info_dict_size` and `get_metadata_percent` (`:172,176,180`) while the session thread may still be mutating the torrent: a data race in the test. | Run the three reads on the session thread, through `run_in_session_thread` plus a channel or `Arc<Mutex<..>>`, and fix the comment. | TSan or Miri run of `TorrentMagnetTest.setMetadataPiece` is clean. | y |

## Unsafe removal

| # | where | removable | enabling refactor | depends on |
|---|---|---|---|---|
| U1 | `torrent_metainfo.rs` MetainfoHandler (705-1580, all 54 uses) | 54 | Rewrite R1: the handler holds `tm: &'a mut tr_torrent_metainfo`, the info-dict span becomes `usize` offsets from `context.tokenSpan()`, and pieces/info_hash use `copy_from_slice`. This alone removes about 42 uses. | The 12 `(*context.error)` writes (`:920,1169,1186,1346,1379,1391,1418,1514,1517,1531,1535,1553,1562`) need the benc `Handler__Context` to carry `&mut tr_error` or the handler to return `Result` (A08). |
| U2 | `resume.rs`, all private `load_*`/`save` helpers plus `pub load/save` | ~82 of 83 | Change every `tor: *mut tr_torrent` to `&mut tr_torrent` / `&tr_torrent`; the callers `torrent.rs:4728,6195` pass `self`. Replace the `*const c_char` error at `:1302-1342` with `Option<&'static str>`. Replace `Vec<*const [u8]>` at `:924` with `Vec<&[u8]>` copied to owned before `set_file_subpath`. | `tr_torrent__ResumeHelper` (`torrent.rs:188`) also holds `tor_: *mut`. Calling helper methods while `&mut tor` is live would alias, so the helper calls become torrent methods or take `&mut tr_torrent` (torrent area). |
| U3 | `file_piece_map.rs:207,252,578,673,693` | 5 | Drop the `fpm_` back-pointers: `tr_file_priorities`/`tr_files_wanted` take `&tr_file_piece_map` per call, and `set__2` takes `&[tr_file_index_t]`. This also removes the self-referential setup at `torrent.rs:353,394,402-403,436-438,4575-4581` and the `placeholder_fpm_` field. `#[derive(Clone)]` on `tr_file_priorities` (`:198`) copies the back-pointer today, a latent dangling hazard. | torrent area (callers at `torrent.rs:2459,6629` and the accessors). |
| U4 | `torrent_files.rs:471,615,811` | 3 of 4 | `u8::to_ascii_uppercase` replaces `libc::toupper` (C locale only). `find`/`has_any_local_data` take `&[&[u8]]` (callers `torrent.rs:5175,5191`). The `remove` callback becomes `FnMut(&[u8])`. `:465` stays (readdir C string) unless `tr_sys_dir_read_name` returns a slice (A09). | A09 for `:465` only. |
| U5 | `magnet_metainfo.rs:257,385,457,468,479,548,661` | 7 | Slice-based `base32_to_sha1(&[u8]) -> Option<[u8;20]>` (also fixes UB-magnet_metainfo-001 with `.get()`). `magnet()` pushes into a `Vec<u8>`. `tr_urlParse` returns borrowed slices. | `:457-479` need RULEBOOK 1.3 item 2 relaxed (the withdrawn DEV web_utils.005 forces `shim::back_inserter`); `:548` needs `tr_urlParse` (A10). |
| U6 | `makemeta.rs:85,839,887,896,912` | 5 | Rewrite R2: the worker holds an `Arc` of shared state; hashing writes into `hashes.chunks_exact_mut(20)` with a `usize` fill index. | none (also fixes UB-makemeta-003 and A07-B10) |
| U7 | `verify.rs:255,283,290,596,624` | 5 | `std::sync::Mutex<State>` replaces `Locked<T>`. The mediator `Box` moves out of the node during `verify_torrent` and back on completion (`remove()` matches on `info_hash`). An `Arc<worker>` replaces the `AssertSend` raw pointer; the `Drop` wait stays. | The mediator must be `Send`, so the TORRENT-XTHREAD fix (ledger) must land first. Today `unsafe impl<T> Sync for Locked<T>` with no `T: Send` bound is how a non-Send mediator crosses threads. |
| U8 | `torrent_magnet.rs:565,681,684,846` (+`725,729,733`) | 4 (+3) | `set_metadata_piece(&[u8])` with `copy_from_slice`, caller `peer_msgs.rs:3178`. Safe `tr_variantDictAddDict` returning `&mut tr_variant` (A08). `&tr_torrent` in `tr_torrentGetMagnetLink`. The queued closure (`:721-733`) needs a session handle instead of `AssertSend(*mut tr_session)`. | A08 (`:565`), peer_msgs area (caller), session area (`:725-733`). |
| U9 | tests: `resume_test` (24), `torrent_magnet_test` (10), `torrent_metainfo_test` (7), `torrent_files_test:258`, `magnet_metainfo_test:177` | ~40 | Fixture helpers return `&tr_torrent` tied to the fixture. An RAII `tr_ctor` wrapper replaces `tr_ctorNew`/`tr_ctorFree`. `&buf[..len]` replaces `slice_from_raw_parts`. The slice-based signatures from U3, U4 and U8 apply here too. | session and torrent test fixtures (A13). |

Ownership model:
- The area uses raw back-pointers: `MetainfoHandler.tm_` (`torrent_metainfo.rs:1843-1851`), `tr_file_priorities.fpm_` / `tr_files_wanted.fpm_`, `tr_torrent__ResumeHelper.tor_`, makemeta's `AssertSend(self)`, and verify's `AssertSend(worker)` plus the raw mediator pointer. In each case the pointee owns or outlives the holder, so plain borrows or explicit arguments are enough. No `shim::UnsafeGlobal` is used in the area.
- resume.rs has about 80 copies of the same `// SAFETY: tor is the live torrent the caller passed` deref. One `&mut tr_torrent` parameter would replace them; the repeated comments concentrate nothing.
- Thread-safety risks come from makemeta (UB-makemeta-003, A07-B10), from verify (the mediator is driven from the verify thread: TORRENT-XTHREAD), and from torrent_magnet_test (A07-B11).

## Rewrite candidates

R1. **MetainfoHandler** (`torrent_metainfo.rs:590-1880`)
- Why a rewrite beats patching: `String` has about 65 branch points and `Int64` about 30. There are 47+ raw `tm_` derefs, 64 single-constant `impl` blocks (`:1586-1841`) and long `pathIs` OR chains. Patching each site keeps the shape that causes A07-B1/B3.
- Target design:
  - `struct MetainfoHandler<'a> { tm: &'a mut tr_torrent_metainfo, info_span: Option<(usize, usize)>, .. }`.
  - Callbacks return `Result<(), tr_error>`.
  - Key paths live in one `const` table of `(&[&[u8]], Action)`, looked up by the current key path.
  - `finish` checks `length >= 0`, a checked total and the block count (fixes A07-B1/B3).
- Risk: medium. This is the .torrent parser, and the parse result and info-hash must not change.
- What keeps behaviour identical: `torrent_metainfo_test`, `torrent_magnet_test`, `difftest-parsers` (`ci-logs/difftest-parsers-p4.log`) over the corpus and fuzz inputs, plus info-hash equality for all assets.

R2. **makemeta checksum worker** (`makemeta.rs:69-115`, `:726-944`)
- Why a rewrite beats patching: the hashing loop has about 18 branches and uses raw cursors, a raw `self` across threads and plain shared fields (UB-makemeta-003, A07-B10).
- Target design:
  - `make_checksums(&self) -> ChecksumJob`, where the job owns `Arc<Progress { piece: AtomicU32, cancel: AtomicBool }>` plus the inputs it needs (files, block_info, top).
  - The worker walks files with `std::fs::File` and `read_exact`, filling `hashes.chunks_exact_mut(20)`.
  - It returns `Result<Vec<u8>, tr_error>`, which the builder stores.
- Risk: low to medium. The visible behaviour is identical hashes, the error texts, and cancel.
- What keeps behaviour identical: `makemeta_test`, `makemeta_checksums_of_truncated_file_report_error_instead_of_hanging`, the `transmission-create` CLI differential (`utils/create.rs`) against the reference binary on the same tree, and a byte-equal `.torrent`.

R3. **resume.rs load/save** (`resume.rs:266-2030`)
- Why a rewrite beats patching: 83 unsafe uses come from `*mut tr_torrent` parameters. `load_from_file` has about 35 branches with 14 copy-pasted flag gates, `set_from_ctor` repeats the same gate five times, and the save and load pairs for dnd, priorities, filenames, ratio and idle are near-duplicates.
- Target design:
  - `load(tor: &mut tr_torrent, ..)` and `save(tor: &tr_torrent, ..)`.
  - One `fn load_field(map, fields, flag, key, |tor, v| ..)` helper that also does the range checks (fixes A07-B5).
  - A generic per-file list builder/loader sharing one alignment prelude.
  - `FileListAlignment` becomes a real enum.
- Risk: medium. The on-disk format must stay byte-compatible.
- What keeps behaviour identical: `resume_test` (all upstream plus p6 cases), the disk-compat harness (`ci-logs/disk-compat-p4-results.json`), and a round-trip of reference-written .resume files.

Not a rewrite: block_info, file_piece_map, torrent_files, torrent_magnet and verify are fixable in place. magnet_metainfo is borderline: the U5 work plus a `match`-based `parseMagnet` covers it.

## Rustification

- `#[repr(C)]` on Rust-only types that hold `Vec`s: `magnet_metainfo.rs:147`, `makemeta.rs:384,511`, `torrent_files.rs:287,374,386`, `file_piece_map.rs:158,197,242`, `torrent_magnet.rs:104,150`, `verify.rs:220`, `torrent_metainfo.rs:1843`. The area has no `extern "C"` items, so the attribute can go.
- Integer newtypes used as enums: `BasenameFormat` (`torrent_metainfo.rs:382-392`), `MetainfoHandler__State` (`:608-630`), `FileListAlignment` (`resume.rs:181-198`). Make them `#[repr(u8)] enum`.
- Sentinels: `verify.rs:368,376` (`TR_BAD_SYS_FILE`, `!file_index`) should be `Option<File>` / `Option<usize>`. `resume.rs:1231` `i64::MAX` should be `Option` (part of A07-B4). `magnet_metainfo.rs:241` 0xFF lookup should be `Option<u8>`. `compare() -> i32` at `verify.rs:734-768` and `file_piece_map.rs:430` should be `Ordering`.
- Out-params: `Option<&mut tr_error>` plus a bool/empty return in `makemeta.rs:726,952,1144`, `torrent_magnet.rs:518`, and the metainfo handler. Use `Result`.
- `is_some()` + `unwrap()` pairs: `magnet_metainfo.rs:539,544,605,623`, `makemeta.rs:590-629`, `torrent_files.rs:480,531,549`, `resume.rs:1153-1327` (`prog.unwrap()` ×6). Use `let-else` / `if let` / `map`.
- Manual `while i < n { ..; i = i.wrapping_add(1) }` loops all over the area. Use `for` / iterators.
- Overload-mangled names (`new__2`, `piece_size__2`, `set__2`, `announce_list__2`) and `operator_*` methods: give them descriptive names and use trait impls (`block_info.rs:113-176`, `makemeta.rs:496-540`).
- `TorrentFile::new(size: usize)` (`makemeta.rs:487,629`) should take `u64` (identical on LP64, and it removes the round-trip cast).
- `makemeta.rs:342-346,1163`: use `is_power_of_two()` and `clamp(14.0, 24.0)`.
- `torrent_magnet.rs:227-231` `div_ceil`: use the `i64::div_ceil`-style helper once the size is positive.

## Simplification (DRY/YAGNI/KISS, complexity)

- One `impl` block per C++ member, across all modules (e.g. `torrent_metainfo.rs:40-483`, `makemeta.rs` about 40 blocks, `torrent_files.rs` about 40, `torrent_metainfo.rs:1586-1841` with 64 one-constant blocks). Merge them into one `impl` per type.
- `torrent_metainfo.rs:329-351,402-409`: `torrent_file`/`magnet_file`/`resume_file`/`make_filename__2` share one body. `:2007-2031,2062-2071`: `migrate_file`/`remove_file` repeat the two-format sequence. Use one helper looping over `BasenameFormat`.
- `torrent_metainfo.rs:1928-1933`: an empty `if name_.is_empty() { // TODO }` branch; dead.
- `torrent_metainfo.rs:1857-1879`: the `benc::Handler` impl only forwards to same-named inherent methods.
- `resume.rs:269-285/309-335` (IPv4/IPv6 twins), `:437-451/543-554/869-886` (per-file list builders), `:471-486/571-586/903-918` (alignment prelude ×3), `:652-679/755-823` (ratio and idle pairs), `:532-536/645-649/664-668` (identical `tr_variant__Val` impls), `:1430-1758` (14 flag gates). Covered by R3.
- `magnet_metainfo.rs:401-408`: `parseHash` becomes `tr_sha1_from_string(sv).or_else(|| parseBase32Hash(sv))`. `:452-479`: the three `&dn=`/`&tr=`/`&ws=` blocks become one helper.
- `torrent_magnet.rs:444-467`: three identical `if !val.is_empty() { try_emplace }`. `:411-412/590-591`: a duplicated remove pair.
- `torrent_files.rs:1031,1045`: `ReservedPrefixes` is derivable from `ReservedNames`. `:221,459`: `file_func_t` is unused. `:498,534`: a duplicated directory-read loop.
- `file_piece_map.rs:427-500`: `CompareToSpan` plus four comparator methods exist only for two `partition_point` closures. `:503,519,636`: no-op `begin = 0` arithmetic. Duplicate imports at `:279,282` versus `:29,32`; unused `tr_macros`/`tr_assert`/`c_char` imports.
- `verify.rs:663-674`: `remove()` rebuilds the whole `BTreeSet`. Use `BTreeSet::retain` or a single removal. `:161,612,667,746,748`: `Option<Box<dyn Mediator>>` is always `Some`.
- `makemeta.rs:606-618`: dead `else` branch (UB-makemeta-004, A16 not-a-bug); hoist the live branch. `:776-780/864-870`: duplicated open-file block.
- Complexity hot spots: `MetainfoHandler::String` (`torrent_metainfo.rs:1006`, about 65 branch points), `Int64` (`:860`, about 30), `resume.rs` `load_from_file` (`:1365`, about 35) and `load_progress` (`:1126`, about 28), `makemeta.rs` `blocking_make_checksums` (`:726`, about 18), `magnet_metainfo.rs` `parseMagnet` (`:531`, about 16), `verify.rs` `verify_torrent` (`:359`, about 15). The first five are covered by R1-R3.

## TEST-ONLY candidates

For the final dead-code unit only. Evidence is `grep -rn` over `crates/**/*.rs`, excluding `//|` lines.

- `file_piece_map.rs:306` `tr_file_piece_map::new__2(&tr_block_info, &[u64])`. Only callers: `tests/file_piece_map_test.rs:140,228,257,529,538,582`. Production builds the map through `new(tm)` (`torrent.rs:353,394,436,4575`). Caveat: these 6 tests are the only unit coverage of `reset__2`. Port them onto `new(&tm)` with a synthetic metainfo rather than deleting them; `reset__2` itself stays (production caller via `reset`).
- `makemeta.rs:254` `tr_metainfo_builder::name()`. Only callers: `tests/makemeta_test.rs:143` (shared check helper), used by `nameIsRootSingleFile` (`:279`) and `nameIsRootMultifile` (`:339`). `benc()` recomputes the basename at `:1032`. `utils/src/create.rs` never calls it.
- `makemeta.rs:244` `tr_metainfo_builder::is_private()`. Only callers: `tests/makemeta_test.rs:147` (helper) and `:225` (`isPrivate`). Production reads the field directly.
- No callers at all, production or test (dead): `makemeta.rs:304` `top()` and `verify.rs:148` `tr_verify_worker__Node::operator_lt` (the `Ord` impl at `:186-190` is what the `BTreeSet` uses).
- Not candidates: `makemeta.rs:108` `cancel_checksums` has no caller today, but it is public builder API. Upstream's GTK/Qt use it, and the UB-makemeta-003 regression test will. `torrent_magnet.rs:843,852` `tr_torrentGetMagnetLink(ToBuf)` are exported through `transmission.rs:1503,1509` (public API). `torrent_magnet.rs:438` `build_metainfo_except_info_dict` has a production caller at `:562`. The haiku "TEST-ONLY" tags on test fixtures (`resume_test` helpers, `TorrentMetainfoTest`, `BEFORE_PATH`/`AFTER_PATH`) are test infrastructure, not production code.

## Rejected haiku claims

- `block_info.rs.md` BUG `:195,197,370,372`: merged into A07-B3 (only reachable through a total size above 64 TiB, which the A07-B3 parse check excludes).
- `file_piece_map.rs.md` BUG `:388/362`: merged into A07-B1. The wrap is a consequence; the fix belongs at parse time.
- `file_piece_map.rs.md` BUG `:508`, `:523`: `tr_file_index_t` is `usize` (`transmission.rs:47`), so nothing narrows.
- `file_piece_map.rs.md` BUG `:526`: this is ledger UB-file_piece_map-001.
- `magnet_metainfo.rs.md` BUG `:147` (`repr(C)`): not a bug; moved to Rustification.
- `magnet_metainfo.rs.md` BUG `:286`: this is ledger UB-magnet_metainfo-001.
- `makemeta.rs.md` BUG `:99,110,791,794,926`: this is ledger UB-makemeta-003.
- `makemeta.rs.md` BUG `:488,629`: the supported targets are LP64 (RULEBOOK.md:275), where `usize == u64`. Moved to Rustification.
- `makemeta.rs.md` BUG `:749`: `20 * u32` cannot overflow a 64-bit usize.
- `makemeta.rs.md` BUG `:896-899`: `total_remain` starts at `total_size`, and each pass subtracts `piece_size(piece_index)`. Those sizes sum to `total_size` over exactly `piece_count` pieces, so `piece_index < piece_count` holds by construction.
- `makemeta.rs.md` BUG `:816-821`: a POSIX read either fails with 0 bytes or returns bytes with no error, so "n_read > 0 with error set" cannot happen. Partial reads loop.
- `makemeta.rs.md` BUG `:843`: `tr_sys_file_read` never returns more than `n_this_pass <= left_in_piece`, so no underflow.
- `makemeta.rs.md` BUG `:1073`: `walkTree` builds every subpath as `basename(top)/…` (`:609`), using the same `tr_sys_path_basename` as `base` at `:1032`.
- `resume.rs.part1.md` BUG `:716`: the unsound part is the callee `tr_torrentUseSessionLimits`' signature (torrent area), not resume.
- `resume.rs.part1.md` BUG `:291-297`: `add_peers` is private. The public unsoundness is `load`/`save`, filed as A07-B9.
- `resume.rs.part1.md` BUG `:934,1002`: `set_file_subpath(i)` rewrites only file i's own buffer. When `subpaths[i]` points into torrent storage it equals `file_subpath(i)`, so the write is skipped; other indexes' heap buffers are untouched. Not dangling.
- `resume.rs.part1.md` BUG `:357,882`: the map is local to `save` and serialised before the torrent can change. (`tr_variant::unmanaged_string` is a safe fn storing `*const [u8]`; that is an A08 API issue.)
- `resume.rs.part1.md` BUG `:966-988`: a saved name equal to another file's metainfo subpath is a real collision, and rejecting it is correct.
- `resume.rs.part2.md` BUG `:1035`: `make_raw__2` copies (`variant.rs:574-579`, `self.to_vec()`), so the temporary is fine.
- `resume.rs.part2.md` BUG `:1271`: `SkipEmptyFiles` is returned only when `n_list + n_empty == n_files` (`:202-217`), so `pos < mtimes.len()`.
- `torrent_files.rs.md` BUG `:567`: `__APPLE__` is out of scope (PLAN.md:20, RULEBOOK.md:275, Linux targets).
- `torrent_files.rs.md` BUG `:202`: merged into A07-B1.
- `torrent_files.rs.md` BUG `:274`: `base_len_` is the length of a prefix of the stored filename (`:623,633`), so it cannot reach `usize::MAX`.
- `torrent_files.rs.md` BUG `:705-707`: documented DEV torrent_files.002. Upstream's hash order is unspecified, so neither tie-break is wrong.
- `torrent_files.rs.md` BUG `:1186-1204`: this is ledger UB-torrent_files-002, and its fix covers the case.
- `torrent_magnet.rs.md` BUG `:725-733`: the closure lives in `session_thread_`'s queue, which the session owns (`session.rs:1909-1913`). Session teardown order belongs to the session area.
- `torrent_magnet.rs.md` BUG `:530,541,565`: `use_new_metainfo` is private with a single caller that checks first (`:611`).
- `torrent_metainfo.rs.part1.md` BUG `:702` and `part2.md` `:1449,1452`: the benc parser emits `StartDict` before `EndDict` on the same stream, so end >= begin. This is Rustification (offsets), not a bug.
- `torrent_metainfo.rs.part1.md` BUG `:646`: the pointer is used only inside the same parse (`EndDict`). This is Rustification.
- `torrent_metainfo.rs.part1.md` BUG `:918-927`: a deliberate p6-fix deviation (torrent_metainfo.013, UB-torrent_metainfo-002).
- `torrent_metainfo.rs.part2.md` BUG `:1054,1429,1496` (third arg `true`): upstream's default is `os_specific = true` (`upstream/libtransmission/torrent-files.h:160`).
- `torrent_metainfo.rs.part2.md` BUG `:2022,2031` (TOCTOU): the config dir belongs to one daemon (config_dir_lock), and both names are keyed by the same info hash.
- `torrent_metainfo.rs.part2.md` BUG `:2035-2045`: this is ledger UB-torrent_metainfo-001.
- `verify.rs.md` BUG `:255`: confirmed but belongs to ledger TORRENT-XTHREAD (the mediator crosses threads). Unsafe removal is U7.
- `verify.rs.md` BUG `:588`: guarded by the lock and stop-flag protocol (DEV verify.006, UB-verify-001 fixed). Unsafe removal is U7.
- `tests/block_info_test.rs.md` BUG `:38…`, `:53-58`: compile-time constants that fit, and the expectations deliberately pin upstream's wrap semantics.
- `tests/file_piece_map_test.rs.md` BUG `:85,102-104,249,261,586`: constants that cannot wrap, and `usize` means no narrowing.
- `tests/magnet_metainfo_test.rs.md` BUG `:151-152` and `tests/torrent_metainfo_test.rs.md` BUG `:180`: these are crash-only fuzz regressions by design (as upstream).
- `tests/resume_test.rs.md` BUG `:833`: the test pins the panic fix of UB-resume-150. The checked-state assertion is added by the A07-B4 regression test.
- `tests/torrent_files_test.rs.md` BUG `:299` (Windows is out of scope) and `:357` (the default is `true`).
- `tests/torrent_magnet_test.rs.md` BUG `:98`: the reference is used immediately on a loaded torrent whose hashes never change. BUG `:197-198`: literal expectations are intended.
- `tests/torrent_metainfo_test.rs.md` BUG `:452`: the macOS skip is out of scope, and the Rust conversion is deterministic. BUG `:302`: the leak happens only on an already-failing test path.

Cross-area hints, not filed here: `peer_msgs.rs:3175` computes `piece * MetadataPieceSize` on a peer-supplied i64, which panics on overflow in debug (peer area). `tr_variant::make_raw` and `unmanaged_string` are safe fns taking raw pointers (A08).

## Coverage

All finding files of the area under `docs/audit/files/crates/libtransmission/src/` were read:
- `block_info.rs.md`, `file_piece_map.rs.md`, `magnet_metainfo.rs.md`, `makemeta.rs.md`, `resume.rs.part1.md`, `resume.rs.part2.md`, `torrent_files.rs.md`, `torrent_magnet.rs.md`, `torrent_metainfo.rs.part1.md`, `torrent_metainfo.rs.part2.md`, `verify.rs.md`.
- `tests/block_info_test.rs.md`, `tests/file_piece_map_test.rs.md`, `tests/magnet_metainfo_test.rs.md`, `tests/makemeta_test.rs.md`, `tests/resume_test.rs.md`, `tests/torrent_files_test.rs.md`, `tests/torrent_magnet_test.rs.md`, `tests/torrent_metainfo_test.rs.md`.

Ledgers were checked by grep of the module names and `UB-<module>` in `UPSTREAM_BUGS.md`, `DEVIATIONS.md`, `DECISIONS.md` and `docs/phase6/U0-ub-triage.md`, and cross-checked against `docs/audit/review/ledger-bugs.md`.
