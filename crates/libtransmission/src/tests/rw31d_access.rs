// RW-31d (D-697, test-first) group G4: A01-A51 of docs/audit/batches/C90/RW-31d-test-inventory.md.
// Not translated line by line; no line format, no ledger row. Scope: access control over HTTP: GRPC corpus auth.jsonl, ipwl.jsonl, hostwl.jsonl, plus Basic auth / 401, anti-brute-force 403,
// IP whitelist 403 (IPv4-mapped), host whitelist 421, the order of the checks.
//
// Black-box only: real sockets against a session's RPC server (helpers in rw31d_common.rs), no evhttp/evbuffer/
// EvRequest/rpc_server.rs internal names. Phase 1: each test passes on the evhttp build. Phase 2: the new responder passes
// them unmodified. Tests may be added, never removed; a changed line of a test is listed with its reason in the unit record.
// Each test names its inventory id and its source (regress_http.c test, corpus id, rpc_server.rs line) in a comment.
