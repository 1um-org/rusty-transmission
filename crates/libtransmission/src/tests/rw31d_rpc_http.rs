// RW-31d (D-697, test-first) group G3: H01-H50 of docs/audit/batches/C90/RW-31d-test-inventory.md.
// Not translated line by line; no line format, no ledger row. Scope: rpc_server.rs dispatch over HTTP: GRPC corpus tools/rpcdiff/requests/http.jsonl (all cases except the web-file
// ones, which are in rw31d_web_listener.rs), redirects, 404/405, OPTIONS, CSRF 409, 204, gzip, standard headers.
//
// Black-box only: real sockets against a session's RPC server (helpers in rw31d_common.rs), no evhttp/evbuffer/
// EvRequest/rpc_server.rs internal names. Phase 1: each test passes on the evhttp build. Phase 2: the new responder passes
// them unmodified. Tests may be added, never removed; a changed line of a test is listed with its reason in the unit record.
// Each test names its inventory id and its source (regress_http.c test, corpus id, rpc_server.rs line) in a comment.
