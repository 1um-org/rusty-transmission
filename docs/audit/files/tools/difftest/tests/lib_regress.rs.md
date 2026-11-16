# tools/difftest/tests/lib_regress.rs
lines: 188 | unsafe: 0

## BUG?
- tools/difftest/tests/lib_regress.rs:50-51 — the two empty-expected rows ("[::1] 5" and the comment-only file) pass for any output, because `got[..0]` always matches; the assert at L60-63 checks nothing for them, so a regression that pings nodes is not caught.
- tools/difftest/tests/lib_regress.rs:177-181 — tr_clientForId is called with a raw buffer pointer and length outside any unsafe block, so the callee is a safe fn that writes through a raw pointer.

## UNSAFE
- none

## RUSTIFY
- tools/difftest/tests/lib_regress.rs:177-182 — C-style out-buffer with a NUL terminator (buf, buf.len(), then position(0)); tr_clientForId should return the name directly.
- tools/difftest/tests/lib_regress.rs:12,27 — global static DHT_LOCK serialises tests that share global DHT/libevent state; keep it, but it is the only global in this file.

## DRY / YAGNI / KISS
- tools/difftest/tests/lib_regress.rs:14-21 — ping_list is TEST-ONLY: its only callers are the test at L59 in this file.
- tools/difftest/tests/lib_regress.rs:67-71 — repo_file is TEST-ONLY: its only callers are the tests at L76 and L138 in this file.
- tools/difftest/tests/lib_regress.rs:77-90 — the remote_361 test string-matches and splits a source line of remote.rs; a formatting change fails the test before any semantics are checked.
- tools/difftest/tests/lib_regress.rs:139-152 — the session_455 test parses upstream session.cc with string splits, and L161-162 repeat the constants that L154-160 already compare against upstream.

## COMPLEXITY
- tools/difftest/tests/lib_regress.rs:75 remote_361_curlopt_httpauth_equals_curlauth_any — about 7 branch points (find closure, let-else, find_map, find, two ifs, and the unwrap chains).

## REWRITE?
no — the tests are right in intent; fix the empty-expected assertions and the unsafe-less call in place.
