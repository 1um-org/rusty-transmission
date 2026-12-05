//! One-shot concurrent fixture RPC calls used by a single transfer poll.
use std::io::{self, Write};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::matrix::Node;
use tokio::task::JoinSet;

use super::{Result, ensure, fail};

#[derive(Serialize, Deserialize)]
pub(super) struct Call {
    pub address: String,
    pub method: String,
    pub params: Value,
    pub legacy: bool,
}

pub(super) async fn run(raw: &str) -> Result<()> {
    let calls: Vec<Call> = serde_json::from_str(raw).map_err(io::Error::other)?;
    ensure(!calls.is_empty(), "rpc batch cannot be empty")?;
    let mut jobs = JoinSet::new();
    for (index, call) in calls.into_iter().enumerate() {
        jobs.spawn(async move {
            let address = call.address.parse().map_err(io::Error::other)?;
            let value = super::rates::fixture_rpc(
                super::rpc::Rpc::new(address, call.legacy),
                &call.method,
                &call.params,
            )
            .await?;
            Ok::<_, crate::HarnessError>((index, value))
        });
    }
    let mut output = Vec::new();
    while let Some(result) = jobs.join_next().await {
        let (index, value) = result.map_err(io::Error::other)??;
        output.push((index, value));
    }
    output.sort_by_key(|(index, _)| *index);
    let values: Vec<_> = output.into_iter().map(|(_, value)| value).collect();
    ensure(!values.is_empty(), "rpc batch returned no results")?;
    writeln!(
        io::stdout(),
        "{}",
        serde_json::to_string(&values).map_err(io::Error::other)?
    )?;
    Ok(())
}

pub(super) fn rpc_nodes(
    fixture: &str,
    subnet: u8,
    nodes: &[Node],
    method: &str,
    params: &Value,
) -> Result<Vec<Value>> {
    let calls: Vec<_> = nodes
        .iter()
        .map(|node| Call {
            address: format!("{}:9091", node.ip(subnet)),
            method: method.to_owned(),
            params: params.clone(),
            legacy: node.reference(),
        })
        .collect();
    execute(fixture, &calls)
}

pub(super) fn execute(fixture: &str, calls: &[Call]) -> Result<Vec<Value>> {
    let raw = serde_json::to_string(calls).map_err(io::Error::other)?;
    let output = Command::new("docker")
        .args([
            "exec",
            fixture,
            "/tmp/tr-harness",
            "swarm",
            "--rpc-batch",
            &raw,
        ])
        .output()?;
    ensure(
        output.status.success(),
        format!("rpc batch: {}", String::from_utf8_lossy(&output.stderr)),
    )?;
    let values: Vec<Value> = serde_json::from_slice(&output.stdout)
        .map_err(|error| fail(format!("invalid rpc batch response: {error}")))?;
    ensure(
        values.len() == calls.len(),
        "rpc batch response count mismatch",
    )?;
    Ok(values)
}
