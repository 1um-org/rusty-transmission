# BUG-53 tools and sys-crate bugs (A15-B13, B14, B18-B28), branch B02-BUG-53

Changes (file:line):
- scripts/asan-leaks.py: `STATIC_MARK` checks project frames for OnceLock/LazyLock/thread_local/get_or_init/static (was `and False`); unused FR removed.
- scripts/miri-native/shims.c: dlopen/dlsym NULL checks abort with a message; lookup is idempotent with atomics (no racy static); curl_version, curl_version_info, curl_easy_strerror shims removed; no stdio/unistd (name clashes).
- crates/tr-libpsl-sys/build.rs: VERSION and VERSION_NUMBER read from upstream version.txt; allowlist psl_get_version; tests/link.rs version_string asserts 0.21.5; DEV tr_libpsl_sys.001.
- crates/tr-miniupnpc-sys/build.rs: cmake_system_name() full map + unit test.
- crates/tr-libevent-sys/build.rs: Windows static link libs.
- crates/tr-libb64-sys/tests/link.rs: returned length checked against raw output.
- crates/tr-libdeflate-sys/tests/link.rs: gzip bound (deflate bound + 18), incompressible round trip.
- tools/difftest/src/bin/difftest-lib.rs, difftest-peer.rs, src/main.rs: die() exit 2; checked dup/dup2; unreadable input and unhex exit 2; buflen clamp (lib).
- tools/difftest/src/bin/difftest_peer/session_modes.rs: harness_abort() (STATUS HARNESS + abort) on timeouts and syscall failures; REC_FILE (Mutex<Option<File>>, try_clone of the record stream) set from difftest-peer.rs; no unsafe added (review ruling 1).
- tools/difftest/tests/lib_regress.rs: empty-expected rows assert no entry from the file.
- tools/u10d/src/main.rs: usage/parse errors exit 2; bench 0 rejected; seed 2*seed+1.

Scope notes: src/main.rs in the Where list is tools/difftest/src/main.rs. Accepted deviations from row text (D-1410): B14 uses atomics instead of pthread_once (same once-semantics); B22 uses the deflate bound + 18 (gzip header/trailer) instead of libdeflate_gzip_compress_bound.
Rust std reopens fds 0-2 at startup, so the "fd 1 closed" acceptance case cannot be reproduced on the Rust driver; the check is code-level (C++ twin shows it). Harness-abort path: see ci-logs/gr-B02-BUG-61-abort.log (BUG-61 doc).

Evidence: ci-logs/gr-B02-BUG-53-before.log, ci-logs/gr-B02-BUG-53-after.log; G0: ci-logs/ci-B02-BUG-53.log.
DECISIONS: D-1403.
