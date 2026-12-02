use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};

use super::{Value, parse};
use crate::CodecError;
use crate::bencode::{BencValue, MAX_DEPTH_DEFAULT, decode as decode_bencode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BandwidthGroup {
    pub download_limit: i64,
    pub download_limited: bool,
    pub honors_session_limits: bool,
    pub name: String,
    pub upload_limit: i64,
    pub upload_limited: bool,
}

impl Default for BandwidthGroup {
    fn default() -> Self {
        Self {
            download_limit: 0,
            download_limited: false,
            honors_session_limits: true,
            name: String::new(),
            upload_limit: 0,
            upload_limited: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct StatsData {
    pub downloaded_bytes: u64,
    pub files_added: u64,
    pub seconds_active: u64,
    pub session_count: u64,
    pub uploaded_bytes: u64,
}

fn to_pretty_json<T: Serialize + ?Sized>(val: &T) -> Result<String, CodecError> {
    let mut buf = Vec::new();
    let formatter = PrettyFormatter::with_indent(b"    ");
    let mut ser = Serializer::with_formatter(&mut buf, formatter);
    val.serialize(&mut ser)?;
    String::from_utf8(buf).map_err(|e| CodecError::Json(e.to_string()))
}

pub fn encode_pretty(val: &Value) -> Result<String, CodecError> {
    to_pretty_json(val)
}

pub fn parse_object(bytes: &[u8]) -> Result<serde_json::Map<String, Value>, CodecError> {
    match parse(bytes)? {
        Value::Object(map) => Ok(map),
        _ => Err(CodecError::Invalid("expected json object".into())),
    }
}

pub fn parse_settings(bytes: &[u8]) -> Result<serde_json::Map<String, Value>, CodecError> {
    parse_object(bytes)
}

pub fn encode_settings(map: &serde_json::Map<String, Value>) -> Result<String, CodecError> {
    to_pretty_json(map)
}

pub fn parse_queue_json(bytes: &[u8]) -> Result<Vec<String>, CodecError> {
    match parse(bytes)? {
        Value::Array(items) => Ok(items
            .into_iter()
            .filter_map(|v| match v {
                Value::String(s) => Some(s),
                _ => None,
            })
            .collect()),
        _ => Ok(Vec::new()),
    }
}

pub fn encode_queue_json(items: &[String]) -> Result<String, CodecError> {
    let filtered: Vec<&str> = items
        .iter()
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .collect();
    to_pretty_json(&filtered)
}

fn parse_bool_val(v: &Value) -> Option<bool> {
    match v {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => match n.as_i64() {
            Some(0) => Some(false),
            Some(1) => Some(true),
            _ => None,
        },
        Value::String(s) => match s.as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn parse_i64_limit(v: &Value) -> Option<i64> {
    let n = v.as_number()?;
    if let Some(i) = n.as_i64() {
        return Some(i);
    }
    if let Some(u) = n.as_u64() {
        return i64::try_from(u).ok();
    }
    let f = n.as_f64()?;
    if f.is_finite() && f >= (i64::MIN as f64) && f < 9223372036854775808.0 {
        return Some(f as i64);
    }
    None
}

pub fn parse_bandwidth_groups(
    bytes: &[u8],
) -> Result<BTreeMap<String, BandwidthGroup>, CodecError> {
    let Value::Object(groups_map) = parse(bytes)? else {
        return Ok(BTreeMap::new());
    };
    let mut out = BTreeMap::new();
    for (key, val) in groups_map {
        let Value::Object(g) = val else {
            continue;
        };
        let mut group = BandwidthGroup {
            name: key.clone(),
            ..BandwidthGroup::default()
        };
        if let Some(b) = g.get("upload_limited").and_then(parse_bool_val) {
            group.upload_limited = b;
        }
        if let Some(b) = g.get("download_limited").and_then(parse_bool_val) {
            group.download_limited = b;
        }
        if let Some(b) = g.get("honors_session_limits").and_then(parse_bool_val) {
            group.honors_session_limits = b;
        }
        if let Some(limit) = g.get("upload_limit").and_then(parse_i64_limit) {
            group.upload_limit = limit;
        }
        if let Some(limit) = g.get("download_limit").and_then(parse_i64_limit) {
            group.download_limit = limit;
        }
        out.insert(key, group);
    }
    Ok(out)
}

pub fn encode_bandwidth_groups(
    groups: &BTreeMap<String, BandwidthGroup>,
) -> Result<String, CodecError> {
    let mut out: BTreeMap<&str, BTreeMap<&'static str, Value>> = BTreeMap::new();
    for (name, g) in groups {
        let mut entry = BTreeMap::new();
        entry.insert("download_limit", Value::from(g.download_limit));
        entry.insert("download_limited", Value::from(g.download_limited));
        entry.insert(
            "honors_session_limits",
            Value::from(g.honors_session_limits),
        );
        entry.insert("name", Value::from(name.as_str()));
        entry.insert("upload_limit", Value::from(g.upload_limit));
        entry.insert("upload_limited", Value::from(g.upload_limited));
        out.insert(name.as_str(), entry);
    }
    to_pretty_json(&out)
}

fn json_u64(map: &serde_json::Map<String, Value>, tr5: &str, tr4: &str) -> u64 {
    let pick = |key| {
        map.get(key)
            .and_then(Value::as_number)
            .and_then(|n| n.as_u64().or_else(|| n.as_i64().map(|v| v as u64)))
    };
    pick(tr5).or_else(|| pick(tr4)).unwrap_or(0)
}

pub fn parse_stats_json(bytes: &[u8]) -> Result<StatsData, CodecError> {
    let Value::Object(map) = parse(bytes)? else {
        return Ok(StatsData::default());
    };
    Ok(StatsData {
        downloaded_bytes: json_u64(&map, "downloaded_bytes", "downloaded-bytes"),
        files_added: json_u64(&map, "files_added", "files-added"),
        seconds_active: json_u64(&map, "seconds_active", "seconds-active"),
        session_count: json_u64(&map, "session_count", "session-count"),
        uploaded_bytes: json_u64(&map, "uploaded_bytes", "uploaded-bytes"),
    })
}

pub fn encode_stats_json(stats: &StatsData) -> Result<String, CodecError> {
    to_pretty_json(stats)
}

fn benc_u64(dict: &BTreeMap<Vec<u8>, BencValue>, tr5: &[u8], tr4: &[u8]) -> u64 {
    let extract = |key: &[u8]| match dict.get(key) {
        Some(BencValue::Int(n)) => Some(*n as u64),
        _ => None,
    };
    extract(tr5).or_else(|| extract(tr4)).unwrap_or(0)
}

pub fn parse_stats_benc(bytes: &[u8]) -> Result<StatsData, CodecError> {
    let BencValue::Dict(dict) = decode_bencode(bytes, MAX_DEPTH_DEFAULT)? else {
        return Ok(StatsData::default());
    };
    Ok(StatsData {
        downloaded_bytes: benc_u64(&dict, b"downloaded_bytes", b"downloaded-bytes"),
        files_added: benc_u64(&dict, b"files_added", b"files-added"),
        seconds_active: benc_u64(&dict, b"seconds_active", b"seconds-active"),
        session_count: benc_u64(&dict, b"session_count", b"session-count"),
        uploaded_bytes: benc_u64(&dict, b"uploaded_bytes", b"uploaded-bytes"),
    })
}
