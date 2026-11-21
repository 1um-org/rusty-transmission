# UNS-03: changed lines of existing tests (D-697, B86 worker rules)

Every changed line of an existing test, with its reason. No test is removed. New tests (the `uns03_golden` modules of S0) are
additions; their expected values were captured on base 18dc8d67 and are not edited by S1..S3.

## S0 (goldens, base code)
No existing test line changed. Added: `web_utils::uns03_golden` (3), `announcer_http::uns03_golden` (1, SessionTest),
`magnet_metainfo::uns03_golden` (1), `webseed::uns03_golden` (1), `announce_list::uns03_golden` (1),
`announcer::uns03_golden` (1, SessionTest), `remote::uns03_golden` (2, utils). Test seams (cfg(test), outside the golden
modules, the only code that follows the output API): `web_utils::uns03_percent_encode`, `web_utils::uns03_percent_encode_digest`,
`webseed::uns03_make_url`.
