# BUG-112: items for after the rebase (RC112 findings outside the unit)

Track-B files, not edited here (rule 10). The comments say the web dir is read in `tr_rpc_server::new`; after BUG-112 it is
read in `tr_rpc_server::new_unstarted` (rpc_server.rs:2638). Comment text only:

- crates/libtransmission/src/tests/rw31d_access.rs:80 `// the web dir is read once, in tr_rpc_server::new, so the variable is held only around the start`
- crates/libtransmission/src/tests/rw31d_web_listener.rs:79 `/// Starts a session with the fixture web directory (`CLUTCH_HOME` is read once, in tr_rpc_server::new).`

Change both to `tr_rpc_server::new_unstarted` (the constructor calls it before the start is posted).
