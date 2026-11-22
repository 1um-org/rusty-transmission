// RW-31f (D-10600 Q3): the two tests of crates/tr-libevent-sys/tests/link.rs that test the C library alone, migrated
// to the Rust code that replaced that C: same names, same assertions where the Rust operation can fail, the original
// body quoted above each as `//|` lines. link.rs itself stays until S3 deletes the crate; its third test,
// zero_timeout_timer_fires_once, continues as golden L9 (rw31f_loop_cases.rs). The base type and its two calls come
// from the golden adapter's `ev` (rw31f_golden.rs), so they flip with it.
use super::rw31f_golden::ev::{event_base_free, event_base_new};
use crate::rpc_conn::{ConnHost, HostWeak, HttpServer, Listener, RequestRef};
use std::rc::Rc;
use std::sync::Arc;

//| #[test]
//| fn evbuffer_round_trip() {
//|     unsafe {
//|         let buf = evbuffer_new();
//|         assert!(!buf.is_null());
//|         let data = b"hello libevent";
//|         assert_eq!(evbuffer_add(buf, data.as_ptr().cast(), data.len()), 0);
//|         assert_eq!(evbuffer_get_length(buf), data.len());
//|         let mut out = [0u8; 32];
//|         let n = evbuffer_remove(buf, out.as_mut_ptr().cast(), out.len());
//|         assert_eq!(n as usize, data.len());
//|         assert_eq!(&out[..data.len()], data);
//|         assert_eq!(evbuffer_get_length(buf), 0);
//|         evbuffer_free(buf);
//|     }
//| }
// The replacement of evbuffer since RW-31d is the Vec<u8> model of rpc_http.rs:13-14 (bytes added at the end, removed
// from the front as evbuffer_remove and evbuffer_drain do; rpc_conn.rs Conn::input/out, rpc_server.rs EvBuf). Its
// evbuffer_new and evbuffer_add cannot fail, so `!buf.is_null()` and `evbuffer_add(..) == 0` have no counterpart;
// evbuffer_remove(buf, out, len) is "copy min(length, len) bytes from the front, then drain them" (buffer.c 1170-1181,
// the form rpc_http.rs:5445-5453 uses).
#[test]
fn evbuffer_round_trip() {
    let mut buf: Vec<u8> = Vec::new();
    let data = b"hello libevent";
    buf.extend_from_slice(data);
    assert_eq!(buf.len(), data.len());
    let mut out = [0u8; 32];
    let n = buf.len().min(out.len());
    out[..n].copy_from_slice(&buf[..n]);
    buf.drain(..n);
    assert_eq!(n, data.len());
    assert_eq!(&out[..data.len()], data);
    assert_eq!(buf.len(), 0);
    drop(buf);
}

//| #[test]
//| fn evhttp_new_succeeds() {
//|     unsafe {
//|         let base = event_base_new();
//|         let http = evhttp_new(base);
//|         assert!(!http.is_null());
//|         evhttp_free(http);
//|         event_base_free(base);
//|     }
//| }
// The replacement of evhttp since RW-31d is the server core of rpc_conn.rs: evhttp_new plus the bind of a listener is
// `HttpServer::start(host, base, listener)` (None where evhttp_new returns NULL); evhttp_free is its Drop. The host is
// the smallest `ConnHost` (no request reaches it: nothing connects).
struct NoHost(Arc<NoWeak>);
struct NoWeak;
impl HostWeak for NoWeak {
    type Host = NoHost;
    fn upgrade(&self) -> Option<Rc<NoHost>> {
        None
    }
}
impl ConnHost for NoHost {
    type Weak = NoWeak;
    fn weak_handle(&self) -> Arc<NoWeak> {
        Arc::clone(&self.0)
    }
    fn with_http<R>(&self, _f: impl FnOnce(&mut HttpServer) -> R) -> Option<R> {
        None
    }
    fn handle_request(&self, _req: RequestRef) {}
}

#[test]
fn evhttp_new_succeeds() {
    // SAFETY: the base is made here and freed last, after the server (and with it the base's timer bridge) is gone.
    unsafe {
        let base = event_base_new();
        let host = NoHost(Arc::new(NoWeak));
        let listener = Listener::bind_tcp(Some(b"127.0.0.1"), 0).expect("bind 127.0.0.1:0");
        let http = HttpServer::start(&host, base, listener);
        assert!(http.is_some());
        drop(http);
        event_base_free(base);
    }
}
