// UNS-19: transmission-daemon parses its options through the safe getopt path (owned args, no raw optstr pointers).
use std::process::Command;

#[test]
fn uns19_daemon_dump_settings_reflects_options() {
    let cfg = std::env::temp_dir().join(format!("uns19-daemon-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cfg);
    std::fs::create_dir_all(&cfg).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
        .args([
            "-d",
            "-g",
            cfg.to_str().unwrap(),
            "-p",
            "23456",
            "-P",
            "34567",
            "-u",
            "alice",
            "--log-level=debug",
        ])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"rpc_port\": 23456"), "{s}");
    assert!(s.contains("\"peer_port\": 34567"), "{s}");
    assert!(s.contains("\"rpc_username\": \"alice\""), "{s}");
    assert!(s.contains("\"message_level\": 5"), "{s}");
    let _ = std::fs::remove_dir_all(&cfg);
}

#[test]
fn uns19_daemon_unknown_option_exits_1() {
    let out = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
        .args(["-d", "--no-such-option"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Unexpected argument"));
}
