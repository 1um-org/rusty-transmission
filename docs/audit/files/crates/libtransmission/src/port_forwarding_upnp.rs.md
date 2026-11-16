# crates/libtransmission/src/port_forwarding_upnp.rs
lines: 835 | unsafe: 22

## BUG?
- crates/libtransmission/src/port_forwarding_upnp.rs:588,641-643,183 — FreeUPNPUrls at 588 leaves `urls` holding freed pointers when UPNP_GetValidIGD fails (641-643 do not reset it), so Drop at 183 frees them again unless FreeUPNPUrls nulls its fields (not verified here).
- crates/libtransmission/src/port_forwarding_upnp.rs:523-528 — tr_upnpClose drops a handle still in Discovering (allowed by the assert at 178) without freeing the UPNPDev list the worker later produces, leaking it (same as upstream destructor).
- crates/libtransmission/src/port_forwarding_upnp.rs:766-767,680-681,697 — isMapped is set true if either TCP or UDP mapping succeeds, but the next pulse's port check requires both and clears it, so WillMap re-runs every pulse when one protocol fails (matches upstream logic).
- crates/libtransmission/src/port_forwarding_upnp.rs:305-306 — the upnpDiscover failure log prints errno, which that call does not set, so the message is misleading (UB-port_forwarding_upnp-002, carried over).
- crates/libtransmission/src/port_forwarding_upnp.rs:455-463 — the return value of UPNP_DeletePortMapping is discarded, so unmap failures are silent (matches upstream line 453).

## UNSAFE
- crates/libtransmission/src/port_forwarding_upnp.rs:151,153 — FFI-required — zeroing bindgen C structs UPNPUrls and IGDdatas to their `= {}` initial value; they have no Rust Default.
- crates/libtransmission/src/port_forwarding_upnp.rs:183,588,657 — FFI-required — FreeUPNPUrls and freeUPNPDevlist release miniupnpc-allocated memory.
- crates/libtransmission/src/port_forwarding_upnp.rs:288,341,412,455,603 — FFI-required — miniupnpc discovery, IGD description and port-mapping calls.
- crates/libtransmission/src/port_forwarding_upnp.rs:305,434,648 — FFI-required — tr_strerror returns a C string.
- crates/libtransmission/src/port_forwarding_upnp.rs:432,621,629,636,716,718,781,783 — FFI-required — reads NUL-terminated C strings via shim::cstr_to_sv.
- crates/libtransmission/src/port_forwarding_upnp.rs:527 — removable-with-refactor (own the handle as Box in the Rust caller and drop the raw tr_upnpInit/tr_upnpClose pair, if no C++ caller remains) — manual Box::into_raw/from_raw lifetime for the handle.

## RUSTIFY
- crates/libtransmission/src/port_forwarding_upnp.rs:114-139 — UpnpState is a u8 newtype with associated consts spread over five impl blocks; it should be a plain `enum` with derives.
- crates/libtransmission/src/port_forwarding_upnp.rs:262 — the `_` arm exists only because the u8 newtype is not exhaustive; a real enum makes the match in port_fwd_state (235-266) exhaustive.
- crates/libtransmission/src/port_forwarding_upnp.rs:471-477,613 — miniupnpc status codes are u8 consts compared via `as i32`; a typed enum or a converted result would remove the casts.
- crates/libtransmission/src/port_forwarding_upnp.rs:318,371,383,442 — get_specific_port_mapping_entry and upnp_add_port_mapping return raw i32 error codes; `Result` with a typed error would be idiomatic.
- crates/libtransmission/src/port_forwarding_upnp.rs:391-393,439-440 — manual errno save/restore around the add-mapping call; this is a C-ism for the caller to handle.
- crates/libtransmission/src/port_forwarding_upnp.rs:514-530 — raw `*mut tr_upnp` handle with manual new/delete (Box::into_raw / from_raw).
- crates/libtransmission/src/port_forwarding_upnp.rs:486-492 — an empty bindaddr is encoded as a null pointer; `Option<&CStr>` would express this directly.
- crates/libtransmission/src/port_forwarding_upnp.rs:673-675,704-707,761-764 — protocol is passed as raw `c"TCP"`/`c"UDP"` pointers; a `Proto { Tcp, Udp }` enum would type it.
- crates/libtransmission/src/port_forwarding_upnp.rs:609 — `lanaddr.len().wrapping_sub(1) as i32` is an unchecked `as` cast; `i32::try_from` (or a const) would state the intent, and wrapping_sub is unnecessary for a non-empty array.

## DRY / YAGNI / KISS
- crates/libtransmission/src/port_forwarding_upnp.rs:301-306,429-435,644-649 — the same "failed: {strerror} ({errno})" log is written three times; one helper would cover all of them.
- crates/libtransmission/src/port_forwarding_upnp.rs:432,621,629,636,716,718,781,783 — the repeated `shim::B(unsafe { shim::cstr_to_sv(...) })` with its SAFETY comment could be one helper.
- crates/libtransmission/src/port_forwarding_upnp.rs:673-675,704-707,761-764 — TCP and UDP are handled by copy-pasted call pairs; a loop over both protocols would dedupe them.
- crates/libtransmission/src/port_forwarding_upnp.rs:579,582-584 — `is_some()` then `as_ref().unwrap()`, then `take().unwrap()` followed by a redundant `discover_future = None` at 584 (take already cleared it).
- crates/libtransmission/src/port_forwarding_upnp.rs:274,494 — upnp_discover's `msec` parameter is always 2000 (493-494); YAGNI.
- crates/libtransmission/src/port_forwarding_upnp.rs:470,474,476 — UPNP_IGD_NONE, UPNP_IGD_VALID_NOT_CONNECTED and UPNP_IGD_INVALID are never used in this file; dead constants.
- crates/libtransmission/src/port_forwarding_upnp.rs:276-296 — `have_err` is a single-use variable and `ret`/`err` are pre-initialized then overwritten; binding once would be simpler.
- crates/libtransmission/src/port_forwarding_upnp.rs:209-210 — `#[repr(C)]` and `pub` fields on a handle that C only sees as an opaque pointer; neither is needed for that.

## COMPLEXITY
- crates/libtransmission/src/port_forwarding_upnp.rs:541 — tr_upnpPulse, about 24 branches (11 ifs, else arms, ~10 &&/|| terms), nesting depth 3 (576 → 603 → 613).

## REWRITE?
yes — this is a line-by-line port of a C++ state machine: a u8 newtype state, a raw-pointer handle, manual errno handling and one ~24-branch function. Restructure as an enum state with per-state methods on an owned struct, keeping behaviour and log strings identical.
