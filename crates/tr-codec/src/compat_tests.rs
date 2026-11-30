use std::collections::BTreeSet;
use std::error::Error;

use serde_json::{Value, json};

use crate::CodecError;
use crate::bencode::BencValue;
use crate::compat::rpc_keys::{RPC_KEYS, lookup_rpc};
use crate::compat::session_keys::{SESSION_KEYS, lookup_session};
use crate::compat::{
    Style, convert_benc_incoming, convert_benc_outgoing, convert_incoming, convert_jsonrpc,
    convert_outgoing, guess_error_code,
};
use crate::rpc_types::{
    METHODS, RpcErrorCode, SESSION_GET_KEYS, TORRENT_GET_FIELDS, is_torrent_get_field, is_valid_id,
    lookup_method, lookup_session_key,
};
use crate::settings_schema::{SettingDefault, SettingSource, SettingsSchema};

macro_rules! check_rt {
    {$($tr4:expr => $tr5:expr);* $(;)?} => {{
        $(
            let (v4, v5): (Value, Value) = (serde_json::from_str($tr4)?, serde_json::from_str($tr5)?);
            assert_eq!(convert_jsonrpc(v4.clone(), Style::Tr5)?, v5);
            assert_eq!(convert_jsonrpc(v5.clone(), Style::Tr4)?, v4);
            assert_eq!(convert_jsonrpc(v4.clone(), Style::Tr4)?, v4);
            assert_eq!(convert_jsonrpc(v5.clone(), Style::Tr5)?, v5);
        )*
    }};
}

macro_rules! check_one {
    {$($src:expr, $st:expr => $exp:expr);* $(;)?} => {{
        $(assert_eq!(convert_jsonrpc($src, $st)?, $exp);)*
    }};
}

#[test]
fn settings_schema_87_and_env() -> Result<(), Box<dyn Error>> {
    let schema = SettingsSchema::canonical();
    let specs = schema.specs();
    assert_eq!(specs.len(), 87);
    let n = |src: SettingSource| specs.iter().filter(|s| s.source == src).count();
    use SettingSource as S;
    assert_eq!(
        (
            n(S::Session),
            n(S::RpcServer),
            n(S::AltSpeeds),
            n(S::Daemon)
        ),
        (61, 14, 7, 5)
    );
    let rpc_en = schema.lookup("rpc_enabled").ok_or("missing rpc_enabled")?;
    assert_eq!(
        (
            rpc_en.default,
            rpc_en.effective_default(false),
            rpc_en.effective_default(true)
        ),
        (
            SettingDefault::Bool(false),
            SettingDefault::Bool(false),
            SettingDefault::Bool(true)
        )
    );
    assert_eq!(schema.lookup("rpc-enabled"), Some(rpc_en));
    for (k, l) in [
        ("cache_size_mib", "cache-size-mb"),
        ("peer_socket_diffserv", "peer-socket-tos"),
    ] {
        let a = schema.lookup(k).ok_or(k)?;
        assert_eq!((a.key, Some(a)), (k, schema.lookup(l)));
    }
    let ok = "DHT_ENABLED=false=dht_enabled=false|rpc_port=9091=rpc_port=9091|\
        preallocation=2=preallocation=2|ratio_limit=1.5=ratio_limit=1.5|\
        umask=027=umask=\"027\"|proxy_url=null=proxy_url=null|\
        proxy_url=socks5h://p:1080=proxy_url=\"socks5h://p:1080\"|\
        preferred_transports=[\"tcp\",\"utp\"]=preferred_transports=[\"tcp\",\"utp\"]";
    for row in ok.split('|') {
        let mut p = row.splitn(4, '=');
        let (Some(k), Some(raw), Some(ek), Some(ev)) = (p.next(), p.next(), p.next(), p.next())
        else {
            return Err(row.into());
        };
        assert_eq!(
            schema.validate_env(k, raw)?,
            (ek, serde_json::from_str::<Value>(ev)?)
        );
    }
    for (k, raw) in [
        ("no_such_key", "1"),
        ("rpc_port", "true"),
        ("rpc_port", "-1"),
        ("rpc_port", "1.5"),
        ("message_level", "1.5"),
        ("dht_enabled", "123"),
    ] {
        assert!(matches!(
            schema.validate_env(k, raw),
            Err(CodecError::Invalid(_))
        ));
    }
    Ok(())
}

#[test]
fn rpc_types_counts_and_codes() -> Result<(), Box<dyn Error>> {
    assert_eq!(METHODS.len(), 24);
    let a_n = METHODS.iter().filter(|m| m.is_async).count();
    let s_n = METHODS.iter().filter(|m| m.has_side_effects).count();
    assert_eq!((24 - a_n, a_n, 24 - s_n, s_n), (20, 4, 6, 18));
    assert!(lookup_method("torrent_get").is_some_and(|m| !m.is_async && !m.has_side_effects));
    assert!(lookup_method("port_test").is_some_and(|m| m.is_async && !m.has_side_effects));
    assert!(lookup_method("missing").is_none());
    assert_eq!(TORRENT_GET_FIELDS.len(), 80);
    assert!(
        TORRENT_GET_FIELDS
            .windows(2)
            .all(|w| matches!(w, [a, b] if a < b))
    );
    assert!(is_torrent_get_field("download_dir") && !is_torrent_get_field("nope"));
    assert_eq!(SESSION_GET_KEYS.len(), 62);
    assert!(
        SESSION_GET_KEYS
            .windows(2)
            .all(|w| matches!(w, [a, b] if a.name < b.name))
    );
    let w_n = SESSION_GET_KEYS.iter().filter(|k| k.writable).count();
    assert_eq!((w_n, 62 - w_n), (52, 10));
    assert!(lookup_session_key("rpc_version").is_some_and(|k| !k.writable));
    assert!(lookup_session_key("download_dir").is_some_and(|k| k.writable));
    let codes = "-32700=Parse error|-32600=Invalid Request|-32601=Method not found|\
        -32602=Invalid params|-32603=Internal error|0=success|1=error setting announce list|\
        2=Invalid tracker list|3=path is not absolute|4=unrecognized info|5=system error|\
        6=file index out of range|7=piece index out of range|\
        8=HTTP error from backend service|9=invalid or corrupt torrent file";
    for row in codes.split('|') {
        let (c_s, msg) = row.split_once('=').ok_or(row)?;
        let c = c_s.parse::<i64>()?;
        let v = RpcErrorCode::from_code(c).ok_or(row)?;
        assert_eq!(
            (
                i64::from(v.code()),
                v.message(),
                RpcErrorCode::message_for_code(c)
            ),
            (c, msg, msg)
        );
    }
    assert_eq!(
        (
            RpcErrorCode::from_code(99),
            RpcErrorCode::message_for_code(99)
        ),
        (None, "")
    );
    assert!(
        [Value::Null, json!(1), json!(1.5), json!("id")]
            .iter()
            .all(is_valid_id)
    );
    assert!(
        [json!(true), json!([]), json!({})]
            .iter()
            .all(|v| !is_valid_id(v))
    );
    Ok(())
}

#[test]
fn compat_tables_sorted_and_unique() -> Result<(), Box<dyn Error>> {
    assert_eq!((RPC_KEYS.len(), SESSION_KEYS.len()), (212, 139));
    for table in [RPC_KEYS.as_slice(), SESSION_KEYS.as_slice()] {
        assert!(table.windows(2).all(|w| matches!(w, [a, b] if a.0 < b.0)));
        let tr5: BTreeSet<&str> = table.iter().map(|&(k, _)| k).collect();
        let tr4: BTreeSet<&str> = table.iter().map(|&(_, v)| v).collect();
        assert_eq!((tr5.len(), tr4.len()), (table.len(), table.len()));
    }
    assert_eq!(
        lookup_rpc("cache-size-mb"),
        Some(("cache_size_mib", "cache-size-mb"))
    );
    assert_eq!(lookup_rpc("isUTP"), Some(("is_utp", "isUTP")));
    assert_eq!(
        lookup_session("cache-size-mb"),
        Some(("cache_size_mib", "cache-size-mb"))
    );
    assert_eq!(
        lookup_session("peer-socket-tos"),
        Some(("peer_socket_diffserv", "peer-socket-tos"))
    );
    let typo = "remote-session-requres-authentication";
    assert_eq!(
        lookup_session(typo),
        Some(("remote_session_requires_authentication", typo))
    );
    let dual = "activity_date|added_date|bandwidth_priority|done_date|downloaded_bytes|\
        files_added|seconds_active|session_count|uploaded_bytes";
    for k in dual.split('|') {
        assert_ne!(lookup_rpc(k).ok_or(k)?.1, lookup_session(k).ok_or(k)?.1);
    }
    Ok(())
}

#[test]
fn compat_jsonrpc_dialects_and_edge_cases() -> Result<(), Box<dyn Error>> {
    check_rt! {
        r#"{"method":"free-space","arguments":{"path":"/dl"},"tag":1}"# => r#"{"jsonrpc":"2.0","method":"free_space","params":{"path":"/dl"},"id":1}"#;
        r#"{"arguments":{"path":"/dl","size-bytes":9,"total_size":8},"result":"success","tag":1}"# => r#"{"jsonrpc":"2.0","result":{"path":"/dl","size_bytes":9,"total_size":8},"id":1}"#;
        r#"{"arguments":{"ip_protocol":"ipv6"},"result":"couldn't test port: 1","tag":2}"# => r#"{"jsonrpc":"2.0","error":{"code":8,"message":"HTTP error from backend service","data":{"error_string":"couldn't test port: 1","result":{"ip_protocol":"ipv6"}}},"id":2}"#;
        r#"{"arguments":{},"result":"path is not absolute","tag":1}"# => r#"{"jsonrpc":"2.0","error":{"code":3,"message":"path is not absolute"},"id":1}"#;
        r#"{"arguments":{},"result":"no method name","tag":1}"# => r#"{"jsonrpc":"2.0","error":{"code":-32601,"message":"Method not found"},"id":1}"#;
        r#"{"arguments":{},"result":"unrecognized info","tag":1}"# => r#"{"jsonrpc":"2.0","error":{"code":4,"message":"unrecognized info"},"id":1}"#;
        r#"{"method":"torrent-get","arguments":{"fields":["downloadDir","totalSize"]}}"# => r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"fields":["download_dir","total_size"]}}"#;
        r#"{"method":"session-set","arguments":{"download-dir":"/dl"}}"# => r#"{"jsonrpc":"2.0","method":"session_set","params":{"download_dir":"/dl"}}"#;
        r#"{"arguments":{"torrents":[{"downloadDir":"/d","wanted":[1,0]}]},"result":"success"}"# => r#"{"jsonrpc":"2.0","result":{"torrents":[{"download_dir":"/d","wanted":[true,false]}]}}"#;
        r#"{"arguments":{"torrents":[["totalSize","wanted"],[5,[1,0]]]},"result":"success"}"# => r#"{"jsonrpc":"2.0","result":{"torrents":[["total_size","wanted"],[5,[true,false]]]}}"#;
        r#"{"arguments":{"download-dir":"/d","encryption":"tolerated"},"result":"success","tag":4}"# => r#"{"jsonrpc":"2.0","result":{"download_dir":"/d","encryption":"allowed"},"id":4}"#;
    };
    check_one! {
        json!({"arguments": {"torrents": [{"wanted": [1, 2]}]}, "result": "success"}), Style::Tr5 => json!({"jsonrpc": "2.0", "result": {"torrents": [{"wanted": [1, 2]}]}});
        json!({"jsonrpc": "2.0", "result": {"torrents": [["wanted"], [[true, "x"]]]}}), Style::Tr4 => json!({"arguments": {"torrents": [["wanted"], [[true, "x"]]]}, "result": "success"});
        json!({"arguments": {}, "result": "mystery failure", "tag": 8}), Style::Tr5 => json!({"jsonrpc": "2.0", "error": {"code": 0, "message": "success", "data": {"error_string": "mystery failure"}}, "id": 8});
        json!({"method": "session-stats", "tag": "0"}), Style::Tr5 => json!({"jsonrpc": "2.0", "method": "session_stats"});
        json!({"method": "session-stats", "tag": true}), Style::Tr5 => json!({"jsonrpc": "2.0", "method": "session_stats", "id": true});
        json!({"jsonrpc": "2.0", "method": "session_stats", "id": "abc"}), Style::Tr4 => json!({"method": "session-stats"});
        json!({"jsonrpc": "2.0", "method": "session_stats", "id": true}), Style::Tr4 => json!({"method": "session-stats"});
    };
    let cfg5 = json!({"encryption": "allowed", "sort_mode": "sort_by_queue", "filter_mode": "show_seeding"});
    let cfg4 =
        json!({"encryption": 0, "sort-mode": "sort-by-queue", "filter-mode": "show-seeding"});
    let mut cfg = cfg5.clone();
    convert_outgoing(&mut cfg, Style::Tr4);
    assert_eq!(cfg, cfg4);
    convert_incoming(&mut cfg, Style::Tr5);
    assert_eq!(cfg, cfg5);
    for (n, s) in [(1, "preferred"), (2, "required")] {
        let mut v = json!({"encryption": n});
        convert_incoming(&mut v, Style::Tr5);
        assert_eq!(v, json!({"encryption": s}));
    }
    let phrases = "success=0|unknown error=0|Path is NOT ABSOLUTE=3|couldn't fetch blocklist: 404=8|\
        couldn't save file=5|couldn't test port=8|file index out of range=6|invalid ip protocol string=-32602|\
        invalid or corrupt torrent=9|Invalid tracker list=2|labels cannot contain comma=-32602|\
        no filename or metainfo specified=-32602|no location=-32602|torrent-rename-path requires 1 torrent=-32602|\
        unrecognized info=4|no method name=-32601";
    for item in phrases.split('|') {
        let (msg, code) = item.split_once('=').ok_or(item)?;
        assert_eq!(guess_error_code(msg), code.parse::<i16>()?);
    }
    assert!(matches!(
        convert_jsonrpc(json!([1]), Style::Tr5),
        Err(CodecError::Invalid(_))
    ));
    assert!(matches!(
        convert_jsonrpc(json!("x"), Style::Tr4),
        Err(CodecError::Invalid(_))
    ));
    Ok(())
}

#[test]
fn compat_bencode_resume() {
    let kvs = [
        (
            "activity-date",
            "activity_date",
            BencValue::Int(1_700_000_000),
        ),
        (
            "bandwidth-priority",
            "bandwidth_priority",
            BencValue::Int(1),
        ),
        (
            "peers2-6",
            "peers2_6",
            BencValue::Bytes(vec![0x7F, 0, 0, 1, 0x1A, 0xE1]),
        ),
        (
            "pieces",
            "pieces",
            BencValue::Bytes(vec![0xFF, 0xFE, 0x80, 0]),
        ),
    ];
    let mut doc = BencValue::Dict(
        kvs.iter()
            .map(|(k4, _, v)| (k4.as_bytes().to_vec(), v.clone()))
            .collect(),
    );
    convert_benc_incoming(&mut doc, Style::Tr5);
    for (_, k5, v) in &kvs {
        assert_eq!(doc.get(k5.as_bytes()), Some(v));
    }
    convert_benc_outgoing(&mut doc, Style::Tr4);
    for (k4, _, v) in &kvs {
        assert_eq!(doc.get(k4.as_bytes()), Some(v));
    }
}
