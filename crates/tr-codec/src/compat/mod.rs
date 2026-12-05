mod jsonrpc;
pub mod rpc_keys;
mod rpc_keys_legacy;
pub mod session_keys;
#[cfg(test)]
mod table_tests;

use serde_json::{Map, Value};

use crate::bencode::BencValue;
pub use crate::types::Style;
pub use jsonrpc::*;
pub use session_keys::guess_error_code;
use session_keys::{
    convert_filter_mode, convert_sort_mode, encryption_settings_to_tr4, encryption_settings_to_tr5,
    lookup_session, lookup_session_tr5,
};

#[derive(Default, Clone, Copy)]
pub(super) struct State {
    pub(super) fs: bool,
    pub(super) req: bool,
    pub(super) resp: bool,
    pub(super) ok: bool,
    pub(super) tor: bool,
    pub(super) wjr: bool,
}

pub(super) fn make_state(top: &Map<String, Value>) -> State {
    let (req, wjr, hres) = (
        top.contains_key("method"),
        top.contains_key("jsonrpc"),
        top.contains_key("result"),
    );
    let resp = hres || (wjr && top.contains_key("error"));
    let ok = resp
        && if wjr {
            hres
        } else {
            top.get("result").and_then(Value::as_str) == Some("success")
        };
    let (ak, sk) = if wjr {
        ("result", "size_bytes")
    } else {
        ("arguments", "size-bytes")
    };
    let args = resp
        .then(|| {
            top.get(ak).and_then(Value::as_object).or_else(|| {
                wjr.then(|| top.get("error")?.get("data")?.get("result")?.as_object())
                    .flatten()
            })
        })
        .flatten();
    let tor_m = matches!(
        top.get("method").and_then(Value::as_str),
        Some("torrent_get" | "torrent-get" | "torrent_set" | "torrent-set")
    );
    State {
        fs: args.is_some_and(|a| a.contains_key("path") && a.contains_key(sk)),
        req,
        resp,
        ok,
        tor: args.map_or(tor_m, |a| a.contains_key("torrents")),
        wjr,
    }
}

fn convert_key(st: State, style: Style, src: &str) -> Option<&'static str> {
    let rpc = st.req || st.resp;
    let nk = if rpc && matches!(src, "downloadDir" | "download-dir" | "download_dir") {
        match (style, st.tor) {
            (Style::Tr5, _) => "download_dir",
            (Style::Tr4, true) => "downloadDir",
            (Style::Tr4, false) => "download-dir",
        }
    } else if rpc && st.fs && matches!(src, "total_size" | "totalSize") {
        "total_size"
    } else {
        match (style, rpc) {
            (Style::Tr5, _) => rpc_keys::lookup_rpc(src).or_else(|| lookup_session(src))?.0,
            (Style::Tr4, true) => rpc_keys::lookup_rpc_tr5(src)?.1,
            (Style::Tr4, false) => lookup_session_tr5(src)?.1,
        }
    };
    (nk != src).then_some(nk)
}

fn convert_str(st: State, style: Style, key: Option<&str>, s: &str) -> Option<String> {
    match (!(st.req || st.resp), key) {
        (true, Some("sort_mode" | "sort-mode")) => convert_sort_mode(s, style).map(str::to_owned),
        (true, Some("filter_mode" | "filter-mode")) => {
            convert_filter_mode(s, style).map(str::to_owned)
        }
        (false, Some("method" | "fields" | "ids" | "torrents")) => {
            convert_key(st, style, s).map(str::to_owned)
        }
        _ => None,
    }
}

pub(super) fn convert_keys(val: &mut Value, st: State, style: Style, key: Option<&str>) {
    match val {
        Value::String(s) => {
            if let Some(ns) = convert_str(st, style, key, s) {
                *s = ns;
            }
        }
        Value::Array(xs) if key == Some("torrents") && xs.first().is_some_and(Value::is_array) => {
            // Tr4 `table` format: only the header row holds key names; data rows are values.
            for (i, row) in xs.iter_mut().enumerate() {
                convert_keys(row, st, style, if i == 0 { key } else { None });
            }
        }
        Value::Array(xs) => {
            let check_str = key.is_some();
            for v in xs.iter_mut() {
                if v.is_array() || v.is_object() || (check_str && v.is_string()) {
                    convert_keys(v, st, style, key);
                }
            }
        }
        Value::Object(m) => {
            let mut any_changed = false;
            for (ok, ch) in m.iter_mut() {
                let nk = convert_key(st, style, ok);
                any_changed |= nk.is_some();
                convert_keys(ch, st, style, Some(nk.map_or(ok.as_str(), |s| s)));
            }
            if any_changed {
                *m = core::mem::take(m)
                    .into_iter()
                    .map(|(mut ok, ch)| {
                        if let Some(nk) = convert_key(st, style, &ok) {
                            ok.clear();
                            ok.push_str(nk);
                        }
                        (ok, ch)
                    })
                    .collect();
            }
        }
        _ => {}
    }
}

fn convert_benc_keys(val: &mut BencValue, style: Style, key: Option<&str>) {
    match val {
        BencValue::Bytes(b) => {
            if let Ok(s) = core::str::from_utf8(b)
                && let Some(ns) = convert_str(State::default(), style, key, s)
            {
                *b = ns.into_bytes();
            }
        }
        BencValue::List(xs) => xs.iter_mut().for_each(|v| convert_benc_keys(v, style, key)),
        BencValue::Dict(d) => {
            *d = core::mem::take(d)
                .into_iter()
                .map(|(mut ok, mut ch)| {
                    let s_ref = core::str::from_utf8(&ok).ok();
                    let nk = s_ref.and_then(|s| convert_key(State::default(), style, s));
                    convert_benc_keys(&mut ch, style, nk.or(s_ref));
                    if let Some(s) = nk {
                        ok.clear();
                        ok.extend_from_slice(s.as_bytes());
                    }
                    (ok, ch)
                })
                .collect();
        }
        BencValue::Int(_) => {}
    }
}

fn convert_benc(val: &mut BencValue, style: Style) {
    if !matches!(val, BencValue::Dict(_)) {
        return;
    }
    convert_benc_keys(val, style, None);
    if let Some(enc) = val
        .as_dict_mut()
        .and_then(|d| d.get_mut(b"encryption".as_slice()))
    {
        match (
            style,
            enc.as_str().and_then(encryption_settings_to_tr4),
            enc.as_int(),
        ) {
            (Style::Tr4, Some(n), _) => *enc = BencValue::Int(n),
            (Style::Tr5, _, Some(n)) => {
                if let Value::String(s) = encryption_settings_to_tr5(n) {
                    *enc = BencValue::Bytes(s.into_bytes());
                }
            }
            _ => {}
        }
    }
}

pub fn convert_benc_incoming(val: &mut BencValue, style: Style) {
    convert_benc(val, style);
}

pub fn convert_benc_outgoing(val: &mut BencValue, style: Style) {
    convert_benc(val, style);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_space_error_preserves_total_size() {
        let tr5 = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 7,
            "error": {
                "code": 3,
                "message": "path is not absolute",
                "data": {
                    "error_string": "directory path is not absolute",
                    "result": {"path": "rel", "size_bytes": -1, "total_size": -1}
                }
            }
        });
        let tr4 = serde_json::json!({
            "tag": 7,
            "result": "directory path is not absolute",
            "arguments": {"path": "rel", "size-bytes": -1, "total_size": -1}
        });
        assert_eq!(
            convert_jsonrpc(tr5.clone(), Style::Tr4).ok(),
            Some(tr4.clone())
        );
        assert_eq!(convert_jsonrpc(tr4, Style::Tr5).ok(), Some(tr5));
    }
}
