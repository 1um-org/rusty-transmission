# A44 PORT: target-dependent C types and 32-bit portability audit (base 0fb5bae0)

Scope: read-only audit of `crates/` (libtransmission/src, daemon, utils; the `-sys` crates are bindgen output built per target). No source edits.

## Platform facts
- 32-bit is NOT a currently built target. `docker/daemon/Dockerfile` builds on `rust:1.100.0-trixie` / `debian:trixie-slim`; `scripts/docker-ci.sh` accepts only `linux/arm64` and `linux/amd64` (anything else: "unsupported platform"); default `linux/arm64 linux/amd64`. No `cfg(target_pointer_width)` or `cfg(target_arch)` exists in `crates/libtransmission/src`.
- Step 1: `rustup target list --installed` in `rusty-transmission/dev:latest` shows only `aarch64-unknown-linux-gnu` (log `ci-logs/port-A44-PORT-check.log`). No 32-bit target is installed, so `cargo check --workspace --target <32-bit>` was NOT run (targets are not downloaded under this task). Note: a real 32-bit check also needs a 32-bit C sysroot for the vendored C libs and bindgen (`tr-libevent-sys`, `tr-libutp-sys`, `tr-libdeflate-sys` ...), so it is more than `rustup target add`.
- Method: grep of non-comment, non-test lines (the files carry C++ `//|` comment lines, excluded). Targeted patterns reviewed by hand: `c_long`/`c_ulong`/`time_t`/`off_t`/`c_short`, `u64|i64 as usize`, file size/offset casts, `usize` MAX sentinels, curl varargs, libc calls with `off_t`/`fsblkcnt_t`. The ~700 generic `as usize/u32/i32` casts (counts below) are index, bitfield, enum and bounded-by-buffer conversions; they were spot-checked by pattern, not each read.

## Pattern counts by module (non-test, non-comment lines; `as usize|u32|i32|isize|u16`, top modules)
peer_mgr.rs 85, peer_msgs.rs 62, announcer_udp.rs 54, shim/rapidjson.rs 50, ip_cache.rs 43, utils/remote.rs 41, net.rs 35, daemon.rs 34, session.rs 31, file_posix.rs 31, torrent.rs 29, tr_lpd.rs 28, peer_io.rs 28, bitfield.rs 28, completion.rs 27, bandwidth.rs 27, tr_dht.rs 26, announcer.rs 23, variant.rs 22, handshake.rs 19, show.rs 18, edit.rs 16, torrent_ctor.rs 15, webseed.rs 13, rpcimpl.rs 13. `c_long`/`c_ulong`: only utils.rs:1791,1795 (curl_global_init, correct). `c_short` (libevent callback flags): watchdir_inotify, tr_lpd, session_thread, timer_ev, tr_udp, peer_io, daemon (16-bit on all targets, correct). `time_t`: 5 non-comment uses. `off_t`: 1. `usize::MAX` as "npos": ~60 sites in blocklist, web_utils, tr_lpd, file_posix, bitfield (correct, usize is the C++ `size_t` there).

## Findings table
Class: OK = correct on 32-bit; W32 = wrong on 32-bit (truncation, overflow, ABI, wire change); ONLY = only matters if a 32-bit target is supported (not wrong today on 64-bit).

| # | Site | Pattern | Class | Note |
|---|---|---|---|---|
| 1 | web.rs:1537,1549 (consts `DnsCacheTimeoutSecs: i64`, `MaxRedirects: i64`), 1540,1546,1552,1559,1580,1583,1612,1615,1645,1651,1723,1743 | variadic `curl_easy_setopt(.., i64)`; curl reads a C `long` | W32 | on 32-bit `long` is 32-bit; passing i64 through varargs is an ABI mismatch (works by accident on little-endian first-vararg, not guaranteed; ARM EABI pair alignment). 15 sites. Fix: `c_long` |
| 2 | utils/remote.rs:4498,4502,4507,4511,4554,4560,4671 | same, `1i64`, `!(1i64 << 4)`, `get_timeout_secs() -> i64` | W32 | 7 sites. Fix: `c_long` |
| 3 | file_posix.rs:219 `posix_fallocate_fd`: `size as libc::off_t` | `off_t` is i32 on 32-bit gnu without LFS | W32 | silent truncation of the preallocation size above 2 GiB (the sibling `fallocate_fd` already uses `fallocate64`/`off64_t`). Fix: `posix_fallocate64`/`off64_t` |
| 4 | file_capacity.rs:416-426 `libc::statvfs` + `f_bavail as u64` | `statvfs` (non-64) on 32-bit returns EOVERFLOW on large filesystems | W32 | free-space check would report failure on big volumes. Fix: `statvfs64` |
| 5 | torrent_files.rs:677-685 `size_per_mime_type: UnorderedMap<&[u8], usize>`, `file_size(i) as usize` summed with `wrapping_add` | u64 file sizes accumulated in `usize` | W32 | overflow above 4 GiB per mime type, wrong icon/mime choice. Mirrors C++ `size_t` (real-C++ also 32-bit-wrong); fix: u64 |
| 6 | makemeta.rs:494,653 `TorrentFile::new(subpath, size: usize)`, `info.size as usize` (tag UB-makemeta-002) | file size stored as usize | W32 | torrent creation with a file >= 4 GiB truncates size/piece count. Fix: u64 (the `torrent_files.rs` builder already takes u64) |
| 7 | blocklist.rs:1023,1091 `file_info.size as usize` | u64 file size as usize | ONLY | blocklist file >= 4 GiB (not realistic); wrap makes the "too small" check wrong. Make `try_from` |
| 8 | shim/fmt.rs:291,310 `t as libc::time_t` (`fmt_strftime*`, used by log.rs timestamps and UI dates) | i64 to 32-bit `time_t` | W32/ONLY | wraps after 2038-01-19 and for far-future dates; `session_alt_speeds.rs:688` already uses `try_from` correctly. Fix: `try_from`, None on failure (`fmt_strftime_checked` already returns Option) |
| 9 | timer_ev.rs:214,216 `secs.count() as time_t`, `as suseconds_t` | i64 to time_t | OK | timer intervals are small; truncation unreachable in practice |
| 10 | shim/time.rs:119-124,142-146, session_thread.rs:317 `tv_sec`/`tv_nsec` widened to i64 | `time_t` to i64 | OK | widening only. `tr_time()`, announcer_udp `connecting_at`/`expires_at` arrays, torrent date fields are all i64: correct on 32-bit (no `time_t` narrowing) |
| 11 | file_posix.rs:759 chunk_size `min(file_size, isize::MAX as u64, i32::MAX as u64) as usize` | bounded cast | OK | already clamped to i32::MAX |
| 12 | inout.rs:422,471,481-495, verify.rs:440,450,463, block_info.rs:200-202,377-382, peer_msgs.rs:850,866,3849-3929,4533 | `block_len`/`bytes_this_pass`/`block_offset`/`length` `as usize`/`as u32` | OK | all bounded by buffer length, piece size (<= u32) or 16 KiB block size; u64 byte offsets are kept in u64 (`tr_sys_file_read_at_slice(.., offset: u64)`, `write_at`, `truncate`, `preallocate`) |
| 13 | cache.rs:126 `(max_size / BlockSize) as usize` | u64 to usize | OK | max cache setting is MiB-scale; <= 2^32 blocks |
| 14 | watchdir_inotify.rs:345-383 `ev.len as usize` (u32) | widening | OK | |
| 15 | handshake.rs pad lengths `as usize`/`as u16` | bounded by PadMaxlen | OK | |
| 16 | peer_msgs.rs:3363, 4037, webseed.rs:1064, torrent.rs:5909, peer_mgr.rs:2505-2985 `as u32` of lengths and byte counts | per-message/-block quantities | OK | each bounded by message size (<= 16 KiB block, wire length u32); `announcer.rs:2723 byteCounts` is u64 |
| 17 | net.rs:2187,2579, tr_dht.rs:433,624,642, tr_lpd.rs:210 `size_of_val(..) as i32`, `socklen_t` casts | struct sizes | OK | |
| 18 | `usize::MAX` npos sentinels (blocklist, web_utils, tr_lpd, file_posix, bitfield, announce_list, tr_getopt) | `size_t` equivalent | OK | |
| 19 | utils.rs:1791,1795 `curl_global_init(.. as c_long)`; web.rs:2154-2176 `curl_share_setopt(.. as i32)` (a C `enum`, int) | | OK | |
| 20 | extern "C" fn pointer types using `usize` for `size_t` (web.rs onDataReceived, remote.rs write_func/parse_response_header) | `usize` == `size_t` | OK | |
| 21 | wire formats: bencode/JSON integers are i64, peer wire lengths u32/u16, UDP tracker fields explicit-width | | OK | no `usize` or `c_long` is serialised anywhere found |
| 22 | clients.rs signed `char` (D-057) | `c_char` | out of scope here | already handled/owned elsewhere |
| 23 | `-sys` crates (bindgen at build time) | `c_long` maps per target automatically | OK | but a 32-bit build needs a target sysroot and C cross toolchain; untested |

Totals: W32: sites 1-6 (+8) = 6 findings (about 25 individual lines: web.rs 15 lines, remote.rs 7 lines, 3 file_posix/file_capacity, 2 torrent_files/makemeta pairs, fmt 2); ONLY: 7 (and 8 if 2038 is ignored); OK: the rest. By module: web.rs 15 lines, remote.rs 7, fmt.rs 2, makemeta.rs 2, blocklist.rs 2, torrent_files.rs 2, file_posix.rs 1, file_capacity.rs 1.

## Proposed unit

Two units; the first is bugs only if 32-bit is declared in scope (OWNER ruling needed, plan marks portability "optional, OWNER to rule"), the second is test-only scaffolding that also needs that ruling.

### PORT-01 (id placeholder BUG-7x) 64-bit-only type assumptions: C `long`, `off_t`, `time_t`, `statvfs`, size accumulators
- Why: the code is correct on the built targets (linux/arm64, linux/amd64) but assumes `long`, `off_t`, `time_t`, `fsblkcnt_t` and `usize` are 64-bit in 6 places (findings 1-8). On any 32-bit Linux target these become ABI mismatches (curl varargs), silent truncations (preallocation above 2 GiB, torrent file sizes above 4 GiB, per-mime sizes), EOVERFLOW (statvfs on large volumes) and a 2038 wrap in log timestamps. Fixes are mechanical and neutral on 64-bit.
- Where/files (sites):
  - `web.rs:1537,1540,1546,1549,1552,1559,1580,1583,1612,1615,1645,1651,1723,1743` and consts `:1276,:1280`: pass `c_long` (cast with `as c_long`, consts typed `c_long`) to `curl_easy_setopt`.
  - `crates/utils/src/remote.rs:4498,4502,4507,4511,4554,4560,4671` and `get_timeout_secs` (`:4614`): same.
  - `file_posix.rs:219`: `posix_fallocate64` with `off64_t` (match `fallocate_fd`).
  - `file_capacity.rs:416-426`: `statvfs64`/`libc::statvfs64`.
  - `torrent_files.rs:677,685`: `UnorderedMap<&[u8], u64>`, `file_size(i)` without cast (check the caller of the map for the `usize` comparison).
  - `makemeta.rs:494,653` (+ `files_` vector and any `usize` size use at `:778-794`): file size as `u64`, drop the `as usize` (clears tag UB-makemeta-002).
  - `blocklist.rs:1023,1091`: `usize::try_from(file_info.size)` with the existing "too small" error on failure.
  - `shim/fmt.rs:291,310`: `time_t::try_from(t)`, return `None`/empty on failure.
- Deps on plan units that rewrite those modules (look-up in `docs/audit/PLAN-units-*.md`, `handover/schedule-3.md` section 2 table): `web.rs` is rewritten by UNS-06 (M) then RW-09 (L, curl crate, deps UNS-06); `remote.rs` by UNS-03 (W), UNS-19 and RW-24 (L, curl crate, deps UNS-19, RW-09); `shim/fmt.rs` by UNS-03 (W) and BUG-50b rest (W, files S/T/R held by C40); `blocklist.rs` by UNS-14 and RW-08 (W, deps UNS-14); `file_posix.rs`, `file_capacity.rs` by the already-done UNS-13a/BUG-36 and open `file_capacity` rows (PLAN-units-bugs.md:279, rustify-dc). `makemeta.rs` by BUG-29 (done) and nothing open; `torrent_files.rs` by BUG-55c and UNS-11 (both open, S/M). So the curl sites (findings 1-2, 22 of about 25 lines) disappear when RW-09 and RW-24 land (the curl crate replaces `curl_easy_setopt`); do not touch them before that unless 32-bit is declared in scope earlier; the rest can go now except `fmt.rs` (after BUG-50b rest/UNS-03) and `blocklist.rs` (after UNS-14/RW-08 or take the two lines now, small hunk) and `torrent_files.rs` (after BUG-55c to avoid a conflict).
- Gates: G0 + `cargo check --workspace --target <32-bit target>` (needs a 32-bit target and C sysroot installed in the dev image first, see PORT-02) + new unit tests (see below) + on 64-bit the unchanged results of `makemeta_test`, `file_capacity` tests, `torrent_files`/`blocklist` tests. New tests (all runnable on 64-bit): `torrent_files` mime-size test with sizes summing above 2^32; `makemeta` builder test with a sparse 5 GiB file size via `TorrentFile::new(.., 5<<30)`; `fmt_strftime_checked` with out-of-range `t` returns None; `try_from` blocklist guard.
- Size: S for rows other than curl (about 8 files, ~40 lines); the curl rows M only if done before RW-09 (22 lines). Recommended: do the non-curl rows as one S unit; let RW-09/RW-24 absorb the curl rows (record that requirement in their unit text: "setopt long args are `c_long`").
- Risk: low; model: sonnet.

### PORT-02 (id placeholder DC-x) optional: 32-bit check lane (only if the OWNER declares 32-bit in scope)
- Why: no gate can catch a regression (finding 1 style) while no 32-bit target is installed; PORT-01 cannot meet its own `cargo check --target` gate without it.
- Where: `docker/dev` image (add `i686-unknown-linux-gnu` or `armv7-unknown-linux-gnueabihf` plus gcc-multilib/`gcc-arm-linux-gnueabihf` and a matching sysroot for bindgen/libevent/openssl/curl), one `scripts/` check wrapper; no change to the production image or `docker-ci.sh` platforms.
- Deps: none; gates: `cargo check --workspace --target <t>` passes at base after PORT-01; size M (dominated by sysroot setup; the vendored C libs, `tr-*-sys` build.rs, must cross-compile). If the sysroot proves too costly, fall back to `cargo check -p transmission-lib --lib --tests --target i686-unknown-linux-gnu` only for the pure-Rust crates, which still catches type errors in `libtransmission` once the `-sys` crates are stubbed (not tried).
- Decision for OWNER: unless 32-bit is wanted, close the "portability" optional row as "audited, 6 latent sites, not a supported target"; PORT-01 non-curl rows are still cheap hygiene.
