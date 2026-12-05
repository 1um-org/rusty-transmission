use crate::CodecError;

pub mod state_files;

pub type Value = serde_json::Value;
pub type Map = serde_json::Map<String, Value>;

pub const MAX_JSON_DEPTH: usize = 63;

#[derive(Debug, Clone, PartialEq)]
pub enum RpcPayload {
    Single(Value),
    Batch(Vec<Value>),
    InvalidBatch(Value),
}

pub fn sanitize_non_finite_f64(v: f64) -> Value {
    if !v.is_finite() {
        Value::Null
    } else {
        serde_json::Number::from_f64(v).map_or(Value::Null, Value::Number)
    }
}

pub fn max_container_depth(val: &Value) -> usize {
    let mut max_depth = 0usize;
    let mut stack = vec![(val, 0usize)];
    while let Some((node, depth)) = stack.pop() {
        match node {
            Value::Array(items) => {
                let next = depth.saturating_add(1);
                max_depth = max_depth.max(next);
                for item in items {
                    stack.push((item, next));
                }
            }
            Value::Object(map) => {
                let next = depth.saturating_add(1);
                max_depth = max_depth.max(next);
                for v in map.values() {
                    stack.push((v, next));
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
                max_depth = max_depth.max(depth);
            }
        }
    }
    max_depth
}

pub fn parse_prefix(bytes: &[u8]) -> Result<(Value, usize), CodecError> {
    if bytes.trim_ascii().is_empty() {
        return Err(CodecError::UnexpectedEof("empty json"));
    }
    let mut stream = serde_json::Deserializer::from_slice(bytes).into_iter::<Value>();
    let val = stream
        .next()
        .ok_or(CodecError::UnexpectedEof("empty json"))??;
    let consumed = stream.byte_offset();
    if max_container_depth(&val) > MAX_JSON_DEPTH {
        return Err(CodecError::TooDeep {
            max: MAX_JSON_DEPTH,
        });
    }
    Ok((val, consumed))
}

pub fn parse(bytes: &[u8]) -> Result<Value, CodecError> {
    let (val, consumed) = parse_prefix(bytes)?;
    let rest = bytes.get(consumed..).unwrap_or_default();
    if !rest.trim_ascii().is_empty() {
        return Err(CodecError::TrailingBytes { count: rest.len() });
    }
    Ok(val)
}

pub fn rpc_error_response(id: Value, code: i64, message: &str) -> Value {
    serde_json::json!({
        "jsonrpc": "2.0",
        "error": {
            "code": code,
            "message": message,
        },
        "id": id,
    })
}

pub fn parse_rpc(bytes: &[u8]) -> Result<RpcPayload, CodecError> {
    match parse(bytes)? {
        Value::Array(items) if items.is_empty() => Ok(RpcPayload::InvalidBatch(
            rpc_error_response(Value::Null, -32600, "Invalid Request"),
        )),
        Value::Array(items) => Ok(RpcPayload::Batch(items)),
        obj @ Value::Object(_) => Ok(RpcPayload::Single(obj)),
        _ => Err(CodecError::Invalid(
            "RPC payload must be object or array".into(),
        )),
    }
}

pub fn encode_rpc(val: &Value) -> Result<String, CodecError> {
    serde_json::to_string(val).map_err(CodecError::from)
}

#[cfg(test)]
mod bencode_json_tests;
#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn nested_array(depth: usize) -> String {
        format!("{}1{}", "[".repeat(depth), "]".repeat(depth))
    }

    #[test]
    fn sanitize_floats() {
        assert_eq!(sanitize_non_finite_f64(f64::NAN), Value::Null);
        assert_eq!(sanitize_non_finite_f64(f64::INFINITY), Value::Null);
        assert_eq!(sanitize_non_finite_f64(f64::NEG_INFINITY), Value::Null);
        assert_eq!(sanitize_non_finite_f64(1.5), json!(1.5));
    }

    #[test]
    fn depth_calculation_and_limit() {
        assert_eq!(max_container_depth(&json!(1)), 0);
        assert_eq!(max_container_depth(&json!([1])), 1);
        assert_eq!(max_container_depth(&json!({"a": [1]})), 2);
        assert!(parse(nested_array(MAX_JSON_DEPTH).as_bytes()).is_ok());
        assert_eq!(
            parse(nested_array(MAX_JSON_DEPTH + 1).as_bytes()),
            Err(CodecError::TooDeep {
                max: MAX_JSON_DEPTH
            })
        );
    }

    #[test]
    fn prefix_and_full_parse() {
        assert_eq!(
            parse_prefix(b""),
            Err(CodecError::UnexpectedEof("empty json"))
        );
        assert_eq!(
            parse_prefix(b" \t\r\n "),
            Err(CodecError::UnexpectedEof("empty json"))
        );
        assert_eq!(parse_prefix(b"{\"a\":1}tail"), Ok((json!({"a": 1}), 7)));
        assert_eq!(parse(b"  {\"a\":1} \n "), Ok(json!({"a": 1})));
        assert_eq!(
            parse(b"{\"a\":1}x"),
            Err(CodecError::TrailingBytes { count: 1 })
        );
    }

    #[test]
    fn rpc_payload_and_encode() -> Result<(), CodecError> {
        assert_eq!(parse_rpc(b"{}")?, RpcPayload::Single(json!({})));
        assert_eq!(
            parse_rpc(b"[{\"id\":1}]")?,
            RpcPayload::Batch(vec![json!({"id": 1})])
        );
        assert_eq!(
            parse_rpc(b"[]")?,
            RpcPayload::InvalidBatch(rpc_error_response(Value::Null, -32600, "Invalid Request"))
        );
        assert!(matches!(parse_rpc(b"123"), Err(CodecError::Invalid(_))));
        let encoded = encode_rpc(&rpc_error_response(json!(1), -32600, "Invalid Request"))?;
        assert_eq!(
            parse(encoded.as_bytes())?,
            json!({ "jsonrpc": "2.0", "error": { "code": -32600, "message": "Invalid Request" }, "id": 1 })
        );
        Ok(())
    }
}
