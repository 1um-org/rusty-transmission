# crates/libtransmission/src/peer_socket.rs
lines: 507 | unsafe: 14

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/peer_socket.rs:385,388,436 — FFI-required — utp_set_userdata, utp_close and utp_write are libutp C calls with no safe wrapper.
- crates/libtransmission/src/peer_socket.rs:53,65,91,343,398 — removable-with-refactor (tagged enum for the handle) — zeroed() only fills the union placeholder; an enum handle needs no zero value.
- crates/libtransmission/src/peer_socket.rs:329,355,369,374,420,485 — removable-with-refactor (tagged enum for the handle) — each union read relies on type_ to know the active field; an enum turns that invariant into a match.

## RUSTIFY
- crates/libtransmission/src/peer_socket.rs:228 — Type is a u8 newtype with associated consts (:215-225); use a plain enum { None, TCP, UTP } with derives.
- crates/libtransmission/src/peer_socket.rs:202 — C++ union handle plus a separate type_ tag; an enum carrying the tcp fd or utp pointer makes the tag and payload one value.
- crates/libtransmission/src/peer_socket.rs:63 — hand-written move constructor and move-assign (new_move, operator_move_assign) that close and invalidate the source; Rust moves are bitwise and moved-from values are not dropped, so these can go.
- crates/libtransmission/src/peer_socket.rs:406 — try_write reports errors through an out-param Option<&mut tr_error> and a 0 sentinel; return Result<usize, tr_error>.
- crates/libtransmission/src/peer_socket.rs:471 — try_read has the same out-param and 0 sentinel.
- crates/libtransmission/src/peer_socket.rs:430 — errno is read and written via shim::set_errno/shim::errno; std::io::Error::last_os_error() covers this.
- crates/libtransmission/src/peer_socket.rs:238 — process-wide AtomicUsize static for the open-socket count; matches the C++ static member, so keep unless sessions must be isolated.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_socket.rs:53 — the zeroed literal `Self { handle: zeroed, socket_address_: tr_socket_address::new(), type_: None }` is repeated at new (:53) and new_move (:65); the zero reset is repeated again at :91 and :398.
- crates/libtransmission/src/peer_socket.rs:285 — macros tr_logAddErrorIo, tr_logAddWarnIo and tr_logAddDebugIo (:285-295) are never invoked in this file; only tr_logAddTraceIo is used.
- crates/libtransmission/src/peer_socket.rs:260 — `use libc;` is unused in this file (no libc:: path appears).
- crates/libtransmission/src/peer_socket.rs:299 — tr_logAddTraceIo calls display_name() while the three sibling macros call display_name__2(); same effect, inconsistent naming.

## COMPLEXITY
- crates/libtransmission/src/peer_socket.rs:406 — try_write: ~6 branch points (max==0, is_tcp, is_utp, n_written>0, error guard with three conditions), nesting depth 3.
- crates/libtransmission/src/peer_socket.rs:365 — close: ~4 branch points (is_tcp && handle != BAD, else-if is_utp, nested unsafe reads).

## REWRITE?
yes — the union-plus-u8-tag handle with zeroed() placeholders and hand-written moves is C++-shaped; an enum-backed handle with Drop removes 11 of the 14 unsafe sites and leaves the three libutp calls.
