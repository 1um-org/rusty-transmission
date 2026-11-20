// RS-06b (B83) golden tests for api_compat. Not translated from upstream; no line format, no ledger row.
// They pin the behaviour of `api_compat::convert` before the RS-06 cleanup (Style enum, one table lookup helper, one encryption
// fix-up, `get_if` dispatch in `convert_keys`, guard clauses in `convert_files_wanted_response`) and are kept unmodified after it.
// Every predefined quark is sent through six message shapes in both target styles; the outputs are folded into one FNV-1a
// digest per (shape, style). The digests were recorded from the unchanged code (port 25902279). A mismatch names the shape.
use crate::api_compat::*;
use crate::quark::*;
use crate::variant::*;

fn fnv(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn convert_text(src: &[u8], style: Style) -> Vec<u8> {
    let mut serde = tr_variant_serde::json();
    let mut parsed = serde
        .parse(src)
        .unwrap_or_else(|| panic!("parse {}: {}", String::from_utf8_lossy(src), serde.error_));
    convert(&mut parsed, style);
    let mut out = tr_variant_serde::json();
    out.inplace().compact().to_string(&parsed)
}

// the quark text is spliced into JSON, so only keys that need no escaping are used (all predefined keys qualify)
fn key_shapes(key: &str) -> [String; 7] {
    [
        format!(r#"{{"{key}":0}}"#),
        format!(r#"{{"method":"torrent-get","arguments":{{"{key}":0}}}}"#),
        format!(r#"{{"method":"session-get","arguments":{{"{key}":0}}}}"#),
        format!(r#"{{"result":"success","arguments":{{"torrents":[{{"{key}":0}}]}}}}"#),
        format!(r#"{{"result":"success","arguments":{{"path":"/","size-bytes":1,"{key}":0}}}}"#),
        format!(r#"{{"jsonrpc":"2.0","method":"torrent-set","params":{{"{key}":0}},"id":1}}"#),
        format!(r#"{{"jsonrpc":"2.0","result":{{"torrents":[{{"{key}":0}}]}},"id":1}}"#),
    ]
}

const SHAPE_NAMES: [&str; 7] = [
    "settings",
    "tr4 request torrent-get",
    "tr4 request session-get",
    "tr4 response torrents",
    "tr4 response free-space",
    "jsonrpc request",
    "jsonrpc response",
];

// (digest to Tr4, digest to Tr5) per shape, recorded from the unchanged code
const KEY_DIGESTS: [(u64, u64); 7] = [
    (0x683ab8d4f9446f8b, 0x16069e86f65e7637),
    (0x7f851f4a67f4cced, 0x91729d4cdb4d80a1),
    (0x117f34d51a3a703c, 0xd25940ccbc97471b),
    (0x3a5d91e9c1b784a6, 0xe20940afa42a03bf),
    (0xc00d6424e3ec2ffa, 0xad85cecd337ab7d6),
    (0xab0c98fa8fb69064, 0xd108b7239a97ff69),
    (0x18d2f91b3d982a19, 0x96f8340c58a9e4fb),
];

fn key_digests() -> [(u64, u64); 7] {
    let mut out = [(0xcbf2_9ce4_8422_2325_u64, 0xcbf2_9ce4_8422_2325_u64); 7];
    for q in 1..TR_N_KEYS {
        let key = String::from_utf8(tr_quark_get_string_view(q).to_vec()).unwrap();
        for (i, shape) in key_shapes(&key).iter().enumerate() {
            let to4 = convert_text(shape.as_bytes(), Style::Tr4);
            let to5 = convert_text(shape.as_bytes(), Style::Tr5);
            out[i].0 = fnv(fnv(out[i].0, &to4), b"\n");
            out[i].1 = fnv(fnv(out[i].1, &to5), b"\n");
        }
    }
    out
}

#[test]
fn rs06_every_quark_converts_as_before() {
    let got = key_digests();
    if std::env::var_os("RS06_DUMP").is_some() {
        eprintln!("RS06 KEY_DIGESTS = {got:#x?}");
    }
    for (i, name) in SHAPE_NAMES.iter().enumerate() {
        assert_eq!(
            got[i], KEY_DIGESTS[i],
            "shape `{name}` (digest to Tr4, digest to Tr5)"
        );
    }
}

// fixed messages: sort and filter strings, crazy keys, encryption in every container, files `wanted` in table and object form
const FIXED: &[&str] = &[
    r#"{"sort-mode":"sort-by-activity","filter-mode":"show-active"}"#,
    r#"{"sort_mode":"sort_by_age","filter_mode":"show_verifying"}"#,
    r#"{"sort-mode":"sort-by-nothing","filter-mode":"show-nothing"}"#,
    r#"{"sort-mode":"sort_by_eta","filter-mode":"show_all","sort_by_id":"sort-by-id"}"#,
    r#"{"encryption":"preferred"}"#,
    r#"{"encryption":"required"}"#,
    r#"{"encryption":"allowed"}"#,
    r#"{"encryption":"tolerated"}"#,
    r#"{"encryption":0}"#,
    r#"{"encryption":1}"#,
    r#"{"encryption":2}"#,
    r#"{"encryption":256}"#,
    r#"{"encryption":-1}"#,
    r#"{"method":"session-set","arguments":{"encryption":"tolerated"}}"#,
    r#"{"method":"session-set","arguments":{"encryption":"allowed"},"tag":3}"#,
    r#"{"result":"success","arguments":{"encryption":"tolerated"}}"#,
    r#"{"result":"success","arguments":{"encryption":"allowed"},"tag":1}"#,
    r#"{"jsonrpc":"2.0","method":"session-set","params":{"encryption":"tolerated"},"id":1}"#,
    r#"{"jsonrpc":"2.0","method":"session_set","params":{"encryption":"allowed"},"id":"x"}"#,
    r#"{"jsonrpc":"2.0","result":{"encryption":"tolerated"},"id":2}"#,
    r#"{"jsonrpc":"2.0","result":{"encryption":"allowed"},"id":2}"#,
    r#"{"jsonrpc":"2.0","error":{"code":-32601,"message":"Method not found","data":{"error_string":"no method name"}},"id":4}"#,
    r#"{"jsonrpc":"2.0","error":{"code":-32602,"message":"Invalid params","data":{"error_string":"bad"}},"id":4}"#,
    r#"{"result":"no method name","arguments":{},"tag":4}"#,
    r#"{"result":"bad","arguments":{"x":1}}"#,
    r#"{"method":"session-get","arguments":{"download-dir":"/a"}}"#,
    r#"{"method":"torrent-get","arguments":{"fields":["downloadDir","total_size","totalSize","download-dir","id"],"ids":[1]}}"#,
    r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"fields":["download_dir","total_size","id"],"ids":[1]},"id":9}"#,
    r#"{"method":"free-space","arguments":{"path":"/"}}"#,
    r#"{"result":"success","arguments":{"path":"/","size-bytes":5,"total_size":7},"tag":1}"#,
    r#"{"jsonrpc":"2.0","result":{"path":"/","size_bytes":5,"total_size":7},"id":1}"#,
    r#"{"result":"success","arguments":{"torrents":[{"id":1,"wanted":[1,0,1],"downloadDir":"/d","totalSize":4}]},"tag":1}"#,
    r#"{"result":"success","arguments":{"torrents":[{"id":1,"wanted":[1,0,2]}]},"tag":1}"#,
    r#"{"result":"success","arguments":{"torrents":[{"id":1,"wanted":[true,false]}]},"tag":1}"#,
    r#"{"result":"success","arguments":{"torrents":[{"id":1},{"wanted":[0,1]},5,{"wanted":3}]}}"#,
    r#"{"result":"success","arguments":{"torrents":[["id","wanted","name"],[1,[1,0],"a"],[2,[0,0],"b"],[3,[2,0],"c"],[4,5,"d"],[5],"x"]}}"#,
    r#"{"result":"success","arguments":{"torrents":[["id","name"],[1,"a"],[2,"b"]]}}"#,
    r#"{"result":"success","arguments":{"torrents":[["id","wanted"],[1,[true,false]],[2,[1,1]]]}}"#,
    r#"{"result":"success","arguments":{"torrents":[[],[1,[1,0]]]}}"#,
    r#"{"result":"success","arguments":{"torrents":[]}}"#,
    r#"{"result":"success","arguments":{"torrents":[7,{"wanted":[1]}]}}"#,
    r#"{"jsonrpc":"2.0","result":{"torrents":[{"id":1,"wanted":[true,false,true]}]},"id":1}"#,
    r#"{"jsonrpc":"2.0","result":{"torrents":[{"id":1,"wanted":[true,0]}]},"id":1}"#,
    r#"{"jsonrpc":"2.0","result":{"torrents":[["id","wanted"],[1,[true,false]],[2,[1,0]]]},"id":1}"#,
    r#"{"jsonrpc":"2.0","result":{"torrents":[]},"id":1}"#,
    r#"{"jsonrpc":"2.0","result":{"torrents":[{"id":1}]},"id":1}"#,
    r#"{"jsonrpc":"2.0","id":5,"method":"torrent_get","params":{"ids":[1],"fields":["id"]}}"#,
    r#"{"method":"torrent-get","arguments":{"ids":[1],"fields":["id"]},"tag":5}"#,
    r#"{"tag":5,"method":"torrent-get"}"#,
    r#"{"method":"nothing"}"#,
    r#"{"params":{"a":1}}"#,
    r#"[1,2,3]"#,
    r#""just a string""#,
    r#"{}"#,
    r#"{"torrent-get":{"torrent_get":["torrent-get","torrent_get","torrent-set"]}}"#,
    r#"{"speed-limit-down":10,"speed_limit_down":11,"alt-speed-enabled":true,"download-dir":"/x","incomplete-dir":"/y"}"#,
    r#"{"a":{"download-dir":{"download_dir":1}},"torrents":[[{"downloadDir":1}]]}"#,
];

const FIXED_DIGEST: (u64, u64) = (0xdcc48998f2589c33, 0xcab5205229df0075);

fn fixed_digest() -> ((u64, u64), Vec<String>) {
    let mut d = (0xcbf2_9ce4_8422_2325_u64, 0xcbf2_9ce4_8422_2325_u64);
    let mut lines = Vec::new();
    for src in FIXED {
        let to4 = convert_text(src.as_bytes(), Style::Tr4);
        let to5 = convert_text(src.as_bytes(), Style::Tr5);
        d.0 = fnv(fnv(d.0, &to4), b"\n");
        d.1 = fnv(fnv(d.1, &to5), b"\n");
        lines.push(format!(
            "{src}\n  tr4: {}\n  tr5: {}",
            String::from_utf8_lossy(&to4),
            String::from_utf8_lossy(&to5)
        ));
    }
    (d, lines)
}

#[test]
fn rs06_fixed_messages_convert_as_before() {
    let (got, lines) = fixed_digest();
    if let Some(path) = std::env::var_os("RS06_DUMP") {
        eprintln!("RS06 FIXED_DIGEST = {got:#x?}");
        std::fs::write(path, lines.join("\n")).unwrap();
    }
    assert_eq!(
        got, FIXED_DIGEST,
        "fixed messages (digest to Tr4, digest to Tr5)"
    );
}

// literal spot checks of the hot spots, independent of the digests
#[test]
fn rs06_hot_spot_literals() {
    // download-dir: kebab in Tr4 session-get, camel in Tr4 torrent-get, snake in Tr5
    assert_eq!(
        convert_text(
            br#"{"method":"session-get","arguments":{"download_dir":"/a"}}"#,
            Style::Tr4
        ),
        br#"{"arguments":{"download-dir":"/a"},"method":"session-get"}"#.to_vec()
    );
    assert_eq!(
        convert_text(
            br#"{"method":"torrent-get","arguments":{"download-dir":"/a"}}"#,
            Style::Tr5
        ),
        br#"{"jsonrpc":"2.0","method":"torrent_get","params":{"download_dir":"/a"}}"#.to_vec()
    );
    // encryption fix-up in a legacy request and in a jsonrpc response
    assert_eq!(
        convert_text(
            br#"{"jsonrpc":"2.0","method":"session_set","params":{"encryption":"allowed"},"id":1}"#,
            Style::Tr4
        ),
        br#"{"arguments":{"encryption":"tolerated"},"method":"session-set","tag":1}"#.to_vec()
    );
    assert_eq!(
        convert_text(
            br#"{"result":"success","arguments":{"encryption":"tolerated"},"tag":1}"#,
            Style::Tr5
        ),
        br#"{"id":1,"jsonrpc":"2.0","result":{"encryption":"allowed"}}"#.to_vec()
    );
    // sort-mode and filter-mode strings
    assert_eq!(
        convert_text(
            br#"{"sort-mode":"sort-by-name","filter-mode":"show-paused"}"#,
            Style::Tr5
        ),
        br#"{"filter_mode":"show_paused","sort_mode":"sort_by_name"}"#.to_vec()
    );
    assert_eq!(
        convert_text(
            br#"{"sort_mode":"sort_by_name","filter_mode":"show_paused"}"#,
            Style::Tr4
        ),
        br#"{"filter-mode":"show-paused","sort-mode":"sort-by-name"}"#.to_vec()
    );
    // total_size is the same key in a free-space response
    let free = convert_text(
        br#"{"result":"success","arguments":{"path":"/","size-bytes":5,"totalSize":7},"tag":1}"#,
        Style::Tr5,
    );
    assert!(
        free.windows(b"total_size".len())
            .any(|w| w == b"total_size"),
        "{}",
        String::from_utf8_lossy(&free)
    );
}

// Tr4 is the default style and sorts before Tr5
#[test]
fn rs06_style_values() {
    assert_eq!(Style::default(), Style::Tr4);
    assert!(Style::Tr4 < Style::Tr5);
    assert_ne!(Style::Tr4, Style::Tr5);
}

// F1/F3 of review 1 (added after the cleanup, run on the base 25902279 too): every sort and filter string row, both spellings in,
// both styles out, against the table written out here (current spelling for Tr5, legacy for Tr4)
const SORT_ROWS: [(&str, &str); 10] = [
    ("sort_by_activity", "sort-by-activity"),
    ("sort_by_age", "sort-by-age"),
    ("sort_by_eta", "sort-by-eta"),
    ("sort_by_id", "sort-by-id"),
    ("sort_by_name", "sort-by-name"),
    ("sort_by_progress", "sort-by-progress"),
    ("sort_by_queue", "sort-by-queue"),
    ("sort_by_ratio", "sort-by-ratio"),
    ("sort_by_size", "sort-by-size"),
    ("sort_by_state", "sort-by-state"),
];
const FILTER_ROWS: [(&str, &str); 8] = [
    ("show_active", "show-active"),
    ("show_all", "show-all"),
    ("show_downloading", "show-downloading"),
    ("show_error", "show-error"),
    ("show_finished", "show-finished"),
    ("show_paused", "show-paused"),
    ("show_seeding", "show-seeding"),
    ("show_verifying", "show-verifying"),
];

#[test]
fn rs06_all_sort_and_filter_rows() {
    for (key4, key5, rows) in [
        ("sort-mode", "sort_mode", &SORT_ROWS[..]),
        ("filter-mode", "filter_mode", &FILTER_ROWS[..]),
    ] {
        for &(current, legacy) in rows {
            for src in [current, legacy] {
                for key in [key4, key5] {
                    let msg = format!(r#"{{"{key}":"{src}"}}"#);
                    assert_eq!(
                        convert_text(msg.as_bytes(), Style::Tr5),
                        format!(r#"{{"{key5}":"{current}"}}"#).into_bytes(),
                        "{msg} to Tr5"
                    );
                    assert_eq!(
                        convert_text(msg.as_bytes(), Style::Tr4),
                        format!(r#"{{"{key4}":"{legacy}"}}"#).into_bytes(),
                        "{msg} to Tr4"
                    );
                }
            }
        }
    }
}

// the `&'static [u8]` (unmanaged string) dispatch arm of convert_keys: values built in code, not parsed
#[test]
fn rs06_unmanaged_string_values_convert() {
    let build = |key: tr_quark, val: &'static [u8]| {
        let mut map = tr_variant__Map::new__2(2);
        map.try_emplace(key, tr_variant::unmanaged_string(val));
        map.try_emplace(TR_KEY_encryption, tr_variant::unmanaged_string(b"allowed"));
        tr_variant::new__2(map)
    };
    let run = |mut v: tr_variant, style: Style| {
        convert(&mut v, style);
        tr_variant_serde::json().inplace().compact().to_string(&v)
    };
    let a = run(build(TR_KEY_sort_mode, b"sort_by_name"), Style::Tr4);
    let b = run(
        build(TR_KEY_sort_mode_kebab_APICOMPAT, b"sort-by-name"),
        Style::Tr5,
    );
    let c = run(build(TR_KEY_filter_mode, b"show_paused"), Style::Tr4);
    let d = run(
        build(TR_KEY_filter_mode_kebab_APICOMPAT, b"show-paused"),
        Style::Tr5,
    );
    eprintln!(
        "RS06 unmanaged: {}\n{}\n{}\n{}",
        String::from_utf8_lossy(&a),
        String::from_utf8_lossy(&b),
        String::from_utf8_lossy(&c),
        String::from_utf8_lossy(&d)
    );
    let has = |out: &[u8], needle: &str| out.windows(needle.len()).any(|w| w == needle.as_bytes());
    assert!(
        has(&a, r#""sort-mode":"sort-by-name""#),
        "{}",
        String::from_utf8_lossy(&a)
    );
    assert!(
        has(&b, r#""sort_mode":"sort_by_name""#),
        "{}",
        String::from_utf8_lossy(&b)
    );
    assert!(
        has(&c, r#""filter-mode":"show-paused""#),
        "{}",
        String::from_utf8_lossy(&c)
    );
    assert!(
        has(&d, r#""filter_mode":"show_paused""#),
        "{}",
        String::from_utf8_lossy(&d)
    );
}
