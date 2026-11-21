// RW-31d (D-697, test-first) group G2: C01-C15 of docs/audit/batches/C90/RW-31d-test-inventory.md.
// Not translated line by line; no line format, no ledger row. Scope: libevent regress_http.c, methods and connection handling (allowed_methods, put, delete, request_extra_body,
// connection, persist_connection, post with Expect, data_length_constraints Expect cases, chunk_out/stream_out analog,
// terminate_chunked analog, write_during_read, close_detection), evhttp reply framing (Date, Content-Length, default
// Content-Type, keep-alive/close, HTTP/1.0).
//
// Black-box only: real sockets against a session's RPC server (helpers in rw31d_common.rs), no evhttp/evbuffer/
// EvRequest/rpc_server.rs internal names. Phase 1: each test passes on the evhttp build. Phase 2: the new responder passes
// them unmodified. Tests may be added, never removed; a changed line of a test is listed with its reason in the unit record.
// Each test names its inventory id and its source (regress_http.c test, corpus id, rpc_server.rs line) in a comment.
