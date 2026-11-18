# BUG-40 fixer note (C26-SES), NW-B2

## What changed (web.rs only)
- `tr_web::Impl::fetch`: a task whose `easy_` is null (URL that does not parse, or `curl_easy_init` failed) is completed at once through `Task::done()` (so through `mediator.run`), with status 0 and `did_connect` false, and is not queued. The tasks_mutex_ guard is dropped first, because the done function may call `fetch`.
- `curlThreadFunc`: if `curl_multi_init` returns null, an error is logged once and every task that reaches the queue is taken out under the lock and failed the same way (outside the lock), then the loop continues; no 100 ms poll with stuck tasks, and `is_idle` turns true.
- The trigger in rpcimpl.rs (`blocklist-update`, forbidden file) is untouched: after this change a bad `blocklist-url` gets its answer through the existing done callback.

## Tests (logs ci-logs/gr-C26-BUG-40-{before,after}.log)
- `bug40_unparsable_url_completes_at_once_with_status_0` (tests/bug40_regress.rs, web_test style, three bad URLs: "not a url", "", "http://[x"): before FAIL (`left: []`, done never called, 5 s wait), after ok. Module tests: `cargo test -p libtransmission --lib web` 14 passed.
- The null `curl_multi_init` branch has no test (libcurl does not fail on demand); it is small and shares `Task::done` with the tested path.

## Unsafe counts
web.rs 171 (unit start, before BUG-15a) -> 170 (after BUG-15a) -> 171 (after BUG-40; one `unsafe` block for the queue hand-over). Net 0 against the start of the batch.

## Suggested records
- DEV: web.0xx (fetch completes a task without easy handle at once; curl_multi_init null fails tasks), UPSTREAM_BUGS: NW-B2 fixed in audit (web.cc `Task` ctor / `curlThreadFunc`).
