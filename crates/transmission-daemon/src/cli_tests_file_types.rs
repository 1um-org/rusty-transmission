use std::sync::mpsc::{Sender, channel};

use serde_json::{Map, Value, json};

use super::{TestResult, settings};
use crate::cli::CliError;

struct WarnProbe(Sender<String>);

impl log::Log for WarnProbe {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        if record.level() == log::Level::Warn {
            let _ = self.0.send(record.args().to_string());
        }
    }
    fn flush(&self) {}
}

fn with_file(key: &str, value: Value) -> Result<Map<String, Value>, CliError> {
    settings(&[], Map::from_iter([(key.to_owned(), value)]), &[])
}

#[test]
fn wrong_typed_file_value_warns_and_defaults() -> TestResult {
    let (sender, warnings) = channel();
    log::set_logger(Box::leak(Box::new(WarnProbe(sender)))).map_err(|error| error.to_string())?;
    log::set_max_level(log::LevelFilter::Warn);
    for bad in [json!("51413"), json!(true), json!(null)] {
        assert_eq!(
            with_file("peer-port", bad)?.get("peer_port"),
            Some(&json!(51413))
        );
        assert!(warnings.try_iter().any(|line| line.contains("peer_port")));
    }
    assert_eq!(
        with_file("peer-port", json!(70000))?.get("peer_port"),
        Some(&json!(70000))
    );
    assert_eq!(
        with_file("x-unknown", json!("keep"))?.get("x-unknown"),
        Some(&json!("keep"))
    );
    Ok(())
}

#[test]
fn numeric_and_integral_file_values_still_load() -> TestResult {
    for good in [json!(51413), json!(51413.0)] {
        let merged = with_file("peer-port", good)?;
        assert_eq!(
            merged.get("peer_port").and_then(Value::as_f64),
            Some(51413.0)
        );
    }
    Ok(())
}
