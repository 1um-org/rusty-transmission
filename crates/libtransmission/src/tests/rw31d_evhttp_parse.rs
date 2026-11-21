// RW-31d (D-697, test-first) group G1: P01-P19 of docs/audit/batches/C90/RW-31d-test-inventory.md.
// Not translated line by line; no line format, no ledger row. Scope: libevent regress_http.c, request parsing and limits (basic, basic_trailing_space, simple_nonconformant, base,
// bad_request, failure, incomplete, incomplete_timeout, multi_line_header, negative_content_length analog, stream_in analog
// (chunked request body), data_length_constraints at evhttp's defaults).
//
// Black-box only: real sockets against a session's RPC server (helpers in rw31d_common.rs), no evhttp/evbuffer/
// EvRequest/rpc_server.rs internal names. Phase 1: each test passes on the evhttp build. Phase 2: the new responder passes
// them unmodified. Tests may be added, never removed; a changed line of a test is listed with its reason in the unit record.
// Each test names its inventory id and its source (regress_http.c test, corpus id, rpc_server.rs line) in a comment.
