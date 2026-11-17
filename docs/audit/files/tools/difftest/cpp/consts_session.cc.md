# tools/difftest/cpp/consts_session.cc
lines: 15 | unsafe: 0 (C++ file; the include hazard is listed under UNSAFE)

## BUG?
- tools/difftest/cpp/consts_session.cc:4 — `#include "libtransmission/session.cc"` compiles a whole `.cc` into this translation unit and relies on `--allow-multiple-definition` at link time (per the comment at L3) against `libtransmission.a`; the linker then silently picks one definition of any duplicated symbol, so the test may not read the constants it claims to read.
- tools/difftest/cpp/consts_session.cc:12-13 — `std::chrono::duration_cast` and `std::chrono` are used without `#include <chrono>`; they come in only transitively through `session.cc`.

## UNSAFE
- tools/difftest/cpp/consts_session.cc:4 — textual `#include` of a `.cc` pulls in an entire translation unit and its anonymous-namespace internals; this is an ODR and link-time hazard — removable-with-refactor (move `QueueInterval` and `SaveInterval` to a header or a shared constants file, so the driver includes that header and not `session.cc`).

## RUSTIFY
- tools/difftest/cpp/consts_session.cc:10-13 — `std::printf` with two manual `duration_cast<milliseconds>(...).count()` and `static_cast<long long>` casts; `std::format` or a small helper that prints a `std::chrono::milliseconds`.

## DRY / YAGNI / KISS
- tools/difftest/cpp/consts_session.cc:12-13 — the two `duration_cast` lines repeat the same conversion; a helper covers both.
- none for dead code: both constants are printed by `main`.

## COMPLEXITY
- none

## REWRITE?
no — a 15-line probe; the only real fix is moving the two constants out of `session.cc` into a header, which is a refactor, not a rewrite.
