# A19 BUG-17 (SESSION-B8; SESSION-B9 was done earlier)
Changed: `session_id.rs` `tr_session_id::sv()` returns `[u8; 48]` by value (copy of the Cell content without the NUL; the raw-slice `unsafe` is gone); `c_str()` calls `sv()` for the expiry refresh and returns the pointer into the stored NUL-terminated value (test-only user). Callers: `session.rs:1876` `sessionId() -> [u8; 48]`, `rpc_server.rs:1565` (compares `&id[..]`), `rpcimpl.rs:4657` (`&id[..]`); `rpc_server.rs:1806` unchanged (`.to_vec()` works on the array). Test adapted: `tests/session_test.rs` SessionTest.sessionId (`shim::B(&sv())`, same assertions).
Deviation id: session_id.008. Behaviour change: none (value semantics; a held id no longer changes at expiry).
Test: `SessionTest_sessionIdValueSurvivesExpiry` (holds the first `sv()` across an expiry plus a second call). Fails before at runtime (the held bytes were rewritten), passes after. Defect is observable without Miri.
Logs: ci-logs/gr-A19-BUG-17-before.log (1 FAILED), gr-A19-BUG-17-after.log (`session` filter 32 passed, `rpc` filter 34 passed 2 ignored). clippy -D warnings and fmt clean.
Unsafe (grep -c unsafe, before -> after): session_id.rs 6 -> 5; session.rs, rpc_server.rs, rpcimpl.rs unchanged.
Deferred: `c_str` removal (no non-test caller was claimed in the review; the test still uses it).
