//! tr_dht bootstrap-file harness shared by the `difftest-lib` driver and the Phase 3 regression tests
//! (tools/difftest/tests/lib_regress.rs): runs the real `tr_dht` against a mock libdht and mock timers and returns
//! the nodes it pinged, in order, as "n=<count> [<ip:port>,...]".

use libtransmission::net::{tr_port, tr_socket_address};
use libtransmission::peer_mgr::tr_pex;
use libtransmission::shim::milliseconds;
use libtransmission::timer::{Timer, TimerMaker};
use libtransmission::timer_ev::EvTimerMaker;
use libtransmission::tr_dht::{tr_dht, tr_dht__API, tr_dht__Mediator, tr_dht__Mediator__virtual};
use libtransmission::tr_macros::tr_sha1_digest_t;
use libtransmission::transmission::tr_torrent_id_t;
use std::cell::RefCell;
use std::rc::Rc;
use tr_libevent_sys::*;

pub struct MockDht {
    pub pinged: Rc<RefCell<Vec<String>>>,
}
impl tr_dht__API for MockDht {
    unsafe fn get_nodes(
        &mut self,
        _: *mut tr_dht_sys::sockaddr_in,
        _: *mut i32,
        _: *mut tr_dht_sys::sockaddr_in6,
        _: *mut i32,
    ) -> i32 {
        0
    }
    unsafe fn nodes(
        &mut self,
        _: i32,
        good: *mut i32,
        dubious: *mut i32,
        cached: *mut i32,
        incoming: *mut i32,
    ) -> i32 {
        // SAFETY: the DHT passes null or valid out pointers.
        unsafe {
            for p in [good, dubious, cached, incoming] {
                if !p.is_null() {
                    *p = 0;
                }
            }
        }
        0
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
    unsafe fn ping_node(&mut self, sa: *const tr_dht_sys::sockaddr, _: i32) -> i32 {
        // SAFETY: sa is the address passed by the DHT.
        if let Some(a) = unsafe { tr_socket_address::from_sockaddr(sa as *const libc::sockaddr) } {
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
    unsafe fn init(&mut self, _: i32, _: i32, _: *const u8, _: *const u8) -> i32 {
        0
    }
    unsafe fn uninit(&mut self) -> i32 {
        0
    }
}

pub struct MockTimer(pub Option<Box<dyn Timer>>);
impl Timer for MockTimer {
    fn stop(&mut self) {
        self.0.as_mut().unwrap().stop();
    }
    fn set_callback(&mut self, cb: Box<dyn FnMut()>) {
        self.0.as_mut().unwrap().set_callback(cb);
    }
    fn set_repeating(&mut self, r: bool) {
        self.0.as_mut().unwrap().set_repeating(r);
    }
    fn set_interval(&mut self, _: milliseconds) {
        self.0.as_mut().unwrap().set_interval(milliseconds(5));
    }
    fn start(&mut self) {
        self.0.as_mut().unwrap().start();
    }
    fn interval(&self) -> milliseconds {
        self.0.as_ref().unwrap().interval()
    }
    fn is_repeating(&self) -> bool {
        self.0.as_ref().unwrap().is_repeating()
    }
}

pub struct MockTimerMaker(pub EvTimerMaker);
impl TimerMaker for MockTimerMaker {
    fn create(&mut self) -> Option<Box<dyn Timer>> {
        Some(Box::new(MockTimer(self.0.create())))
    }
}

pub struct MockMediator {
    base: tr_dht__Mediator,
    pub config_dir: Vec<u8>,
    timers: MockTimerMaker,
    dht: MockDht,
}
impl MockMediator {
    pub fn new(evb: *mut tr_libevent_sys::event_base, pinged: Rc<RefCell<Vec<String>>>) -> Self {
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
    fn timer_maker(&mut self) -> &mut dyn TimerMaker {
        &mut self.timers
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
    // SAFETY: plain libevent calls on a base created and freed here.
    let evb = unsafe { event_base_new() };
    let mut mediator = MockMediator::new(evb, pinged.clone());
    mediator.config_dir = dir.clone().into_bytes();
    let n_lines = content.iter().filter(|&&c| c == b'\n').count() as u64 + 2;
    {
        let _dht = <dyn tr_dht>::create(Box::new(mediator), tr_port::from_host(909), 404, 418);
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_millis(60 + n_lines * 12);
        while std::time::Instant::now() < deadline {
            // SAFETY: evb is live.
            unsafe { event_base_loop(evb, (EVLOOP_ONCE | EVLOOP_NONBLOCK) as i32) };
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    // SAFETY: evb is live and no timer outlives it.
    unsafe { event_base_free(evb) };
    let _ = std::fs::remove_dir_all(&dir);
    let p = pinged.borrow();
    let mut ret = format!("n={} [", p.len());
    for s in p.iter() {
        ret += &format!("{s},");
    }
    ret + "]"
}

fn esc(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b {
        if c == b'\\' {
            s.push_str("\\\\");
        } else if (0x20..0x7f).contains(&c) {
            s.push(c as char);
        } else {
            s.push_str(&format!("\\x{c:02x}"));
        }
    }
    s
}
