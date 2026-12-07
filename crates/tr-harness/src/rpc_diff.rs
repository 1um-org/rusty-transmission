//! RPC response comparison against the local Transmission oracle.

use std::collections::BTreeSet;
use std::ffi::OsString;

use bytes::Bytes;
use http::Method;
use serde::Deserialize;
use serde_json::{Value, json};
use tr_codec::compat::{Style as WireStyle, convert_outgoing};
use tr_engine::EnvMode;

use crate::HarnessError;

#[path = "rpc_diff_compare.rs"]
mod compare;
#[path = "rpc_diff_http.rs"]
mod http_client;
#[path = "rpc_diff_live.rs"]
mod live;
#[path = "rpc_diff_norm.rs"]
mod norm;
#[path = "rpc_diff_pool.rs"]
mod pool;

use compare::Comparison;

#[cfg(test)]
#[path = "rpc_diff_tests.rs"]
mod rpc_diff_tests;

const CORPUS: &str = include_str!("../data/rpc-corpus.jsonl");
const NORMALISE: &str = include_str!("../data/normalise.json");
const ALLOWLIST: &str = include_str!("../data/allowlist.json");

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    Compat,
    Strict,
}

#[derive(Debug)]
pub struct Options {
    profiles: Vec<Profile>,
    inject_diff: bool,
    port: bool,
    group: Option<String>,
}

impl Options {
    pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Self, HarnessError> {
        let mut profiles = vec![Profile::Compat, Profile::Strict];
        let mut inject_diff = false;
        let mut port = false;
        let mut group = None;
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--inject-diff") => inject_diff = true,
                Some("--port") => port = true,
                Some("--group") => {
                    group = Some(
                        args.next()
                            .and_then(|v| v.into_string().ok())
                            .ok_or_else(|| error("--group requires a UTF-8 name"))?,
                    );
                }
                Some("--profiles") => {
                    profiles = match args.next().as_deref().and_then(|arg| arg.to_str()) {
                        Some("both") => vec![Profile::Compat, Profile::Strict],
                        Some("compat") => vec![Profile::Compat],
                        Some("strict") => vec![Profile::Strict],
                        _ => return Err(error("--profiles requires both, compat, or strict")),
                    };
                }
                _ => return Err(error("unknown rpc-diff option")),
            }
        }
        Ok(Self {
            profiles,
            inject_diff,
            port,
            group,
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    group: String,
    id: u32,
    style: Style,
    request: Value,
    case: Option<String>,
    profile: Option<Profile>,
    transport: Option<Transport>,
    path: Option<String>,
    pad_header_bytes: Option<usize>,
    pad_body_bytes: Option<usize>,
    timeout_ms: Option<u64>,
    settle: Option<bool>,
}

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Style {
    Jsonrpc,
    Legacy,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Transport {
    Options,
    Head,
    Get,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Normalise {
    peer_id_prefix: String,
    peer_id_tail_chars: usize,
    type_only_fields: BTreeSet<String>,
    type_only_pointers: BTreeSet<String>,
    ignored_headers: BTreeSet<String>,
    presence_only_headers: BTreeSet<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Allowlist {
    historical_classes: Vec<HistoricalClass>,
    entries: Vec<Allowance>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HistoricalClass {
    kind: String,
    path: String,
    count: usize,
}

#[derive(Deserialize)]
struct Allowance {
    profile: Profile,
    case: String,
    #[serde(flatten)]
    primary: Pair,
    also: Vec<Pair>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pair {
    pointer: String,
    reference: Expected,
    product: Expected,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Expected {
    Absent,
    Object,
    Value(Value),
    ArrayLen(usize),
}

impl Case {
    fn wire_request(&self) -> Result<(Method, &str, Option<String>, Bytes), HarnessError> {
        let mut payload = self.request.clone();
        if self.style == Style::Legacy {
            convert_outgoing(&mut payload, WireStyle::Tr4);
        }
        let (method, default_path) = match self.transport {
            Some(Transport::Options) => (Method::OPTIONS, "/transmission/rpc"),
            Some(Transport::Head) => (Method::HEAD, "/transmission/rpc"),
            Some(Transport::Get) => (Method::GET, "/transmission/web/missing"),
            None => (Method::POST, "/transmission/rpc"),
        };
        let path = self.path.as_deref().unwrap_or(default_path);
        let pad_header = self.pad_header_bytes.map(|n| "a".repeat(n));
        let bytes = if let Some(pad) = self.pad_body_bytes {
            let mut buf = vec![b' '; pad];
            buf.extend(serde_json::to_vec(&payload).map_err(error)?);
            Bytes::from(buf)
        } else if method == Method::POST {
            Bytes::from(serde_json::to_vec(&payload).map_err(error)?)
        } else {
            Bytes::new()
        };
        Ok((method, path, pad_header, bytes))
    }
}

struct Inputs {
    cases: Vec<Case>,
    normalise: Normalise,
    allowlist: Allowlist,
}

impl Inputs {
    fn load() -> Result<Self, HarnessError> {
        let cases: Vec<Case> = CORPUS
            .lines()
            .map(serde_json::from_str)
            .collect::<Result<_, _>>()
            .map_err(error)?;
        let normalise: Normalise = serde_json::from_str(NORMALISE).map_err(error)?;
        let allowlist: Allowlist = serde_json::from_str(ALLOWLIST).map_err(error)?;
        let groups: BTreeSet<_> = cases.iter().map(|case| &case.group).collect();
        let group_runs = cases
            .chunk_by(|left, right| left.group == right.group)
            .count();
        let ordered_ids = cases.iter().map(|case| case.id).eq(1..=2955);
        let reviewed_ids = cases.iter().filter_map(|case| case.case.as_deref());
        let seen_reviewed_ids: BTreeSet<_> = reviewed_ids.clone().collect();
        if cases.len() != 2955
            || groups.len() != 39
            || group_runs != groups.len()
            || !ordered_ids
            || seen_reviewed_ids.len() != reviewed_ids.count()
            || !normalise.valid_peer_id_format()
            || !normalise.valid_type_only_fields()
        {
            return Err(error(
                "RPC corpus or historical classification counts differ",
            ));
        }
        allowlist.validate(&cases)?;
        Ok(Self {
            cases,
            normalise,
            allowlist,
        })
    }
}

pub fn run(options: &Options, env: &EnvMode) -> Result<(), HarnessError> {
    let inputs = Inputs::load()?;
    if options.inject_diff {
        return injected(&inputs);
    }
    live::run(&inputs, options, env)
}

fn injected(inputs: &Inputs) -> Result<(), HarnessError> {
    let case = inputs
        .cases
        .first()
        .ok_or_else(|| error("empty RPC corpus"))?;
    let mut comparison = Comparison::new(inputs, Profile::Compat, false);
    comparison.add(
        case,
        &json!({"body":{"result":{"fixture":1}}}),
        &json!({"body":{"result":{"fixture":2}}}),
    );
    comparison.finish(true)
}

fn error(message: impl std::fmt::Display) -> HarnessError {
    HarnessError::Argument(message.to_string())
}
