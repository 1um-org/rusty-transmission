//! Pre-parse structural scan for RPC JSON bodies (depth, batch size, and node count).

pub(super) const MAX_BATCH: usize = 256;
pub(super) const MAX_JSON_DEPTH: usize = 63;
pub(super) const MAX_JSON_NODES: usize = 65_536;

/// Cheap structural pass run before JSON parsing: bounds depth, batch size, and total nodes.
pub(super) fn prescan(bytes: &[u8]) -> Result<(), &'static str> {
    let (mut depth, mut in_string, mut escaped, mut in_atom) = (0usize, false, false, false);
    let (mut top_array, mut elements, mut nodes) = (false, 0usize, 0usize);
    let bump = |nodes: &mut usize| -> Result<(), &'static str> {
        *nodes = nodes.saturating_add(1);
        if *nodes > MAX_JSON_NODES {
            return Err("JSON exceeds 65536 nodes");
        }
        Ok(())
    };
    for &byte in bytes {
        if in_string {
            match (escaped, byte) {
                (true, _) => escaped = false,
                (false, b'\\') => escaped = true,
                (false, b'"') => in_string = false,
                _ => {}
            }
            continue;
        }
        match byte {
            b'"' => {
                in_atom = false;
                in_string = true;
                bump(&mut nodes)?;
            }
            b'[' | b'{' => {
                in_atom = false;
                bump(&mut nodes)?;
                depth = depth.saturating_add(1);
                if depth > MAX_JSON_DEPTH {
                    return Err("JSON nesting exceeds 63 levels");
                }
                if depth == 1 {
                    top_array = byte == b'[';
                }
            }
            b']' | b'}' => {
                in_atom = false;
                depth = depth.saturating_sub(1);
            }
            b',' => {
                in_atom = false;
                if depth == 1 && top_array {
                    elements = elements.saturating_add(1);
                    if elements >= MAX_BATCH {
                        return Err("batch exceeds 256 requests");
                    }
                }
            }
            b':' | b' ' | b'\t' | b'\r' | b'\n' => in_atom = false,
            _ => {
                if !in_atom {
                    in_atom = true;
                    bump(&mut nodes)?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{MAX_BATCH, MAX_JSON_DEPTH, MAX_JSON_NODES, prescan};

    #[test]
    fn depth_and_batch_are_bounded_before_parsing() {
        assert!(prescan(br#"{"a":[1,2,{"b":"]]]\"["}]}"#).is_ok());
        let ok_depth = format!(
            "{}{}",
            "[".repeat(MAX_JSON_DEPTH),
            "]".repeat(MAX_JSON_DEPTH)
        );
        assert!(prescan(ok_depth.as_bytes()).is_ok());
        let deep = format!(
            "{}{}",
            "[".repeat(MAX_JSON_DEPTH + 1),
            "]".repeat(MAX_JSON_DEPTH + 1)
        );
        assert!(prescan(deep.as_bytes()).is_err());
        let ok_batch = format!("[{}]", vec!["{}"; MAX_BATCH].join(","));
        assert!(prescan(ok_batch.as_bytes()).is_ok());
        let big_batch = format!("[{}]", vec!["{}"; MAX_BATCH + 1].join(","));
        assert!(prescan(big_batch.as_bytes()).is_err());
    }

    #[test]
    fn node_count_is_bounded_at_65536() {
        // Envelope adds 3 nodes: outer `{`, key `"x"`, array `[`.
        let at_cap = format!(r#"{{"x":[{}]}}"#, vec!["0"; MAX_JSON_NODES - 3].join(","));
        assert!(prescan(at_cap.as_bytes()).is_ok());
        let over_cap = format!(r#"{{"x":[{}]}}"#, vec!["0"; MAX_JSON_NODES - 2].join(","));
        assert_eq!(
            prescan(over_cap.as_bytes()),
            Err("JSON exceeds 65536 nodes")
        );

        let pairs = (0..32_768)
            .map(|i| format!(r#""k{i}":null"#))
            .collect::<Vec<_>>()
            .join(",");
        let big_obj = format!("{{{pairs}}}");
        assert_eq!(prescan(big_obj.as_bytes()), Err("JSON exceeds 65536 nodes"));

        let huge_str = format!(r#"{{"metainfo":"{}"}}"#, "A".repeat(200_000));
        assert!(prescan(huge_str.as_bytes()).is_ok());
    }
}
