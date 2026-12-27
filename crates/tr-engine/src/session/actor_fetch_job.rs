//! One outbound HTTP job: proxy/TLS/client setup plus the webseed-batch or plain fetch.

use std::{fmt, io, time::Duration};

use http::{HeaderMap, StatusCode};

use crate::error::EngineError;
use crate::net::dns::DnsSource;
use crate::net::http_fetch::{
    CookieEntry, FetchOptions, fetch_kind_lazy_counted, fetch_kind_lazy_counted_dns,
};
use crate::net::http_pool::KeepAlive;
use crate::net::tls::{LazyTls, SharedTlsConfig};
use crate::net::{
    bind::BindAddresses, http_caps::ResponseKind, http_client::HttpClient, proxy::ProxyConfig,
    ssrf::SsrfPolicy,
};
use crate::seams::{DnsHandle, EnvMode, PrivacyProfile};
use crate::session::mediators::{WebseedTask, run_webseed_batch_lazy};
use crate::spawner::DnsProcPool;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HttpStatusClass {
    ClientError,
    ServerError,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HttpStatusError {
    status: StatusCode,
    class: HttpStatusClass,
}

impl HttpStatusError {
    fn new(status: StatusCode) -> Self {
        let class = if status.is_client_error() {
            HttpStatusClass::ClientError
        } else if status.is_server_error() {
            HttpStatusClass::ServerError
        } else {
            HttpStatusClass::Other
        };
        Self { status, class }
    }

    fn from_engine_error(error: &EngineError) -> Option<Self> {
        let EngineError::Io(io) = error else {
            return None;
        };
        io.get_ref()?.downcast_ref::<Self>().copied()
    }
}

/// Lazy TLS, network counters and, to reuse connections, an idle pool.
type JobState<'a> = (
    &'a mut LazyTls,
    &'a mut crate::net::telemetry::NetCounters,
    Option<&'a mut KeepAlive>,
);

pub(super) fn status_code(error: &EngineError) -> Option<StatusCode> {
    HttpStatusError::from_engine_error(error).map(|e| e.status)
}

impl fmt::Display for HttpStatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = match self.class {
            HttpStatusClass::ClientError => "http_4xx",
            HttpStatusClass::ServerError => "http_5xx",
            HttpStatusClass::Other => "http_other",
        };
        write!(f, "{} ({tag})", self.status)
    }
}

impl std::error::Error for HttpStatusError {}

pub(in crate::session::actor) struct FetchJob {
    pub(in crate::session::actor) url: String,
    pub(in crate::session::actor) headers: HeaderMap,
    pub(in crate::session::actor) cookies: Vec<CookieEntry>,
    pub(in crate::session::actor) raw_proxy: Option<String>,
    pub(in crate::session::actor) env: EnvMode,
    pub(in crate::session::actor) policy: SsrfPolicy,
    pub(in crate::session::actor) profile: PrivacyProfile,
    pub(in crate::session::actor) bind: BindAddresses,
    pub(in crate::session::actor) ipv6: bool,
    pub(in crate::session::actor) now: i64,
}

impl FetchJob {
    #[cfg(test)]
    pub(in crate::session::actor) async fn run_op(
        self,
        pool: &mut DnsProcPool,
        webseed: Option<&WebseedTask>,
    ) -> Result<Vec<u8>, EngineError> {
        let mut transferred = 0;
        self.run_op_tls(pool, None, ResponseKind::General, webseed, &mut transferred)
            .await
    }

    pub(in crate::session::actor) async fn run_op_tls(
        self,
        pool: &mut DnsProcPool,
        shared_tls: Option<&SharedTlsConfig>,
        kind: ResponseKind,
        webseed: Option<&WebseedTask>,
        transferred: &mut u64,
    ) -> Result<Vec<u8>, EngineError> {
        let mut lazy_tls = LazyTls::default();
        let mut net = crate::net::telemetry::NetCounters::default();
        self.run_op_lazy(
            pool,
            shared_tls,
            kind,
            webseed,
            transferred,
            (&mut lazy_tls, &mut net),
        )
        .await
    }

    pub(in crate::session::actor) async fn run_op_lazy(
        self,
        pool: &mut DnsProcPool,
        shared_tls: Option<&SharedTlsConfig>,
        kind: ResponseKind,
        webseed: Option<&WebseedTask>,
        transferred: &mut u64,
        (lazy, net): (&mut LazyTls, &mut crate::net::telemetry::NetCounters),
    ) -> Result<Vec<u8>, EngineError> {
        let (dns, state) = (DnsSource::Pool(pool), (lazy, net, None));
        self.run_op_with_dns(dns, shared_tls, kind, webseed, transferred, state)
            .await
    }

    pub(in crate::session::actor) async fn run_op_lazy_dns(
        self,
        dns: &DnsHandle,
        shared_tls: Option<&SharedTlsConfig>,
        kind: ResponseKind,
        webseed: Option<&WebseedTask>,
        transferred: &mut u64,
        state: JobState<'_>,
    ) -> Result<Vec<u8>, EngineError> {
        let dns = DnsSource::Handle(dns);
        self.run_op_with_dns(dns, shared_tls, kind, webseed, transferred, state)
            .await
    }

    async fn run_op_with_dns(
        self,
        dns: DnsSource<'_>,
        shared_tls: Option<&SharedTlsConfig>,
        kind: ResponseKind,
        webseed: Option<&WebseedTask>,
        transferred: &mut u64,
        (lazy_tls, net, mut idle): JobState<'_>,
    ) -> Result<Vec<u8>, EngineError> {
        if let Some(pool) = idle.as_deref_mut() {
            pool.set_degraded_window(net.degraded_window);
        }
        let proxy = ProxyConfig::from_settings(self.raw_proxy.as_deref(), &self.env)?;
        let client = HttpClient {
            tls: shared_tls,
            proxy: proxy.as_ref(),
            policy: &self.policy,
            bind: Some(self.bind),
            ipv6_enabled: self.ipv6,
            timeout: Duration::from_secs(if webseed.is_some() { 30 } else { 20 }),
        };
        if let Some(task) = webseed {
            let ctx = (self.cookies.as_slice(), self.profile, self.now);
            let lazy = (&self.env, lazy_tls);
            run_webseed_batch_lazy(&client, dns, task, ctx, lazy, (transferred, net))
                .await
                .map(|(b, c)| {
                    *transferred = c;
                    b
                })
                .map_err(|e| {
                    *transferred = e.transferred;
                    e.error
                })
        } else {
            let opts = FetchOptions {
                url: &self.url,
                headers: self.headers,
                range: None,
                cookies: &self.cookies,
                profile: self.profile,
                now_unix: self.now,
            };
            let lazy = (&self.env, lazy_tls);
            let response = match dns {
                DnsSource::Handle(h) => {
                    fetch_kind_lazy_counted_dns(&client, h, idle, opts, kind, lazy, net).await
                }
                DnsSource::Pool(p) => {
                    fetch_kind_lazy_counted(&client, p, opts, kind, lazy, net).await
                }
            };
            match response {
                Ok(r) if r.status() == StatusCode::OK => Ok(r.into_body().into_vec()),
                Ok(r) => Err(io::Error::other(HttpStatusError::new(r.status())).into()),
                Err(error) => Err(error),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;

    use super::{HttpStatusClass as C, *};

    type TestResult = Result<(), Box<dyn Error>>;

    #[tokio::test(flavor = "current_thread")]
    async fn run_op_lazy_dns_preserves_http_status_class_and_uses_shared_cache() -> TestResult {
        let (env, profile) = (
            EnvMode::Fixed(Default::default()),
            PrivacyProfile::UpstreamCompat,
        );
        let policy = SsrfPolicy::new(profile, Some(true), false, 9091, &env)?;
        let bind = BindAddresses::parse("127.0.0.1", "", profile)?;
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let dns = DnsHandle::new(2, 8);
        dns.store(
            "tracker.test",
            addr.port(),
            vec![addr],
            Duration::from_secs(60),
        );
        let cases = [
            (
                "404 Not Found",
                StatusCode::NOT_FOUND,
                C::ClientError,
                "http_4xx",
            ),
            (
                "503 Bad",
                StatusCode::SERVICE_UNAVAILABLE,
                C::ServerError,
                "http_5xx",
            ),
            ("204 Empty", StatusCode::NO_CONTENT, C::Other, "http_other"),
        ];
        for (line, code, class, tag) in cases {
            let serve = async {
                let mut r = BufReader::new(listener.accept().await?.0);
                let mut buf = String::new();
                while r.read_line(&mut buf).await? != 0 && buf != "\r\n" {
                    buf.clear();
                }
                let head = format!("HTTP/1.1 {line}\r\nContent-Length: 0\r\n\r\n");
                r.get_mut().write_all(head.as_bytes()).await
            };
            let job = FetchJob {
                url: format!("http://tracker.test:{}/announce", addr.port()),
                headers: HeaderMap::new(),
                cookies: Vec::new(),
                raw_proxy: None,
                env: env.clone(),
                policy: policy.clone(),
                profile,
                bind,
                ipv6: false,
                now: 1,
            };
            let (mut tx, mut lazy, mut net) = (0, LazyTls::default(), Default::default());
            let k = ResponseKind::Announce;
            let run =
                job.run_op_lazy_dns(&dns, None, k, None, &mut tx, (&mut lazy, &mut net, None));
            let (srv, res) = tokio::join!(serve, run);
            srv?;
            let err = res.err().ok_or("expected non-200 status error")?;
            assert_eq!(status_code(&err), Some(code));
            let parsed = HttpStatusError::from_engine_error(&err).ok_or("HttpStatusError")?;
            assert_eq!((parsed.status, parsed.class), (code, class));
            assert!(err.to_string().starts_with(code.as_str()) && err.to_string().contains(tag));
            assert_eq!((net.dns_hits, net.dns_misses), (1, 0));
            use crate::discovery::telemetry::TrackerOutcomeReason as Reason;
            let reason = match class {
                C::ClientError => Reason::Http4xx,
                C::ServerError => Reason::Http5xx,
                C::Other => Reason::Malformed,
            };
            crate::session::actor::actor_fetch::tests::assert_http_outcome(Err(err), reason)?;
        }
        Ok(())
    }
}
