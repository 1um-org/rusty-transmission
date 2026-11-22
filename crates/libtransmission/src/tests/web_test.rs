use crate::*;
//@ upstream: tests/libtransmission/web-test.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <atomic>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
//| #include <cstdlib> // std::abort()
// [no-equivalent: #include of C++ standard library]
//| #include <future>
// [no-equivalent: #include of C++ standard library]
//| #include <iostream>
// [no-equivalent: #include of C++ standard library]
//| #include <thread>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/web.h>
use crate::web::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| class WebTest : public ::libtransmission::test::TransmissionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     // A tr_web destructor asks its curl thread to stop and then joins it.
//|     // The request races the thread's decision to sleep, and roughly one
//|     // run in 1500 lands in the window where the request can be missed.
//|     // Keep this high enough that a stuck curl thread fails every run.
//|     static auto constexpr Reps = 10000;
impl WebTest {
    pub const Reps: i32 = 10000;
}
//|
//|     // How long the reps get before the test calls the curl thread stuck.
//|     // The slowest CI machines take thirty times longer than the fastest.
//|     // This only has to be short enough to beat ctest's own timeout.
//|     static auto constexpr StuckBudget = std::chrono::seconds{ 120 };
impl WebTest {
    pub const StuckBudget: seconds = seconds(120);
}
//|
//|     // Run func on a helper thread and end the process if it overruns.
//|     // A curl thread that never notices the shutdown request leaves the
//|     // helper blocked in join(), and that helper can't be cancelled.
//|     // Aborting turns a stalled CI job into a reported failure.
//|     // func counts the reps it finishes so that the message can tell a
//|     // stuck curl thread apart from a slow machine.
//|     template<typename Func>
//|     static void runWithinBudget(Func&& func)
//|     {
impl WebTest {
    // [deviation: web_test.001]
    pub fn runWithinBudget<Func: FnOnce(&std::sync::atomic::AtomicI32) + Send + 'static>(func: Func) {
//|         auto n_done = std::atomic<int>{};
        let n_done = std::sync::Arc::new(std::sync::atomic::AtomicI32::new(0));
//|         auto promise = std::promise<void>{};
        let mut promise = shim::Promise::<()>::new();
//|         auto future = promise.get_future();
        let future = promise.get_future();
//|         auto thread = std::thread{ [&n_done, promise = std::move(promise), func = std::forward<Func>(func)]() mutable
//|                                    {
//|                                        func(n_done);
//|                                        promise.set_value();
//|                                    } };
        // [deviation: web_test.001] the counter is shared by Arc, so the helper thread needs no borrowed pointer
        let thread_n_done = std::sync::Arc::clone(&n_done);
        let thread = std::thread::spawn(move || {
            func(&thread_n_done);
            promise.set_value(());
        });
//|
//|         if (future.wait_for(StuckBudget) == std::future_status::timeout)
//|         {
        if !future.wait_for(WebTest::StuckBudget) {
//|             std::cerr << "tr_web did not finish within " << StuckBudget.count() << " seconds (" << n_done.load()
//|                       << " reps done)\n";
            // [deviation: web_test.003]
            beprint!(
                "tr_web did not finish within {} seconds ({} reps done)\n",
                WebTest::StuckBudget.count(),
                n_done.load(std::sync::atomic::Ordering::SeqCst)
            );
//|             thread.detach();
            drop(thread);
//|             std::abort();
            std::process::abort();
//|         }
        }
//|
//|         thread.join();
        thread.join().unwrap();
//|     }
    }
}
//| };
pub struct WebTest {
    pub base: TransmissionTest,
}
impl Fixture for WebTest {
    fn __new() -> Self {
        WebTest { base: TransmissionTest }
    }
    fn SetUpTestSuite() {
        TransmissionTest::SetUpTestSuite()
    }
}
//|
//| TEST_F(WebTest, destroyWhileIdleDoesNotHang)
//| {
TEST_F!(WebTest, destroyWhileIdleDoesNotHang, |this| {
//|     runWithinBudget(
//|         [](std::atomic<int>& n_done)
//|         {
//|             auto mediator = tr_web::Mediator{};
            WebTest::runWithinBudget(|n_done: &std::sync::atomic::AtomicI32| {
                let mediator = tr_web__Mediator__Default; // [gap: default-constructed tr_web::Mediator (all methods defaulted); concrete type below]
//|
//|             for (auto i = 0; i < Reps; ++i)
//|             {
                { let mut i: i32 = 0; while i < WebTest::Reps {
//|                 auto const web = tr_web::create(mediator);
                    // [deviation: web_test.002]
                    let mut web = tr_web::create(Box::new(mediator));
//|                 EXPECT_TRUE(web->is_idle());
                    EXPECT_TRUE!(web.is_idle());
//|                 ++n_done;
                    n_done.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
//|             }
                    i = i.wrapping_add(1); } }
//|         });
            });
//| }
});
//|
//| TEST_F(WebTest, startShutdownThenDestroyDoesNotHang)
//| {
TEST_F!(WebTest, startShutdownThenDestroyDoesNotHang, |this| {
//|     runWithinBudget(
//|         [](std::atomic<int>& n_done)
//|         {
//|             auto mediator = tr_web::Mediator{};
            WebTest::runWithinBudget(|n_done: &std::sync::atomic::AtomicI32| {
                let mediator = tr_web__Mediator__Default; // [gap: default-constructed tr_web::Mediator (all methods defaulted); concrete type below]
//|
//|             for (auto i = 0; i < Reps; ++i)
//|             {
                { let mut i: i32 = 0; while i < WebTest::Reps {
//|                 auto const web = tr_web::create(mediator);
                    // [deviation: web_test.002]
                    let mut web = tr_web::create(Box::new(mediator));
//|                 web->startShutdown(0ms);
                    web.startShutdown(milliseconds(0));
//|                 ++n_done;
                    n_done.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
//|             }
                    i = i.wrapping_add(1); } }
//|         });
            });
//| }
});
//|
//| TEST_F(WebTest, destroyWithTaskInFlightDoesNotHang)
//| {
TEST_F!(WebTest, destroyWithTaskInFlightDoesNotHang, |this| {
//|     // A tr_web with work in flight takes the other path out of the loop,
//|     // where the curl thread cancels the task instead of waiting for one.
//|     runWithinBudget(
//|         [](std::atomic<int>& n_done)
//|         {
//|             auto mediator = tr_web::Mediator{};
            WebTest::runWithinBudget(|n_done: &std::sync::atomic::AtomicI32| {
                let mediator = tr_web__Mediator__Default; // [gap: default-constructed tr_web::Mediator (all methods defaulted); concrete type below]
//|             auto const web = tr_web::create(mediator);
                // [deviation: web_test.002]
                    let mut web = tr_web::create(Box::new(mediator));
//|
//|             // TEST-NET-1 (RFC 5737) has no route, so this fetch is still
//|             // in flight when the tr_web is destroyed.
//|             web->fetch({ "http://192.0.2.1/"sv, [](tr_web::FetchResponse const&) {}, nullptr, 60s });
                web.fetch(tr_web__FetchOptions::with_closure(
                    sv!("http://192.0.2.1/"),
                    |_: &tr_web__FetchResponse| {},
                    seconds(60),
                ));
//|             ++n_done;
                n_done.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
//|         });
            });
//| }
});
// [gap: default-constructed tr_web::Mediator; the upstream interface has only defaulted virtuals, so a unit struct implements it]
#[derive(Clone, Copy)]
pub struct tr_web__Mediator__Default;
impl tr_web__Mediator for tr_web__Mediator__Default {}

// RW-09 golden tests (not translated from upstream; no line format): they pin the observable behaviour of the web
// layer against a local HTTP server before and after the move of web.rs onto the `curl` crate. They pass on the 1:1
// port and on the rewrite; only the two helper functions below know the API shape.
mod rw09_golden {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::sync::{mpsc, Arc, Mutex};
    use std::thread::ThreadId;
    use std::time::{Duration, Instant};

    type Got = (i64, Vec<u8>, Vec<u8>, bool, bool);

    // The shape-dependent helpers: how a web object is created and how a fetch is built.
    fn rw09_create(m: &mut Med) -> Box<tr_web> {
        tr_web::create(Box::new(m.clone()))
    }
    fn rw09_options(url: &str, f: impl FnMut(&tr_web__FetchResponse) + Send + 'static, secs: i64) -> tr_web__FetchOptions {
        tr_web__FetchOptions::with_closure(url.as_bytes(), f, seconds(secs))
    }

    #[derive(Clone, Default)]
    struct Med {
        ua: Option<Vec<u8>>,
        proxy: Option<Vec<u8>>,
        deny_clamps: usize,
        clamp_calls: Arc<AtomicUsize>,
        proxy_threads: Arc<Mutex<Vec<ThreadId>>>,
        clamp_threads: Arc<Mutex<Vec<ThreadId>>>,
        run_threads: Arc<Mutex<Vec<ThreadId>>>,
    }
    impl tr_web__Mediator for Med {
        fn userAgent(&self) -> Option<&[u8]> {
            self.ua.as_deref()
        }
        fn proxyUrl(&self) -> Option<Vec<u8>> {
            self.proxy_threads.lock().unwrap().push(std::thread::current().id());
            self.proxy.clone()
        }
        fn clamp(&self, _tag: i32, byte_count: usize) -> usize {
            self.clamp_threads.lock().unwrap().push(std::thread::current().id());
            if self.clamp_calls.fetch_add(1, SeqCst) < self.deny_clamps {
                0
            } else {
                byte_count
            }
        }
        fn run(&self, mut func: tr_web__FetchDoneFunc, response: tr_web__FetchResponse) {
            self.run_threads.lock().unwrap().push(std::thread::current().id());
            func(&response)
        }
    }

    struct Srv {
        port: u16,
        reqs: Arc<Mutex<Vec<String>>>,
        conns: Arc<AtomicUsize>,
    }
    fn resp(status: &str, headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
        let mut out = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\n", body.len()).into_bytes();
        for (k, v) in headers {
            out.extend_from_slice(format!("{k}: {v}\r\n").as_bytes());
        }
        out.extend_from_slice(b"\r\n");
        out.extend_from_slice(body);
        out
    }
    // `f(head, n)` gets the request head and the 0-based index of the request over all connections; None = stay silent.
    fn serve<F: Fn(&str, usize) -> Option<Vec<u8>> + Send + Sync + 'static>(f: F) -> Srv {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let reqs = Arc::new(Mutex::new(Vec::<String>::new()));
        let conns = Arc::new(AtomicUsize::new(0));
        let (reqs2, conns2, f) = (reqs.clone(), conns.clone(), Arc::new(f));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut s) = stream else { continue };
                conns2.fetch_add(1, SeqCst);
                let (reqs3, f) = (reqs2.clone(), f.clone());
                std::thread::spawn(move || {
                    let mut buf = Vec::new();
                    let mut tmp = [0u8; 4096];
                    loop {
                        match s.read(&mut tmp) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => buf.extend_from_slice(&tmp[..n]),
                        }
                        while let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            let head = String::from_utf8_lossy(&buf[..pos]).to_string();
                            buf.drain(..pos + 4);
                            let idx = {
                                let mut r = reqs3.lock().unwrap();
                                r.push(head.clone());
                                r.len() - 1
                            };
                            if let Some(out) = f(&head, idx) {
                                let _ = s.write_all(&out);
                            }
                        }
                    }
                });
            }
        });
        Srv { port, reqs, conns }
    }
    fn has_header(head: &str, name: &str, value: &str) -> bool {
        head.lines().skip(1).any(|l| l.to_ascii_lowercase() == format!("{name}: {value}").to_ascii_lowercase())
    }
    fn header_names(head: &str) -> Vec<String> {
        head.lines().skip(1).filter_map(|l| l.split(':').next()).map(|s| s.to_ascii_lowercase()).collect()
    }

    fn fetch(web: &mut tr_web, url: &str, secs: i64, tweak: impl FnOnce(&mut tr_web__FetchOptions)) -> mpsc::Receiver<Got> {
        let (tx, rx) = mpsc::channel::<Got>();
        let mut o = rw09_options(
            url,
            move |r: &tr_web__FetchResponse| {
                let _ = tx.send((r.status, r.body.clone(), r.primary_ip.clone(), r.did_connect, r.did_timeout));
            },
            secs,
        );
        tweak(&mut o);
        web.fetch(o);
        rx
    }
    fn wait(rx: &mpsc::Receiver<Got>) -> Got {
        rx.recv_timeout(Duration::from_secs(30)).expect("done function not called")
    }

    #[test]
    fn rw09_get_reports_status_body_ip_and_sends_options() {
        let srv = serve(|_, _| Some(resp("200 OK", &[], b"hello")));
        let mut med = Med { ua: Some(b"rw09-agent/1.0".to_vec()), proxy: None, ..Default::default() };
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{}/a?b=1", srv.port);
        let rx = fetch(&mut web, &url, 30, |o| o.cookies = Some(b"a=1; b=2".to_vec()));
        let (status, body, ip, did_connect, did_timeout) = wait(&rx);
        assert_eq!(status, 200);
        assert_eq!(body, b"hello");
        assert_eq!(ip, b"127.0.0.1");
        assert!(did_connect);
        assert!(!did_timeout);
        let head = srv.reqs.lock().unwrap()[0].clone();
        assert!(head.starts_with("GET /a?b=1 HTTP/1.1"), "{head}");
        assert!(has_header(&head, "user-agent", "rw09-agent/1.0"), "{head}");
        assert!(has_header(&head, "cookie", "a=1; b=2"), "{head}");
        assert!(header_names(&head).contains(&"accept-encoding".to_string()), "{head}");
        // NW-B3: the mediator's proxy value is read on the calling thread, the done function runs on the curl thread
        let me = std::thread::current().id();
        assert!(med.proxy_threads.lock().unwrap().iter().all(|t| *t == me));
        assert!(med.run_threads.lock().unwrap().iter().all(|t| *t != me));
        assert_eq!(med.run_threads.lock().unwrap().len(), 1);
        drop(web);
    }

    #[test]
    fn rw09_compressed_answers_are_decoded_but_not_for_range_requests() {
        use flate2::write::GzEncoder;
        let gz = {
            let mut e = GzEncoder::new(Vec::new(), flate2::Compression::default());
            e.write_all(b"zipped payload").unwrap();
            e.finish().unwrap()
        };
        let gz2 = gz.clone();
        let srv = serve(move |_, _| Some(resp("200 OK", &[("Content-Encoding", "gzip")], &gz2)));
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{}/z", srv.port);
        let (status, body, _, _, _) = wait(&fetch(&mut web, &url, 30, |_| {}));
        assert_eq!((status, body.as_slice()), (200, &b"zipped payload"[..]));
        let rx = fetch(&mut web, &url, 30, |o| o.range = Some((0, 3)));
        let (status, body, ..) = wait(&rx);
        // a range request is not answered by 206 here, so it is aborted; the point is the request headers
        let _ = (status, body);
        let heads = srv.reqs.lock().unwrap().clone();
        assert!(!has_header(&heads[0], "accept-encoding", "identity"), "{}", heads[0]);
        assert!(has_header(&heads[1], "accept-encoding", "identity"), "{}", heads[1]);
        drop(web);
    }

    #[test]
    fn rw09_range_request_gets_206_body_and_reports_data_received() {
        let srv = serve(|head, _| {
            assert!(head.to_ascii_lowercase().contains("range: bytes=2-5"), "{head}");
            Some(resp("206 Partial Content", &[("Content-Range", "bytes 2-5/10")], b"cdef"))
        });
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{}/f", srv.port);
        let seen = Arc::new(AtomicUsize::new(0));
        let seen2 = seen.clone();
        let rx = fetch(&mut web, &url, 30, move |o| {
            o.range = Some((2, 5));
            o.on_data_received = Some(Box::new(move |n| {
                seen2.fetch_add(n, SeqCst);
            }));
        });
        let (status, body, _, did_connect, _) = wait(&rx);
        assert_eq!((status, body.as_slice(), did_connect), (206, &b"cdef"[..], true));
        assert_eq!(seen.load(SeqCst), 4);
        let head = srv.reqs.lock().unwrap()[0].clone();
        assert!(has_header(&head, "accept-encoding", "identity"), "{head}");
        drop(web);
    }

    #[test]
    fn rw09_range_request_answered_with_200_is_aborted_without_body() {
        let srv = serve(|_, _| Some(resp("200 OK", &[], b"whole file, not a range")));
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{}/f", srv.port);
        let seen = Arc::new(AtomicUsize::new(0));
        let seen2 = seen.clone();
        let rx = fetch(&mut web, &url, 30, move |o| {
            o.range = Some((0, 3));
            o.on_data_received = Some(Box::new(move |n| {
                seen2.fetch_add(n, SeqCst);
            }));
        });
        let (status, body, _, did_connect, did_timeout) = wait(&rx);
        assert_eq!(status, 200);
        assert!(body.is_empty());
        assert!(did_connect);
        assert!(!did_timeout);
        assert_eq!(seen.load(SeqCst), 0);
        drop(web);
    }

    #[test]
    fn rw09_bandwidth_pause_delays_the_transfer_and_resumes_it() {
        let srv = serve(|_, _| Some(resp("200 OK", &[], b"paced body")));
        let mut med = Med { deny_clamps: 1, ..Default::default() };
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{}/p", srv.port);
        let t0 = Instant::now();
        let rx = fetch(&mut web, &url, 30, |o| o.speed_limit_tag = Some(7));
        let (status, body, ..) = wait(&rx);
        let took = t0.elapsed();
        assert_eq!((status, body.as_slice()), (200, &b"paced body"[..]));
        assert!(took >= Duration::from_millis(450), "resumed after only {took:?}");
        assert!(took < Duration::from_secs(10), "{took:?}");
        assert!(med.clamp_calls.load(SeqCst) >= 2);
        let me = std::thread::current().id();
        assert!(med.clamp_threads.lock().unwrap().iter().all(|t| *t != me));
        drop(web);
    }

    #[test]
    fn rw09_timeout_reports_zero_status_did_connect_and_did_timeout() {
        let srv = serve(|_, _| None);
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{}/slow", srv.port);
        let t0 = Instant::now();
        let rx = fetch(&mut web, &url, 1, |_| {});
        let (status, body, _, did_connect, did_timeout) = wait(&rx);
        let took = t0.elapsed();
        assert_eq!(status, 0);
        assert!(body.is_empty());
        assert!(did_connect, "the request was sent");
        assert!(did_timeout);
        assert!(took >= Duration::from_millis(900) && took < Duration::from_secs(8), "{took:?}");
        drop(web);
    }

    #[test]
    fn rw09_refused_connection_reports_zero_status_without_connect_or_timeout() {
        let port = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{port}/x");
        let (status, body, _, did_connect, did_timeout) = wait(&fetch(&mut web, &url, 30, |_| {}));
        assert_eq!((status, did_connect, did_timeout), (0, false, false));
        assert!(body.is_empty());
        drop(web);
    }

    #[test]
    fn rw09_connections_to_one_host_are_reused() {
        let srv = serve(|_, _| Some(resp("200 OK", &[], b"x")));
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{}/k", srv.port);
        for _ in 0..3 {
            let (status, ..) = wait(&fetch(&mut web, &url, 30, |_| {}));
            assert_eq!(status, 200);
        }
        assert_eq!(srv.reqs.lock().unwrap().len(), 3);
        assert_eq!(srv.conns.load(SeqCst), 1, "one keep-alive connection serves the three fetches");
        drop(web);
    }

    #[test]
    fn rw09_redirects_are_followed_with_referer_and_capped_at_ten() {
        let srv = serve(|head, _| {
            if head.starts_with("GET /r1 ") {
                Some(resp("302 Found", &[("Location", "/r2")], b""))
            } else if head.starts_with("GET /r2 ") {
                Some(resp("200 OK", &[], b"end"))
            } else {
                Some(resp("302 Found", &[("Location", "/loop")], b""))
            }
        });
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        let base = format!("http://127.0.0.1:{}", srv.port);
        let (status, body, ..) = wait(&fetch(&mut web, &format!("{base}/r1"), 30, |_| {}));
        assert_eq!((status, body.as_slice()), (200, &b"end"[..]));
        {
            let heads = srv.reqs.lock().unwrap();
            assert_eq!(heads.len(), 2);
            assert!(has_header(&heads[1], "referer", &format!("{base}/r1")), "{}", heads[1]);
        }
        let before = srv.reqs.lock().unwrap().len();
        let (status, ..) = wait(&fetch(&mut web, &format!("{base}/loop"), 30, |_| {}));
        assert_eq!(srv.reqs.lock().unwrap().len() - before, 11, "the first request plus ten redirects");
        assert_eq!(status, 302);
        drop(web);
    }

    #[test]
    fn rw09_non_utf8_option_bytes_reach_curl_unchanged() {
        // tr_urlParse only admits ASCII URL characters, so the bytes that can be non-UTF-8 are the cookie, user agent, proxy and interface strings;
        // own listener: the request head is checked as raw bytes
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (tx, rx) = mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = Vec::new();
            let mut tmp = [0u8; 4096];
            while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                match s.read(&mut tmp) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.extend_from_slice(&tmp[..n]),
                }
            }
            let _ = tx.send(buf);
            let _ = s.write_all(&resp("200 OK", &[], b"x"));
        });
        let mut med = Med { ua: Some(b"ua-\xfe/1".to_vec()), ..Default::default() };
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{port}/a").into_bytes();
        let (dtx, drx) = mpsc::channel::<i64>();
        let mut o = tr_web__FetchOptions::with_closure(&url, move |r: &tr_web__FetchResponse| { let _ = dtx.send(r.status); }, seconds(30));
        o.cookies = Some(b"a=\xffb".to_vec());
        web.fetch(o);
        assert_eq!(drx.recv_timeout(Duration::from_secs(30)).expect("done function not called"), 200);
        let head = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let has = |needle: &[u8]| head.windows(needle.len()).any(|w| w == needle);
        assert!(has(b"\r\nCookie: a=\xffb\r\n"), "{:?}", String::from_utf8_lossy(&head));
        assert!(has(b"\r\nUser-Agent: ua-\xfe/1\r\n"), "{:?}", String::from_utf8_lossy(&head));
        assert!(!has(&[0xEF, 0xBF, 0xBD]));
        drop(web);
    }

    #[test]
    fn rw09_proxy_url_from_the_mediator_is_used() {
        let srv = serve(|_, _| Some(resp("200 OK", &[], b"via proxy")));
        let mut med = Med { proxy: Some(format!("http://127.0.0.1:{}", srv.port).into_bytes()), ..Default::default() };
        let mut web = rw09_create(&mut med);
        let (status, body, ..) = wait(&fetch(&mut web, "http://rw09.invalid/x", 30, |_| {}));
        assert_eq!((status, body.as_slice()), (200, &b"via proxy"[..]));
        let head = srv.reqs.lock().unwrap()[0].clone();
        assert!(head.starts_with("GET http://rw09.invalid/x HTTP/1.1"), "{head}");
        drop(web);
    }

    #[test]
    fn rw09_ip_protocol_selects_the_address_family() {
        let srv = serve(|_, _| Some(resp("200 OK", &[], b"v4")));
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{}/i", srv.port);
        let (status, ..) = wait(&fetch(&mut web, &url, 30, |o| o.ip_proto = tr_web__FetchOptions__IPProtocol::V4));
        assert_eq!(status, 200);
        let (status, _, _, did_connect, _) = wait(&fetch(&mut web, &url, 30, |o| o.ip_proto = tr_web__FetchOptions__IPProtocol::V6));
        assert_eq!((status, did_connect), (0, false), "an IPv4 literal cannot be fetched over IPv6");
        assert_eq!(srv.reqs.lock().unwrap().len(), 1);
        drop(web);
    }

    #[test]
    fn rw09_socket_buffer_options_do_not_stop_the_transfer() {
        let srv = serve(|_, _| Some(resp("200 OK", &[], b"small payload")));
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{}/b", srv.port);
        let rx = fetch(&mut web, &url, 30, |o| {
            o.sndbuf = Some(4096);
            o.rcvbuf = Some(4096);
        });
        let (status, body, _, did_connect, _) = wait(&rx);
        assert_eq!((status, body.as_slice(), did_connect), (200, &b"small payload"[..], true));
        drop(web);
    }

    #[test]
    fn rw09_shutdown_deadline_kills_pending_requests_with_408() {
        let srv = serve(|_, _| None);
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        let url = format!("http://127.0.0.1:{}/hang", srv.port);
        let rx = fetch(&mut web, &url, 60, |_| {});
        let t0 = Instant::now();
        while srv.reqs.lock().unwrap().is_empty() && t0.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!web.is_idle());
        web.startShutdown(milliseconds(500));
        let (status, body, ip, did_connect, did_timeout) = wait(&rx);
        assert_eq!((status, did_timeout, did_connect), (408, true, false));
        assert!(body.is_empty() && ip.is_empty());
        let t1 = Instant::now();
        while !web.is_idle() && t1.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(web.is_idle());
        drop(web);
    }

    #[test]
    fn rw09_fetch_after_start_of_shutdown_is_dropped_without_a_done_call() {
        let srv = serve(|_, _| Some(resp("200 OK", &[], b"x")));
        let mut med = Med::default();
        let mut web = rw09_create(&mut med);
        web.startShutdown(milliseconds(60_000));
        let url = format!("http://127.0.0.1:{}/late", srv.port);
        let rx = fetch(&mut web, &url, 30, |_| {});
        assert!(rx.recv_timeout(Duration::from_millis(700)).is_err(), "done function must not run");
        assert!(web.is_idle());
        assert!(srv.reqs.lock().unwrap().is_empty());
        drop(web);
    }
}
