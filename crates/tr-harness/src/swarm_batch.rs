//! One-shot concurrent fixture RPC calls used by a single transfer poll.
use std::io::{self, Write};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::matrix::Node;
use std::future::{Future, poll_fn};
use std::task::Poll;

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
    let count = calls.len();
    let mut jobs: Vec<_> = calls
        .into_iter()
        .enumerate()
        .map(|(index, call)| {
            Some(Box::pin(async move {
                let address = call.address.parse().map_err(io::Error::other)?;
                let value = super::rates::fixture_rpc(
                    super::rpc::Rpc::new(address, call.legacy),
                    &call.method,
                    &call.params,
                )
                .await?;
                Ok::<_, crate::HarnessError>((index, value))
            }))
        })
        .collect();
    let mut output: Vec<Option<Result<(usize, Value)>>> = (0..count).map(|_| None).collect();
    poll_fn(|cx| {
        let mut pending = false;
        for (job, result) in jobs.iter_mut().zip(output.iter_mut()) {
            let polled = job.as_mut().map(|future| future.as_mut().poll(cx));
            match polled {
                Some(Poll::Ready(value)) => {
                    *result = Some(value);
                    *job = None;
                }
                Some(Poll::Pending) => pending = true,
                None => {}
            }
        }
        if pending {
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    })
    .await;
    let mut values = Vec::with_capacity(count);
    for result in output {
        let (_, value) = result.ok_or_else(|| fail("rpc batch omitted a response"))??;
        values.push(value);
    }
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
