# BUG-49 last callers (C58)
- web.rs:696-698 tr_env_key_exists -> tr_env_key_exists_cstr; makemeta.rs:958 sha.add -> add_slice(&buf); tr_dht.rs dht_random_bytes: one slice from the C pointer (SAFETY) then tr_rand_buffer_slice; crypto_utils.rs tr_salt_shaker: one byte Vec filled by tr_rand_buffer_slice, split by RandBytes::from_ne_bytes_slice (same single draw).
- Deleted: utils.rs tr_env_key_exists (no caller left, //| lines kept under no-equivalent comments).
- Kept: tr_rand_buffer (tests/makemeta_test.rs:92, tests/web_utils_test.rs:416), tr_sha1::add (test crypto_utils.rs sha_add_slice_matches_add): DC units.
- Tests: crypto_utils, makemeta, web, dht, utils filters and crypto_utils --release: same counts before/after (logs ci-logs/gr-C58-BUG-49-{before,after}.log).
- Unsafe: tr_dht 45->46, utils 6->5, TOTAL 3023 -> 3023. DEFERRED: none.
