use super::*;

#[test]
fn table_rows_keep_values_matching_key_names() {
    let mut v = serde_json::json!({
        "result": "success",
        "arguments": {"torrents": [["downloadDir", "name"], ["downloadDir", "download-dir"]]}
    });
    let top = v.as_object().cloned().unwrap_or_default();
    let st = make_state(&top);
    convert_keys(&mut v, st, Style::Tr5, None);
    let rows = v.pointer("/arguments/torrents");
    assert_eq!(
        rows.and_then(|r| r.pointer("/0/0")),
        Some(&"download_dir".into())
    );
    assert_eq!(
        rows.and_then(|r| r.pointer("/1/0")),
        Some(&"downloadDir".into())
    );
    assert_eq!(
        rows.and_then(|r| r.pointer("/1/1")),
        Some(&"download-dir".into())
    );
}

#[test]
fn legacy_lookup_is_found_via_index() {
    assert_eq!(
        rpc_keys::lookup_rpc("alt-speed-down"),
        Some(("alt_speed_down", "alt-speed-down"))
    );
    assert_eq!(rpc_keys::lookup_rpc("nope"), None);
}

#[test]
fn table_strictly_sorted_by_current_key() {
    assert!(rpc_keys::RPC_KEYS.windows(2).all(|w| match w {
        [a, b] => a.0 < b.0,
        _ => true,
    }));
}

#[test]
fn all_keys_roundtrip() {
    for &(cur, l) in rpc_keys::RPC_KEYS.iter() {
        assert_eq!(rpc_keys::lookup_rpc(cur), Some((cur, l)));
        assert_eq!(rpc_keys::lookup_rpc(l), Some((cur, l)));
    }
}
