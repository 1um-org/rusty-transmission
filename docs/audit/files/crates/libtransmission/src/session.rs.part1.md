# crates/libtransmission/src/session.rs lines 1-1366
lines: 1366 | unsafe: 23

## BUG?
- crates/libtransmission/src/session.rs:199 — `pub extern "C" fn onCanRead` is a safe fn that dereferences a raw `vself` pointer, so any safe caller can trigger UB; it should be `unsafe extern "C" fn` or otherwise sealed.
- crates/libtransmission/src/session.rs:292 — `udp_core_.as_ref().unwrap()` panics if the UDP core is unset; C++ `->` would be a null deref, so this is a safer divergence, but confirm `udp_core_` is always set before the announcer sends.
- crates/libtransmission/src/session.rs:365 — `config_dir()` returns `&[u8]` whose lifetime is bound to the mediator `&self`, not to the session it reads; the slice can outlive a session mutation or drop.
- crates/libtransmission/src/session.rs:387,486,708,819 — `timer_maker()` builds `&mut dyn TimerMaker` from a raw deref with an unbounded lifetime; several mediators sharing one session can yield aliasing `&mut` to the same timer maker.
- crates/libtransmission/src/session.rs:792,798 — `settings_bind_addr()` returns slices into `settings_` through a raw deref with an unbounded lifetime, same hazard as line 365.

## UNSAFE
- crates/libtransmission/src/session.rs:204 — FFI-required: libevent callback casts the `void*` cb_data back to `BoundSocket` and calls `cb_`; the C boundary requires this.
- crates/libtransmission/src/session.rs:292,304,312,365,376,387,453,464,475,486,498,501,559,675,686,697,708,792,798,819 — removable-with-refactor (replace each mediator's `*mut tr_session` back-pointer with a safe handle or scoped `&mut` access passed per call) — every mediator method dereferences its raw session pointer; the D-115(a1) note records that raw receivers were chosen to avoid aliasing `&mut tr_session`, so this is a non-trivial change.
- crates/libtransmission/src/session.rs:504,776 — removable-with-refactor (route the re-entry from the port-forwarding timer and the IP-cache fetch through a queued call instead of a raw-receiver static call) — both pass `self.session_` to static methods to avoid forming `&mut tr_session`, which needs the re-entry path restructured.

## RUSTIFY
- crates/libtransmission/src/session.rs:256-258,323-325,401-404,517-519,573-575,624-626,728-730,830-832 — each mediator stores a raw `*mut tr_session` back-pointer (C++ `tr_session&`/`tr_session*`); a safe shared handle or index would remove the need for raw pointers here.
- crates/libtransmission/src/session.rs:787-808 — `match` with an explicit `return` in every arm; an expression-valued `match` returning `&[u8]` is more idiomatic.
- crates/libtransmission/src/session.rs:1247-1366 — manual `Field__MemberPtr` accessor structs emulate C++ member pointers (`&Settings::x`); a table built from a macro or closures would replace ~40 hand-written impls.

## DRY / YAGNI / KISS
- crates/libtransmission/src/session.rs:6,77 — `use crate::transmission::*;` is imported twice (line 77 repeats the import at line 6); `use libc;` at line 36 is mid-file among `use` lines.
- crates/libtransmission/src/session.rs:233-238,275-281,342-347,439-444,545-550,592-597,661-666,762-767 — eight `new(session)` constructors each do `let mut this = Self{..}; this`; the `mut` binding and temporary are unnecessary.
- crates/libtransmission/src/session.rs:259-266,326-333,405-430,520-536,576-583,627-652,731-753,833-843 — trait impls that only forward to same-named inherent methods, duplicating every signature; the indirection adds no behavior.
- crates/libtransmission/src/session.rs:921-984 — `Settings::new` builds via `let mut this = Self{..}; this`; a direct struct literal suffices.
- crates/libtransmission/src/session.rs:997-1001 — `new__2` does `let mut this = Self::new(); this.load(src); this`; the same logic can be written in two lines without the temporary.
- crates/libtransmission/src/session.rs:1247-1366 — about 40 identical six-line `Field__MemberPtr` impl blocks; a single macro would remove the duplication.
- crates/libtransmission/src/session.rs:1182 — `tr_session__Settings__Field` alias has no references anywhere under `crates/`; dead code (no caller at all, not TEST-ONLY).

## COMPLEXITY
- none

## REWRITE?
no — this chunk is a faithful, mechanical port of the C++ header's mediators and settings; the only substantive change it would need (replacing raw session back-pointers) is a design-level refactor, not a rewrite.
