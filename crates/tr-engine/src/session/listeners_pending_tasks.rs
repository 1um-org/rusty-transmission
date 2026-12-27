//! Spawn, release and join pending handshake tasks.

use super::*;

impl<T: Send + 'static> PendingHandshakes<T> {
    pub(super) fn start(
        &mut self,
        expires: Instant,
        slot: Slot,
        utp: Option<UtpConnectionId>,
        handshake: impl Future<Output = Result<T, (EngineError, Option<HandshakeRetry>)>>
        + Send
        + 'static,
    ) -> Result<bool, EngineError> {
        if self.is_full() || Instant::now() >= expires {
            return Ok(false);
        }
        let mut guard = SlotGuard {
            slot,
            failed: None,
            retry: None,
            close_utp: None,
            tx: self.release_tx.clone(),
        };
        self.tasks
            .spawn(async move {
                let res = match timeout_at(expires, handshake).await {
                    Ok(Ok(val)) => Ok(val),
                    Ok(Err((err, retry))) => {
                        guard.retry = retry;
                        if retry.is_none() {
                            let to = matches!(&err, EngineError::Io(e) if e.kind() == io::ErrorKind::TimedOut);
                            (guard.failed, guard.close_utp) = (Some(to), utp);
                        }
                        Err(err)
                    }
                    Err(e) => {
                        (guard.failed, guard.close_utp) = (Some(true), utp);
                        Err(io::Error::new(io::ErrorKind::TimedOut, e).into())
                    }
                };
                drop(guard);
                res
            })
            .map_err(io::Error::other)?;
        self.count += 1;
        match slot {
            Some((ip, true, _)) => {
                self.inbound += 1;
                *self.per_ip.entry(ip).or_insert(0) += 1;
            }
            Some((ip, false, dial)) => {
                self.outbound += 1;
                *self.per_ip.entry(ip).or_insert(0) += 1;
                if let Some(key) = dial {
                    self.dialing.insert(key);
                }
            }
            None => self.outbound += 1,
        }
        Ok(true)
    }

    pub(crate) fn drain_released(&mut self) {
        while let Ok(rel) = self.release_rx.try_recv() {
            if let Some(id) = rel.close_utp {
                self.closed_utp.push(id);
            }
            if let Some(retry) = rel.retry {
                self.retries.push(retry);
            }
            match rel.slot {
                Some((ip, inbound, dial)) => {
                    let used = if inbound {
                        &mut self.inbound
                    } else {
                        &mut self.outbound
                    };
                    *used = used.saturating_sub(1);
                    if let Some(n) = self.per_ip.get_mut(&ip) {
                        *n = n.saturating_sub(1);
                        if *n == 0 {
                            self.per_ip.remove(&ip);
                        }
                    }
                    if let Some(key) = dial {
                        self.dialing.remove(&key);
                        if let Some(timed_out) = rel.failed {
                            self.failed.push((key, timed_out));
                        }
                    }
                }
                None => self.outbound = self.outbound.saturating_sub(1),
            }
        }
    }

    pub async fn join_next(&mut self) -> Option<Result<Result<T, EngineError>, JoinError>> {
        let result = self.tasks.join_next().await?;
        self.count = self.count.saturating_sub(1);
        self.drain_released();
        Some(result)
    }

    pub async fn shutdown(&mut self) {
        self.tasks.shutdown().await;
        (self.count, self.inbound, self.outbound) = (0, 0, 0);
        self.drain_released();
        self.per_ip.clear();
        self.dialing.clear();
        self.utp_dial_started.clear();
        self.utp_staggered_tcp.clear();
        self.failed.clear();
        self.retries.clear();
        self.closed_utp.clear();
    }
}
