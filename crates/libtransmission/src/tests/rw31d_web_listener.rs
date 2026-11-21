// RW-31d (D-697, test-first) group G5: W01-W22 of docs/audit/batches/C90/RW-31d-test-inventory.md.
// Not translated line by line; no line format, no ledger row. Scope: web client files (GW smoke-webui.sh, corpus http.0019-0023 and 0047), the listener (unix socket, IPv6, bind
// retry, socket mode, unlink), and the D-19041 flush-before-free test (session-close reply is never lost).
//
// Black-box only: real sockets against a session's RPC server (helpers in rw31d_common.rs), no evhttp/evbuffer/
// EvRequest/rpc_server.rs internal names. Phase 1: each test passes on the evhttp build. Phase 2: the new responder passes
// them unmodified. Tests may be added, never removed; a changed line of a test is listed with its reason in the unit record.
// Each test names its inventory id and its source (regress_http.c test, corpus id, rpc_server.rs line) in a comment.
