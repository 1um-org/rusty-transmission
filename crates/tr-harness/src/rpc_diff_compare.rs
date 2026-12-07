//! Exact, request-local exceptions and structural response comparison.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::HarnessError;

use super::{Allowlist, Case, Expected, Inputs, Normalise, Pair, Profile, error};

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
    executed: BTreeSet<String>,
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
            executed: BTreeSet::new(),
            used: BTreeSet::new(),
            failures: 0,
            first: Vec::new(),
        }
    }

    pub(super) fn add(&mut self, case: &Case, reference: &Value, product: &Value) {
        if let Some(name) = &case.case {
            self.executed.insert(name.clone());
        }
        let mut differing = BTreeSet::new();
        self.normalise
            .differences(Some(reference), Some(product), "", "", case, &mut differing);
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

    pub(super) fn finish(&self, check_all_stale: bool) -> Result<(), HarnessError> {
        let stale: Vec<_> = self
            .rules
            .iter()
            .filter(|r| {
                (check_all_stale || self.executed.contains(&r.case)) && !self.used.contains(&r.case)
            })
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
