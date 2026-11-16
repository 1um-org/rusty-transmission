# crates/libtransmission/src/port_forwarding_natpmp.rs
lines: 554 | unsafe: 22

## BUG?
- crates/libtransmission/src/port_forwarding_natpmp.rs:421-431 — documented upstream bug UB-port_forwarding_natpmp-001 (UPSTREAM_BUGS.md) is reproduced faithfully: the state stays RecvUnmap with `is_mapped_` set when `local_port_` differs from the unmapped port, matching upstream natpmp.cc:132-137.

## UNSAFE
- crates/libtransmission/src/port_forwarding_natpmp.rs:42,331,399,478 — FFI-required — zeroed C structs (`natpmp_t`, `natpmpresp_t`) used as libnatpmp out-parameters.
- crates/libtransmission/src/port_forwarding_natpmp.rs:64 — FFI-required — `closenatpmp` on the owned handle in Drop.
- crates/libtransmission/src/port_forwarding_natpmp.rs:309,314,334,384,402,463,481 — FFI-required — libnatpmp calls (initnatpmp, sendpublicaddressrequest, readnatpmpresponseorretry, sendnewportmappingrequest) that take the handle pointer.
- crates/libtransmission/src/port_forwarding_natpmp.rs:245,261 — removable-trivially — `func` is always a `c"..."` literal, so log_val can take `&'static str` and drop cstr_to_sv.
- crates/libtransmission/src/port_forwarding_natpmp.rs:263,266 — FFI-required — strnatpmperr and tr_strerror return C strings.
- crates/libtransmission/src/port_forwarding_natpmp.rs:345,350 — removable-with-refactor (build a `std::net::Ipv4Addr` from the reply's address bytes, dropping evutil_inet_ntop and the 128-byte buffer) — the union read at 345 stays unsafe unless the reply is decoded once (see 411,494,497,500).
- crates/libtransmission/src/port_forwarding_natpmp.rs:411,494,497,500 — removable-with-refactor (decode `natpmpresp_t` once into a safe Rust struct of port, lifetime and address fields after readnatpmpresponseorretry, confining union reads to one place) — union fields are only valid after a successful reply.

## RUSTIFY
- crates/libtransmission/src/port_forwarding_natpmp.rs:113-131 — C++ `enum class State : uint8_t` is emulated as a `u8` newtype with associated consts; use a `#[repr(u8)]` enum.
- crates/libtransmission/src/port_forwarding_natpmp.rs:230 — `log_val(func: *const c_char, ret: i32)` takes a C string pointer; callers at 311,316,336,386,404,465,483 pass `c"...".as_ptr()`, so `&'static str` is the idiomatic form.
- crates/libtransmission/src/port_forwarding_natpmp.rs:231-233,340-361,357,435,508 — `NATPMP_TRYAGAIN` is an integer sentinel checked by hand in every reply path; a `Result`/enum reply type would make retry explicit.
- crates/libtransmission/src/port_forwarding_natpmp.rs:309,314,334,384,402,463,481 — explicit `&mut self.natpmp_ as *mut natpmp_t` casts at seven call sites where a plain reference coerces; wrap the FFI pointer conversion once.

## DRY / YAGNI / KISS
- crates/libtransmission/src/port_forwarding_natpmp.rs:331-361,399-439,478-512 — the three reply-read blocks repeat the zeroed response, `readnatpmpresponseorretry`, `log_val`, and the `if val >= 0 … else if val != NATPMP_TRYAGAIN { state = Err }` tail; one helper covers all three.
- crates/libtransmission/src/port_forwarding_natpmp.rs:316-321,386-390,465-469 — each send repeats `log_val`, `self.state_ = if val < 0 { Err } else { RecvX }` and `setCommandTime()`; one send helper covers all three.
- crates/libtransmission/src/port_forwarding_natpmp.rs:521-552 — `tr_natpmp__PulseResult { …, tr_port::new(), tr_port::new() }` is spelled out four times; a `PulseResult` constructor from a state would remove the repetition.
- crates/libtransmission/src/port_forwarding_natpmp.rs:245,261 — `B(unsafe { cstr_to_sv(func) })` is computed in both branches of log_val; hoist it to one binding.
- crates/libtransmission/src/port_forwarding_natpmp.rs:306-554 — `self.state_ == tr_natpmp__State::X` comparisons repeat about fifteen times across the cascade; a single match on the state removes them.

## COMPLEXITY
- crates/libtransmission/src/port_forwarding_natpmp.rs:303 — `pulse` has roughly 30 branches (if/else-if chains, `&&`/`||` terms, ternaries and a 4-arm match) and nesting depth 3 across its five state blocks.

## REWRITE?
yes — `pulse` is a C-style cascade of re-checked state conditions that mixes FFI return codes with sentinel values; a single state match with per-state send/receive helpers and Result-based reply decoding would shrink it, provided UB-port_forwarding_natpmp-001 behaviour is preserved.
