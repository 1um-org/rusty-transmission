//! Path-scoped response normalisation and exact numeric equality for RPC diff.

use std::collections::BTreeSet;

use serde_json::{Number, Value};

use super::{Case, Normalise, Style};
#[cfg(test)]
use super::{Inputs, Profile, compare::Comparison};

const TWO_63: f64 = (1_u128 << 63) as f64;
const TWO_64: f64 = (1_u128 << 64) as f64;

fn canonical_key(raw: &str, style: Style) -> &str {
    if style == Style::Legacy {
        tr_codec::compat::rpc_keys::lookup_rpc(raw)
            .or_else(|| tr_codec::compat::session_keys::lookup_session(raw))
            .map_or(raw, |(canonical, _)| canonical)
    } else {
        raw
    }
}

fn child_object_logical(logical: &str, key: &str, style: Style) -> String {
    if logical.is_empty() {
        return format!("/{key}");
    }
    if logical == "/body" {
        let is_result = match style {
            Style::Jsonrpc => key == "result",
            Style::Legacy => key == "arguments",
        };
        return if is_result {
            "/result".to_owned()
        } else {
            format!("/body/{key}")
        };
    }
    if logical.starts_with("/result") {
        return format!("{logical}/{}", canonical_key(key, style));
    }
    format!("{logical}/{key}")
}

fn table_cols<'a>(logical: &str, left: &'a [Value], right: &'a [Value]) -> Option<Vec<&'a str>> {
    if logical != "/result/torrents" {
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

fn int_eq_float(int: &Number, float: f64) -> bool {
    if !float.is_finite() || float.fract() != 0.0 {
        return false;
    }
    if let Some(u) = int.as_u64() {
        (0.0..TWO_64).contains(&float) && (float as u128) == u128::from(u)
    } else if let Some(i) = int.as_i64() {
        (-TWO_63..TWO_63).contains(&float) && (float as i128) == i128::from(i)
    } else {
        false
    }
}

pub(super) fn numbers_equal(a: &Number, b: &Number) -> bool {
    let a_int = a.is_i64() || a.is_u64();
    let b_int = b.is_i64() || b.is_u64();
    if a_int && b_int {
        return a.as_i64().zip(b.as_i64()).is_some_and(|(x, y)| x == y)
            || a.as_u64().zip(b.as_u64()).is_some_and(|(x, y)| x == y);
    }
    if !a_int && !b_int {
        return a.as_f64().zip(b.as_f64()).is_some_and(|(x, y)| x == y);
    }
    if a_int {
        b.as_f64().is_some_and(|f| int_eq_float(a, f))
    } else {
        a.as_f64().is_some_and(|f| int_eq_float(b, f))
    }
}

fn is_peer_id_path(logical: &str) -> bool {
    let last = logical.rsplit('/').next().unwrap_or_default();
    matches!(last, "peer_id" | "peer-id" | "peerId")
        && matches!(
            logical.strip_suffix(last),
            Some("/result/" | "/result/torrents/[]/peers/[]/")
        )
}

impl Normalise {
    pub(super) fn valid_peer_id_format(&self) -> bool {
        self.peer_id_prefix == "-TR4140-" && self.peer_id_tail_chars == 12
    }

    pub(super) fn valid_type_only_fields(&self) -> bool {
        !self.type_only_fields.is_empty()
            && self
                .type_only_fields
                .iter()
                .all(|path| path.starts_with("/result/"))
    }

    pub(super) fn differences(
        &self,
        left: Option<&Value>,
        right: Option<&Value>,
        pointer: &str,
        logical: &str,
        case: &Case,
        differences: &mut BTreeSet<String>,
    ) {
        if left == right || self.equivalent(left, right, pointer, logical, case) {
            return;
        }
        match (left, right) {
            (Some(Value::Object(a)), Some(Value::Object(b))) => {
                for key in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                    let child = format!("{pointer}/{}", key.replace('~', "~0").replace('/', "~1"));
                    let next_logical = child_object_logical(logical, key, case.style);
                    self.differences(
                        a.get(key),
                        b.get(key),
                        &child,
                        &next_logical,
                        case,
                        differences,
                    );
                }
            }
            (Some(Value::Array(a)), Some(Value::Array(b))) => {
                let cols = table_cols(logical, a, b);
                let item_logical = if logical == "/body" {
                    "/body".to_owned()
                } else {
                    format!("{logical}/[]")
                };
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
                            let col_logical =
                                format!("{item_logical}/{}", canonical_key(col, case.style));
                            self.differences(
                                ra.get(c),
                                rb.get(c),
                                &cp,
                                &col_logical,
                                case,
                                differences,
                            );
                        }
                        continue;
                    }
                    self.differences(
                        a.get(index),
                        b.get(index),
                        &rp,
                        &item_logical,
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
        logical: &str,
        case: &Case,
    ) -> bool {
        if let Some(hdr) = pointer.strip_prefix("/headers/") {
            return self.ignored_headers.contains(hdr)
                || (self.presence_only_headers.contains(hdr) && left.is_some() == right.is_some());
        }
        let (Some(left), Some(right)) = (left, right) else {
            return false;
        };
        if self.type_only_fields.contains(logical)
            || (case.request.get("method").and_then(Value::as_str) == Some("free_space")
                && self.type_only_pointers.contains(pointer))
        {
            return std::mem::discriminant(left) == std::mem::discriminant(right);
        }
        if is_peer_id_path(logical) {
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
        matches!(
            (left, right),
            (Value::Number(a), Value::Number(b))
                if pointer.starts_with("/body/") && numbers_equal(a, b)
        )
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use serde_json::{Value, json};

    use super::{Comparison, Inputs, Profile, Style};

    #[test]
    fn exact_ints_and_scoped_type_only_paths() -> Result<(), Box<dyn std::error::Error>> {
        let inputs = Inputs::load()?;
        let json_case = inputs
            .cases
            .first()
            .ok_or_else(|| io::Error::other("no fixture"))?;
        let legacy_case = inputs
            .cases
            .iter()
            .find(|c| c.style == Style::Legacy)
            .ok_or_else(|| io::Error::other("no legacy fixture"))?;
        let cmp = |case, a: Value, b: Value| {
            let mut c = Comparison::new(&inputs, Profile::Compat, false);
            c.add(case, &a, &b);
            c.finish(false)
        };
        let eq_cases = [
            (
                json_case,
                json!({"body":{"result":{"a":2,"b":-1}}}),
                json!({"body":{"result":{"a":2.0,"b":-1.0}}}),
            ),
            (
                json_case,
                json!({"body":[{},{"result":{"current_stats":{"seconds_active":1}}}]}),
                json!({"body":[{},{"result":{"current_stats":{"seconds_active":9}}}]}),
            ),
            (
                legacy_case,
                json!({"body":{"arguments":{"current-stats":{"secondsActive":1}}}}),
                json!({"body":{"arguments":{"current-stats":{"secondsActive":9}}}}),
            ),
        ];
        for (case, left, right) in eq_cases {
            cmp(case, left, right)?;
        }
        let neq_cases = [
            (
                json!({"body":{"result":{"n":9007199254740992_u64}}}),
                json!({"body":{"result":{"n":9007199254740993_u64}}}),
            ),
            (
                json!({"body":{"result":{"n":9007199254740993_u64}}}),
                json!({"body":{"result":{"n":9007199254740992.0}}}),
            ),
            (
                json!({"body":{"result":{"added_date":1}}}),
                json!({"body":{"result":{"added_date":2}}}),
            ),
            (
                json!({"body":{"error":{"data":{"session_id":"a"}}}}),
                json!({"body":{"error":{"data":{"session_id":"b"}}}}),
            ),
        ];
        for (left, right) in neq_cases {
            assert!(cmp(json_case, left, right).is_err());
        }
        Ok(())
    }
}
