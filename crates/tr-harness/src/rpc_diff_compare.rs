//! Exact, request-local exceptions and structural response comparison.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::Value;

use crate::HarnessError;

use super::{Case, Inputs, Profile, Style, error};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Normalise {
    peer_id_prefix: String,
    peer_id_tail_chars: usize,
    type_only_fields: BTreeSet<String>,
    type_only_pointers: BTreeSet<String>,
    ignored_headers: BTreeSet<String>,
    presence_only_headers: BTreeSet<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Allowlist {
    historical_classes: Vec<HistoricalClass>,
    pub(super) entries: Vec<Allowance>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HistoricalClass {
    kind: String,
    path: String,
    count: usize,
}

#[derive(Deserialize)]
pub(super) struct Allowance {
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
#[serde(rename_all = "lowercase")]
enum Expected {
    Absent,
    Value(Value),
}

impl Expected {
    fn matches(&self, actual: Option<&Value>) -> bool {
        match self {
            Self::Absent => actual.is_none(),
            Self::Value(value) => actual == Some(value),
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
            .map(|class| (&class.kind, &class.path))
            .collect();
        if self.historical_count() != 29
            || classes.len() != 29
            || self.historical_classes.iter().any(|class| class.count == 0)
        {
            return Err(error("invalid historical RPC difference classification"));
        }
        let mut owners = BTreeSet::new();
        for rule in &self.entries {
            let mut pointers = BTreeSet::new();
            if !owners.insert((rule.profile, &rule.case))
                || !cases
                    .iter()
                    .any(|case| case.case.as_ref() == Some(&rule.case))
                || rule.pairs().any(|pair| {
                    !valid_pointer(&pair.pointer)
                        || pair.reference == pair.product
                        || !pointers.insert(&pair.pointer)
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
            .filter(|rule| allow_product_deltas && rule.profile == profile)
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
        self.normalise
            .differences(Some(reference), Some(product), "", case, &mut differing);
        if differing.is_empty() {
            return;
        }
        let rule = self
            .rules
            .iter()
            .find(|rule| case.case.as_ref() == Some(&rule.case));
        if let Some(rule) = rule
            && differing.contains(&rule.primary.pointer)
            && rule.pairs().all(|pair| {
                differing.contains(&pair.pointer)
                    && pair.reference.matches(reference.pointer(&pair.pointer))
                    && pair.product.matches(product.pointer(&pair.pointer))
            })
        {
            self.used.insert(rule.case.clone());
            for pair in rule.pairs() {
                differing.remove(&pair.pointer);
            }
        }
        if !differing.is_empty() {
            self.failures += 1;
            if self.first.len() < 12 {
                self.first.push(format!(
                    "{}/{}: {}",
                    case.group,
                    case.id,
                    differing.into_iter().collect::<Vec<_>>().join(", ")
                ));
            }
        }
    }

    pub(super) fn finish(&self) -> Result<(), HarnessError> {
        let stale: Vec<_> = self
            .rules
            .iter()
            .filter(|rule| !self.used.contains(&rule.case))
            .map(|rule| rule.case.as_str())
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

impl Normalise {
    pub(super) fn valid_peer_id_format(&self) -> bool {
        self.peer_id_prefix == "-TR4140-" && self.peer_id_tail_chars == 12
    }

    fn differences(
        &self,
        left: Option<&Value>,
        right: Option<&Value>,
        pointer: &str,
        case: &Case,
        differences: &mut BTreeSet<String>,
    ) {
        if left == right || self.equivalent(left, right, pointer, case) {
            return;
        }
        match (left, right) {
            (Some(Value::Object(a)), Some(Value::Object(b))) => {
                for key in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                    let child = format!("{pointer}/{}", key.replace('~', "~0").replace('/', "~1"));
                    self.differences(a.get(key), b.get(key), &child, case, differences);
                }
            }
            (Some(Value::Array(a)), Some(Value::Array(b))) => {
                for index in 0..a.len().max(b.len()) {
                    self.differences(
                        a.get(index),
                        b.get(index),
                        &format!("{pointer}/{index}"),
                        case,
                        differences,
                    );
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
        case: &Case,
    ) -> bool {
        if let Some(header) = pointer.strip_prefix("/headers/") {
            return self.ignored_headers.contains(header)
                || (self.presence_only_headers.contains(header)
                    && left.is_some() == right.is_some());
        }
        let (Some(left), Some(right)) = (left, right) else {
            return false;
        };
        let key = pointer.rsplit('/').next().unwrap_or_default();
        let key = if case.style == Style::Legacy {
            tr_codec::compat::rpc_keys::RPC_KEYS
                .iter()
                .find_map(|&(canonical, legacy)| (legacy == key).then_some(canonical))
                .unwrap_or(key)
        } else {
            key
        };
        if pointer.starts_with("/body/") && self.type_only_fields.contains(key)
            || (case.request.get("method").and_then(Value::as_str) == Some("free_space")
                && self.type_only_pointers.contains(pointer))
        {
            return std::mem::discriminant(left) == std::mem::discriminant(right);
        }
        if pointer.starts_with("/body/") && matches!(key, "peer_id" | "peer-id" | "peerId") {
            let matching_prefix = |value: &Value| {
                value
                    .as_str()
                    .and_then(|value| value.strip_prefix(&self.peer_id_prefix))
                    .is_some_and(|tail| {
                        tail.len() == self.peer_id_tail_chars
                            && tail.bytes().all(|byte| byte.is_ascii_alphanumeric())
                    })
            };
            return matching_prefix(left) && matching_prefix(right);
        }
        false
    }
}
