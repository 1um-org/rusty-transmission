# A47 UNS-05b fixer note (session_modes.rs)

- `on_session` now requires `F: FnOnce() + Send + 'static`; the `AssertSend` (1 unsafe block) is gone.
- `remove_torrent` captures the torrent as `SessionPtr<tr_torrent>`; the other pointer captures were already `usize`.
- The non-Send shared cells (`SharedPtr<tr_peerIo>`, `MsgsState`, handshake result, handshake box) now use one local `SessionCell<T>` (Arc<Mutex<T>>, one `unsafe impl Send`, documented), replacing `HsBox`'s `unsafe impl Send` and the per-cell `arc_with_non_send_sync` allows. Behaviour unchanged.
- Unsafe (word count in file): 32 -> 31; `unsafe {` blocks 31 -> 30; `unsafe impl` 1 -> 1.
- Tests: docker `cargo build -p difftest --bins`, `cargo clippy -p difftest --bins -- -D warnings`, `cargo fmt --check -p difftest`: all clean. Log ci-logs/unit-A47-UNS05b-session_modes.log. GPe run left to COORD.
