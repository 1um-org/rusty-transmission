# tools/difftest/cpp/driver_peer.cc
lines: 592 | unsafe: 0 (C++ file; raw-memory hazards listed under UNSAFE)

## BUG?
- tools/difftest/cpp/driver_peer.cc:538-539 — `std::ifstream f{ path }` is never checked with `is_open()`; a missing or unreadable input is silently treated as empty data and emitted as a normal record.
- tools/difftest/cpp/driver_peer.cc:525-526 — `dup(1)`, `fdopen(...)` and `dup2(2, 1)` results are unchecked; if `dup` fails, `rec_out` is NULL and every later `fprintf(rec_out, ...)` (L536, L584) is undefined behaviour.
- tools/difftest/cpp/driver_peer.cc:439 — `d.resize(max(size, 136))` zero-pads short MSE input, so a truncated input is accepted and run as if it were valid rather than reported as short.
- tools/difftest/cpp/driver_peer.cc:248 — `Reader::u8()` returns 0 past end of input instead of signalling truncation, so a short bitfield/clientid record is indistinguishable from a real zero byte.

## UNSAFE
- tools/difftest/cpp/driver_peer.cc:160-162,176 — `std::array<char,40>` reinterpreted as `std::byte*` and passed to `sa.to_compact(out)` with no length; the helper's write bound is trusted, not checked — removable-with-refactor (pass a `std::span<std::byte>` and check bytes written) — raw write into a fixed buffer.
- tools/difftest/cpp/driver_peer.cc:208,213 — `reinterpret_cast<uint8_t const*>(std::data(fbytes))` on `char` data, paired with a size argument; the `with_f` flag decides whether the pointer is used — removable-with-refactor (`std::span<uint8_t const>`) — type-punning cast.
- tools/difftest/cpp/driver_peer.cc:219,224,229 — `reinterpret_cast<std::byte const*>(std::data(compact))` feeding fixed-width readers (16/4/2 bytes); guarded by size checks at L217, L222, L227 — removable-with-refactor (span-based `from_compact` overloads) — the guards are the only bound.
- tools/difftest/cpp/driver_peer.cc:441-445 — `memcpy` of hard-coded 20/96/20 bytes at offsets 0/20/116 from `d`; safe only because `d` was resized at L439 — removable-with-refactor (`std::span` subranges) — offsets are magic numbers.
- tools/difftest/cpp/driver_peer.cc:285 — `memcpy(&u, &p, sizeof(u))` type-puns a `float` to `uint32_t`; sizes match (`percent()` returns `float`) — removable-trivially (`std::bit_cast`).
- tools/difftest/cpp/driver_peer.cc:120-126 — `put(std::string&, char const* fmt, A...)` is printf-style with a non-literal format; any caller mismatch is UB and not diagnosed — removable-with-refactor (`std::format`).
- tools/difftest/cpp/driver_peer.cc:525-526 — raw `FILE*` from `fdopen(dup(1))` and `dup2` on fd 1, never closed — removable-with-refactor (RAII `FILE` owner) — manual fd ownership.

## RUSTIFY
- tools/difftest/cpp/driver_peer.cc:61-72 — hand-rolled hex via `snprintf` into `char buf[4]` and string append; `std::format("{:02x}")` or a loop with a lookup table.
- tools/difftest/cpp/driver_peer.cc:119-130 — variadic printf-style `put` helper with a double `snprintf` (size query then write); `std::format` / `std::format_to` removes both.
- tools/difftest/cpp/driver_peer.cc:236-266 — hand-rolled reader with a `std::string const&` member and silent EOF; a checked reader returning `std::optional` or `std::expected` is idiomatic.
- tools/difftest/cpp/driver_peer.cc:302-413 — opcodes as raw integers `r.u8() % 11U` with `case 0..9` and `default`; an `enum class` plus `std::variant`-style dispatch is clearer.
- tools/difftest/cpp/driver_peer.cc:362-372 — `std::vector<char> flags` copied into `std::make_unique<bool[]>(size + 1)` (the `+1` is unexplained); `std::vector<bool>` or a direct `std::vector` suffices.
- tools/difftest/cpp/driver_peer.cc:543-578 — mode dispatch is an if/else chain over a `std::string` compare; a `std::map` of handlers or an enum-based `switch` is clearer.
- tools/difftest/cpp/driver_peer.cc:193,204,577,582 — status is returned as magic `"STATUS ..."` strings and `catch (...)` maps every failure to `STATUS PANIC`; a typed status is cleaner.
- tools/difftest/cpp/driver_peer.cc:257-265 — `Reader::bytes` is a `push_back` loop; a range constructor over a checked span would do.

## DRY / YAGNI / KISS
- tools/difftest/cpp/driver_peer.cc:205-214 — the `v6 ? from_compact_ipv6(...) : from_compact_ipv4(...)` call repeats the same five arguments twice; one helper with the family selected once would remove the duplication.
- tools/difftest/cpp/driver_peer.cc:217-231 — three nearly identical `put(rec, "ADDRn/PORT %s adv=%d\n", ...)` blocks with the same `p - data` offset arithmetic; one helper.
- tools/difftest/cpp/driver_peer.cc:13 — `<atomic>` is included but never used in this file or in `driver_peer_session.inc` (includes are a transitive-include hazard, not dead code by itself).
- tools/difftest/cpp/driver_peer.cc:4-54 — the include list mixes POSIX socket headers (`<poll.h>`, `<sys/socket.h>`, `<arpa/inet.h>`, `<netinet/in.h>`) that are only needed by `driver_peer_session.inc`; they belong with that include.
- none for dead functions: every helper (`hex`, `hexs`, `hexcap`, `esc`, `put`, `opt`, `addr_str`, `dump_socket_address`, `dump_pex_vec`, `do_*`) has a production caller within this driver.

## COMPLEXITY
- tools/difftest/cpp/driver_peer.cc:303 `do_bitfield` — about 18 branches, nesting depth 4 (switch of 8 cases plus a 3-way default, inside a loop of up to 64 steps).
- tools/difftest/cpp/driver_peer.cc:516 `main` — about 14 branches (argc check, mode if-chain of 8, session-mode checks, try/catch), nesting depth 4.
- tools/difftest/cpp/driver_peer.cc:189 `do_compact` — about 8 branches (length checks, v6/with_f flags, three guarded helper blocks).
- tools/difftest/cpp/driver_peer.cc:144 `dump_socket_address` — about 6 branches (IPv6 mapped check, family loop, compare ternary).
- tools/difftest/cpp/driver_peer.cc:268 `dump_bf` — 3 branches plus an immediately-invoked lambda.

## REWRITE?
no — this is the C++ oracle side of the differential test; its output format must stay byte-identical. Only the unchecked I/O (L525-526, L538-539) and the printf/raw-pointer helpers are worth fixing, in place.
