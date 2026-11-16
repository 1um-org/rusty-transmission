# crates/libtransmission/src/port_forwarding.rs
lines: 583 | unsafe: 15

## BUG?
- crates/libtransmission/src/port_forwarding.rs:291,296 — the timer callback captures a raw `*mut Self` taken from an earlier `&mut self` and re-enters `onTimer` while the owning `Box<dyn Timer>` is executing, a Stacked-Borrows aliasing hazard that the SAFETY comment at line 295 defers to Miri.
- crates/libtransmission/src/port_forwarding.rs:329,332 — `natpmp_.as_ref().unwrap()` panics if the state is MAPPED while `natpmp_` is None; this holds only because natPulse creates `natpmp_` first and stopForwarding clears both states, and no type enforces it.

## UNSAFE
- crates/libtransmission/src/port_forwarding.rs:146 — removable-with-refactor (give `tr_port_forwarding_impl` a lifetime parameter holding `&'m mut dyn Mediator` and drop the `transmute` lifetime erasure) — the mediator-outlives-object rule is currently enforced only by upstream convention.
- crates/libtransmission/src/port_forwarding.rs:199,267,293,296,375,437 — removable-with-refactor (replace the raw-pointer timer callback and the `unsafe fn natPulse(this: *mut Self)` re-entry with an owned flag or queue that the owner polls, so natPulse can take `&mut self`) — these exist only because the timer closure and mediator callbacks re-enter the object.
- crates/libtransmission/src/port_forwarding.rs:462,470,493,495,499 — removable-with-refactor (pass `&mut dyn Mediator` into each entry point instead of storing and dereferencing a `*mut dyn`) — each dereference repeats the same "mediator outlives this object" argument, and the timer path is what currently blocks passing it.
- crates/libtransmission/src/port_forwarding.rs:491 — removable-with-refactor (hold the handle as `Option<Box<tr_upnp>>`, since tr_upnpClose at port_forwarding_upnp.rs:523 already frees it with `Box::from_raw`) — the raw handle and `&mut *` deref exist only for ownership.
- crates/libtransmission/src/port_forwarding.rs:513,515 — removable-trivially (getNatStateStr can return `&'static str` instead of `*const c_char`, so the cstr_to_sv round trip is unnecessary).

## RUSTIFY
- crates/libtransmission/src/port_forwarding.rs:152,274-277,552 — `upnp_` is a raw `*mut tr_upnp` with manual null checks and reset; use `Option<Box<tr_upnp>>`.
- crates/libtransmission/src/port_forwarding.rs:558 — `mediator_` is a stored raw `*mut dyn Mediator`; a borrowed `&mut dyn` with a lifetime is the idiomatic form (see UNSAFE line 146).
- crates/libtransmission/src/port_forwarding.rs:394-430 — getNatStateStr returns `*const c_char` built from `c"...".as_ptr()` in each arm; return `&'static str` from the match.
- crates/libtransmission/src/port_forwarding.rs:291-297 — a boxed closure holding a raw self-pointer is a C++ callback idiom; shared state through `Rc<RefCell<..>>`/`Weak` or a channel the owner drains is the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/port_forwarding.rs:560-573 — the `tr_port_forwarding` trait impl only forwards to inherent methods of the same names (lines 182-245); move the bodies into the trait impl and keep one set.
- crates/libtransmission/src/port_forwarding.rs:578-583 — `create` returns `Option<Box<dyn tr_port_forwarding>>` but always returns `Some`, while upstream returns a never-null unique_ptr; return the `Box` directly.
- crates/libtransmission/src/port_forwarding.rs:462,470,493,495,499 — five identical `unsafe { (*(*this).mediator_).… }` dereferences with the same SAFETY text; one `mediator()` accessor would cover them.
- crates/libtransmission/src/port_forwarding.rs:199,267 — the same `Self::natPulse(self as *mut Self, …)` call with duplicated SAFETY text; fold into one helper.

## COMPLEXITY
- none — natPulse (437) has about 8 branches at nesting depth 2 and restartTimer (306) about 6; nothing near a high-complexity threshold.

## REWRITE?
no — the file is a thin wrapper around upstream control flow; its problems (raw mediator and timer pointers, raw upnp handle, Option-returning create) are fixed by local refactors without changing behaviour.
