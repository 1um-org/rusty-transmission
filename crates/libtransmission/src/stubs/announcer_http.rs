// FORWARD-STUB (D-022): libtransmission/announcer-http.cc (its declarations in announcer.h and announcer-common.h are re-exported by the translation); replaced by the translation in wave 5 (5a)
// [deviation: announcer.502]
use crate::announce_list::*;
use crate::announcer::*;
use crate::announcer_common::*;
use crate::net::*;
use crate::session::*;

pub fn tr_tracker_http_announce(
    _session: *const tr_session,
    _req: &tr_announce_request,
    _on_response: tr_announce_response_func,
) {
    unimplemented!("forward stub: tr_tracker_http_announce")
}

pub fn tr_tracker_http_scrape(
    _session: *const tr_session,
    _req: &tr_scrape_request,
    _on_response: tr_scrape_response_func,
) {
    unimplemented!("forward stub: tr_tracker_http_scrape")
}

pub fn tr_announcerParseHttpAnnounceResponse(
    _response: &mut tr_announce_response,
    _benc: &[u8],
    _log_name: &[u8],
) {
    unimplemented!("forward stub: tr_announcerParseHttpAnnounceResponse")
}

pub fn tr_announcerParseHttpScrapeResponse(
    _response: &mut tr_scrape_response,
    _benc: &[u8],
    _log_name: &[u8],
) {
    unimplemented!("forward stub: tr_announcerParseHttpScrapeResponse")
}
