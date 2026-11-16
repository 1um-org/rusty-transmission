# A12 core-utils — area review

Reviewer A12 (read-only), branch `port`. The modules are the core-utils set from `docs/audit/areas.md`. Paths are relative to `crates/libtransmission/src/` unless stated otherwise. Line numbers are at the reviewed HEAD.

## Summary

- **Confirmed bugs: 18 new** (critical 0, high 0, medium 3, low 15). Two of the low items are test-only defects (B17, B18).
- **Bugs cited, not repeated.**
  - Ledger items in this area, already in `review/ledger-bugs.md` (A16): UB-utils-002 (`tr_strratio`), UB-crypto_utils-001 (`tr_rand_int(0)`), UB-bitfield-001, UB-tr_arc4-001, UB-observable-001, UB-clients-001/003/004. UB-utils-001 and UB-clients-002 are NOT-A-BUG (A16), and I agree.
  - Cross-area: PW-B1 (`peer-wire.md`) is the remote trigger for the `bitfield::set` invariant break (A12-B14). PW-B4 asks A12 to change `tr_arc4` to slices, which is covered by A12-B1.
- **Rejected haiku claims: 46** (listed in the last section).
- **`unsafe` in the area today: 162 lines** (production 122, tests 40). Per file: utils 31, subprocess_posix 20, crypto_utils 18, crypto_utils_openssl 17, bitfield 9, lru_cache 9, platform 5, log 4, clients 3, error 2, observable 2, tr_arc4 2. Tests: platform_test 20, utils_test 8, subprocess_test 6, crypto_test 4, clients_test 1, subprocess_test_program 1.
- **Estimated removable: about 152** (production ~114, tests ~38).
  - What stays: `curl_global_init`/`curl_global_cleanup` (3), one `strerror_r` funnel (1), the `tzset` test hook (1-2), and the SIGCHLD reaper (0-2) if R1 keeps it.
  - Knock-on removals outside the area: about 30 `unsafe { cstr_to_sv(tr_strerror(..)) }` call sites across crates (via U2), and 4 sites in `open_files.rs` (via R2).
- **Rewrite candidates: 4.**
  - R1: `subprocess_posix.rs` becomes `std::process::Command`.
  - R2: `lru_cache.rs` becomes safe slot handling.
  - R3: `observable.rs` becomes Rc/Weak handles with a re-entrancy-safe emit.
  - R4: the crypto backend (`crypto_utils_openssl.rs`, plus the libb64/hex/rand parts of `crypto_utils.rs`) moves to RustCrypto `sha1`/`sha2` + `getrandom` + `base64`. This drops `tr-openssl-sys` and `tr-libb64-sys`.
- **Module-level findings missed by the per-file pass:**
  - `observable` is not re-entrancy-safe, and every torrent removal hits this (B3).
  - About 28 safe `pub fn`s dereference caller raw pointers (B1).
  - `tr_strerror` is a funnel that concentrates unsafe in its callers instead of removing it, and it is not thread-safe (B16).
  - `tr-openssl-sys`, `tr-libb64-sys` and `tr-wildmat-sys` are used only by this area, so the area alone decides whether these C dependencies can be dropped.

## Confirmed bugs

| id | severity | where | what | fix sketch | regression test | upstream-inherited |
|---|---|---|---|---|---|---|
| A12-B1 | medium (soundness) | **Safe `pub fn`s that read or write through caller raw pointers:**<br>`log.rs:564` `tr_logFreeQueue` (`Box::from_raw`), `:649` `tr_logAddMessage` (stores the pointee as `&'static [u8]` in the static `counts` map, `:715`)<br>`utils.rs:583` `tr_locale_set_global`, `:830-855` `tr_strv_to_buf`, `:860-866` `tr_wildmat`, `:1551` `tr_env_key_exists`<br>`error.rs:115` `set__3`<br>`crypto_utils.rs:1009` `tr_crc32c`, `:1023` `tr_rand_buffer_std`, `:1057` `tr_rand_buffer`<br>`crypto_utils_openssl.rs:252,316` `tr_sha1/256::add`, `:358,372,395` x509 fns, `:414` `tr_rand_buffer_crypto`<br>`clients.rs:1186` `tr_clientForId`<br>`bitfield.rs:769` `set_raw`, `:804` `set_from_bools`<br>`platform.rs:345,393` `*ToBuf`<br>`subprocess_posix.rs:216` `tr_spawn_async` (argv read to a NULL by execvp)<br>`tr_arc4.rs:50,62,97` `new__2`, `init`, `process` | Safe code can trigger UB: out-of-bounds access, double free, or a dangling `'static` key. Today every caller passes valid buffers, but the type system enforces none of it. | Use slices, `&CStr` or `&'static str` (`tr_logAddMessage(file: &'static str, ..)` from `file!()`), and an owned `Vec<tr_log_message>` instead of the list plus `tr_logFreeQueue`. Use `&[&CStr]` for argv and `&mut [u8]` for random buffers. Keep an `unsafe fn` only where a C ABI needs it (none does today). Delete the dead x509 and `*ToBuf` fns (see TEST-ONLY). | The compiler enforces the new signatures. The existing crypto, clients, bitfield, subprocess and `tests/log_queue.rs` tests pass unchanged. | n |
| A12-B2 | medium (memory safety) | `utils.rs:1261-1289` (`tr_truncd`) | The function writes NUL at `pt + decimal_places + 1` into a 128-byte stack buffer with no bound. `tr_truncd(x, 2)` with `|x|` in about 1e124..1e126 puts `.` at index 124-126, so the write goes past `buf[127]`. A negative `decimal_places` wraps to a huge offset. Either way this is a stack overflow write from a safe `pub fn`. Production callers (`tr_strpercent`, `:1300,1309`) pass x < 100, so it is latent. | Format into a `String` with `{:.15}`, find `.` with `find`, then `truncate(dot + dp + 1)` (`dp == 0` means truncate at the dot). Parse the result with `str::parse::<f64>`. This removes the 5 unsafe sites. Clamp a negative `dp` to 0. | `tr_truncd(1.5e125, 2)` and `tr_truncd(1.0, -3)` return finite values under ASan/Miri. The existing `truncd` table (`tests/utils_test.rs:370-384`) is unchanged. | y |
| A12-B3 | medium (soundness) | `observable.rs:154-167` (`observe` captures `*mut Self`), `:175-183` (`emit` holds `iter_mut()` while observers run), `:157` (static key counter). Trigger: `peer_mgr.rs:2221` (swarm observes `doomed_`) and `peer_mgr.rs:2844-2857` (`on_torrent_doomed` frees the swarm, which drops its tags, which call `(*this).remove(key)`) | **(a)** During `doomed_.emit` (`torrent.rs:4035`) the observer removes itself from the `BTreeMap` that `emit` is iterating. That is a second `&mut` to the map plus a removal under a live `IterMut`. It is UB in form. It happens on every torrent removal and only "works" because the swarm is the single observer. **(b)** `observe` is safe, but a `SimpleObservable` moved after `observe` leaves every tag pointing at the old address, so dropping the tag is a use-after-free from safe code. **(c)** The per-type static key counter is unsynchronized, through `shim::TypeMap` unsafe. | Rewrite R3. Hold observers in `Rc<RefCell<BTreeMap<Key, Rc<RefCell<Observer>>>>>`, the tag holds a `Weak` plus the key, and the key counter is a field. `emit` clones the `Rc` observer list first (a snapshot), then calls each one, skipping any that was removed meanwhile. Delete the dead `new_move`/`operator_move_assign` (this also resolves UB-observable-001). Add `#[must_use]` on `observe`. | Unit tests (run under Miri): (1) an observer that drops its own tag inside `emit`; (2) observe, move the observable, drop the tag; (3) two observers where the first removes the second, so the second is not called. The torrent remove tests and the swarm smoke tests stay green. | y (a: iterator invalidation is also UB in upstream); n (b, c) |
| A12-B4 | low (soundness) | `crypto_utils.rs:301-310` (`tr_rand_obj<T: Copy>`: `mem::zeroed` then random bytes over `T`), `:390-404` (`tr_salt_shaker<T: Copy>` refill) | The generic bound allows `bool`, `char`, `NonZero*`, references and enums, and random bytes in those types are UB. Every current instantiation is an integer or a byte array (`announcer_udp.rs:135`, `torrent.rs:388`, `tr_lpd.rs:295`, `session_id.rs:287`, `peer_mse.rs:418`, `tr_dht.rs:1137`, `crypto_utils.rs:663`), so it is latent. | Add a sealed `RandBytes` trait, implemented for `u8..u64`, `usize` and `[u8; N]` via `from_ne_bytes`, and use it as the bound for both. This needs no `zeroed` (std only). | A compile-fail doc test for `tr_rand_obj::<bool>()`. The existing `crypto_test` rand tests pass. | n |
| A12-B5 | low | `utils.rs:743-819` (`tr_file_save`) | **(a)** `umask(0)` then restore (`:776-779`) is process-global. A file another thread creates in that window gets mode `0666`/`0777`. **(b)** On a write, close or rename failure, `.tmp.XXXXXX` is left on disk (`:800-815`). **(c)** A `tr_sys_file_write` that succeeds with 0 bytes (`:798-806`) loops forever. | Create the temp file with `OpenOptions::new().write(true).create_new(true).mode(0o666)` and a random suffix, retrying on `AlreadyExists`. The kernel then applies the umask, so `umask` and `fchmod` are gone (3 unsafe). Unlink `tmp` on every failure path. Treat `n_written == 0` as `EIO`. Record as DEV. | Unit: save into a read-only dir, or force a rename failure: no `*.tmp.*` remains. Mode test: with umask 022 the result is `0644`. A fake writer returning 0 errors out. | y |
| A12-B6 | low | `utils.rs:647-720` (`tr_file_read`) | **(a)** The failure check (`:665-668`) tests the caller's `error` object, not the result of `tr_sys_path_get_info`. A stale error makes a good read fail. This is reachable through `tr_variant_serde::parse_file` (`variant.rs:2467`), which passes its persistent `self.error_` and does not reset it. **(b)** `info.size as usize` (`:715`) truncates on 32-bit targets, and the read then writes `info.size` bytes into the smaller buffer. | Branch on `info` (an `Option`) and keep the error only as an output. Use `usize::try_from(size)` and return `EFBIG` on overflow. Better still, return `Result<Vec<u8>, tr_error>`. | Reuse one `tr_variant_serde` for a failing parse then a good `parse_file`: the second succeeds. Pre-set an `error` and call `tr_file_read` on a valid file: it returns true. | y |
| A12-B7 | low | `utils.rs:1217-1252` (`tr_num_parse_range`), callers `crates/utils/src/remote.rs:1058,1218,1345` | Input such as `"1-3,x"` is accepted silently as `[1,2,3]`, which contradicts the doc comment (`:1213`). `"1-2147483647"` expands into about 8 GiB of `i32` and aborts on OOM. Both come from `transmission-remote` arguments. | Return an empty `Vec` on any malformed fragment and print "Invalid range" in remote. Cap the expansion: the remote callers know the file count or 7 days, so pass a `max` and clamp. Fix the doc comment. Record as DEV. | `tr_num_parse_range(b"1-3,x")` is empty. `remote -g 1-2147483647` exits with an error, not OOM. |  y |
| A12-B8 | low (security) | `crypto_utils.rs:695-698` (`tr_ssha1_matches`), used for the RPC password at `rpc_server.rs:1584` | The salted-hash compare is a slice `==`, which returns early on the first differing byte. It is a timing side channel on the RPC password hash (reduced by the anti-brute-force limit). | Compare in constant time: `a.len() == b.len() && a.iter().zip(b).fold(0, \|acc, (x, y)\| acc \| (x ^ y)) == 0` (std, wrapped in `std::hint::black_box`). Alternatively use the `subtle` crate (established, `no_std`, no unsafe). | Unit: equal and unequal inputs give the same results as before. A comment states the constant-time intent. | y |
| A12-B9 | low | `crypto_utils_openssl.rs:211-236,275-300` (`EVP_MD_CTX_new` not null-checked before `EVP_DigestInit_ex`), `:190-203` (`EVP_DigestFinal_ex` failure is only `TR_ASSERT`ed, so release builds return a zeroed digest), `:414-430` (`length as i32`: a length above `u32::MAX` wraps to a small positive value, so only part of the buffer is filled and success is reported) | Errors on the OpenSSL path are dropped or turned into wrong values. | Fixed by R4: a pure-Rust hash cannot fail, and `getrandom` takes `&mut [u8]` of any length. Without R4: panic via `handle_alloc_error` on a null ctx, return `Option<Digest>` from `finish`, and call `RAND_bytes` in `i32::MAX` chunks. | Unit: `tr_rand_buffer` over a buffer of `(1 << 32) + 16` bytes (or a chunking seam) touches the last bytes. | y |
| A12-B10 | low | `clients.rs:1138-1139` (`-WT`/`-WT-`), `:1163-1164` (`M`/`Mbrst`), `:1168-1169` (`Q`/`QVOD`), lookup `:1249-1258` | `equal_range` returns every entry whose prefix matches, and the code takes `eq_begin`, the shortest prefix. So `Mbrst…`, `QVOD…` and `-WT-…` ids are named "BitTorrent", "Queen Bee" and "BitLet x.y", and `burst_formatter`/`qvod_formatter` never run. | Within `[eq_begin, eq_end)` take the entry with the longest `begins_with` (the last one, because the table is sorted). Record as DEV. | `tr_clientForId("Mbrst1-2-3--…")` gives "burst! 1.2.3". `"QVOD0054…"` gives "QVOD 54". `"-WT-…"` gives "BitLet". The existing `clientForId` table is unchanged. | y |
| A12-B11 | low | `clients.rs:632` (blizzard), `:801` (transmission `id[3] <= '3'`), `:1211` (BitSpirit) | Values go through `c_char`, so the same peer id gives a different client string on the amd64 and the arm64 Docker images when a byte is >= 0x80. Example: `-TR\x80…` takes the 2.x branch on x86 and the 3.x branch on arm64. | Use `u8` everywhere (the arm64 behaviour), and record as DEV. | Ids with `0x80..0xFF` in the version bytes give the same string on both architectures (in a unit table). | y |
| A12-B12 | low | `bitfield.rs:658-668` (`set_true_count`), reached via `set_raw` (`:796`) and `set_from_bools` (`:835`) with 0 bits, for example a 0-byte BITFIELD message before the metadata arrives (`peer_msgs.rs:3396-3401`) | With `bit_count_ == 0` and `n == 0`, both hints are set. `has_all()` is then true, `percent()` is 1.0, and the peer is marked a seed (`peer_msgs.rs:3402-3404`). | In `set_true_count`, set `have_all_hint_ = bit_count_ > 0 && n == bit_count_`. `set_has_all()` still sets the hint explicitly, so magnet HAVE_ALL is unaffected. | `tr_bitfield::new(0)` + `set_raw(&[])`: `has_all()` is false and `has_none()` is true. `bitfield_test` is unchanged. | y |
| A12-B13 | low | `bitfield.rs:408-530` (`count_flags__2`), `:537-544` (`count__2`); reachable via `completion.rs:624-646` `amount_done` with `n_tabs` > block count (`blocks_per_tab == 0`), from the public `tr_torrentAmountFinished` (`torrent.rs:5773`) | With `end <= begin` only a `TR_ASSERT` guards the range. In release, `count(5,5)` returns the popcount of bits 5-7, `count(0,0)` counts the whole array, and `has_all` returns `end.wrapping_sub(begin)`. `amount_done` then divides by 0 (`inf`/NaN tabs). | In `count__2`, `if begin >= end { return 0 }` and clamp `end` to `bit_count_`. In `amount_done`, clamp `n_tabs` to the block count or give empty tabs 0. | `count__2(5,5) == 0` and `count__2(7,3) == 0` on a partial bitfield. `amount_done` with `n_tabs = blocks + 3` returns only finite values. | y |
| A12-B14 | low | `bitfield.rs:843-905` (`set` grows the array past `bit_count_` and increments `true_count_`), `:769-799` (`set_raw` masks spare bits only when `byte_count` equals the needed size, so a longer buffer from `resume.rs:1060,1327` counts the junk bits) | `true_count_` can exceed `bit_count_`. `count()` and `percent()` then exceed the size, and `has_all()` stays false while all bits are set. PW-B1 is the remote trigger (HAVE before metadata). A corrupt resume file is another. | `set_raw`: `flags_.truncate(needed)` when `bit_count_ > 0`, then mask. `set`/`set_span`: ignore `nth >= bit_count_` when `bit_count_ > 0`. The no-metainfo case is bounded by the PW-B1 cap (coordinate with A01). | `set_raw` with a buffer 2 bytes too long and all bits set: `count() == size()` and `has_all()`. Plus the PW-B1 test. | y |
| A12-B15 | low | `subprocess_posix.rs:54-66` (handler), `:229` (`signal`), `:248-259` (pipe + separate `fcntl`), `:101-126` (child allocates after `fork`), `:156-205` (non-EINTR `read` error returns `Ok`) | **(a)** The SIGCHLD handler does not save or restore `errno`, so an interrupted thread can read `ECHILD` from an unrelated failed call. **(b)** `signal` replaces any existing handler, and `waitpid(-1)` reaps every child of the process. **(c)** The pipe is not created `O_CLOEXEC` atomically. **(d)** The child calls `malloc` between `fork` and `exec`, which can deadlock in a multithreaded process. **(e)** A read error on the status pipe reports a successful spawn. | Rewrite R1 (`std::process::Command`: CLOEXEC pipes, no allocation after fork, exec errors reported). Reap with a detached waiter thread per child, which removes the SIGCHLD handler and the global `waitpid(-1)`. Without R1: save and restore errno in the handler, use `pipe2(O_CLOEXEC)`, return `Err` on a read error. | The existing `SubprocessTest` suite (`tests/subprocess_test.rs`, 6 spawn tests incl. missing exec and cwd). New: spawn 50 children, then assert no zombies remain (via `/proc` or `waitpid(pid, WNOHANG) == -1/ECHILD`). | y |
| A12-B16 | low | `utils.rs:871-886` (`tr_strerror` → `libc::strerror`); called off the session thread via `error.rs:166-175` `set_from_errno`, for example verify-thread file errors | `strerror` is not thread-safe: glibc formats an unknown errno into a static buffer. The function also returns a raw pointer, so about 30 callers across crates need `unsafe { cstr_to_sv(..) }`. | `pub fn tr_strerror(e: i32) -> Vec<u8>` (or `Cow<'static, str>`) built with `libc::strerror_r` (the XSI variant via `libc`) into a local buffer, falling back to "Unknown Error". This is one unsafe in one funnel. std's `io::Error` Display adds " (os error N)", which would change wire-visible messages, so std alone does not fit. | Unit: `tr_strerror(ENOENT)` equals the old text. 8 threads each call `tr_strerror(9999)` 10k times and every result is well-formed. | y |
| A12-B17 | low (test) | `tests/bitfield_test.rs:736-738` | After `b &= a`, the test checks `a.percent()` (unchanged at 0.1), so the result of `&=` into `b` is never checked. The same weak assertion is in upstream `bitfield-test.cc:434-435`. | Add `EXPECT_NEAR(0.05, b.percent(), 0.01)` and keep the `a` check. This strengthens the test and removes nothing. | The test itself. | y |
| A12-B18 | low (test) | `tests/utils_test.rs:414-436` (`TR_TEST_ENV` left at "135"), `log.rs:851-861` (TZ left as "UTC"), `tests/platform_test.rs:53-231` (HOME/XDG_* not restored on panic), `tests/subprocess_test.rs:425-428` | Tests mutate the process environment and do not restore it. Isolation depends on `RUST_TEST_THREADS=1` in `.cargo/config.toml`, which uses `force = false`, so a user's environment can override it. Upstream runs each gtest case in its own process. | Add an `EnvGuard` in `tests/test_fixtures.rs` that sets the variable and restores it on drop, via `std::env::set_var`/`remove_var` (safe in edition 2021). Use it at all these sites. This removes 25 unsafe blocks. Set `force = true`. | Run `cargo test` with `RUST_TEST_THREADS=4` twice, with no failures. |  n |

## Unsafe removal

The replacement order follows the user rule: std, then an established crate, then port or adopt. Wire compatibility is kept in every case.

| # | where | removable | enabling refactor | choice and justification | dependencies |
|---|---|---|---|---|---|
| U1 | `utils.rs:153,169`, `:898`, `crypto_utils.rs:862,866,936,970`, `clients.rs:1288` (libc `tolower`/`toupper`/`isspace`/`isxdigit`/`isprint`) | 8 | `u8::make_ascii_lowercase`, `to_ascii_*`, `is_ascii_hexdigit`, `(0x20..=0x7e).contains`, and `isspace` as `matches!(c, b' ' \| b'\t'..=b'\r')` (this keeps `\v`) | (1) std. The output is identical in the C locale. The only difference is under 8-bit locales, which are deterministic now. Record as DEV. | none |
| U2 | `utils.rs:871-886` `tr_strerror`, `error.rs:173`, `subprocess_posix.rs:88`, plus about 30 caller sites in other areas | 2 here, about 30 elsewhere | Return owned bytes (B16) | (1) std rejected: `io::Error` Display appends " (os error N)", which changes the message text. So one `libc::strerror_r` call stays. libc is the established FFI crate. | callers in all areas (mechanical) |
| U3 | `utils.rs:1551-1612` (`getenv` ×3), `platform.rs:166-179` (`getpwuid_r` ×3) | 6 | `std::env::var_os` with `OsStr::from_bytes`. `getHomeDir`: keep the `HOME`-non-empty check, then call `std::env::home_dir()` (not deprecated on 1.91) | (1) std. The same POSIX lookups, and std handles growth of the `ERANGE` buffer. | tests switch to `std::env::set_var` (B18) |
| U4 | `utils.rs:776-782` (umask/fchmod) | 3 | `OpenOptions` `create_new` + `mode(0o666)` (B5) | (1) std, `std::os::unix::fs::OpenOptionsExt`. | `tr_sys_file_open_temp` (disk-io A09) stays for other users |
| U5 | `utils.rs:1496-1540` (htonll/ntohll union + `htonl`) | 6 | `u64::to_be()` / `u64::from_be()` | (1) std. | `tr_buffer.rs:299,584` |
| U6 | `utils.rs:294,303,981,1278-1288,1267-1272,1828,1898` | 9 | `slice::from_ref`, `&sv[..n]`, the `String`-based `tr_truncd` (B2), and deleting the dead `begin_ch` arithmetic | (1) std. | none |
| U7 | `utils.rs:830-866` (`tr_strv_to_buf`, `tr_wildmat` derefs), `utils.rs:865` (wildmat FFI) | 5 + the FFI call | `&mut [u8]` out parameter. Wildmat: (1) std has nothing. (2) `glob::Pattern` and `wildmatch` differ (no `[^…]`, no `\` escape), and the RPC whitelist strings are user config, so they would break compatibility. (3) Port `wildmat.c` (about 120 lines, frozen algorithm) to safe Rust. Recommended over adopt-and-improve, because the code is tiny and stable. | (3) port, then remove `tr-wildmat-sys` after a differential test against the C version (proptest or fuzz over `*?[]^\` patterns). | `rpc_server.rs` (A10) callers |
| U8 | `crypto_utils.rs:755-799` (libb64 ×7) | 7 | `tr_base64_encode/decode` on the `base64` crate | (1) std has no base64. (2) `base64`: hundreds of millions of downloads, maintained, `#![forbid(unsafe_code)]`, no advisories. Encode is `STANDARD.encode`, the same as libb64 with the line breaks stripped. Decode needs a parity shim: drop non-alphabet bytes (libb64 skips them, including `=`), drop a lone trailing char (`len % 4 == 1`), then decode with `DecodePaddingMode::Indifferent` and `decode_allow_trailing_bits(true)`. Differential fuzz against libb64 before deleting `tr-libb64-sys`. | RPC `metainfo` path (A10), `peer_msgs`/`tr_udp` callers |
| U9 | `crypto_utils_openssl.rs` (17), `crypto_utils.rs:1036-1045` | 17 + 3 | R4 | SHA-1/SHA-256: (1) none in std. (2) RustCrypto `sha1` + `sha2`: very widely used, actively maintained, no open advisories. Their unsafe is confined to SIMD/SHA-NI backends behind `cpufeatures`. Digests are bit-identical. RAND: (1) no stable CSPRNG in std. (2) `getrandom`: the de-facto standard, used by `rand`, and its only unsafe is the syscall. The x509 fns are dead (no caller), so delete them. Result: `tr-openssl-sys` is removed. | piece verify and handshake hashing (A01/A09) perf check; `rpc_server` ssha1 |
| U10 | `crypto_utils.rs:304` (`tr_rand_obj` zeroed), `:828,870,1016` (hex walk and crc32c pointer) | 4 | sealed `RandBytes` trait (B4); `&[u8]` / `&mut [u8]` signatures | (1) std. | `peer_mgr.rs:1795,1876` crc callers |
| U11 | `clients.rs:98` (shim `format_to_n` raw write), `:1191` | 2 | `format_into` writes through `std::io::Write for &mut [u8]` (a `Cursor`). `tr_clientForId(&mut [u8], id)`, or return `Vec<u8>` | (1) std. | `handshake.rs:1295`, `peer_msgs.rs:4668`, `values.rs:206,518,531,544` |
| U12 | `bitfield.rs:338,347,374-381,772,821,983,1027` | 9 | `&mut [u8]` + `fill`, `iter().map(count_ones).sum()`, `set_raw(&[u8])`, `set_from_bools(&[bool])` | (1) std. | `handshake.rs:1194`, `peer_msgs.rs:3401`, `resume.rs:1060,1327`, `completion.rs` (`set_from_bools`) |
| U13 | `lru_cache.rs` ×9 | 9 (+4 in `open_files.rs`) | R2 | (1) std. | `open_files.rs` (A09) |
| U14 | `observable.rs:157,165` | 2 | R3 | (1) std (`Rc`/`Weak`/`RefCell`). | torrent R1 in `torrent.md` (observer signature), peer_mgr/session subscribers |
| U15 | `subprocess_posix.rs` ×20 | 18-20 | R1 | (1) std `process::Command` (fork/exec/env/cwd/exec-error pipe) plus a waiter thread. 2 remain only if the SIGCHLD reaper is kept. | `torrent.rs:3722` (done script) |
| U16 | `log.rs:570,658` | 2 | `tr_logGetQueue() -> Vec<tr_log_message>`, `file: &'static str` | (1) std. | `crates/daemon/src/daemon.rs:747-778`, `tests/log_queue.rs` |
| U17 | `log.rs:834-836,851-860` (test `extern tzset`, `set_var`) | 1-2 | use `libc::tzset`. `set_var` is safe in edition 2021. Better: make `tr_logGetTimeStr` take a UTC offset seam | (1) std plus libc. | none |
| U18 | `error.rs:118` | 1 | `set__3(code, Option<&CStr>)` | (1) std. | callers |
| U19 | `platform.rs:349,517` | 2 | delete the dead `*ToBuf` (see TEST-ONLY) and use the `b"/usr/local/share"` literal | (1) std. | none |
| U20 | `tr_arc4.rs:83,106` | 2 | `init(&[u8])`, `process(&[u8], &mut [u8])` plus an in-place variant | (1) std. A crate (`rc4`, RustCrypto) is not needed for 40 lines. | `peer_mse.rs:481,499` (PW-B4) |
| U21 | tests: `platform_test` 20, `utils_test` 8, `subprocess_test` 6, `crypto_test` 4, `clients_test` 1, `subprocess_test_program` 1 | about 38 | `EnvGuard` (B18); slice compares in place of `memcmp`/`strstr`; `CStr::from_bytes_until_nul`; `io::Error::from_raw_os_error` for test messages; `std::fs::remove_file` | (1) std. | follows the production API changes |

## Rewrite candidates

**R1. `subprocess_posix.rs` (321 lines, 20 unsafe).**
- Why rewrite rather than patch: the fork/pipe/exec/errno protocol is hand-rolled and carries five latent defects (B15). Each defect would need its own careful libc fix. std already solves all of them.
- Target design:
  1. `tr_spawn_async(argv: &[&[u8]], env: &BTreeMap<&[u8], &[u8]>, work_dir: &[u8]) -> Result<(), tr_error>`.
  2. Build a `Command` with `.envs(env)` and `.current_dir(work_dir)` when it is non-empty, then call `.spawn()`.
  3. Map an `io::Error` to `tr_error` with the code from `raw_os_error()` and the message from `tr_strerror` (U2), so the messages stay identical.
  4. Hand the `Child` to `std::thread::spawn(move || { let _ = child.wait(); })`. This reaps only our own children and removes the SIGCHLD handler.
- Risk: low to medium. One thread per spawned script (scripts are rare). Exec error timing is unchanged (std reports exec failure synchronously).
- Behaviour kept by: `tests/subprocess_test.rs` (args, env, cwd inherit/override, missing exec), the done-script swarm runs, and a new zombie-count test.

**R2. `lru_cache.rs` (293 lines, 9 unsafe).**
- Why rewrite: the file is a line-by-line raw-pointer transliteration, and every unsafe block exists only to mirror `Entry*`.
- Target design:
  1. `entries: [Entry; N]`.
  2. `fn find(&mut self, key) -> Option<&mut Entry>`.
  3. `get(&mut self, key) -> Option<&mut Val>` (it bumps the sequence).
  4. `add` takes the free slot as `iter_mut().min_by_key(|e| e.seq)` (the first minimum, the same as `min_element`).
  5. `erase_if` uses `iter_mut().filter(..)` and resets in place.
  6. Delete `contains`, `find__2` and `erase__2`, and use a single `impl` block.
- Risk: low.
- Behaviour kept by: `open_files` users (`tests/open_files_test`, if present, plus `move`/`rename` tests), the disk-compat suite, and new unit tests for eviction order (LRU, ties go to the lowest index).

**R3. `observable.rs` (229 lines, 2 unsafe; B3).**
- Why rewrite: the soundness problems sit in the core design (a raw self pointer in the tags, `iter_mut` across callbacks), not in single lines.
- Target design:
  1. `SimpleObservable<Args> { inner: Rc<RefCell<Inner<Args>>> }` with `Inner { next_key, observers: BTreeMap<Key, Rc<RefCell<Box<dyn FnMut(Args)>>>> }`.
  2. `observe` returns `ObserverTag { weak, key }`, and the tag's `Drop` removes the key if the `Weak` upgrades.
  3. `emit` snapshots the observer `Rc`s, releases the borrow, then calls each observer still present.
- Risk: low to medium. The rewrite must agree with torrent R1 (observers take ids) on the callback signature, and ordering stays key-sorted as today.
- Behaviour kept by: the B3 tests under Miri, the torrent add/remove/magnet tests, and swarm smoke.

**R4. Crypto backend (`crypto_utils_openssl.rs` 430 lines; plus `crypto_utils.rs` libb64/hex/rand parts; 35 unsafe).**
- Why rewrite: the OpenSSL shim is FFI around primitives that safe crates provide bit-identically. It carries B9, and it keeps two C dependencies alive only for this area.
- Target design:
  1. `tr_sha1`/`tr_sha256` become thin newtypes over `sha1::Sha1` / `sha2::Sha256`: one generic `Digester<D: Digest>` with `add(&[u8])`, `finish() -> [u8; N]` and `clear()`.
  2. `tr_rand_buffer(&mut [u8])` calls `getrandom::fill`, keeping the mt19937 fallback on error.
  3. Base64 moves to U8.
  4. Hex uses `chunks_exact(2)`.
  5. Delete the dead x509 fns.
- Risk: medium on performance only (piece hashing). Use the `sha1` `asm`/SHA-NI auto-detection, and benchmark verify against the OpenSSL build.
- Behaviour kept by: `tests/crypto_test.rs` (known vectors, ssha1, base64 round-trips), `handshake_test`, the verify/completion tests, rpc-diff (`torrent-add` metainfo base64), and the swarm runs.

Not rewrite candidates:
- `utils.rs` (the haiku said yes for part 2): it is a grab-bag of independent helpers, so U1-U7 and B2/B5/B6/B7 as local changes are enough.
- `bitfield.rs`: local changes (U12, B12-B14) preserve the wire bit order and the hints with less risk.
- `log.rs`: U16 is a two-function API change.
- `clients.rs`, `platform.rs`, `tr_arc4.rs`, `error.rs`, `history.rs`.

## Rustification

- `utils.rs:189,256-268,977,1738`: replace the `usize::MAX` "not found" sentinels with `Option<usize>` (`position`, `split_once`-style `tr_strv_sep`).
- `utils.rs:273-305`: change the `tr_strv_sep__*(&mut sv, &mut token) -> bool` out-parameters to `Option<(&[u8], &[u8])>` or an iterator.
- `utils.rs:234-253`: `tr_compare_3way` returning `i32` becomes `Ord::cmp` → `Ordering`. There are 26 callers in announcer, net, peer_mgr and wishlist (cross-area, mechanical).
- `utils.rs:647,743`: `tr_file_read` and `tr_file_save` return `Result<_, tr_error>`, which removes the `local_error` dance (`:652-662`).
- `utils.rs:932-951`: `tr_getRatio` returns the float sentinels `TR_RATIO_NA`/`TR_RATIO_INF`. Keep them at the RPC boundary (wire values) and use an enum internally only if it helps. Low priority.
- `utils.rs:1234-1243`: `values.extend(range.low..=range.high)` replaces the overflow-guarded loop. `utils.rs:1248`: `sort_unstable()`. `:1177-1186`: `strip_prefix`.
- `utils.rs:1373-1439`: bind `error.as_mut().unwrap()` once.
- `log.rs:54-62`: make `tr_log_level(pub u8)` + consts a `#[repr(u8)] enum` with `Ord`. `log.rs:808-828`: `iter().find`. `log.rs:422-434`: use a single struct literal. `log.rs:586,639`: `tr_logGetTimeStr` returns a `String`.
- `error.rs:27-34`: `#[derive(Default)]`. `error.rs:40-121`: use `with_code`/`set(impl Into<Vec<u8>>)` instead of the `__2`/`__3` name suffixes. `error.rs:126-130`: plain `splice`.
- `crypto_utils.rs:128-248`: replace the variadic-template emulation (`tr_sha1__Arg/Args`, tuple macros) with `digest(parts: &[&[u8]])`.
- `crypto_utils.rs:390,468`: `tr_salt_shaker` implements `Iterator`, and `tr_urbg` gets `next()`. `crypto_utils.rs:423,481`: drop the `#[derive(Copy)]` on the stateful RNG buffers (a copy silently replays the stream; there is no copy site today). `crypto_utils.rs:670,774`: use `map`/`filter().collect()`.
- `clients.rs:1258`: `formatter: fn(..)` instead of `Option` (it is always `Some`). `clients.rs:1217-1256`: replace `Compare` and `shim::equal_range` with `partition_point` (see B10). `clients.rs:183-210`: `base62str` becomes a `match`. `clients.rs:220-223`: `strint` derives the span from the slice length.
- `bitfield.rs:214-1164`: remove the `as i32` promotion casts on `u8` ops. `bitfield.rs:1047,1093`: implement `BitOrAssign<&Self>`/`BitAndAssign<&Self>`. `bitfield.rs:306-321`: `usize::div_ceil`.
- `lru_cache.rs`, `observable.rs`, `subprocess_posix.rs`: see R1-R3. Also add `#[must_use]` on `observe` (`observable.rs:154`).
- `platform.rs:487`: `LinkedList` becomes `Vec`. `platform.rs:523`: `split(\|&b\| b == b':')`. `platform.rs:187-559`: return `Option<Vec<u8>>` instead of using an empty `Vec` as the "absent" sentinel.
- `tr_arc4.rs:62-158`: use `self.s_.swap(i, j)` and `u8::wrapping_add` instead of the `i32` promotion casts and the `while ({..})` emulation of `length--`.
- `history.rs:81-97`: iterator `fold`, and merge the `impl` blocks.
- Remove `#[repr(C)]` where no C reads the layout: `log.rs:92`, `error.rs:147`, `bitfield.rs:266`, `clients.rs:906`, `observable.rs:120,210`, `crypto_utils.rs:123,209,421,479`, `tests/clients_test.rs:41`.
- Tests: `operator_bit*_assign` becomes `|=`/`&=`. Replace the `while i < n { …; i = i.wrapping_add(1) }` loops with `for` loops (`bitfield_test`, `crypto_test`, `clients_test`, `utils_test`, `subprocess_test_program`). `tests/subprocess_test.rs:93-109`: `getline` returns `Option<Vec<u8>>`.

## Simplification (DRY/YAGNI/KISS, complexity)

- `utils.rs:676,708,726`: the three identical `tr_logAddError!` blocks in `tr_file_read` become one helper. `utils.rs:146-173`: `tr_strlower`/`tr_strupper` become one function, or use std directly (U1).
- `utils.rs:1622-1717`: the `tr_net_init_mgr` singleton (a `OnceLock<Box<ZST>>` with a `Drop` that never runs) duplicates the `Once` in `tr_lib_init`. Call `curl_global_init` directly inside `call_once`. (`curl_global_cleanup` at exit is optional, so this is not a bug.)
- `utils.rs:1297-1315`: one `match` on the precision. `utils.rs:1403-1432`: one `tr_sys_path_rename` call. `utils.rs:1269,1823,1900`: dead stores. `utils.rs:56-60`: the identity `__!` macro.
- `utils.rs:1884-1892`: the f32 `tr_num_parse__Float` impl is unused. Remove it (YAGNI). This also removes the haiku-flagged double rounding.
- `utils.rs:1346` `tr_file_move` (about 10 branches), `utils.rs:743` `tr_file_save` (about 8): flatten them with `Result` + `?`.
- `log.rs:154-206`: one macro arm per level instead of six copies. `log.rs:680-747`: an errno save/restore RAII guard (3 copies). `log.rs:598,596-608`: dead `Fmt` and the dead `HasTmGmtoff` else branch. `log.rs:764-801`: a `match` replaces `LogKeys` + `keysAreOrdered`. `log.rs:649` `tr_logAddMessage` (about 9 branches): split out the repeat limiter.
- `crypto_utils.rs:106/192, 886/903, 920/954, 821/850`: the sha1/sha256 twins (digest, to_string, from_string, the `Hex` table) become one generic helper each. `crypto_utils.rs:35-39`: duplicate import and a glob import of the empty fallback module. `crypto_utils.rs:736`: `base64AllocSize * 8` over-allocates 8x (safe, so not a bug); this goes with U8.
- `crypto_utils_openssl.rs:211-335`: the identical sha1/sha256 impls (R4). `:80-104`: use `Once`. `:178`: a redundant 0-length guard.
- `clients.rs:503-554`: `three/four_digit_formatter`, `amazon`/`aria2`, and the repeated name fallback become shared helpers. `clients.rs:1186` (about 9 branches) and `:309` `decodeShad0wClient` (about 14): extract the `%XX` fallback and the shad0w number parser.
- `bitfield.rs:957-1038`: `set_span` duplicates its set and clear branches; use one pass parameterised by the fill byte (about 12 branches, depth 4). `bitfield.rs:1047-1171`: `|=`, `&=` and `intersects` share one byte-op helper. `bitfield.rs:477-501`: replace the hand-unrolled accumulator with `sum()`. `bitfield.rs:356-362`: `doPopcount` becomes `count_ones`.
- `platform.rs:146,197,306,407,417,493`: one `env_nonempty(key) -> Option<Vec<u8>>` helper (6 copies). `platform.rs:2,108`: unused or duplicate imports. `platform.rs:403` `tr_getWebClientDir` (about 8 branches, depth 4): split candidate building from probing. `platform.rs:403`: the `session` parameter is unused.
- `subprocess.rs:1`: dead `use crate::*`. `error_types.rs:34`, `tests/platform_test.rs:9`: redundant `use libc;`.
- `observable.rs:179`: unused `tag` binding. `observable.rs:197-199`: the bool-to-usize assert.
- `lru_cache.rs:82`: dead store. `lru_cache.rs:172,288`: literals that duplicate `InvalidSeq`.
- `bin/subprocess-test.rs:3-28`: 14 crate-wide `allow`s, including `clippy::all`, hide warnings in the included test program. Narrow them.
- Tests:
  - `tests/clients_test.rs:155-232`: one `name(id)` helper. The comment at `:235` is wrong: upstream prints the first 8 bytes with `%XX`, not "the raw id".
  - `tests/subprocess_test.rs:240-603`: one spawn helper and one strerror helper. `:193-197`: replace the struct state with consts.
  - `tests/utils_test.rs:66-151,370-384`: use tables. `:102,104`: duplicate assertion. `:216,223`: dead reassignment.
  - `tests/crypto_test.rs:446-547`: use a function table for the three `randBuf` loops.
  - `tests/bitfield_test.rs:243-374`: one predicate helper. `:435-511`: `EXPECT_FALSE` instead of `EXPECT_TRUE(!x)`.

## TEST-ONLY candidates

These are for the plan's FINAL dead-code unit only. Evidence: `grep -rnw` over `crates/` (non-test vs `/tests/`, `_test.rs`), excluding comment lines.

| item | evidence | tests that exercise only it |
|---|---|---|
| `bitfield.rs:1139` `tr_bitfield::intersects` | 15 references, all in `tests/bitfield_test.rs`; no production caller | `BitfieldTest.intersects` (`tests/bitfield_test.rs:744-848`) |
| `bitfield.rs:1093` `tr_bitfield::operator_bitand_assign` | 7 references, all in `tests/bitfield_test.rs` (`operator_bitor_assign` has a production caller, `peer_mgr.rs`) | `BitfieldTest.bitwiseAnd` (`:636-742`) |

Dead with no caller at all, neither production nor test. These are also for the final unit; deleting them removes unsafe and B1 surface:
- `lru_cache.rs:58` `contains`.
- `observable.rs:60,72` `new_move`/`operator_move_assign` (this also closes UB-observable-001).
- `crypto_utils_openssl.rs:341,358,372,395` `tr_ssl_get_x509_store`/`tr_x509_store_add`/`tr_x509_cert_new`/`tr_x509_cert_free` and the types at `crypto_utils.rs:255,258`. These are Windows-only upstream.
- `crypto_utils.rs:441` `tr_urbg__result_type`.
- The empty module `crypto_utils_fallback.rs`.
- `utils.rs:1884-1892` f32 `tr_num_parse__Float`.
- `platform.rs:345,393` `tr_getDefaultConfigDirToBuf`/`tr_getDefaultDownloadDirToBuf`: they are re-exported at `transmission.rs:205,231` and nothing calls them. They are part of the public C-API surface for GUI clients, so they need an OWNER decision.

## Rejected haiku claims

- `utils.rs.part2.md` BUG 1891 (f32 double rounding): no f32 instantiation exists. Moved to YAGNI removal.
- `utils.rs.part2.md` BUG 1694 (`curl_global_cleanup` never runs): calling cleanup at process exit is optional, so there is no observable effect. Moved to Simplification.
- `log.rs.md` BUG 105/97 (`repr(C)` on a struct with Vec fields): no C code reads the layout. Moved to Rustify.
- `log.rs.md` BUG 612-630 (Windows timezone): Windows is out of scope. The build is the fixed Linux configuration (`DECISIONS.md:12` defines).
- `log.rs.md` BUG 852 (TZ race): tests run serialized (`.cargo/config.toml` `RUST_TEST_THREADS=1`). The real issue, the variable left set, is B18.
- `error.rs.md` BUG 147-152 (`repr(C)` on `tr_error`): no C consumer. Moved to Rustify.
- `error_types.rs.md` BUG 46-58, 62-74, 37-39 (Windows branches): out-of-scope platform. The Linux values match the configured build.
- `crypto_utils.rs.md` BUG 423 (`Copy` on the RNG buffers): there is no copy site, so this is a footgun rather than a bug. Moved to Rustify.
- `crypto_utils.rs.md` BUG 1012 (`tr_crc32c` returns 0 on null): null with `count > 0` is a contract violation, and returning 0 is safer than UB. The fix is the slice API (U10).
- `crypto_utils.rs.md` BUG 736 (base64 allocates 8x): wasteful but correct, and identical to upstream. Goes with U8.
- `crypto_utils.rs.md` BUG 442 (signed `tr_urbg`): it is instantiated only for unsigned types (`crypto_utils.rs:533-537`).
- `crypto_utils.rs.md` BUG 862 (`tr_hex_to_binary` unvalidated): it is in the private `hex_impl` module, and its only callers check `isxdigit` first (`:936,970`).
- `crypto_utils.rs.md` BUG 819/848 (soundness of `tr_binary_to_hex`/`tr_hex_to_binary`): these are private to the module, so they are not reachable from safe code outside it. The rest of that item is in B1.
- `crypto_utils_openssl.rs.md` BUG 378 (`der_length as i64` vs C `long`): `long` is 64-bit on the supported LP64 targets, and the function is dead anyway.
- `crypto_utils_openssl.rs.md` BUG 121 (`'static` view of a stack buffer): sound, because the view is used only inside the function. The `'static` return of `shim::cstr_to_sv` is a shim-wide issue for A13.
- `clients.rs.md` BUG 480-486, 316/359: already in the ledger as UB-clients-003 and UB-clients-001/002 (A16).
- `clients.rs.md` BUG 89-90 (`format_to_n_nul` with `buflen == 0`): `buf_append` always keeps the NUL slot, and the worst case is a bounds-check panic, not UB.
- `bitfield.rs.md` BUG 527: already in the ledger as UB-bitfield-001.
- `bitfield.rs.md` BUG 319 (`getBytesNeededSafe` wrap): bit counts are u32 piece and block counts, far below `usize::MAX - 7`. `div_ceil` is the simplification.
- `lru_cache.rs.md` BUG 31 (`get` returns `*mut Val`): returning a raw pointer is safe, and dereferencing it needs `unsafe` at the caller (`open_files.rs:380-424` uses it soundly). This is R2 rustification.
- `lru_cache.rs.md` BUG 85 (`add` returns an unbounded `&mut`): the elided return lifetime is tied to `&mut self`, so the borrow checker prevents aliasing.
- `lru_cache.rs.md` BUG 183 (`erase__2` safe with a raw pointer): it is a private associated fn whose only callers are in the module. R2 removes it.
- `lru_cache.rs.md` BUG 39/77/256 (sequence wrap): a u64 counter never wraps in practice.
- `lru_cache.rs.md` BUG 261 (`N == 0` panic): the only instantiation is `MaxOpenFiles` (non-zero const).
- `observable.rs.md` BUG 154 (missing `#[must_use]`): there is no runtime defect today. Moved to Rustify.
- `platform.rs.md` BUG 336 (macOS config dir): Apple is an out-of-scope platform (Linux build config). The port intentionally takes the `#else` branch.
- `platform.rs.md` BUG 511 (`PACKAGE_DATA_DIR`): `/usr/local/share` is exactly the configured define (`DECISIONS.md:12`, DEV platform.008).
- `platform.rs.md` BUG 173 (`getpwuid_r` return ignored): the null `pw` check covers failure. U3 replaces the call.
- `subprocess.rs.md` BUG 24 (no Windows path): out-of-scope platform.
- `subprocess_posix.rs.md` BUG 130 (chdir pointer from a temporary): the temporary lives through the call, so it is valid. R1 removes it.
- `subprocess_posix.rs.md` BUG 302/148 (child falls through): unreachable, because `execvp` returns only on failure.
- `subprocess_posix.rs.md` BUG 224/238 (handler install race): installing the same handler twice is benign. R1 removes it.
- `tr_arc4.rs.md` BUG 84: already in the ledger as UB-tr_arc4-001.
- `tests/utils_test.rs.md` BUG 268 (vacuous non-null check): faithful to upstream, where `data()` is also never null. It is harmless.
- `tests/utils_test.rs.md` BUG 414-436 (env race): tests are serialized. The leak is B18.
- `tests/crypto_test.rs.md` BUG 147/167 (unbounded `cstr_to_sv`): the buffers are zeroed 128-byte arrays longer than the inputs. Moved to Rustify (slice compare).
- `tests/crypto_test.rs.md` BUG 185/207 (`memcmp` length): both operands are `[u8; 20]` by type.
- `tests/clients_test.rs.md` BUG 235 (comment): a doc error, not a bug. The comment fix is in Simplification.
- `tests/clients_test.rs.md` BUG 170-199, 205-218 (fuzz tests without asserts): these are crash/UB tests by design, as upstream.
- `tests/clients_test.rs.md` BUG 265 (shad0w special case): it deliberately pins upstream's `buf[-1] = '\0'`, which affects truncated buffers only. No caller truncates.
- `tests/platform_test.rs.md` BUG 53 (race): serialized. The leak is B18.
- `tests/platform_test.rs.md` BUG 120-125, 208-212 (Apple/mac guards dropped): consistent with the Linux-configured build.
- `tests/subprocess_test.rs.md` BUG 76-82 (walk-up gives up): a wrong path fails loudly at spawn time.
- `tests/subprocess_test.rs.md` BUG 107 (read error treated as EOF): the files are local temp files, so the risk is negligible. Moved to Rustify (`Option<Result>`).
- `tests/subprocess_test.rs.md` BUG 131/145/526/530/579 (no NUL): `tr_sys_path_native_separators` is a no-op on POSIX (`file_posix.rs:869-873`).
- `tests/subprocess_test.rs.md` BUG 425-428 (setenv race): serialized. The leak is B18.
- `tests/subprocess_test_program.rs.md` BUG 71/86/107, 128-130 (ignored write/rename results): this is a test helper. A failure shows up as a test failure, never a false pass.
- `tests/subprocess_test.rs.md` DRY items tagging 7 test helpers as TEST-ONLY, and `tests/subprocess_test_program.rs.md` `main_body` as TEST-ONLY: these are test infrastructure, not production functions.
- UNSAFE classifications that were wrong:
  - `clients.rs.md:98` is labelled "FFI-required", but `format_to_n` is a Rust shim.
  - `tests/subprocess_test.rs.md:425` and `tests/utils_test.rs.md:414` say "FFI-required, `set_var` is equally unsafe", but `std::env::set_var` is a safe fn in edition 2021 (workspace `Cargo.toml:7`).

## Coverage

The finding files read, all under `docs/audit/files/crates/libtransmission/src/`:
- `utils.rs.part1.md`, `utils.rs.part2.md`, `log.rs.md`, `error.rs.md`, `error_types.rs.md`
- `crypto_utils.rs.md`, `crypto_utils_fallback.rs.md`, `crypto_utils_openssl.rs.md`
- `clients.rs.md`, `bitfield.rs.md`, `history.rs.md`, `lru_cache.rs.md`, `observable.rs.md`, `platform.rs.md`
- `subprocess.rs.md`, `subprocess_posix.rs.md`, `tr_arc4.rs.md`, `bin/subprocess-test.rs.md`
- `tests/utils_test.rs.md`, `tests/crypto_test.rs.md`, `tests/bitfield_test.rs.md`, `tests/clients_test.rs.md`, `tests/platform_test.rs.md`, `tests/subprocess_test.rs.md`, `tests/subprocess_test_program.rs.md`, `tests/history_test.rs.md`, `tests/error_test.rs.md`

That is 27 files. I also consulted `review/ledger-bugs.md`, `review/peer-wire.md`, `review/torrent.md` and `review/utils-daemon.md` for cross-references.
