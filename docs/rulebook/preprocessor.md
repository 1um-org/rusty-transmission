# preprocessor.md

Rule IDs detailed here: R4.26 R4.27 R4.28. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

### R4.26 `#include`

For each `#include` line:

| Include | Rust (placed immediately after that `//|` line) |
|---|---|
| `"libtransmission/<x>.h"` (a project header) | `use crate::<x_with_underscores>::*;` |
| `<libtransmission/<x>.h>` in tests | the same, with `crate::` |
| `"test-fixtures.h"` and other test headers | `use super::test_fixtures::*;` (the module in `src/tests/`) |
| a C++ standard-library header | no Rust; tag `[no-equivalent: #include of C++ standard library]` |
| a replaced C++ library header | no Rust; tag per §1.1; the replacement is a `shim` import (§5) written as `use crate::shim::…;` after the line |
| a kept C library header (`<event2/event.h>`, `<curl/curl.h>`, `<openssl/evp.h>`, `<libutp/utp.h>`…) | `use tr_<lib>_sys::*;` (§6.1), once per distinct crate per file (a repeat gets no Rust and the tag `[no-equivalent: already imported]`) |
| a C library header (`<cerrno>`, `<cstring>`, `<cstdlib>`, `<cstdio>`, `<ctime>`, `<cctype>`) or a POSIX/libc header (`<unistd.h>`, `<sys/stat.h>`, `<fcntl.h>`, `<sys/socket.h>`, `<errno.h>`, `<stdlib.h>`…) | `use libc;` once per file (errno through `shim::errno()`); every use of a libc function, type or macro is then written `libc::name` (`mkstemp(…)` is `libc::mkstemp(…)`; `O_RDWR` is `libc::O_RDWR`; `struct stat` is `libc::stat`) |
| any other C standard header with no name used through `libc` (`<stddef.h>`, `<stdint.h>`, `<time.h>`, `<stdbool.h>`, `<cmath>`, …) | `[no-equivalent: #include of C/C++ standard library]`; the first header whose names are used through `libc` is followed by `use libc;` instead, once per file, and later ones carry the tag (D-047e) |
| `<cfloat>`, `<climits>`, `<arpa/inet.h>`, `<netinet/in.h>` | `use libc;` |
| `<windows.h>`, `<io.h>` and other Windows/Apple headers | inactive-platform line (R4.27) |

Wildcard imports are fine. A name that two imported modules both define is resolved with the more specific module path at use.

- A `use` needed by no `#include` goes after the first `#include` line of the section, or after the section's first line if there is none; it is rule-mandated. Names reached through `use crate::*;` (§1.3) need none. `c_char`, `c_void` and the other `std::ffi` types are not among them (§1.3, D-044), and `shim` items are imported as §1.3 says.
- When a header declares a function whose definition is in another module (`crypto-utils.h` declares `tr_rand_buffer_crypto`, defined in `crypto-utils-openssl.cc`), the declaring module re-exports it at the declaration line: `pub use crate::crypto_utils_openssl::tr_rand_buffer_crypto;` (rule-mandated).
- Declarations defined in a later-wave module (D-037): the declaring module re-exports each at the declaration line (`pub use crate::<defining_module>::<name>;`). A declaration whose only definition is in an out-of-scope file is tagged `[no-equivalent: declaration; definition out of scope (<file>)]`; one never defined upstream is tagged `[no-equivalent: declaration never defined upstream]`.
- When a module and a struct share a name (`tr_strbuf`), callers add `use crate::tr_strbuf::tr_strbuf;` after the glob (rule-mandated).

### R4.27 `#ifdef` and platform branches

The target is Linux (glibc) on x86_64/arm64, built with OpenSSL and the vendored C libraries (D-002, D-010).

1. Evaluate each conditional against the table below. Translate **only the active branch**. Keep every line of the inactive branch (and the preprocessor lines themselves) as `//|` lines.
2. The `#if`, `#ifdef`, `#else`, `#elif`, `#endif` lines are `//|` lines tagged `[no-equivalent: preprocessor directive]`.
3. The directive line that opens an inactive branch carries only the optional block tag of §1.1 (or only the per-line tag of point 2): `// [no-equivalent-block: out-of-scope platform]` for `_WIN32`, `__APPLE__`, `__ANDROID__`, BSDs, `__sun`, `__NetBSD__`, or `// [no-equivalent-block: inactive configuration (<macro>)]` for feature macros. The block tag covers the lines up to the next directive line of the same nesting level; those lines need no tags.
4. Exceptions: build-mode macros (`NDEBUG`, `TR_ENABLE_ASSERTS`, `TR_FORCE_ASSERTIONS`) are R4.22 (both branches translated under `cfg`); `__cplusplus` version tests choose the C++20 branch (`TR_CONSTEXPR20` is dropped anyway, R4.20).

Feature macro values: the table is replaced by `docs/config-macros.md` (reference build, D-010). Notable: `USE_COPY_FILE_RANGE`, `USE_SENDFILE64`, `HAVE_HTONLL`, `HAVE_NTOHLL` undefined; tooling macros `__clang__`, `__clang_analyzer__`, `ENABLE_GETTEXT`, `WORKAROUND_CLANG_TIDY_*` undefined; `__has_include` is true for headers that exist. `NDEBUG` is defined in the reference build, so `TR_ASSERT` is inactive in the oracle while Rust tests run with `debug_assertions`: a Rust test failing only on a `TR_ASSERT` is reported, classified `assertion-only`, and investigated (it may be an upstream bug the oracle hides). 

`#if defined(A) && !defined(B)` and the like are evaluated on `docs/config-macros.md`. A macro that is not in it: tag `// [gap: unknown configuration macro <name>]` and treat as undefined.

When an active branch needs a Linux call that is only declared in a header the build uses (`file-posix.cc:35-38`), call it through `libc::`.

### R4.28 Forward declarations, `extern`, `typedef`, namespaces-level misc

- Forward declarations, `extern "C"` blocks in upstream headers that only declare C functions already provided by a `*-sys` crate: `[no-equivalent: forward declaration]`.
- `typedef struct { … } name_t;` is a struct named `name_t` (R4.2).
- `friend` functions/classes: tagged; visibility per §2.3.
- `extern "C"` function **definitions** in upstream that C calls back into: `#[no_mangle] pub extern "C" fn name(…)` (none expected in 4.1.4 outside tests).
- File-scope assembly, `#pragma`: `[no-equivalent: #pragma]` (and `#pragma once` is the include-guard tag).


## 1.3 additions (D-056)

**Item 17 (§1.1/R4.26): repeated `use`.** A later include that would emit a `use` already emitted in the same file (a second libc header, a repeated project header) gets the tag `[no-equivalent: already imported]` and no new `use`. The first C header followed by `use libc;` needs no tag.
```rust
//| #include <stdlib.h>
use libc;
//| #include <time.h>
// [no-equivalent: already imported]
```
