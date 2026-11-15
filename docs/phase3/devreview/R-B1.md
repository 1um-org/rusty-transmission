# R-B1 (slice-B1)
rows reviewed: 81 (slice header says 81)
findings: 13
| id | type | detail (one sentence) | suggested fix |
|---|---|---|---|
| web.007 | LOCATOR | Locator web.cc:197 is the enclosing `if (curl_ssl_verify)`; the deviating construct (`auto const* bundle = ... c_str()`) is at web.cc:199. | Change locator to `libtransmission/web.cc:199`. |
| subprocess_test.001 | LOCATOR | Locator subprocess-test.cc:34 is the function header of getTestProgramPath; the changed logic replaces `auto const exe_dir = tr_sys_path_dirname(exe_path);` at subprocess-test.cc:37. | Change locator to `tests/libtransmission/subprocess-test.cc:37`. |
| web.026 | LOCATOR | Reason is about Impl ownership and `Drop for Impl` becoming `Impl::destructor`, but locator web.cc:233 is startShutdown; the destructor being replaced is `~Impl()` at web.cc:227. | Change locator to `libtransmission/web.cc:227`. |
| web_test.002 | CATEGORY | Reason is that `tr_web` must be bound `mut` because startShutdown and fetch take `&mut self` (a borrowing need), so the category is `compile`, not `test`. | Change category to `compile`. |
| ip_cache_test.002 | CATEGORY | Reason is that std::shared_ptr is replaced by shim SharedPtr (no Deref), which is a std facility replaced by a Rust one. | Change category to `replaced-library`. |
| watchdir_test.001 | CATEGORY | Reason is that shared_ptr with event_base_free deleter is replaced by a local Arc wrapper because the shim SharedPtr lacks a deleter constructor; this is a std facility replaced by a Rust one. | Change category to `replaced-library`. |
| ip_cache_test.003 | REASON | Reason says the trait is `settings_bind_addr(&self)`, but crates/libtransmission/src/ip_cache.rs:86 declares `fn settings_bind_addr(&mut self, ...)`, and the test impl at tests/ip_cache_test.rs:258 also takes `&mut self`, so the stated reason does not describe the code. | Rewrite reason: the test impl takes `&mut self` to match the trait declaration at ip_cache.rs:86 (or drop the deviation if no mismatch remains). |
| ip_cache_test.005 | NOT-DEV | The only difference is selecting the `display_name__2` overload, which is the rule-mandated overload naming (RULEBOOK §2.2, line 82). | WITHDRAW ip_cache_test.005 (not a deviation). |
| watchdir_test.003 | NOT-DEV | The only difference is calling the `createFileWithContents__2` overload, which is rule-mandated overload naming (RULEBOOK §2.2). | WITHDRAW watchdir_test.003 (not a deviation). |
| blocklist.011 | NOT-DEV | The only difference is calling `is_valid__2`, which is rule-mandated overload naming (RULEBOOK §2.2). | WITHDRAW blocklist.011 (not a deviation). |
| torrent_magnet.104 | NOT-DEV | The changes are `announce_list__2` overload naming (RULEBOOK §2.2) and access through `tm.base` for inherited members (RULEBOOK §9.3 composition); both are rule-mandated. | WITHDRAW torrent_magnet.104 (not a deviation). |
| tr_dht.012 | NOT-DEV | The Rust tail (`if let Some(setme_node_count)`, `good < 4 || good + dubious <= 8`) is a direct translation of upstream tr-dht.cc:228-261, so the restoration is not a deviation; its category `test` is also wrong for production code in tr_dht.rs. | WITHDRAW tr_dht.012 (not a deviation). |
| blocklist.012 | REASON | Reason says the `__!` form does not fit tr_logAddInfo, but web.rs:738 already uses `tr_logAddInfo!(__!(...).to_vec())`; the real difference is the dropped `_()` translation wrapper with bformat! used instead. | Rewrite reason: the `_()` translation wrapper is dropped and the message is built with bformat! (no translation). |
