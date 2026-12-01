//! Exact, request-local exceptions and structural response comparison.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::HarnessError;

use super::{Allowlist, Case, Expected, Inputs, Normalise, Pair, Profile, Style, error};

pub(super) use super::Allowance;

impl Expected {
    fn matches(&self, actual: Option<&Value>) -> bool {
        match self {
            Self::Absent => actual.is_none(),
            Self::Object => matches!(actual, Some(Value::Object(_))),
            Self::Value(value) => actual == Some(value),
            Self::ArrayLen(len) => {
                matches!(actual, Some(Value::Array(items)) if items.len() == *len)
            }
            Self::Prefix(prefix) => {
                matches!(actual, Some(Value::String(s)) if s.starts_with(prefix))
            }
        }
    }
}

impl Allowlist {
    pub(super) fn historical_count(&self) -> usize {
        self.historical_classes.len()
    }

    pub(super) fn validate(&self, cases: &[Case]) -> Result<(), HarnessError> {
        let classes: BTreeSet<_> = self
            .historical_classes
            .iter()
            .map(|c| (&c.kind, &c.path))
            .collect();
        if self.historical_count() != 29
            || classes.len() != 29
            || self.historical_classes.iter().any(|c| c.count == 0)
        {
            return Err(error("invalid historical RPC difference classification"));
        }
        let mut owners = BTreeSet::new();
        for rule in &self.entries {
            let mut ptrs = BTreeSet::new();
            let has_case = cases.iter().any(|c| c.case.as_ref() == Some(&rule.case));
            if !owners.insert((rule.profile, &rule.case))
                || !has_case
                || rule.pairs().any(|p| {
                    !valid_pointer(&p.pointer)
                        || p.reference == p.product
                        || !ptrs.insert(&p.pointer)
                })
            {
                return Err(error(format!(
                    "invalid RPC allowlist rule for {}",
                    rule.case
                )));
            }
        }
        Ok(())
    }
}

impl Allowance {
    fn pairs(&self) -> impl Iterator<Item = &Pair> {
        std::iter::once(&self.primary).chain(&self.also)
    }
}

pub(super) fn valid_pointer(pointer: &str) -> bool {
    if !pointer.starts_with('/') || pointer.contains('*') {
        return false;
    }
    let mut chars = pointer.chars();
    while let Some(ch) = chars.next() {
        if ch == '~' && !matches!(chars.next(), Some('0' | '1')) {
            return false;
        }
    }
    true
}

pub(super) struct Comparison<'a> {
    normalise: &'a Normalise,
    rules: Vec<&'a Allowance>,
    used: BTreeSet<String>,
    failures: usize,
    first: Vec<String>,
}

impl<'a> Comparison<'a> {
    pub(super) fn new(inputs: &'a Inputs, profile: Profile, allow_product_deltas: bool) -> Self {
        let rules = inputs
            .allowlist
            .entries
            .iter()
            .filter(|r| allow_product_deltas && r.profile == profile)
            .collect();
        Self {
            normalise: &inputs.normalise,
            rules,
            used: BTreeSet::new(),
            failures: 0,
            first: Vec::new(),
        }
    }

    pub(super) fn add(&mut self, case: &Case, reference: &Value, product: &Value) {
        let mut differing = BTreeSet::new();
        self.normalise.differences(
            Some(reference),
            Some(product),
            "",
            None,
            case,
            &mut differing,
        );
        if differing.is_empty() {
            return;
        }
        if let Some(rule) = self
            .rules
            .iter()
            .find(|r| case.case.as_ref() == Some(&r.case))
            && differing.contains(&rule.primary.pointer)
            && rule.pairs().all(|p| {
                differing.contains(&p.pointer)
                    && p.reference.matches(reference.pointer(&p.pointer))
                    && p.product.matches(product.pointer(&p.pointer))
            })
        {
            self.used.insert(rule.case.clone());
            for p in rule.pairs() {
                differing.remove(&p.pointer);
            }
        }
        if !differing.is_empty() {
            self.failures += 1;
            if self.first.len() < 12 {
                let sample = differing
                    .iter()
                    .take(10)
                    .map(|p| {
                        format!(
                            "{p}({:?} vs {:?})",
                            reference.pointer(p),
                            product.pointer(p)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                self.first
                    .push(format!("{}/{}: {sample}", case.group, case.id));
            }
        }
    }

    pub(super) fn finish(&self, check_stale: bool) -> Result<(), HarnessError> {
        let stale: Vec<_> = self
            .rules
            .iter()
            .filter(|r| check_stale && !self.used.contains(&r.case))
            .map(|r| r.case.as_str())
            .collect();
        if self.failures == 0 && stale.is_empty() {
            Ok(())
        } else {
            Err(error(format!(
                "RPC difference gate: {} differing requests, stale rules {stale:?}\n{}",
                self.failures,
                self.first.join("\n")
            )))
        }
    }
}

fn table_cols<'a>(pointer: &str, left: &'a [Value], right: &'a [Value]) -> Option<Vec<&'a str>> {
    if !matches!(
        pointer,
        "/body/result/torrents" | "/body/arguments/torrents"
    ) {
        return None;
    }
    let cols = |a: &'a [Value]| {
        a.first()?
            .as_array()?
            .iter()
            .map(Value::as_str)
            .collect::<Option<Vec<_>>>()
    };
    let (ca, cb) = (cols(left)?, cols(right)?);
    (ca == cb).then_some(ca)
}

impl Normalise {
    pub(super) fn valid_peer_id_format(&self) -> bool {
        self.peer_id_prefix == "-TR4140-" && self.peer_id_tail_chars == 12
    }

    fn differences(
        &self,
        left: Option<&Value>,
        right: Option<&Value>,
        pointer: &str,
        field_key: Option<&str>,
        case: &Case,
        differences: &mut BTreeSet<String>,
    ) {
        if left == right || self.equivalent(left, right, pointer, field_key, case) {
            return;
        }
        match (left, right) {
            (Some(Value::Object(a)), Some(Value::Object(b))) => {
                for key in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                    let child = format!("{pointer}/{}", key.replace('~', "~0").replace('/', "~1"));
                    self.differences(a.get(key), b.get(key), &child, None, case, differences);
                }
            }
            (Some(Value::Array(a)), Some(Value::Array(b))) => {
                let cols = table_cols(pointer, a, b);
                for index in 0..a.len().max(b.len()) {
                    let rp = format!("{pointer}/{index}");
                    if index > 0
                        && let Some(cols) = cols.as_ref()
                        && let (Some(Value::Array(ra)), Some(Value::Array(rb))) =
                            (a.get(index), b.get(index))
                        && ra.len() == cols.len()
                        && rb.len() == cols.len()
                    {
                        for (c, col) in cols.iter().enumerate() {
                            let cp = format!("{rp}/{c}");
                            self.differences(
                                ra.get(c),
                                rb.get(c),
                                &cp,
                                Some(col),
                                case,
                                differences,
                            );
                        }
                        continue;
                    }
                    self.differences(a.get(index), b.get(index), &rp, None, case, differences);
                }
            }
            _ => {
                differences.insert(pointer.to_owned());
            }
        }
    }

    fn equivalent(
        &self,
        left: Option<&Value>,
        right: Option<&Value>,
        pointer: &str,
        field_key: Option<&str>,
        case: &Case,
    ) -> bool {
        if let Some(hdr) = pointer.strip_prefix("/headers/") {
            return self.ignored_headers.contains(hdr)
                || (self.presence_only_headers.contains(hdr) && left.is_some() == right.is_some());
        }
        let (Some(left), Some(right)) = (left, right) else {
            return false;
        };
        let raw_key = field_key.unwrap_or_else(|| pointer.rsplit('/').next().unwrap_or_default());
        let key = if case.style == Style::Legacy {
            tr_codec::compat::rpc_keys::RPC_KEYS
                .iter()
                .find_map(|&(c, l)| (l == raw_key).then_some(c))
                .unwrap_or(raw_key)
        } else {
            raw_key
        };
        if pointer.starts_with("/body/") && self.type_only_fields.contains(key)
            || (case.request.get("method").and_then(Value::as_str) == Some("free_space")
                && self.type_only_pointers.contains(pointer))
        {
            return std::mem::discriminant(left) == std::mem::discriminant(right);
        }
        if pointer.starts_with("/body/") && matches!(key, "peer_id" | "peer-id" | "peerId") {
            let ok = |v: &Value| {
                v.as_str()
                    .and_then(|s| s.strip_prefix(&self.peer_id_prefix))
                    .is_some_and(|t| {
                        t.len() == self.peer_id_tail_chars
                            && t.bytes().all(|b| b.is_ascii_alphanumeric())
                    })
            };
            return ok(left) && ok(right);
        }
        matches!((left, right), (Value::Number(a), Value::Number(b)) if pointer.starts_with("/body/") && a.as_f64().is_some() && a.as_f64() == b.as_f64())
    }
}
