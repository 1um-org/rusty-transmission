use super::is_wildcard_entry;

#[test]
fn wildcard_variants_are_detected() {
    for entry in [
        "*",
        "*.*.*.*",
        "*.*",
        "**",
        "*:*",
        "::ffff:*",
        "::FFFF:*",
        "*.*.*",
        "::ffff:*.*.*.*",
    ] {
        assert!(is_wildcard_entry(entry), "{entry}");
    }
    for entry in [
        "",
        "127.0.0.1",
        "192.168.*.*",
        "::1",
        "fe80::*",
        "10.0.0.0/8",
    ] {
        assert!(!is_wildcard_entry(entry), "{entry}");
    }
}
