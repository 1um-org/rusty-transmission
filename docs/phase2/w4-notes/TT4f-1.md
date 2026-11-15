# TT4f-1 notes: test translation of net-test.cc lines 1-340

Part: `crates/libtransmission/parts/net_test.cc.01.rs.part` (part 01: `use crate::*;`, `use std::ffi::c_void;`, the `//@` line, the file head, the `NetTest` alias, and TEST_F 1-9; ends with the blank `//|` at upstream 340, before `TEST_F(NetTest, isIPv4LinkLocal)` at 341).
Verification: `line-check --upstream upstream` on the part plus the `line-check scaffold` lines 341-977 (scratch assembly) → `OK (1 sections, 977 lines)`. The part alone reports only the expected "missing lines at end of section". Cargo not run.

## Counts (upstream 1-340 vs part)

| | TEST_F | tables |
|---|---|---|
| upstream 1-340 | 9 | 5 (`Tests`) |
| part | 9 | 5 (lengths 17, 19, 18, 19, 19 checked against element counts) |

TEST_F in range (pass-list names `NetTest_<name>`): `conversionsIPv4`, `trAddress`, `compact4`, `compact6`, `isGlobalUnicastAddress`, `isIPv4CurrentNetwork`, `isIPv4And10Private`, `isIPv4CarrierGradeNAT`, `isIPv4Loopback`.

## Gaps (2)
- 2 × `[gap: structured binding over a struct (tr_socket_address); fields bound by name]` (`auto const& [addr, port] = socket_address;`, compact4 and compact6). Same kind as TT4e-1. Translated as `let addr = &socket_address.address_; let port = socket_address.port_;`.

## DEV / UB / DEVIATIONS
None. No replaced library is used in this range; `libc` is the FFI crate. Nothing appended to DEVIATIONS.md or UPSTREAM_BUGS.md.

## Decisions
- `using NetTest = ::libtransmission::test::TransmissionTest;` is `pub type NetTest = TransmissionTest;` (quark_test.rs precedent). Parts 02/03 use `TEST_F!(NetTest, name, |this| { … });`.
- `using namespace std::literals;` is `[no-equivalent: using-directive]`. The `sv!` macro covers `"…"sv`.
- `#ifdef _WIN32` block: `[no-equivalent-block: out-of-scope platform]`; `#else` branch: `use libc;` placed after `#include <netinet/in.h>` (first libc-using header, same as net.rs / blocklist.rs). `<sys/socket.h>` tagged `already imported`, as in net.rs.
- Local `static auto constexpr X = "…"sv;` is `const X: &[u8] = sv!("…");`. `static auto constexpr X = tr_port::from_host(n);` is `let X = …;`, because `tr_port::from_host` is not a `const fn` (R4.20 "calls a non-const function").
- `std::byte` / `std::array<std::byte, N>` / `std::data(buf)` → `u8`, `[u8; N]`, `buf.as_ptr()` / `buf.as_mut_ptr()` (the output pointer `out` is `*mut u8`, so `as_mut_ptr()` wherever it is written; `*mut u8 == *const u8` does not compile, so `compact6.as_mut_ptr().wrapping_add(...)` on the right of `EXPECT_EQ` with `out`).
- Pointer difference `out - std::data(buf)` is `(unsafe { out.offset_from(buf.as_ptr()) }) as usize`, with a SAFETY line above the statement.
- Table `static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, N>{ { … } };` (multi-line): the `//|` element lines have no Rust of their own (intermediate lines of a multi-line statement); the whole `const Tests: [(&[u8], bool); N] = [ … ];` is emitted after the closing `//| } };` line. Range loop: `for &(presentation, expected) in Tests.iter() {` after the body's `//| {`.
- `EXPECT_EQ(expected, …) << presentation;` is `EXPECT_EQ!(expected, …; presentation);` (`&[u8]` is Display-able through the gtest `ViaBytes` helper).
- `addrport->address()` on an `Option` is `addrport.as_ref().unwrap().address()`; `EXPECT_EQ(addr, <address>)` with `addr: Option<tr_address>` is `EXPECT_EQ!(addr, Some(*…address()))`.
- `reinterpret_cast<sockaddr_in const*>(&ss)->sin_port` is `unsafe { (*(&ss as *const libc::sockaddr_storage as *const libc::sockaddr_in)).sin_port }`, SAFETY above.
- Member/static overloads of the net API: `to_sockaddr(addr, port)` is the static 2-arg form (`net.rs:2657`); `socket_address.to_sockaddr()` is `to_sockaddr__2()`; `socket_address.to_compact(out)` is `to_compact__2`; `tr_socket_address::to_compact(out, &ss)` is `to_compact__4(out, Some(&ss))`; `display_name()` on an address is `display_name__2()`.
- The `tr_pex` calls match the stub (`stubs/peer_mgr.rs`): `tr_pex::from_compact_ipv4/6(compact: *const c_void, compact_len, added_f: *const u8, added_f_len) -> Vec<tr_pex>` (argument `nullptr, 0U` is `std::ptr::null(), 0`); `tr_pex::to_compact__2(out, pex: *const tr_pex, n_pex)`; `pex.front()` is `pex[0]` after `ASSERT_EQ!(1, pex.len())`. No signature differs from the stub.

## Names parts 02 / 03 must resolve (no `use` needed, they come from part 01's head)
- `NetTest` (`pub type NetTest = TransmissionTest;`), `TEST_F!` (`|this|` closures).
- Glob imports in part 01: `crate::*`, `crate::net::*`, `crate::peer_mgr::*` (`tr_pex`), `super::test_fixtures::*`, `use libc;`, `use std::ffi::c_void;`.
- Free names used by the tests: `sv!` (shim strings), `tr_port::from_host`, `tr_address::{from_string, any}`, `tr_socket_address::{to_sockaddr, from_sockaddr, from_compact_ipv4, from_compact_ipv6, to_compact__4}`, `tr_pex::{from_compact_ipv4, from_compact_ipv6, to_compact__2}`.

## Rulebook problems (for the RF)
- No row for POSIX system headers (`<netinet/in.h>`, `<sys/socket.h>`): tagged `#include of C/C++ standard library` and `already imported` as net.rs does. Suggest a standard row.
- R4.10 has no row for a multi-line table with a single Rust statement after the closing line. Same placement as RULEBOOK §1.2 item 5 (Rust after the last `//|`), which is what was used.
- R4.20: a local `static constexpr` whose initialiser calls a `constexpr` function that Rust cannot const-evaluate (`tr_port::from_host`) is not covered explicitly; `let` was used (rule's "calls a non-const function" clause).
- `use std::ffi::c_void;` (D-044) is written between `use crate::*;` and `//@`, as the file-start rule requires `use crate::*;` first and the C type import follows it.
