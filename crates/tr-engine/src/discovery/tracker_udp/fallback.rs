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
        (failure != Some(UdpFailure::Send) && !self.fallback.is_empty()).then(|| {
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
