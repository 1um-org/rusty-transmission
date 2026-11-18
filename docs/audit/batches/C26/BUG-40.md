# BUG-40 records (C26-SES)

Code commit c31ce66a, records commit "BUG-15a, BUG-40, BUG-54: records". Fixer note: batches/C26/BUG-40-fixer-note.md. Decision D-3211.

## Rows
- DEV web.027 (task without easy handle completes at once; null curl_multi_init fails queued tasks).
- UPSTREAM_BUGS: NW-B2 fixed in audit.

## Tests
- bug40_regress::bug40_unparsable_url_completes_at_once_with_status_0: FAIL before (done never called), ok after. web module: 14 passed.
- Logs: ci-logs/gr-C26-BUG-40-{before,after}.log.
- Null curl_multi_init branch: no test (not triggerable with libcurl).
