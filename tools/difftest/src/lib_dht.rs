//! tr_dht bootstrap-file harness shared by the `difftest-lib` driver and the Phase 3 regression tests
//! (tools/difftest/tests/lib_regress.rs): runs the real `tr_dht` against a mock libdht and mock timers and returns
//! the nodes it pinged, in order, as "n=<count> [<ip:port>,...]".

use crate::common::esc;
use libtransmission::ev_loop::evcompat::*;
use libtransmission::net::{tr_port, tr_socket_address};
use libtransmission::peer_mgr::tr_pex;
use libtransmission::shim::milliseconds;
use libtransmission::timer::{Timer, TimerMaker};
use libtransmission::timer_ev::EvTimerMaker;
use libtransmission::tr_dht::{
    tr_dht, tr_dht__API, tr_dht__Mediator, tr_dht__Mediator__virtual, tr_dht__PingAddr,
};
use libtransmission::tr_macros::tr_sha1_digest_t;
use libtransmission::transmission::tr_torrent_id_t;
use std::cell::RefCell;
use std::rc::Rc;

pub struct MockDht {
    pub pinged: Rc<RefCell<Vec<String>>>,
}
impl tr_dht__API for MockDht {
    fn get_nodes(
        &mut self,
        _: &mut [tr_dht_sys::sockaddr_in],
        _: &mut i32,
        _: &mut [tr_dht_sys::sockaddr_in6],
        _: &mut i32,
    ) -> i32 {
        0
    }
    fn nodes(&mut self, _: i32) -> libtransmission::tr_dht::tr_dht__NodeCounts {
        libtransmission::tr_dht::tr_dht__NodeCounts::default()
    }
    unsafe fn periodic(
        &mut self,
        _: *const std::ffi::c_void,
        _: usize,
        _: *const tr_dht_sys::sockaddr,
        _: i32,
        _: *mut i64,
        _: tr_dht_sys::dht_callback_t,
        _: *mut std::ffi::c_void,
    ) -> i32 {
        0
    }
    fn ping_node(&mut self, sa: tr_dht__PingAddr) -> i32 {
        let parsed = if sa.family_matches() {
            // SAFETY: the family stored in the referent matches the variant (checked first), so from_sockaddr reads only the live sockaddr_in or sockaddr_in6 sa refers to.
            unsafe { tr_socket_address::from_sockaddr(sa.as_raw().0 as *const libc::sockaddr) }
        } else {
            None
        };
        if let Some(a) = parsed {
            self.pinged.borrow_mut().push(esc(&a.display_name__2()));
        }
        0
    }
    unsafe fn search(
        &mut self,
        _: *const u8,
        _: i32,
        _: i32,
        _: tr_dht_sys::dht_callback_t,
        _: *mut std::ffi::c_void,
    ) -> i32 {
        0
    }
    // SAFETY: the caller upholds the trait's `# Safety` contract; the mock touches no library state
    unsafe fn init(&mut self, _: i32, _: i32, _: &[u8; 20], _: Option<&[u8; 4]>) -> i32 {
        0
    }
    // SAFETY: the caller upholds the trait's `# Safety` contract; the mock touches no library state
    unsafe fn uninit(&mut self) -> i32 {
        0
    }
}

pub struct MockTimer(pub Box<dyn Timer>);
impl Timer for MockTimer {
    fn stop(&mut self) {
        self.0.stop();
    }
    fn set_callback(&mut self, cb: Box<dyn FnMut() + Send>) {
        self.0.set_callback(cb);
    }
    fn set_repeating(&mut self, r: bool) {
        self.0.set_repeating(r);
    }
    fn set_interval(&mut self, _: milliseconds) {
        self.0.set_interval(milliseconds(5));
    }
    fn start(&mut self) {
        self.0.start();
    }
    fn interval(&self) -> milliseconds {
        self.0.interval()
    }
    fn is_repeating(&self) -> bool {
        self.0.is_repeating()
    }
}

pub struct MockTimerMaker(pub EvTimerMaker);
impl TimerMaker for MockTimerMaker {
    fn create(&self) -> Option<Box<dyn Timer>> {
        self.0
            .create()
            .map(|t| Box::new(MockTimer(t)) as Box<dyn Timer>)
    }
}

pub struct MockMediator {
    base: tr_dht__Mediator,
    pub config_dir: Vec<u8>,
    timers: MockTimerMaker,
    dht: MockDht,
}
impl MockMediator {
    pub fn new(evb: *mut event_base, pinged: Rc<RefCell<Vec<String>>>) -> Self {
        Self {
            base: tr_dht__Mediator::new(),
            config_dir: Vec::new(),
            timers: MockTimerMaker(EvTimerMaker::new(evb)),
            dht: MockDht { pinged },
        }
    }
}
impl tr_dht__Mediator__virtual for MockMediator {
    fn base(&self) -> &tr_dht__Mediator {
        &self.base
    }
    fn base_mut(&mut self) -> &mut tr_dht__Mediator {
        &mut self.base
    }
    fn torrents_allowing_dht(&self) -> Vec<tr_torrent_id_t> {
        Vec::new()
    }
    fn torrent_info_hash(&self, _: tr_torrent_id_t) -> tr_sha1_digest_t {
        Default::default()
    }
    fn config_dir(&self) -> &[u8] {
        &self.config_dir
    }
    fn may_write_config_dir(&self) -> bool {
        false
    }
    fn timer_maker(&self) -> &dyn TimerMaker {
        &self.timers
    }
    fn api(&mut self) -> &mut dyn tr_dht__API {
        &mut self.dht
    }
    fn add_pex(&mut self, _: &tr_sha1_digest_t, _: &[tr_pex]) {}
}

pub fn run(content: &[u8], lineno: usize) -> String {
    let dir = format!("/tmp/u9a-dht-rs-{}-{}", std::process::id(), lineno);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/dht.bootstrap"), content).unwrap();
    let pinged = Rc::new(RefCell::new(Vec::new()));
    // RW-31f S2: a native base of the Rust loop, created and freed here (safe evcompat calls)
    let evb = event_base_new();
    let mut mediator = MockMediator::new(evb, pinged.clone());
    mediator.config_dir = dir.clone().into_bytes();
    let n_lines = content.iter().filter(|&&c| c == b'\n').count() as u64 + 2;
    {
        let _dht = <dyn tr_dht>::create(Box::new(mediator), tr_port::from_host(909), 404, 418);
        // HK-22b: the ping window is wall-clock; a descheduled process (asan.sh under load) can miss it entirely.
        // Same env as the other tests' wait-for deadlines (unset = 1: the GL output is unchanged); read here
        // because this file is #[path]-included in the difftest-lib bin, where tests/test_fixtures.rs does not exist.
        let scale = std::env::var("TR_TEST_DEADLINE_SCALE")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(1)
            .clamp(1, 20);
        let deadline = std::time::Instant::now()
            + std::time::Duration::from_millis((60 + n_lines * 12) * scale);
        while std::time::Instant::now() < deadline {
            // SAFETY: loop-thread contract of event_base_loop (design r4 sec. 2.1): evb was created on this thread above and is run only here; every callback on it (the DHT's timers and its mock mediator's watches, which capture Rc state) was registered on this thread and may run on it; no other thread runs or frees the base.
            unsafe { event_base_loop(evb, (EVLOOP_ONCE | EVLOOP_NONBLOCK) as i32) };
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    // the DHT (and its timers) is dropped above, before the base
    event_base_free(evb);
    let _ = std::fs::remove_dir_all(&dir);
    let p = pinged.borrow();
    let mut ret = format!("n={} [", p.len());
    for s in p.iter() {
        ret += &format!("{s},");
    }
    ret + "]"
}
