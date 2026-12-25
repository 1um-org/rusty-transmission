use std::net::SocketAddr;

use super::{Pending, TrackerRequest, UdpFailure, UdpTracker};

impl UdpTracker {
    pub(crate) fn arm_fallback(
        &mut self,
        destination: SocketAddr,
        request: TrackerRequest,
        fallback: Vec<SocketAddr>,
    ) {
        self.start_fallback = (!fallback.is_empty()).then_some((destination, request, fallback));
    }

    pub(super) fn take_fallback(
        &mut self,
        destination: SocketAddr,
        request: &TrackerRequest,
    ) -> (TrackerRequest, Vec<SocketAddr>) {
        self.start_fallback
            .take()
            .filter(|(target, _, _)| *target == destination)
            .map_or_else(
                || (request.clone(), Vec::new()),
                |(_, request, addresses)| (request, addresses),
            )
    }
}

impl Pending {
    pub(super) fn fallback_after(
        &mut self,
        failure: Option<UdpFailure>,
    ) -> Option<(TrackerRequest, Vec<SocketAddr>)> {
        (failure.is_some_and(|failure| failure != UdpFailure::Send) && !self.fallback.is_empty())
            .then(|| {
                (
                    self.fallback_request.clone(),
                    std::mem::take(&mut self.fallback),
                )
            })
    }

    pub(super) fn fallback_timeout(&self) -> Option<(TrackerRequest, Vec<SocketAddr>)> {
        (!self.fallback.is_empty()).then(|| (self.fallback_request.clone(), self.fallback.clone()))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    fn pending() -> Pending {
        let request = TrackerRequest::Scrape(Vec::new());
        Pending {
            destination: SocketAddr::from(([192, 0, 2, 1], 80)),
            request: request.clone(),
            fallback_request: request,
            connect_transaction: None,
            retransmit_at: None,
            deadline: Instant::now(),
            fallback: vec![SocketAddr::from(([198, 51, 100, 2], 80))],
        }
    }

    #[test]
    fn success_and_local_send_do_not_retry() {
        let mut pending = pending();
        assert!(pending.fallback_after(None).is_none());
        assert!(pending.fallback_after(Some(UdpFailure::Send)).is_none());
        assert_eq!(pending.fallback.len(), 1);
    }

    #[test]
    fn remote_failure_returns_the_next_address_once() -> Result<(), String> {
        let mut pending = pending();
        let (_, addresses) = pending
            .fallback_after(Some(UdpFailure::Timeout))
            .ok_or_else(|| "timeout should advance to the next address".to_owned())?;
        assert_eq!(addresses, [SocketAddr::from(([198, 51, 100, 2], 80))]);
        assert!(pending.fallback.is_empty());
        assert!(pending.fallback_after(Some(UdpFailure::Timeout)).is_none());
        Ok(())
    }
}
