use serde_json::{Map, Value};

use super::session_keys::{
    encryption_rpc_convert, encryption_settings_to_tr4, encryption_settings_to_tr5,
    guess_error_code, wanted_item_to_tr4, wanted_item_to_tr5,
};
use super::{State, Style, convert_keys, make_state};
use crate::{CodecError, rpc_types::RpcErrorCode};

fn convert_wanted_resp(top: &mut Map<String, Value>, style: Style) {
    let cw = |w: &mut Vec<Value>| {
        let conv = |v: &Value| match style {
            Style::Tr5 => wanted_item_to_tr5(v).map(Value::from),
            Style::Tr4 => wanted_item_to_tr4(v).map(Value::from),
        };
        if let Some(next) = w.iter().map(conv).collect::<Option<Vec<_>>>() {
            *w = next;
        }
    };
    let k = if style == Style::Tr5 {
        "result"
    } else {
        "arguments"
    };
    let Some(Value::Array(ts)) = top.get_mut(k).and_then(|v| v.get_mut("torrents")) else {
        return;
    };
    if let Some(Value::Array(h)) = ts.first()
        && let Some(i) = h.iter().position(|v| v.as_str() == Some("wanted"))
    {
        ts.iter_mut()
            .skip(1)
            .filter_map(|r| r.as_array_mut()?.get_mut(i)?.as_array_mut())
            .for_each(cw);
    } else if matches!(ts.first(), Some(Value::Object(obj)) if obj.contains_key("wanted")) {
        ts.iter_mut()
            .filter_map(|t| t.as_object_mut()?.get_mut("wanted")?.as_array_mut())
            .for_each(cw);
    }
}

fn rename_key(map: &mut Map<String, Value>, old: &str, new: &str) {
    if !map.contains_key(new)
        && let Some(val) = map.remove(old)
    {
        map.insert(new.to_owned(), val);
    }
}

fn convert_rpc_enc(top: &mut Map<String, Value>, key: &str, style: Style) {
    if let Some(enc) = top.get_mut(key).and_then(|v| v.get_mut("encryption"))
        && let Some(next) = enc.as_str().and_then(|s| encryption_rpc_convert(s, style))
    {
        *enc = next.into();
    }
}

fn err_to_tr4(top: &mut Map<String, Value>) {
    let obj = top
        .get("error")
        .is_some_and(Value::is_object)
        .then(|| top.remove("error"))
        .flatten();
    if let Some(Value::Object(mut err)) = obj {
        if err.get("code").and_then(Value::as_i64) == Some(-32601) {
            top.entry("result")
                .or_insert_with(|| "no method name".into());
        }
        if let Some(Value::Object(mut d)) = err.remove("data") {
            if let Some(s) = d.get("errorString").and_then(Value::as_str) {
                top.entry("result").or_insert_with(|| s.into());
            }
            if let Some(res) = d.remove("result") {
                top.entry("arguments").or_insert(res);
            }
        }
        if let Some(s) = err.get("message").and_then(Value::as_str) {
            top.entry("result").or_insert_with(|| s.into());
        }
    }
    top.entry("arguments").or_insert_with(|| Map::new().into());
}

fn err_to_tr5(top: &mut Map<String, Value>) {
    let (res, args) = (top.remove("result"), top.remove("arguments"));
    let errstr = res
        .as_ref()
        .and_then(Value::as_str)
        .unwrap_or("unknown error");
    let code = guess_error_code(errstr);
    let errmsg = RpcErrorCode::message_for_code(i64::from(code));
    let mut data = Map::new();
    if errstr != errmsg && errstr != "no method name" {
        data.insert("error_string".into(), errstr.into());
    }
    if let Some(a) = args.filter(|v| v.as_object().is_some_and(|m| !m.is_empty())) {
        data.insert("result".into(), a);
    }
    let mut err = Map::from_iter([
        ("code".into(), i64::from(code).into()),
        ("message".into(), errmsg.into()),
    ]);
    if !data.is_empty() {
        err.insert("data".into(), data.into());
    }
    top.entry("error").or_insert_with(|| err.into());
}

fn convert_jsonrpc_map(top: &mut Map<String, Value>, st: State, style: Style) {
    let tr5 = style == Style::Tr5;
    let keep = |v: &Value| v.as_i64().is_some() || (tr5 && v.is_boolean());
    let (oid, nid) = if tr5 {
        top.entry("jsonrpc").or_insert_with(|| "2.0".into());
        ("tag", "id")
    } else {
        top.remove("jsonrpc");
        ("id", "tag")
    };
    rename_key(top, oid, nid);
    if (tr5 ^ st.wjr) && top.get(nid).is_some_and(|v| !keep(v)) {
        top.remove(nid);
    }
    if st.resp && st.ok && (tr5 ^ st.wjr) {
        let ak = if tr5 {
            top.remove("result");
            rename_key(top, "arguments", "result");
            "result"
        } else {
            rename_key(top, "result", "arguments");
            top.entry("result").or_insert_with(|| "success".into());
            "arguments"
        };
        convert_wanted_resp(top, style);
        convert_rpc_enc(top, ak, style);
    } else if st.resp && !tr5 && !st.ok {
        err_to_tr4(top);
    } else if st.resp && tr5 && !st.ok && !st.wjr {
        err_to_tr5(top);
    }
    if st.req {
        let (ok, nk) = if tr5 {
            ("arguments", "params")
        } else {
            ("params", "arguments")
        };
        rename_key(top, ok, nk);
        convert_rpc_enc(top, nk, style);
    }
}

fn convert(val: &mut Value, style: Style) {
    let Some(st) = val.as_object().map(make_state) else {
        return;
    };
    convert_keys(val, st, style, None);
    let Some(top) = val.as_object_mut() else {
        return;
    };
    if st.req || st.resp {
        convert_jsonrpc_map(top, st, style);
    } else if let Some(enc) = top.get_mut("encryption") {
        match (
            style,
            enc.as_str().and_then(encryption_settings_to_tr4),
            enc.as_i64(),
        ) {
            (Style::Tr4, Some(n), _) => *enc = n.into(),
            (Style::Tr5, _, Some(n)) => *enc = encryption_settings_to_tr5(n),
            _ => {}
        }
    }
}

pub fn convert_incoming(val: &mut Value, style: Style) {
    convert(val, style);
}

pub fn convert_outgoing(val: &mut Value, style: Style) {
    convert(val, style);
}

pub fn convert_jsonrpc(mut env: Value, style: Style) -> Result<Value, CodecError> {
    if !env.is_object() {
        return Err(CodecError::Invalid(
            "jsonrpc payload must be an object".into(),
        ));
    }
    convert(&mut env, style);
    Ok(env)
}
