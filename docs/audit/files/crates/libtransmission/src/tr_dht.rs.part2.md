# crates/libtransmission/src/tr_dht.rs lines 758-1517
lines: 760 | unsafe: 38

## BUG?
- crates/libtransmission/src/tr_dht.rs:861,867,871,873 — `times` is a raw pointer into `self.announce_times_` and `announce_after` is a `&mut` derived from it, yet both are used after `self.announce_torrent(&mut self)` at 871 reborrows `self`, an aliasing hazard the C++ `auto& times` does not have.
- crates/libtransmission/src/tr_dht.rs:928 — `*msg.add(msglen)` reads one byte past the caller's buffer when `msglen > 0` (the tagged UB-tr_dht-001), and it runs whenever `TR_ASSERT_MSG` is evaluated.
- crates/libtransmission/src/tr_dht.rs:975 — `slice_from_raw_parts(info_hash, 20)` builds a slice from the C-supplied pointer with no null check, so a NULL `info_hash` from libdht would be UB; the C++ copy is equally unguarded, so this is a shared hazard, not a divergence.
- crates/libtransmission/src/tr_dht.rs:1052,1090 — the compact buffers are sized `MaxNodes` entries, but the loops at 1058-1077 and 1096-1114 write `num4`/`num6` entries with no check that the count is `<= MaxNodes`, relying on libdht honouring the input count.
- crates/libtransmission/src/tr_dht.rs:1176 — `t + IdTtl` on an `i64` read from the file can overflow (panic in debug, wrap in release), so the freshness check is not overflow-safe; `checked_add` or `saturating_add` fixes it.
- crates/libtransmission/src/tr_dht.rs:1280 — `read_until(...).unwrap_or(0)` turns an I/O error into EOF and silently drops the rest of the bootstrap file; `std::getline` does the same, so this is a lost error rather than a new divergence.
- crates/libtransmission/src/tr_dht.rs:1289 — `u8::is_ascii_whitespace` excludes `\x0B` (vertical tab) while `istream >>` uses `isspace`, which includes it, so such lines split differently from the C++ original.

## UNSAFE
- crates/libtransmission/src/tr_dht.rs:830,858,871,886,934,984,994,1033 — removable-with-refactor (hold the mediator as an owned `Box` or lifetime-bound `&mut` instead of `*mut dyn`; the libdht calls themselves stay FFI) — each block dereferences `self.mediator_` to reach the mediator API.
- crates/libtransmission/src/tr_dht.rs:867,882 — removable-with-refactor (drop the raw `times` pointer and read/update `announce_times_` by key after `announce_torrent` returns) — raw deref to alias a map entry across a `&mut self` call.
- crates/libtransmission/src/tr_dht.rs:928 — removable-with-refactor (pass `msg` as a slice that includes the terminator, so the assertion reads inside the slice) — raw read past the logical end.
- crates/libtransmission/src/tr_dht.rs:968 — FFI-required — `extern "C"` callback entry point invoked by libdht.
- crates/libtransmission/src/tr_dht.rs:975 — FFI-required — copies the C-provided 20-byte info hash.
- crates/libtransmission/src/tr_dht.rs:1205,1231 — removable-with-refactor (take the variant's raw bytes as a slice, as in the RUSTIFY item for 1197-1200) — `raw.add(raw_len)` pointer arithmetic.
- crates/libtransmission/src/tr_dht.rs:1023,1026 — removable-with-refactor (field-by-field initialiser for the `sockaddr_in`/`sockaddr_in6` arrays instead of `mem::zeroed`) — zeroing C structs.
- crates/libtransmission/src/tr_dht.rs:1052,1054,1060,1064,1067,1070,1073,1076,1082,1090,1092,1098,1102,1105,1108,1111,1114,1120 — removable-with-refactor (iterate `sins4[..num4]` / `sins6[..num6]` and build the compact output with `extend_from_slice` / `to_ne_bytes`) — `memcpy` and out/in pointer cursors over the C sockaddr arrays.
- crates/libtransmission/src/tr_dht.rs:1354 — FFI-required — zero-initialising the libc `addrinfo` hints struct for `getaddrinfo`.
- crates/libtransmission/src/tr_dht.rs:1373 — FFI-required — `getaddrinfo` call.
- crates/libtransmission/src/tr_dht.rs:1385 — removable-with-refactor (take `name` as `&CStr` so the `cstr_to_sv` read needs no unsafe) — raw C-string read used only for logging.
- crates/libtransmission/src/tr_dht.rs:1385 — FFI-required — `gai_strerror` returns a static C string.
- crates/libtransmission/src/tr_dht.rs:1402,1411,1417 — removable-with-refactor (wrap the `getaddrinfo` result in an RAII iterator whose `Drop` calls `freeaddrinfo`) — manual linked-list walk and manual free.

## RUSTIFY
- crates/libtransmission/src/tr_dht.rs:1258 — `nodes: &mut Nodes` is an out-parameter; return the collected nodes instead.
- crates/libtransmission/src/tr_dht.rs:1278-1285 — manual `loop` over `read_until` plus trailing-newline pop; `BufRead::split(b'\n')` removes both.
- crates/libtransmission/src/tr_dht.rs:1197-1200 — `raw`/`raw_len` out-parameter pair from `tr_variantDictFindRaw__2`; return an `Option<&[u8]>`.
- crates/libtransmission/src/tr_dht.rs:1202-1218 — pointer-cursor loop `while walk < end` over raw bytes; `chunks_exact(CompactLen)` on a slice is the idiomatic form (same at 1227-1244).
- crates/libtransmission/src/tr_dht.rs:1051-1077 — `char* out` write cursor and `in`/`end` pointer loop over the sockaddr array; a `Vec<u8>` with `extend_from_slice` replaces both.
- crates/libtransmission/src/tr_dht.rs:1351 — `name: *const c_char` raw C-string parameter; take `&CStr`.
- crates/libtransmission/src/tr_dht.rs:1368-1373 — `info: *mut addrinfo` out-parameter filled by `getaddrinfo`; wrap it in a guard with `Drop` calling `freeaddrinfo`.
- crates/libtransmission/src/tr_dht.rs:1396-1412 — manual null-terminated walk with `!= std::ptr::null_mut()`; an iterator over the guard replaces it.
- crates/libtransmission/src/tr_dht.rs:1299-1316 — hand-rolled digit loop with a manual overflow flag; the prefix could be parsed with a checked fold, shortening the branch structure.
- crates/libtransmission/src/tr_dht.rs:1491 — `mediator_: *mut dyn tr_dht__Mediator__virtual` erases the lifetime, so the caller's keep-alive guarantee is unenforced; hold `&'a mut dyn` or `Box` instead.
- crates/libtransmission/src/tr_dht.rs:947-954 — `let IsBadPex = |...| -> bool { return ...; }` uses a non-snake-case name and an explicit `return` in a closure; `is_bad_pex` with an expression body is idiomatic.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_dht.rs:1048-1084 and 1086-1122 — the IPv4 and IPv6 compact-node serialisation loops are near-identical; one generic helper serves both.
- crates/libtransmission/src/tr_dht.rs:1015,1019 and 1163,1165 — `CompactLen`/`Compact6Len` are defined twice in `save_state` and `init_state`; hoist them to module scope.
- crates/libtransmission/src/tr_dht.rs:1208-1218 and 1234-1244 — the bootstrap-node walk is duplicated for v4 and v6; one helper parameterised by the address parser removes the copy.
- crates/libtransmission/src/tr_dht.rs:1210-1212 and 1236-1238 — `tr_address::new()` / `tr_port::new()` placeholders are immediately overwritten by the tuple assignment, which is noise.
- crates/libtransmission/src/tr_dht.rs:805-808 — `front().unwrap().clone()` followed by `pop_front()` queries the queue twice; a single `pop_front()` that destructures the socket address removes the clone.
- crates/libtransmission/src/tr_dht.rs:1461-1474 — hand-written `new()` duplicates what `#[derive(Default)]` provides; `new()` is removable.
- crates/libtransmission/src/tr_dht.rs:1496-1503 — the `tr_dht` trait methods only forward to same-named inherent methods; the indirection can be dropped.
- crates/libtransmission/src/tr_dht.rs:1512-1514 — `create` returns `Option` and always returns `Some`; it can return `Box<dyn tr_dht>` directly (YAGNI).
- crates/libtransmission/src/tr_dht.rs:1405-1406 — `if addrport.is_some() { push(addrport.unwrap()) }`; `if let Some(a)` removes the check and the unwrap.
- crates/libtransmission/src/tr_dht.rs:1480 — `#[repr(C)]` on `tr_dht_impl`, which is never passed to C; drop it (YAGNI).
- crates/libtransmission/src/tr_dht.rs:835,936,959,1514 — trailing `return x;` at the end of function bodies; drop the keyword.

## COMPLEXITY
- crates/libtransmission/src/tr_dht.rs:1258 `get_nodes_from_bootstrap_file` — roughly 14 branches (loop, two `if let`, match arms, digit loop, overflow and sign ternaries, empty-address check), nested 4-5 deep.
- crates/libtransmission/src/tr_dht.rs:1133 `init_state` — roughly 10 branches with `&&` short-circuits and two `while walk < end` loops, nested 4 deep.
- crates/libtransmission/src/tr_dht.rs:843 `on_announce_timer` — roughly 8 branches across the `&&` guard, the for loop, and two nested if-blocks per address family.
- crates/libtransmission/src/tr_dht.rs:1006 `save_state` — roughly 6 branches across two `if num` blocks with nested loops.
- crates/libtransmission/src/tr_dht.rs:1351 `get_nodes_from_name` — roughly 7 branches: the `rc` check, the pointer-walk loop, and the `is_some` check.

## REWRITE?
yes — the raw mediator pointer, the raw-pointer aliasing in `on_announce_timer`, and the pointer-walk serialisation are better expressed with an owned or borrowed mediator, slices, and RAII guards; the libdht FFI calls stay as they are.
