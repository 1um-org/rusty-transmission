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

struct Mock {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Mock {
    fn start(mut script: Script) -> Self {
        let sock = UdpSocket::bind((Ipv4Addr::LOCALHOST, 5351)).expect("bind 127.0.0.1:5351");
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
    let queue = tr_logGetQueue();
    let mut node = queue;
    while !node.is_null() {
        // SAFETY: node is a live element of the list returned by tr_logGetQueue, freed below.
        let m = unsafe { &*node };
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
        node = m.next;
    }
    tr_logFreeQueue(queue);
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

fn scenario<F: FnOnce(&mut Vec<String>)>(out: &mut Vec<String>, name: &str, f: F) {
    out.push(format!("== {}", name));
    f(out);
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
    let old_level = tr_logGetLevel();
    tr_logSetLevel(TR_LOG_DEBUG);
    tr_logSetQueueEnabled(true);
    let _ = tr_logGetQueue();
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
