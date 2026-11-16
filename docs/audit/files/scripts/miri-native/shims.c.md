# scripts/miri-native/shims.c
lines: 70 | unsafe: 0

## BUG?
- scripts/miri-native/shims.c:20-21 — if dlopen fails, `h` is NULL and `dlsym(NULL, name)` on glibc means RTLD_DEFAULT, which finds this shim itself, so the call recurses without end; there is no NULL check.
- scripts/miri-native/shims.c:26-27 — no NULL check after `find()`; a missing symbol makes the shim call a null function pointer.
- scripts/miri-native/shims.c:26 — the lazy `static fn8 real` initialisation is unsynchronised; benign only while the native library is single-threaded under Miri.
- scripts/miri-native/shims.c:34,35,38 — curl_version, curl_version_info and curl_easy_strerror return pointers into native memory, the case the header (L8-10) says cannot work when Rust dereferences them; check their Rust callers.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — Small documented C shim layer; the NULL-handle recursion and missing NULL checks are the items to fix.
