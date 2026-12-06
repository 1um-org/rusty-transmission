//! Bounded parallel operations for independent daemon containers.
use std::path::Path;
use std::thread;

use serde_json::Value;

use super::matrix::Node;
use super::runtime::Swarm;
use super::{Data, Result, fail};

pub(super) type Stage = (Node, Value, bool, Option<String>);

pub(super) fn stage_all(swarm: &Swarm<'_, '_>, stages: Vec<Stage>, data: &Data) -> Result<()> {
    thread::scope(|scope| {
        let handles: Vec<_> = stages
            .into_iter()
            .map(|(node, settings, seed, bootstrap)| {
                scope.spawn(move || {
                    swarm.stage(node, settings, seed.then_some(data), bootstrap.as_deref())
                })
            })
            .collect();
        for handle in handles {
            handle
                .join()
                .map_err(|_| fail("swarm staging worker panicked"))??;
        }
        Ok(())
    })
}

pub(super) fn start_all(swarm: &Swarm<'_, '_>, nodes: &[Node]) -> Result<()> {
    thread::scope(|scope| {
        let handles: Vec<_> = nodes
            .iter()
            .copied()
            .map(|node| scope.spawn(move || swarm.start(node)))
            .collect();
        for handle in handles {
            handle
                .join()
                .map_err(|_| fail("swarm start worker panicked"))??;
        }
        Ok(())
    })
}

pub(super) fn stop_all(swarm: &Swarm<'_, '_>, nodes: &[Node]) -> Result<()> {
    thread::scope(|scope| {
        let handles: Vec<_> = nodes
            .iter()
            .copied()
            .map(|node| scope.spawn(move || swarm.stop(node)))
            .collect();
        for handle in handles {
            handle
                .join()
                .map_err(|_| fail("swarm stop worker panicked"))??;
        }
        Ok(())
    })
}

pub(super) fn verify_all(
    swarm: &Swarm<'_, '_>,
    nodes: &[Node],
    work: &Path,
    remote: &str,
    data: &Data,
) -> Result<()> {
    if nodes.is_empty() {
        return Ok(());
    }
    thread::scope(|scope| {
        let handles: Vec<_> = nodes
            .iter()
            .copied()
            .map(|node| {
                scope.spawn(move || super::transfer::verify_files(swarm, node, work, remote, data))
            })
            .collect();
        for handle in handles {
            handle
                .join()
                .map_err(|_| fail("swarm verify worker panicked"))??;
        }
        Ok(())
    })
}
