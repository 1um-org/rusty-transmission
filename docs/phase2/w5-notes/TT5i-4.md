# TT5i-4 notes (Phase 2 Wave 5, sub-wave 5i, test translator)

File: `crates/libtransmission/parts/session_test.cc.01.rs.part`: upstream `tests/libtransmission/session-test.cc` lines 1-287 (includes, `propertiesApi`, `peerId`, `current_time_mock`, `sessionId`; line 287 is the blank line after `sessionId`). Holds the `//@` line. Part .02 (288-484, `getDefaultSettingsIncludesSubmodules` .. closing namespace) is TT5i-5's; this part makes no assumption about it beyond the fixture helper names of `test_fixtures.rs`. Common brief: `docs/phase2/w5-notes/TT5i-common.md`.

Verification: 287 `//|` lines (= range length), 1 `//@` line, `use crate::*;` first. Assembled with the `line-check scaffold` lines of upstream 288-484 (scratch `TT5i-4/assembled.rs`, 484 lines): `line-check --upstream upstream` prints `OK (1 sections, 484 lines)`. No cargo run. No edits to any other file. No DEVIATIONS.md rows added (see fmt note below).

## Counts vs upstream (1-287)

| Item | Upstream | Rust (part .01) | Note |
|---|---|---|---|
| TEST_F | 3 | 3 | propertiesApi, peerId, sessionId |
| EXPECT_TRUE | 11 | 11 | |
| EXPECT_FALSE | 7 | 7 | |
| EXPECT_EQ | 48 | 48 | the streamed one (sessionId, line 245) keeps its message as `; shim::B(..), ", ", shim::B(..)` |
| EXPECT_NE | 5 | 5 | |
| ASSERT_* | 0 | 0 | |
| GTEST_SKIP | 1 | 0 | inside `#ifdef __sun` (line 235), inactive on Linux: kept as `//|` lines, block form (D-124(3)) |
| `unsafe {` / `// SAFETY:` | - | 49 / 49 | one SAFETY line directly above each unsafe-holding line |

Gaps (`[gap:`): 0. Test deviations (`[deviation: test]`): none. DEV ids: none (no `fmt`/`cerr` site in 1-287; the 001-049 range is unused by this part). UB ids: none.

## Platform-configuration form (D-124(3), R4.27)

- sessionId, upstream 233-236 `#ifdef __sun`: `//| #ifdef __sun` with `// [no-equivalent-block: out-of-scope platform]` below it, the inactive lines `//|` only, `//| #endif` with `// [no-equivalent: preprocessor directive]`. No Rust.

## Non-rule forms (no tag)

- `auto* const session = session_;` is `let session: *mut tr_session = this.session_;`.
- `session->m(args)` (tr_session methods, `&self`/`&mut self`) is `unsafe { (*session).m(args) }` in its own statement, or `let got = unsafe { (*session).m() };` when it sits inside an `EXPECT_*!` argument (§7: unsafe inside macro arguments is hoisted to a `let` line with its own SAFETY line above). Plain C API calls (`tr_session*(session, ...)`, `tr_blocklist*`, `tr_sessionIs*`) are safe Rust fns and need no unsafe.
- Overloads: `useIncompleteDir` ordinal 1 is the getter (`useIncompleteDir(&self)`), ordinal 2 the setter (`useIncompleteDir__2(&mut self, enabled)`); `useScript` ordinal 1 is the setter (`useScript(&mut self, i, enabled)`), ordinal 2 the getter (`useScript__2(&self, i)`). Both per OVERLOADS.tsv, matching session.rs.
- `const char*` returned by the C API compared with `std::string_view` (gtest content compare): `let got = unsafe { shim::cstr_to_sv(p) };` then `EXPECT_EQ!(value, got)`. `shim::cstr_to_sv` is the shim re-export (shim/mod.rs:51-54); precedent files use the bare `cstr_to_sv(...)` form.
- `std::string(value).c_str()` / `std::string{ value }.c_str()` (temporary) is `shim::c_str(&value.to_vec()).as_ptr()`; `salted.c_str()` on a `Vec<u8>` is `shim::c_str(&salted).as_ptr()` (D-127(b) form).
- `for (auto const& value : { "foo"sv, "bar"sv, ""sv })` is `for value in [sv!("foo"), sv!("bar"), sv!("")] {`; `for (auto const& type : {...})` is `for r#type in [...]` (names.md: keyword raw).
- `for (int i = 0; i < 100000; ++i)` is `let mut i: i32 = 0;` + `while i < 100000 {` after the `//| {` line, `i += 1;` after the body's `//| }` (rule 1.2.2, no `continue`).
- `for (char const ch : suffix)` is `for ch in suffix.iter().copied()`.
- `std::array<char, 2>{ ch, '\0' }` is `[u8; 2]` `[ch, b'\0']`; `strtoul(tmp.data(), nullptr, 36)` is `libc::strtoul(tmp.as_ptr() as *const c_char, std::ptr::null_mut(), 36)` in unsafe (SAFETY above). `c_ulong` is u64 on LP64.
- `int val += unsigned long` (mixed signed/unsigned, R4.18(2)-(3)): `val = (val as u64).wrapping_add(parsed) as i32;`.
- `(3600U - 1U)` (unsigned int, R4.18(3)): `3600u32.wrapping_sub(1) as i64` inside the `time_t` addition.
- `EXPECT_EQ('{', p[0])` (char, p a C string): `let first = unsafe { *p.add(0) } as u8;` and `EXPECT_EQ!(b'{', first)`.
- `std::string_view{ reinterpret_cast<char const*>(buf.data()), std::size(buf) }` over `tr_peerIdInit()`'s `[u8; 20]` is `let peer_id: &[u8] = &buf[..];`.
- `std::string{ PEERID_PREFIX }` is `PEERID_PREFIX.to_vec()`; `peer_id.substr(0, n)` is `&peer_id[0..n]`, `substr(n)` is `&peer_id[n..]`.
- `std::unique_ptr<tr_session_id>` from `std::make_unique<tr_session_id>(current_time_mock::get)` is `Option<Box<tr_session_id>>` = `Some(Box::new(tr_session_id::new(Some(current_time_mock::get))))` (R4.14); `session_id->m()` is `session_id.as_ref().unwrap().m()`; `session_id.reset()` is `session_id = None;` (R4.14).
- `std::size(session_id_str_3)` is `.len()`; `strlen(...)` is `libc::strlen` in unsafe (SAFETY above), result compared to the literal `48` (literal adapts to usize).
- `time_t` is `i64` (R4.1); `time_t{}` is `0`.
- Mutable anonymous-namespace global `auto value = time_t{};` is `static value: shim::Global<i64> = shim::Global::new(|| 0);` (R4.17); `value = now` is `unsafe { *value.get() = now };` (Global::get is `unsafe fn get(&self) -> &mut T`, global.rs:31).
- Unused `this` in TEST_F bodies (peerId, sessionId) is `|_this|` (D-127(c) form).

## Visibility decision (needs a rulebook line, not a deviation)

`namespace current_time_mock { namespace { ... } }`: the named namespace is `pub mod current_time_mock`, its anonymous namespace is flattened into it with the standard `[no-equivalent: anonymous namespace; items are private]` tags, and `get`/`set` are `pub(crate) fn` because `TEST_F` bodies in the parent module call `current_time_mock::set(...)` and pass `current_time_mock::get` as a function pointer. `value` stays private. R2.3 has no row for an anonymous namespace nested inside a named namespace whose items are used by the parent (the table covers the reverse case). Build-fix: nothing to reconcile, the names resolve.

## Signatures used (Rust definition file:line)

- `tr_session` methods (session.rs): `downloadDir(&self) -> &Vec<u8>` 2074; `setDownloadDir(&mut self, &[u8])` 2084; `incompleteDir` 2124; `setIncompleteDir` 2134; `useIncompleteDir(&self) -> bool` 2146; `useIncompleteDir__2(&mut self, bool)` 2156; `useScript(&mut self, TrScript, bool)` 2168; `useScript__2(&self, TrScript) -> bool` 2178; `setScript(&mut self, TrScript, &[u8])` 2195; `script(&self, TrScript) -> &Vec<u8>` 2207; `set_blocklist_enabled(&mut self, bool)` 2236; `blocklist_enabled(&self) -> bool` 2248; `blocklistUrl(&self) -> &Vec<u8>` 2258; `setBlocklistUrl(&mut self, &[u8])` 2268.
- C API (session.rs): `tr_sessionSetDownloadDir` 5609, `tr_sessionGetDownloadDir` 5621, `tr_sessionSetIncompleteDir` 5687, `tr_sessionGetIncompleteDir` 5699, `tr_sessionSetIncompleteDirEnabled` 5712, `tr_sessionIsIncompleteDirEnabled` 5724, `tr_sessionSetScriptEnabled` 7518, `tr_sessionIsScriptEnabled` 7532, `tr_sessionSetScript` 7546, `tr_sessionGetScript` 7563, `tr_sessionSetRPCPassword` 7442, `tr_sessionGetRPCPassword` 7454, `tr_sessionSetRPCUsername` 7467, `tr_sessionGetRPCUsername` 7479, `tr_blocklistIsEnabled` 7215, `tr_blocklistSetURL` 7266, `tr_blocklistGetURL` 7278 (all safe fns over `*mut`/`*const tr_session`).
- `tr_peerIdInit() -> tr_peer_id_t` (`[u8; 20]`) session.rs:4024; `tr_ssha1(&[u8]) -> Vec<u8>` crypto_utils.rs:652; `PEERID_PREFIX: &[u8]` version.rs:9; `TR_SCRIPT_ON_TORRENT_ADDED` transmission.rs:1003; `TrScript(pub u8)` transmission.rs:1014.
- `tr_session_id::new(get_current_time: Option<fn() -> i64>)` session_id.rs:36 (alias session_id.rs:30); `is_local(&[u8]) -> bool` session_id.rs:322; `sv(&self) -> &[u8]` 400; `c_str(&self) -> *const c_char` 432; `Drop` 307.
- shim: `Global::new(fn() -> T)` shim/global.rs:20, `Global::get` (unsafe, `&self -> &mut T`) global.rs:31; `cstr_to_sv` (unsafe, `-> &'static [u8]`) shim/strings.rs:106; `c_str(&[u8]) -> CStrTemp` strings.rs:128; `CStrTemp::as_ptr` strings.rs:119; `B<'a>(pub &'a [u8])` strings.rs:21; `sv!`, `EXPECT_*!`, `TEST_F!` (shim/gtest.rs:331 for `EXPECT_EQ!`, the `; m` streamed form in the same macro).
- Fixture (test_fixtures.rs): `SessionTest { pub base, ..., pub(crate) session_: *mut tr_session }` at 1098-1101; `Fixture for SessionTest` 1106. `this.session_` is the field access.

## Reconcile points for the build-fix

- Every `session->` method call is the `unsafe { (*session).m() }` shape; a compile error there is the receiver shape, not the test semantics.
- `Option<Box<tr_session_id>>` plus `.as_ref().unwrap()`: no `reset()` method is called (`= None`).
- `current_time_mock::get`/`set` are `pub(crate)` (above).
- `use std::ffi::{c_char};` after `use libc;` (D-044 placement); `libc::strlen`/`libc::strtoul` are full paths, no other new `use`.
- `use crate::quark::*;` and `use crate::utils::*;` are imported per upstream includes but no name from them is used in 1-287; an unused-import warning is expected, not an error.
- `EXPECT_EQ!(Vec<u8>, &[u8])` (`salted`, `session_id_str_2` against `cs`) relies on `Vec<u8>: PartialEq<&[u8]>`; `EXPECT_EQ!(&[u8], &Vec<u8>)` (`value` against `session->...()` getters) relies on `[u8]: PartialEq<Vec<u8>>`. Both exist in std.

## Rulebook note

- `current_time_mock` visibility: see the "Visibility decision" section (R2.3 gap, `docs/rulebook` candidate for Phase 3 housekeeping).
- §7 hoisting: the `EXPECT_*!` arguments that hold an `unsafe` are hoisted (normative §7 text). `announce_list_test.rs:73` and `:269` inline the unsafe inside the macro argument with a SAFETY line above; this part follows §7 instead. Both are compile-equivalent.
