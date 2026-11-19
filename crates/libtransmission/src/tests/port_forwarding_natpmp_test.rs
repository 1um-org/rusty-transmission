// UNS-26: mock-gateway test of the NAT-PMP state machine (UDP responder on 127.0.0.1:5351).
// Recorded against the libnatpmp FFI build before the safe port and run unchanged after it.
use crate::log::*;
use crate::net::*;
use crate::port_forwarding_natpmp::*;
use crate::transmission::*;
use crate::utils::*;
use std::net::{Ipv4Addr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A reply script: gets the request bytes and the 1-based request count, returns the datagrams to send back.
type Script = Box<dyn FnMut(&[u8], usize) -> Vec<Vec<u8>> + Send>;

/// BUG-69: binds the fixed NAT-PMP gateway port. Every user in this file holds `SERIAL`; the short retry covers a
/// socket another test's thread is still closing, so a full parallel lib run no longer fails with AddrInUse.
fn bind_gateway() -> UdpSocket {
    let mut last = None;
    for _ in 0..100 {
        match UdpSocket::bind((Ipv4Addr::LOCALHOST, 5351)) {
            Ok(s) => return s,
            Err(e) => {
                last = Some(e);
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
    panic!("bind 127.0.0.1:5351: {:?}", last);
}

struct Mock {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Mock {
    fn start(mut script: Script) -> Self {
        let sock = bind_gateway();
        sock.set_read_timeout(Some(Duration::from_millis(10))).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        let thread = std::thread::spawn(move || {
            let mut n = 0usize;
            let mut buf = [0u8; 64];
            while !stop2.load(Ordering::Relaxed) {
                if let Ok((len, from)) = sock.recv_from(&mut buf) {
                    n += 1;
                    // A real gateway never answers within the microseconds between the library's send and its read.
                    std::thread::sleep(Duration::from_millis(30));
                    for reply in script(&buf[..len], n) {
                        let _ = sock.send_to(&reply, from);
                    }
                }
            }
        });
        Self { stop, thread: Some(thread) }
    }
}

impl Drop for Mock {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn pub_reply(code: u16, ip: [u8; 4]) -> Vec<u8> {
    let mut v = vec![0, 128];
    v.extend_from_slice(&code.to_be_bytes());
    v.extend_from_slice(&1234u32.to_be_bytes());
    v.extend_from_slice(&ip);
    v
}

fn map_reply(code: u16, opcode: u8, private: u16, public: u16, lifetime: u32) -> Vec<u8> {
    let mut v = vec![0, opcode];
    v.extend_from_slice(&code.to_be_bytes());
    v.extend_from_slice(&1234u32.to_be_bytes());
    v.extend_from_slice(&private.to_be_bytes());
    v.extend_from_slice(&public.to_be_bytes());
    v.extend_from_slice(&lifetime.to_be_bytes());
    v
}

fn req_port(req: &[u8]) -> u16 {
    u16::from_be_bytes([req[4], req[5]])
}

fn req_lifetime(req: &[u8]) -> u32 {
    u32::from_be_bytes([req[8], req[9], req[10], req[11]])
}

fn drain_log(out: &mut Vec<String>) -> bool {
    let mut saw_failure = false;
    for m in &tr_logGetQueue_vec() {
        if String::from_utf8_lossy(m.file).contains("port_forwarding_natpmp") {
            let mut text = String::from_utf8_lossy(&m.message).into_owned();
            // errno is whatever an earlier non-blocking recv left behind (the library never resets it): only a refused
            // connection (-7) sets it for the failing call itself, so mask the rest.
            if let Some(i) = text.find("errno is ") {
                if !text.contains("Natpmp returned -7 ") {
                    text.truncate(i + "errno is ".len());
                    text.push_str("<leftover>");
                }
            }
            saw_failure |= text.contains("failed");
            out.push(format!("log: {}", text));
        }
    }
    saw_failure
}

fn record(out: &mut Vec<String>, natpmp: &tr_natpmp, r: &tr_natpmp__PulseResult) {
    out.push(format!(
        "pulse: state={} local={} advertised={} renew_in={}",
        r.state.0,
        r.local_port.host(),
        r.advertised_port.host(),
        // tr_time() is a process-wide clock other tests may advance: report the renewal as an offset, 0 when none is set
        if natpmp.renewTime() == 0 { 0 } else { natpmp.renewTime() - tr_time() }
    ));
}

/// Pulses until the library settles (mapped, unmapped or error) or logs a failure; one record per scenario step.
fn pump(natpmp: &mut tr_natpmp, port: u16, enabled: bool, out: &mut Vec<String>) {
    out.push(format!("step: pulse(port={}, enabled={})", port, enabled));
    let mut last = natpmp.pulse(tr_port::from_host(port), enabled);
    for _ in 0..600 {
        let failed = drain_log(out);
        if failed || last.state == TR_PORT_MAPPED || last.state == TR_PORT_UNMAPPED || last.state == TR_PORT_ERROR {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
        natpmp.reset_command_wait();
        last = natpmp.pulse(tr_port::from_host(port), enabled);
    }
    drain_log(out);
    record(out, natpmp, &last);
}

fn new_natpmp() -> tr_natpmp {
    let mut n = tr_natpmp::new();
    n.set_forced_gateway(Ipv4Addr::LOCALHOST);
    n
}

fn scenario<F: FnMut(&mut Vec<String>)>(out: &mut Vec<String>, name: &str, mut f: F) {
    out.push(format!("== {}", name));
    // [BUG-78] tr_time() is a process-wide cached clock that any running session's timer advances, and `renew_in` is read against
    // it. Run the scenario again (fresh mock and tr_natpmp each time) until the clock did not tick during it; the scenarios keep no
    // state outside their own closure, and the tick is at most once per second.
    let start = out.len();
    for _ in 0..200 {
        out.truncate(start);
        let before = tr_time();
        f(out);
        if tr_time() == before {
            return;
        }
    }
    panic!("the cached clock ticked during every one of 200 runs of scenario {name}");
}

fn transcript() -> String {
    let mut out = Vec::new();

    scenario(&mut out, "map then unmap", |out| {
        let _mock = Mock::start(Box::new(|req, _| match req.len() {
            2 => vec![pub_reply(0, [203, 0, 113, 7])],
            12 => vec![map_reply(0, 128 + req[1], req_port(req), 40000, req_lifetime(req))],
            _ => vec![],
        }));
        let mut n = new_natpmp();
        pump(&mut n, 51413, true, out);
        pump(&mut n, 51413, true, out);
        pump(&mut n, 51413, false, out);
    });

    scenario(&mut out, "public address refused with network failure", |out| {
        let _mock = Mock::start(Box::new(|_, _| vec![pub_reply(3, [0; 4])]));
        let mut n = new_natpmp();
        pump(&mut n, 51413, true, out);
    });

    scenario(&mut out, "reply for another private port is ignored", |out| {
        let _mock = Mock::start(Box::new(|req, _| match req.len() {
            2 => vec![pub_reply(0, [198, 51, 100, 2])],
            12 => vec![
                map_reply(0, 128 + req[1], req_port(req).wrapping_add(1), 1, 60),
                map_reply(0, 128 + req[1], req_port(req), 51413, 600),
            ],
            _ => vec![],
        }));
        let mut n = new_natpmp();
        pump(&mut n, 51413, true, out);
    });

    scenario(&mut out, "reply of another type is ignored", |out| {
        let _mock = Mock::start(Box::new(|req, _| match req.len() {
            2 => vec![map_reply(0, 130, 0, 9, 9), pub_reply(0, [192, 0, 2, 55])],
            12 => vec![map_reply(0, 128 + req[1], req_port(req), req_port(req), 7200)],
            _ => vec![],
        }));
        let mut n = new_natpmp();
        pump(&mut n, 6881, true, out);
    });

    scenario(&mut out, "first request is lost and retried", |out| {
        let _mock = Mock::start(Box::new(|req, n| match (req.len(), n) {
            (2, 1) => vec![],
            (2, _) => vec![pub_reply(0, [203, 0, 113, 99])],
            (12, _) => vec![map_reply(0, 128 + req[1], req_port(req), req_port(req), 3600)],
            _ => vec![],
        }));
        let mut n = new_natpmp();
        pump(&mut n, 51413, true, out);
    });

    scenario(&mut out, "unsupported version", |out| {
        let _mock = Mock::start(Box::new(|_, _| {
            let mut r = pub_reply(0, [1, 2, 3, 4]);
            r[0] = 1;
            vec![r]
        }));
        let mut n = new_natpmp();
        pump(&mut n, 51413, true, out);
    });

    scenario(&mut out, "no gateway support (connection refused)", |out| {
        let mut n = new_natpmp();
        pump(&mut n, 51413, true, out);
    });

    scenario(&mut out, "mapping refused with out of resources", |out| {
        let _mock = Mock::start(Box::new(|req, _| match req.len() {
            2 => vec![pub_reply(0, [203, 0, 113, 1])],
            12 => vec![map_reply(4, 128 + req[1], 0, 0, 0)],
            _ => vec![],
        }));
        let mut n = new_natpmp();
        pump(&mut n, 51413, true, out);
    });

    out.join("\n") + "\n"
}

static SERIAL: Mutex<()> = Mutex::new(());

#[test]
fn natpmp_mock_gateway_transcript() {
    let _g = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] log level/queue are process-global
    let old_level = tr_logGetLevel();
    tr_logSetLevel(TR_LOG_DEBUG);
    tr_logSetQueueEnabled(true);
    let _ = tr_logGetQueue_vec();
    let got = transcript();
    tr_logSetQueueEnabled(false);
    tr_logSetLevel(old_level);
    println!("----- transcript -----\n{}----- end -----", got);
    assert_eq!(got, EXPECTED);
}

const EXPECTED: &str = r#"== map then unmap
step: pulse(port=51413, enabled=true)
log: initnatpmp succeeded (0)
log: sendpublicaddressrequest succeeded (2)
log: readnatpmpresponseorretry succeeded (0)
log: Found public address '203.0.113.7'
log: sendnewportmappingrequest succeeded (12)
log: readnatpmpresponseorretry succeeded (0)
log: Port 51413 forwarded successfully
pulse: state=4 local=51413 advertised=40000 renew_in=1800
step: pulse(port=51413, enabled=true)
pulse: state=4 local=51413 advertised=40000 renew_in=1800
step: pulse(port=51413, enabled=false)
log: sendnewportmappingrequest succeeded (12)
log: readnatpmpresponseorretry succeeded (0)
log: Port 51413 is no longer forwarded
pulse: state=1 local=0 advertised=0 renew_in=1800
== public address refused with network failure
step: pulse(port=51413, enabled=true)
log: initnatpmp succeeded (0)
log: sendpublicaddressrequest succeeded (2)
log: readnatpmpresponseorretry failed. Natpmp returned -52 (network failure); errno is <leftover>
log: sendnewportmappingrequest succeeded (12)
pulse: state=3 local=0 advertised=0 renew_in=0
== reply for another private port is ignored
step: pulse(port=51413, enabled=true)
log: initnatpmp succeeded (0)
log: sendpublicaddressrequest succeeded (2)
log: readnatpmpresponseorretry succeeded (0)
log: Found public address '198.51.100.2'
log: sendnewportmappingrequest succeeded (12)
log: readnatpmpresponseorretry succeeded (0)
log: Port 51413 forwarded successfully
pulse: state=4 local=51413 advertised=51413 renew_in=300
== reply of another type is ignored
step: pulse(port=6881, enabled=true)
log: initnatpmp succeeded (0)
log: sendpublicaddressrequest succeeded (2)
log: readnatpmpresponseorretry succeeded (0)
log: Found public address '192.0.2.55'
log: sendnewportmappingrequest succeeded (12)
log: readnatpmpresponseorretry succeeded (0)
log: Port 6881 forwarded successfully
pulse: state=4 local=6881 advertised=6881 renew_in=3600
== first request is lost and retried
step: pulse(port=51413, enabled=true)
log: initnatpmp succeeded (0)
log: sendpublicaddressrequest succeeded (2)
log: readnatpmpresponseorretry succeeded (0)
log: Found public address '203.0.113.99'
log: sendnewportmappingrequest succeeded (12)
log: readnatpmpresponseorretry succeeded (0)
log: Port 51413 forwarded successfully
pulse: state=4 local=51413 advertised=51413 renew_in=1800
== unsupported version
step: pulse(port=51413, enabled=true)
log: initnatpmp succeeded (0)
log: sendpublicaddressrequest succeeded (2)
log: readnatpmpresponseorretry failed. Natpmp returned -14 (unsupported nat-pmp version error from server); errno is <leftover>
log: sendnewportmappingrequest succeeded (12)
pulse: state=3 local=0 advertised=0 renew_in=0
== no gateway support (connection refused)
step: pulse(port=51413, enabled=true)
log: initnatpmp succeeded (0)
log: sendpublicaddressrequest succeeded (2)
log: readnatpmpresponseorretry failed. Natpmp returned -7 (the gateway does not support nat-pmp); errno is 111 (Connection refused)
log: sendnewportmappingrequest succeeded (12)
log: readnatpmpresponseorretry failed. Natpmp returned -7 (the gateway does not support nat-pmp); errno is 111 (Connection refused)
pulse: state=0 local=0 advertised=0 renew_in=0
== mapping refused with out of resources
step: pulse(port=51413, enabled=true)
log: initnatpmp succeeded (0)
log: sendpublicaddressrequest succeeded (2)
log: readnatpmpresponseorretry succeeded (0)
log: Found public address '203.0.113.1'
log: sendnewportmappingrequest succeeded (12)
log: readnatpmpresponseorretry failed. Natpmp returned -53 (nat-pmp server out of resources); errno is <leftover>
pulse: state=0 local=0 advertised=0 renew_in=0
"#;

// ---- oracle: the safe client against the vendored libnatpmp (tr-libnatpmp-sys), same datagrams in, same codes out ----

/// The raw libnatpmp, behind one small safe surface.
struct Oracle(tr_libnatpmp_sys::natpmp_t);

impl Oracle {
    fn new(gateway: Ipv4Addr) -> Self {
        // SAFETY: natpmp_t is a plain C struct; initnatpmp overwrites it completely.
        let mut raw: tr_libnatpmp_sys::natpmp_t = unsafe { std::mem::zeroed() };
        // SAFETY: raw is a live natpmp_t; a forced gateway skips the route lookup.
        let rc = unsafe { tr_libnatpmp_sys::initnatpmp(&mut raw, 1, u32::from_ne_bytes(gateway.octets())) };
        assert_eq!(rc, 0);
        Self(raw)
    }

    fn send_public(&mut self) -> i32 {
        // SAFETY: self.0 was set up by initnatpmp.
        unsafe { tr_libnatpmp_sys::sendpublicaddressrequest(&mut self.0) }
    }

    fn send_map(&mut self, protocol: i32, private: u16, public: u16, lifetime: u32) -> i32 {
        // SAFETY: self.0 was set up by initnatpmp.
        unsafe { tr_libnatpmp_sys::sendnewportmappingrequest(&mut self.0, protocol, private, public, lifetime) }
    }

    fn read(&mut self) -> (i32, u16, [u8; 4], u16, u16, u32) {
        // SAFETY: natpmpresp_t is a plain C struct, zeroed before the call fills it.
        let mut r: tr_libnatpmp_sys::natpmpresp_t = unsafe { std::mem::zeroed() };
        // SAFETY: self.0 was set up by initnatpmp and r is a live local.
        let rc = unsafe { tr_libnatpmp_sys::readnatpmpresponseorretry(&mut self.0, &mut r) };
        if rc != 0 {
            return (rc, 0, [0; 4], 0, 0, 0);
        }
        // SAFETY: r was filled by a successful read; the union arm is chosen by r.type.
        unsafe {
            if r.type_ == 0 {
                (rc, r.type_, r.pnu.publicaddress.addr.s_addr.to_ne_bytes(), 0, 0, 0)
            } else {
                (rc, r.type_, [0; 4], r.pnu.newportmapping.privateport, r.pnu.newportmapping.mappedpublicport, r.pnu.newportmapping.lifetime)
            }
        }
    }
}

impl Drop for Oracle {
    fn drop(&mut self) {
        // SAFETY: self.0 was set up by initnatpmp and is closed once, here.
        unsafe { tr_libnatpmp_sys::closenatpmp(&mut self.0) };
    }
}

#[test]
fn natpmp_error_strings_match_libnatpmp() {
    for code in -200..=10 {
        // SAFETY: strnatpmperr returns a static NUL-terminated string.
        let want = unsafe { std::ffi::CStr::from_ptr(tr_libnatpmp_sys::strnatpmperr(code)) }.to_str().unwrap();
        assert_eq!(strnatpmperr(code), want, "code {}", code);
    }
}

/// Runs one request/reply exchange through the safe client and the oracle: (request bytes, read result) of each.
fn exchange(public: bool, protocol: i32, ports: (u16, u16), lifetime: u32, reply: &[u8]) -> [(Vec<u8>, String); 2] {
    let mut results = Vec::new();
    for use_oracle in [false, true] {
        let gateway = bind_gateway();
        gateway.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let mut safe = natpmp_client::new();
        let mut oracle = None;
        let sent = if use_oracle {
            let mut o = Oracle::new(Ipv4Addr::LOCALHOST);
            let rc = if public { o.send_public() } else { o.send_map(protocol, ports.0, ports.1, lifetime) };
            oracle = Some(o);
            rc
        } else {
            assert_eq!(safe.init(Some(Ipv4Addr::LOCALHOST)), 0);
            if public { safe.send_public_address_request() } else { safe.send_new_port_mapping_request(protocol, ports.0, ports.1, lifetime) }
        };
        if sent < 0 {
            results.push((Vec::new(), format!("send {}", sent)));
            continue;
        }
        let mut buf = [0u8; 64];
        let (len, from) = gateway.recv_from(&mut buf).expect("request datagram");
        let request = buf[..len].to_vec();
        gateway.send_to(reply, from).unwrap();
        let mut outcome = String::new();
        for _ in 0..500 {
            std::thread::sleep(Duration::from_millis(1));
            let (rc, summary) = match oracle.as_mut() {
                Some(o) => {
                    let (rc, kind, addr, private, public_port, life) = o.read();
                    (rc, format!("{} kind={} addr={:?} private={} public={} lifetime={}", rc, kind, addr, private, public_port, life))
                }
                None => {
                    let mut r = natpmp_response::default();
                    let rc = safe.read_response_or_retry(&mut r);
                    let (kind, addr, private, public_port, life) = if rc == 0 { (r.kind, r.public_address.octets(), r.private_port, r.mapped_public_port, r.lifetime) } else { (0, [0; 4], 0, 0, 0) };
                    let (private, public_port, life) = if rc == 0 && r.kind == 0 { (0, 0, 0) } else { (private, public_port, life) };
                    let addr = if rc == 0 && r.kind == 0 { addr } else { [0; 4] };
                    (rc, format!("{} kind={} addr={:?} private={} public={} lifetime={}", rc, kind, addr, private, public_port, life))
                }
            };
            outcome = summary;
            if rc != NATPMP_TRYAGAIN {
                break;
            }
        }
        results.push((request, outcome));
    }
    let second = results.pop().unwrap();
    let first = results.pop().unwrap();
    [first, second]
}

#[test]
fn natpmp_client_matches_libnatpmp() {
    let _g = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut cases: Vec<(bool, i32, (u16, u16), u32, Vec<u8>)> = Vec::new();
    for (public, protocol) in [(true, NATPMP_PROTOCOL_TCP), (false, NATPMP_PROTOCOL_TCP), (false, NATPMP_PROTOCOL_UDP), (false, 3), (false, 0)] {
        let ports = (51413u16, 40000u16);
        let lifetime = 3600u32;
        // replies: every version, opcode and result code a gateway may send, for the matching and a foreign private port
        for version in [0u8, 1] {
            for opcode in [127u8, 128, 129, 130, 131] {
                for code in [0u16, 1, 2, 3, 4, 5, 6, 300] {
                    for private in [ports.0, ports.0 + 1] {
                        let mut r = vec![version, opcode];
                        r.extend_from_slice(&code.to_be_bytes());
                        r.extend_from_slice(&77u32.to_be_bytes());
                        if opcode == 128 {
                            r.extend_from_slice(&[203, 0, 113, 9]);
                        } else {
                            r.extend_from_slice(&private.to_be_bytes());
                            r.extend_from_slice(&40001u16.to_be_bytes());
                            r.extend_from_slice(&7200u32.to_be_bytes());
                        }
                        cases.push((public, protocol, ports, lifetime, r));
                    }
                }
            }
        }
    }
    let mut failures = Vec::new();
    for (public, protocol, ports, lifetime, reply) in &cases {
        let [safe, oracle] = exchange(*public, *protocol, *ports, *lifetime, reply);
        if safe != oracle {
            failures.push(format!("public={} protocol={} reply={:?}: safe {:?} oracle {:?}", public, protocol, reply, safe, oracle));
        }
    }
    assert!(failures.is_empty(), "{} of {} cases differ, first: {}", failures.len(), cases.len(), failures.first().unwrap());
}
