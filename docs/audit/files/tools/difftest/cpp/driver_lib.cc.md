# tools/difftest/cpp/driver_lib.cc
lines: 691 | unsafe: 6

## BUG?
- tools/difftest/cpp/driver_lib.cc:157,200 — `buflen` comes from the case file (lines 172, 198) but is passed to `to_string(data, buflen)` and `tr_clientForId(data, buflen, id)` writing into a fixed `std::array<char,128>`; any buflen above 128 overflows the stack buffer.
- tools/difftest/cpp/driver_lib.cc:201 — `esc(std::data(buf))` assumes a NUL terminator; if the callee fills all `buflen` bytes without one, the read runs past the array.
- tools/difftest/cpp/driver_lib.cc:99-102 — `unhex` maps non-hex characters to out-of-range nibbles, `static_cast<char>` truncates silently, and an odd-length input drops its last nibble.
- tools/difftest/cpp/driver_lib.cc:147-148,175,182,384 — `std::stoull`/`stoll` accept a leading `-` and wrap to huge unsigned values instead of rejecting the input.
- tools/difftest/cpp/driver_lib.cc:348 — `tok.find(':')` returns npos when there is no colon; `npos + 1` wraps to 0, so the whole token is silently parsed as the size.
- tools/difftest/cpp/driver_lib.cc:379 — `static_cast<uint32_t>(std::stoul(...))` silently truncates piece sizes above 2^32-1.
- tools/difftest/cpp/driver_lib.cc:384-385 — `total += sizes.back()` wraps on uint64 overflow, and the `total == 0` check at 387 and the offsets at 407 then operate on a wrong total.
- tools/difftest/cpp/driver_lib.cc:391 — `piece_size` is passed to `tr_block_info` without a zero check (no guard against a zero piece size).
- tools/difftest/cpp/driver_lib.cc:171,176 — `static_cast<MemoryUnits>(unit)` converts an arbitrary parsed int to an enum; an out-of-range value is UB if the enum has no fixed underlying type.
- tools/difftest/cpp/driver_lib.cc:567-568,589 — `/tmp/u9a-dht-cpp-<pid>-<n>` is a predictable shared path that is `rm -rf`ed before `mkdir`, so a pre-existing or symlinked directory is deleted or written through.
- tools/difftest/cpp/driver_lib.cc:570-571 — `ofstream` open failure is not checked; `dht.bootstrap` is silently not written and the run proceeds with empty input.
- tools/difftest/cpp/driver_lib.cc:573-574 — `event_base_new` result is not checked for nullptr before `MockMediator{ evb }` uses it.
- tools/difftest/cpp/driver_lib.cc:578-589 — if `tr_dht::create` throws, `evb` (573) and the temp dir (589) leak because `event_base_free` and `rm -rf` are skipped.
- tools/difftest/cpp/driver_lib.cc:608-609 — `dup`, `fdopen` and `dup2` return values are unchecked; a failed `fdopen` yields a null `rec_out` that is dereferenced at 687.
- tools/difftest/cpp/driver_lib.cc:614-616 — a missing or unreadable case file is not detected (`ifstream` not checked); the driver emits zero records and exits 0.

## UNSAFE
- tools/difftest/cpp/driver_lib.cc:157,199-200 — removable-with-refactor (use a `std::string` sized to `buflen` instead of the fixed `std::array<char,128>`) — buffer sized by untrusted input; overflow hazard.
- tools/difftest/cpp/driver_lib.cc:218,224 — FFI-required — `reinterpret_cast<std::byte const*>` over `std::string` data feeds `tr_socket_address::from_compact_ipv4/ipv6`, whose API takes a raw byte pointer; the end-pointer arithmetic at 220,226 depends on it.
- tools/difftest/cpp/driver_lib.cc:110,120 — removable-with-refactor (`std::bit_cast`, C++20; the build is gnu++17, so `memcpy` stays until the standard is bumped) — type-punning double bits through `memcpy`.
- tools/difftest/cpp/driver_lib.cc:568,589 — removable-with-refactor (`std::filesystem::create_directories` / `remove_all`) — `std::system` shell command built from the temp path; the inputs are only pid and line number, but a shell is still spawned.
- tools/difftest/cpp/driver_lib.cc:573,588 — removable-with-refactor (RAII owner with `event_base_free` as deleter) — manual libevent handle lifetime, freed only on the normal path.
- tools/difftest/cpp/driver_lib.cc:608-609 — FFI-required — raw fd duplication to redirect libtransmission stdout into the record stream.

## RUSTIFY
- tools/difftest/cpp/driver_lib.cc:169-173,180,187 — string-typed `kind` ("u"/"n"/else) selects the input form; an enum with `match` would replace the string compares.
- tools/difftest/cpp/driver_lib.cc:176-190 — three identical `mem{}/sto{}/spd{}` builder expressions across the three forms; one generic helper with a unit enum would replace them.
- tools/difftest/cpp/driver_lib.cc:622-677 — 16-arm `if/else if` chain on the mode string; an enum and `match` replace it.
- tools/difftest/cpp/driver_lib.cc:394-405 — manual index loops over `sizes` and piece index; `enumerate()` and range iterators replace them.
- tools/difftest/cpp/driver_lib.cc:153-164 — fixed `std::array<char,128>` scratch buffer in a template; a sized `String` replaces it.
- tools/difftest/cpp/driver_lib.cc:424-443 — `MockDht::nodes` out-params guarded by repeated null checks; returning a struct replaces the pointers.
- tools/difftest/cpp/driver_lib.cc:197,301,303 — manual length-clamped `memcpy` into zeroed fixed arrays; `try_from` / `copy_from_slice` with explicit length errors replaces it.
- tools/difftest/cpp/driver_lib.cc:99-102 — hand-rolled hex decode with char arithmetic; `u8::from_str_radix` on byte pairs replaces it.
- tools/difftest/cpp/driver_lib.cc:568,589 — shell `rm -rf` / `mkdir -p` used for file management; std::fs replaces it.
- tools/difftest/cpp/driver_lib.cc:616-617,687-688 — `getline` loop and `fprintf` record output; line iterator and `writeln!` replace them.

## DRY / YAGNI / KISS
- tools/difftest/cpp/driver_lib.cc:51-72 — `esc` is byte-identical to tools/difftest/cpp/driver.cc:27-48.
- tools/difftest/cpp/driver_lib.cc:74-90 — `hex` and `hexs` duplicate tools/difftest/cpp/driver.cc:50-66; the only difference is the `"-"` empty sentinel at 84.
- tools/difftest/cpp/driver_lib.cc:176-178,183-185,188-190 — the same three-line `mem/sto/spd` record concatenation repeated three times.
- tools/difftest/cpp/driver_lib.cc:426-441 — four identical null-guarded zero assignments in `MockDht::nodes`.
- tools/difftest/cpp/driver_lib.cc:18 — `<map>` is included but never used (YAGNI).
- tools/difftest/cpp/driver_lib.cc:622-677 — mode dispatch repeats the same pattern as tools/difftest/cpp/driver.cc:274-293.
- TEST-ONLY: tools/difftest/cpp/driver_lib.cc:417-562 — `MockDht`, `MockTimer`, `MockTimerMaker`, `MockMediator` are used only by `do_dht` (mode `dht`); kept, not removed.
- TEST-ONLY: tools/difftest/cpp/driver_lib.cc:564-596 — `do_dht` is reached only through the `dht` mode arm (line 674-676).

## COMPLEXITY
- tools/difftest/cpp/driver_lib.cc:main (599-690) — about 19 branches (16 mode arms, argc check, try/catch, loop), nesting depth 3.
- tools/difftest/cpp/driver_lib.cc:do_observable (310-340) — about 6 branches across nested if/else in a loop.
- tools/difftest/cpp/driver_lib.cc:do_fpm (376-413) — about 7 branches and 3 loops.
- tools/difftest/cpp/driver_lib.cc:do_addr (204-233) — about 5 branches (kind arms plus length guards).
- tools/difftest/cpp/driver_lib.cc:do_transports (353-374) — about 3 branches.

## REWRITE?
no — this is the C++ oracle for the replaced-library differential test and must stay C++; only the buffer overflow at 157,200 and the input-handling gaps above need fixing.
