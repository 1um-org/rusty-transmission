# crates/libtransmission/src/platform.rs
lines: 583 | unsafe: 5

## BUG?
- crates/libtransmission/src/platform.rs:336 — tr_getDefaultConfigDir always returns the XDG path; C++ (:313-316) returns ~/Library/Application Support/<appname> under __APPLE__, so on this darwin build the default config dir diverges.
- crates/libtransmission/src/platform.rs:345 — pub fn tr_getDefaultConfigDirToBuf is safe but takes a raw `*const c_char` and dereferences it at :349; a safe fn cannot guarantee a valid NUL-terminated pointer and should be an unsafe extern "C" fn.
- crates/libtransmission/src/platform.rs:393 — pub fn tr_getDefaultDownloadDirToBuf is safe yet writes through a raw `*mut u8` for buflen bytes via tr_strv_to_buf; the safe signature has no null or length contract.
- crates/libtransmission/src/platform.rs:511 — pkg is hardcoded to "/usr/local/share" where C++ (:510) uses the build-time PACKAGE_DATA_DIR, so the XDG_DATA_DIRS candidate order diverges from the C++ build configuration.
- crates/libtransmission/src/platform.rs:173 — the getpwuid_r return code is discarded; the null check at :176 catches failure, but the errno/ERANGE cause is lost.

## UNSAFE
- crates/libtransmission/src/platform.rs:166,173,179,349 — FFI-required — passwd out-struct initialisation, getpwuid_r, reading the C-owned pw_dir, and the C-ABI char* entry point of tr_getDefaultConfigDirToBuf.
- crates/libtransmission/src/platform.rs:517 — removable-trivially — pkg is a fixed literal; b"/usr/local/share" needs no pointer round trip through shim::cstr_to_sv.

## RUSTIFY
- crates/libtransmission/src/platform.rs:487 — std::list of candidates is a LinkedList; a Vec is enough since it is only pushed to and iterated.
- crates/libtransmission/src/platform.rs:523 — tr_strv_sep out-param loop with a token and a moving view; use split(|&b| b == b':') with trim and a non-empty filter.
- crates/libtransmission/src/platform.rs:187,223,237,248,559 — an empty Vec is the "not found" sentinel; Option<Vec<u8>> makes absence explicit.
- crates/libtransmission/src/platform.rs:232 — hand-rolled windows().position substring search with index arithmetic for key="val"; a line-based parse would be clearer.

## DRY / YAGNI / KISS
- crates/libtransmission/src/platform.rs:146 — the `let dir = tr_env_get_string(...); if !dir.is_empty() { return dir; }` pattern repeats at :146, :197, :306, :407, :417 and :493; one helper returning Option removes six copies.
- crates/libtransmission/src/platform.rs:2 — c_void is imported but never used.
- crates/libtransmission/src/platform.rs:108 — `use crate::tr_strbuf::tr_strbuf;` duplicates the glob import on :107.
- crates/libtransmission/src/platform.rs:403 — session parameter is unused in tr_getWebClientDir (C++ marks it [[maybe_unused]]); callers at rpc_server.rs:2402,2419 and platform_test.rs:184 still pass it.
- crates/libtransmission/src/platform.rs:241 — wrapping_add on indices that are already bounds-checked (:235, :246); plain + is clearer (same at :243 and :264).

## COMPLEXITY
- crates/libtransmission/src/platform.rs:403 — tr_getWebClientDir: ~8 branch points (two env checks, XDG_DATA_HOME if/else, XDG_DATA_DIRS loop, candidate for-loop, isWebClientDir guard, token guard), nesting depth 4.
- crates/libtransmission/src/platform.rs:212 — getXdgEntryFromUserDirs: ~6 branch points (early returns at :221, :235, :246, the $HOME replace guard at :261).

## REWRITE?
no — this is a straight port of small path lookups; fixing the macOS branch, making the raw-pointer entry points unsafe extern fns, and the Option/helper refactors is enough.
