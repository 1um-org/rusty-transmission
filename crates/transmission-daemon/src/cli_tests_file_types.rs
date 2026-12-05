use std::path::Path;

use serde_json::{Map, Value, json};

use super::{TestResult, settings};
use crate::cli::{Cli, CliError};

type Merged = (Map<String, Value>, Vec<String>);

fn with_file(key: &str, value: Value) -> Result<Merged, CliError> {
    Cli::default().merged_settings(
        Map::from_iter([(key.to_owned(), value)]),
        [],
        Path::new("/home/test/Downloads"),
    )
}

#[test]
fn wrong_typed_file_value_warns_and_defaults() -> TestResult {
    for bad in [json!("51413"), json!(true), json!(null)] {
        let (merged, warnings) = with_file("peer-port", bad.clone())?;
        assert_eq!(merged.get("peer_port"), Some(&json!(51413)));
        assert_eq!(
            warnings,
            [format!(
                "Ignoring wrong-typed value for peer-port in settings.json: {bad}; using default 51413"
            )]
        );
    }
    let (merged, warnings) = with_file("peer-port", json!(70000))?;
    assert_eq!(merged.get("peer_port"), Some(&json!(70000)));
    assert!(warnings.is_empty());
    let (merged, warnings) = with_file("x-unknown", json!("keep"))?;
    assert_eq!(merged.get("x-unknown"), Some(&json!("keep")));
    assert!(warnings.is_empty());
    Ok(())
}

#[test]
fn numeric_and_integral_file_values_still_load() -> TestResult {
    for good in [json!(51413), json!(51413.0)] {
        let merged = settings(&[], Map::from_iter([("peer-port".to_owned(), good)]), &[])?;
        assert_eq!(
            merged.get("peer_port").and_then(Value::as_f64),
            Some(51413.0)
        );
    }
    Ok(())
}
