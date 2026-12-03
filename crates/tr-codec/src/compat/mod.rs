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
    lookup_session,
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
        .then(|| top.get(ak).and_then(Value::as_object))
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

fn convert_key(st: State, style: Style, src: &str) -> &str {
    let rpc = st.req || st.resp;
    if rpc && matches!(src, "downloadDir" | "download-dir" | "download_dir") {
        return match (style, st.tor) {
            (Style::Tr5, _) => "download_dir",
            (Style::Tr4, true) => "downloadDir",
            (Style::Tr4, false) => "download-dir",
        };
    }
    if rpc && st.fs && matches!(src, "total_size" | "totalSize") {
        return "total_size";
    }
    match (style, rpc) {
        (Style::Tr5, _) => rpc_keys::lookup_rpc(src)
            .or_else(|| lookup_session(src))
            .map_or(src, |p| p.0),
        (Style::Tr4, true) => rpc_keys::lookup_rpc(src).map_or(src, |p| p.1),
        (Style::Tr4, false) => lookup_session(src).map_or(src, |p| p.1),
    }
}

fn convert_str(st: State, style: Style, key: Option<&str>, s: &str) -> Option<String> {
    match (!(st.req || st.resp), key) {
        (true, Some("sort_mode" | "sort-mode")) => convert_sort_mode(s, style).map(str::to_owned),
        (true, Some("filter_mode" | "filter-mode")) => {
            convert_filter_mode(s, style).map(str::to_owned)
        }
        (false, Some("method" | "fields" | "ids" | "torrents")) => {
            let nk = convert_key(st, style, s);
            (nk != s).then(|| nk.to_owned())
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
        Value::Array(xs) => xs.iter_mut().for_each(|v| convert_keys(v, st, style, key)),
        Value::Object(m) => {
            *m = core::mem::take(m)
                .into_iter()
                .map(|(ok, mut ch)| {
                    let nk = convert_key(st, style, &ok).to_owned();
                    convert_keys(&mut ch, st, style, Some(&nk));
                    (nk, ch)
                })
                .collect();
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
                .map(|(ok, mut ch)| {
                    let nk = core::str::from_utf8(&ok)
                        .ok()
                        .map(|s| convert_key(State::default(), style, s).to_owned());
                    convert_benc_keys(&mut ch, style, nk.as_deref());
                    (nk.map_or(ok, String::into_bytes), ch)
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
