//! Small, ordered worker pool for independent RPC groups.
//! Two workers cap live resources at two networks and four containers.

use std::net::SocketAddr;
use std::sync::mpsc;
use std::thread;

use tr_engine::EnvMode;

use crate::HarnessError;

use super::http_client::Client;
use super::live::{Container, Sandbox};
use super::{Case, Profile, error};
use crate::oracle::Target;

pub(super) fn run<T, F>(len: usize, work: F) -> Result<Vec<T>, HarnessError>
where
    T: Send,
    F: Fn(usize) -> Result<T, HarnessError> + Sync,
{
    if len == 0 {
        return Ok(Vec::new());
    }
    let workers = len.min(2);
    let (sender, receiver) = mpsc::channel();
    thread::scope(|scope| {
        for worker in 0..workers {
            let sender = sender.clone();
            let work = &work;
            scope.spawn(move || {
                for index in (worker..len).step_by(workers) {
                    if sender.send((index, work(index))).is_err() {
                        return;
                    }
                }
            });
        }
        drop(sender);
        let mut results = Vec::with_capacity(len);
        for _ in 0..len {
            let result = receiver
                .recv()
                .map_err(|_| crate::HarnessError::Argument("RPC worker stopped".into()))?;
            results.push(result);
        }
        results.sort_by_key(|(index, _)| *index);
        results.into_iter().map(|(_, result)| result).collect()
    })
}

pub(super) fn execute_group<'a>(
    group: &'a [Case],
    idx: usize,
    profile: Profile,
    reference: (Target, &str),
    product: (Target, &str),
    env: &EnvMode,
) -> Result<Vec<(&'a Case, serde_json::Value, serde_json::Value)>, HarnessError> {
    let name = group.first().map_or("", |c| c.group.as_str());
    let sandbox = Sandbox::create(profile, idx)?;
    let left = Container::launch(&sandbox, "ref", idx, reference, profile, env)?;
    let right = Container::launch(&sandbox, "prod", idx, product, profile, env)?;
    let endpoints = (left.endpoint()?, right.endpoint()?);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime
        .block_on(compare_group(group, profile, endpoints))
        .map_err(|failure| error(format!("{profile:?}/{name}: {failure}")))
}

async fn compare_group(
    group: &[Case],
    profile: Profile,
    endpoints: (SocketAddr, SocketAddr),
) -> Result<Vec<(&Case, serde_json::Value, serde_json::Value)>, HarnessError> {
    let (mut left, mut right) = (Client::new(endpoints.0), Client::new(endpoints.1));
    tokio::try_join!(left.ready(), right.ready())?;
    let mut delta = Vec::new();
    for case in group {
        if case
            .profile
            .is_some_and(|case_profile| case_profile != profile)
        {
            continue;
        }
        let (method, path, pad_header, bytes) = case.wire_request()?;
        let extra = pad_header.as_deref().map(|value| ("x-pad", value));
        let (reference, product) = tokio::try_join!(
            left.request(&method, path, bytes.clone(), extra, case.timeout_ms),
            right.request(
                &method,
                path,
                bytes,
                extra,
                product_timeout_ms(case.timeout_ms),
            )
        )
        .map_err(|failure| error(format!("{}/{}: {failure}", case.group, case.id)))?;
        delta.push((case, reference, product));
        if case.settle.unwrap_or(false) {
            tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
        }
    }
    Ok(delta)
}

const MIN_PRODUCT_TIMEOUT_MS: u64 = 5_000;

/// Short corpus timeouts bound upstream reference hangs; keep at least 5s on
/// the product side so parallel amd64 emulation jitter does not turn a slow
/// fresh-TCP reply into a spurious timeout while genuine hangs still fail.
fn product_timeout_ms(timeout_ms: Option<u64>) -> Option<u64> {
    timeout_ms.map(|ms| ms.max(MIN_PRODUCT_TIMEOUT_MS))
}

#[cfg(test)]
mod tests {
    use super::product_timeout_ms;

    #[test]
    fn product_timeout_floors_short_corpus_timeouts_without_affecting_default() {
        assert_eq!(product_timeout_ms(Some(1_000)), Some(5_000));
        assert_eq!(product_timeout_ms(Some(8_000)), Some(8_000));
        assert_eq!(product_timeout_ms(None), None);
    }
}
