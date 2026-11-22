# RPC size limits check (worker 107-X105, A106 head)

Verdict: BY DESIGN. libevent's defaults are unlimited, upstream sets no limit, the port copies both. Paths below: libevent = upstream/third-party/libevent.

## (a) libevent defaults are unlimited
- http.c:3678-3679 (evhttp_new_object): `evhttp_set_max_headers_size(http, EV_SIZE_MAX); evhttp_set_max_body_size(http, EV_SIZE_MAX);`
- http.c:3884-3898: a negative argument (EV_SIZE_MAX passed as ev_ssize_t is -1) stores `default_max_headers_size = EV_SIZE_MAX` and `default_max_body_size = EV_UINT64_MAX`.
- http.c:4260-4261 (evhttp_get_request_connection): the connection copies `evcon->max_headers_size = http->default_max_headers_size; evcon->max_body_size = http->default_max_body_size;`.
- http.c:2394-2395 (evhttp_connection_base_bufferevent_new): initial `max_headers_size = EV_SIZE_MAX; max_body_size = EV_SIZE_MAX;`.
- The checks exist (http.c:953, 1094-1096, 2035, 2041, 2111, 2147, 2255) but compare against these maxima, so they never fire.

## (b) upstream rpc-server.cc sets no limit
- Grep: `grep -rn "evhttp_set_max\|evhttp_set_timeout\|max_connections" upstream/libtransmission/rpc-server.cc` gives none; across upstream/libtransmission only webseed.cc:121,136 has `max_connections` (unrelated, webseed).
- rpc-server.cc:783 `auto* const httpd = evhttp_new(base);` then :785 `evhttp_set_allowed_methods(httpd, GET | POST | OPTIONS)` is the only server configuration.
- The handler's only length use is rpc-server.cc:394 (`evbuffer_get_length(input_buffer)`, building the request body view); no cap.

## (c) our port applies no other limit
- crates/libtransmission/src/rpc_http.rs:7477-7478 `MAX_HEADERS_SIZE = usize::MAX`, `MAX_BODY_SIZE = u64::MAX`, the 1:1 copy of the libevent defaults. Their uses are the 1:1 ported checks at rpc_http.rs:8569, 8795-8796, 10012, 10026, 10153, 10226, 10412-10413.
- rpc_http.rs:7484 defines HTTP_ENTITYTOOLARGE (413), the libevent status, not an extra limit.
- Greps for limit/MAX_/too large in rpc_server.rs: only `anti_brute_force_limit` (login attempts, rpc_server.rs:137, 1853-1859; ported from upstream). No body-length check, no chunk limit.
