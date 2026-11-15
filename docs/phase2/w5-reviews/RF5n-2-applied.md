# RF5n-2: D-149 applied to crates/utils/src/remote.rs from process_response's neighbours (upstream remote.cc 2033-3650 + `pub fn main`)

Role RF (sonnet/low). Reviews R5n-4, R5n-5. Scope: every finding of R5n-4/R5n-5, the D-149 (b)/(c) file-wide items for rs 3788-end, (a) stof, (f) aliasing. Sites located by content (RF5n-1 moved lines). D-149 (e) items not applied. `//|`/`//@` lines unchanged (line-check OK, 1 section, 3650 lines; the diff of `//|` lines shows only the `//| break;` of the filter_ids `default:` moving below its `_ => {}` Rust line, stream order unchanged).

## Applied

R5n-4
- W1 `std::stof` (remote.316): `shim::strings::c_str(arg)` + `libc::strtof` + `shim::set_errno(0)`; `assert!` on "no characters converted" (invalid_argument) and on `ERANGE` (out_of_range), so whitespace and a numeric prefix are accepted as upstream. DEV remote.316 withdrawn in place (WITHDRAWN row), tag removed. (D-149 (a))
- filter_ids R4.18: `pos.wrapping_add(1)` (x3: `++pos`, `pos + 1` twice) and `pos.wrapping_add(2)`.
- filter_ids switch: 7 trailing `//| break;` tagged `[no-equivalent: trailing break; the match arm ends the case]`; `//| default:` followed by `_ => {}` right after it, then the tagged `//| break;` (print_trackers_impl form).
- filter_ids `find`: `shim::sv_find(&status, b"Down"/b"Up")`, `shim::sv_find(name, arg)` (npos `usize::MAX`) per D-149 (b); DEV remote.313/314/315 withdrawn (rule-mandated), tags removed.
- `parsed.get_if::<tr_variant__Map>()` (ordinal 1, non-const receiver).
- unsafe in macro args (flush, `curl_easy_strerror`): hoisted to `let strerror = unsafe { .. }` with its own SAFETY line.
- tr_curl_easy_init raw `*mut RemoteConfig` receiver: new DEV remote.651 (D-141(a) form) with `// [deviation: remote.651]` above the `pub fn`.
- params/args restructure of ensure_sset/ensure_tset/ensure_tadd: tag `[deviation: remote.358/359/360]` above each second block; the three reasons extended in place, upstream locators now ranges (2517-2525, 2527-2531 and the like).
- `std::to_string(i) + ","`: `res.extend_from_slice(&[i.to_string().into_bytes(), b",".to_vec()].concat())`.
- SAFETY notes: the four flagged setopt calls (WRITEDATA, HEADERDATA, HTTPHEADER, PRIVATE) state their own true reasons; the 14 other generic notes of tr_curl_easy_init/flush were made option-specific as well (long value / NUL-terminated copy / live buffer), 18 notes in total.
- Fallthrough: `}` closing the `if __c <= 12` block moved before `//| [[fallthrough]];`, which now has its own tag line `[no-equivalent: fallthrough attribute; the flag form falls through by construction]` (bandwidth.rs form).
- `pub` dropped on `flush`, `ensure_sset`, `ensure_tset`, `ensure_tadd` (anonymous namespace). `flush_utils` items stay `pub` (nested namespace mod). No `#[must_use]` remained in the range.
- `using namespace flush_utils;`: `use flush_utils::*;` stays as a translation (D-149 (c)); the inner `use tr_curl_sys::*;` of `mod flush_utils` and of `flush` dropped (file-level use, RF5n-1); `std::ffi::c_void` casts in tr_curl_easy_init now `c_void` (import).
- `let mut` (D-075(a)): `parsed`, `empty_result`, `result` (now `result = if result.is_some() { result } else { Some(&empty_result) };`, uses `result.unwrap()` as the pointer deref), `total_size`, `size_when_done`, `res`, `val` (`-e`), `args` (2 `auto&` sites), `parsed`/`ok` in parse_port_string. `if let` / let-else forms are (e).
- `sv!("unknown error")`, `sv!("https")` / `sv!("http")` for `"..."sv`.
- DEV remote.317: upstream locator now `2118, 2144` (both reads).

R5n-5
- 1 argv: `get_host_and_port_and_rpc_url(argc: &mut i32, argv: *mut *mut c_char, ..)` indexed with `add` (SAFETY notes); tr_main passes `argv as *const *const c_char`; no slice built (the `from_raw_parts_mut` is gone). DEV remote.504 withdrawn, tag removed.
- 2 `last_colon.wrapping_add(1)`.
- 3 `first_colon = shim::sv_find(sv, &b':')` (npos `usize::MAX`), `last_colon = sv.iter().rposition(..).unwrap_or(usize::MAX)`; `host = sv[..last_colon]`, `last_colon != usize::MAX`.
- 4 `rpcurl_c = shim::strings::c_str(&rpcurl)`; no `CString`. DEV remote.505 withdrawn, tag removed.
- 5 `let mut` on `val` (`-e`), `parsed`, `ok`.
- 6 `tr_locale_set_global(c"".as_ptr())`.
- 7 `//| } // namespace` tagged `[no-equivalent: anonymous namespace; items are private]`.
- 8 locators of remote.500-505: already numeric (RF5n-1); the rs column is regenerated.
- `pub fn main` unchanged (daemon/show form).

CI fix outside the review lists: RF5n-1's `unsafe fn put` in the remote.650 `VariantOut` (rs ~1094) lacked its own SAFETY line (count-unsafe MISSING 1, found because RF5n-1 did not run CI); added.

## Rows

New DEV remote.651. WITHDRAWN remote.313, 314, 315, 316, 504, 505 (DEV rows kept). DEV rows 358/359/360 reasons and upstream locators, 317 upstream locator updated. The rs column of every `remote.*` row regenerated (all moved): `devcheck . remote`: checked 246, bad 0. UB-remote-350/100 anchors are tag-only (no line numbers), unchanged. No row deleted, no id changed.

## (f) Aliasing result

Verified, no change needed. Raw pointers cross the transfer: `flush` turns its `config` parameter into `cfg: *mut RemoteConfig` (remote.357) and uses it only through short place expressions; `tr_curl_easy_init` takes `*mut RemoteConfig` and `*mut Vec<u8>` and holds `&*config` only before the transfer starts (header options set, function returns); `write_func` and `parse_response_header` build their `&mut` from the user-data pointers inside the callback only; `buf` is touched only through `&mut buf` for the registering call (a temporary that ends at the call) and `&buf` after `curl_easy_perform`; the 409 recursion passes a fresh `&mut *cfg` after the transfer. No `&mut` or `&` to the write buffer or the `RemoteConfig` is live across `curl_easy_perform`.

## CI and smoke

- ci-logs/ci-run-p2w5-RF5n-2.log: `CI PASSED` (fmt, build, clippy -D warnings, workspace tests, line-check, count-unsafe), workspace 741 passed / 0 failed / 14 ignored, count-unsafe unsafe=4263 SAFETY=4246 MISSING 0. A first CI run stopped at count-unsafe on the `unsafe fn put` note (above); the final log is the rerun after the fix (D-104 lock taken and released around each run).
- ci-logs/smoke-p2w5-RF5n-2.log: Rust daemon `-f -g /tmp/cfg`; `transmission-remote -l`, `-si`, `-st`, `-a <Inner_Sanctum torrent> --start-paused`, `-l`, `-t 1 -i`, then the stof site: `-F r:-5xyz -i` (numeric prefix `-5` followed by `xyz` accepted as upstream: torrent 1 included and printed, ratio 0.00 >= -5) and `-F r:5x -l` (prefix 5: excluded, empty list), then `-F r:abc -l` (no conversion: `stof: invalid_argument` panic, exit 101 where upstream throws uncaught), `-t 1 -r`, `-l`; every other call exits 0 with upstream-shaped output; daemon stopped (exit 0). The daemon is started in the background inside the container script only (smoke method of BF5n); the readiness probe is a bounded retry of the first `-l`.
