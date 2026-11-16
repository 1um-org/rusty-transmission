# crates/libtransmission/src/watchdir_inotify.rs
lines: 443 | unsafe: 22

## BUG?
- crates/libtransmission/src/watchdir_inotify.rs:253 — `self as *mut Self` is taken from the `&mut self` borrow inside `init` and stored in libevent; that pointer outlives the borrow and is later used after `Box::from_raw` (line 103) moves ownership, an aliasing/provenance hazard.
- crates/libtransmission/src/watchdir_inotify.rs:330-331 — on a short event read the loop `break`s with the partial record still buffered, so the next callback resumes mid-record (same as C++ original, but a real stream-desync flaw).
- crates/libtransmission/src/watchdir_inotify.rs:389-390 — on a short filename read the loop `break`s and leaves the rest of the record buffered, with the same mid-record resync problem (same as C++ original).

## UNSAFE
- crates/libtransmission/src/watchdir_inotify.rs:96,103 — removable-with-refactor (construct the object as `Pin<Box<Self>>` and register the libevent callback last, so the `into_raw`/`from_raw` pair goes away) — the pair exists only to give libevent a stable `void*` to the object during construction.
- crates/libtransmission/src/watchdir_inotify.rs:124,127,139,145 — FFI-required — libevent `bufferevent_disable`/`bufferevent_free` and inotify `inotify_rm_watch`/`close` in `Drop`.
- crates/libtransmission/src/watchdir_inotify.rs:159,189 — FFI-required — `inotify_init` and `inotify_add_watch` (the latter with a pointer from a temporary `tr_pathbuf`, valid only through that statement).
- crates/libtransmission/src/watchdir_inotify.rs:219,250,253,256 — FFI-required — libevent `bufferevent_socket_new`, `bufferevent_setwatermark`, `bufferevent_setcb`, `bufferevent_enable`.
- crates/libtransmission/src/watchdir_inotify.rs:288,347 — FFI-required — libevent `bufferevent_read` into a local struct and into the name buffer.
- crates/libtransmission/src/watchdir_inotify.rs:264,267 — FFI-required — `extern "C"` libevent callback and the `void*` dereference back to `INotifyWatchdir`.
- crates/libtransmission/src/watchdir_inotify.rs:173,203,233,301,360 — removable-with-refactor (`std::io::Error::from_raw_os_error(error_code)` for the message text, instead of `tr_strerror` plus `cstr_to_sv`) — the `unsafe` only reads a C string returned by `tr_strerror`.
- crates/libtransmission/src/watchdir_inotify.rs:277 — removable-trivially (`libc::inotify_event` has only plain integer fields, so a struct literal `libc::inotify_event { wd: 0, mask: 0, cookie: 0, len: 0 }` replaces `mem::zeroed()`).

## RUSTIFY
- crates/libtransmission/src/watchdir_inotify.rs:76-78 — the associated const `InotifyWatchMask` uses C++ naming; SCREAMING_SNAKE_CASE (`INOTIFY_WATCH_MASK`) is idiomatic.
- crates/libtransmission/src/watchdir_inotify.rs:413-419 — raw `infd_: i32`, `inwd_: i32`, `event_: *mut bufferevent` with manual close/free in `Drop` (117-149); `OwnedFd` plus an RAII wrapper for the bufferevent would replace the manual lifetime code.
- crates/libtransmission/src/watchdir_inotify.rs:162,192,222 — `-1` and null sentinels for "not open" checks; `Option<OwnedFd>` and `Option<NonNull<bufferevent>>` express the same state.
- crates/libtransmission/src/watchdir_inotify.rs:284-288 — C++ out-param loop `while { nread = ...; nread != 0 }` is `loop { let n = ...; if n == 0 { break } ... }`.
- crates/libtransmission/src/watchdir_inotify.rs:291,350 — `usize::MAX` as the C `-1` error sentinel; a `Result`-returning read wrapper would make the error branch explicit.
- crates/libtransmission/src/watchdir_inotify.rs:189 — `tr_pathbuf` C-style path buffer; `CString::new(dirname)` fits (returns an error on an interior NUL instead of silently passing it).
- crates/libtransmission/src/watchdir_inotify.rs:116-149 — manual `Drop` ordering (disable, free, rm_watch, close) would be implicit with RAII owners.

## DRY / YAGNI / KISS
- crates/libtransmission/src/watchdir_inotify.rs:163-181,193-211,223-241 — three identical "Couldn't watch '{path}': {error} ({error_code})" log blocks, each with the same errno/strerror/arguments; extract one helper taking the errno.
- crates/libtransmission/src/watchdir_inotify.rs:163-181,193-211,223-241,292-308,351-367 — the errno, `tr_strerror`, `cstr_to_sv`, and `tr_logAddError!` sequence repeats five times with its own `unsafe`; one helper `log_errno(template, code)` removes the repetition and the repeated unsafe.
- crates/libtransmission/src/watchdir_inotify.rs:317-329,376-388 — the two "expected {expected_size}, got {actual_size}" blocks differ by one word and should share a helper.
- crates/libtransmission/src/watchdir_inotify.rs:124,250,256 — `EV_READ as c_short` cast repeated four times; a single const would do.
- crates/libtransmission/src/watchdir_inotify.rs:412 — `#[repr(C)]` on `INotifyWatchdir` has no FFI use in this file (YAGNI).
- crates/libtransmission/src/watchdir_inotify.rs:77,86,105,155,262,273 — one `impl INotifyWatchdir` block per method; one block would do.
- crates/libtransmission/src/watchdir_inotify.rs:414-415 — `base: Box<BaseWatchdir>` is a second heap allocation kept for the stable timer address (D-046); indirection with a stated reason.

## COMPLEXITY
- crates/libtransmission/src/watchdir_inotify.rs:274 — `handleInotifyEvent`: `while` plus four `if`s and three `TR_ASSERT!`s, plus an `unwrap_or`; nesting depth 3 (while, then if, then if) and roughly 7 decision points.
- crates/libtransmission/src/watchdir_inotify.rs:118 — `Drop`: nesting depth 3 (if fd, then if watch), about 4 decision points; below threshold.

## REWRITE?
no — the fixes are local (RAII fd and bufferevent wrappers, one error-logging helper, a `loop` for the read, Box-first construction); the libevent callback design stays.
