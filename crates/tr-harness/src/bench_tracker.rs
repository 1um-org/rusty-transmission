//! Local HTTP tracker process for the benchmark's private Docker network.

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Read as _;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use http::{Request, Response, StatusCode};
use http_body_util::Full;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;
use tr_codec::bencode::{BencValue, encode};
use tr_codec::crypto::dh768::Dh768;
use tr_codec::url::{percent_decode, query_entries};
use tr_codec::{CompactAddr, SocketAddr4};
use tr_engine::{EnvMode, spawner::ReactorTasks};

use super::{ensure, error};
use crate::HarnessError;
use crate::oracle::{self, LaunchOptions, Target};

const TRACKER_IP: Ipv4Addr = Ipv4Addr::new(10, 203, 0, 10);
const TRACKER_PORT: u16 = 6969;

pub(super) struct Tracker(String);

impl Tracker {
    pub(super) fn announce_url() -> String {
        format!("http://{TRACKER_IP}:{TRACKER_PORT}/announce")
    }

    pub(super) fn start(
        network: &str,
        image: &OsStr,
        platform: &str,
        seeders: [SocketAddrV4; 2],
    ) -> Result<Self, HarnessError> {
        let [first, second] = seeders.map(|seed| seed.to_string());
        let worker = native_worker(platform)?;
        let name = format!("{network}-tracker");
        docker(
            Command::new("docker")
                .args([
                    "create",
                    "--pull=never",
                    "--platform",
                    platform,
                    "--network",
                    network,
                    "--ip",
                    &TRACKER_IP.to_string(),
                    "--entrypoint",
                    "/tmp/tr-harness",
                    "--cap-drop",
                    "ALL",
                    "--security-opt",
                    "no-new-privileges",
                    "--name",
                    &name,
                ])
                .arg(image)
                .args(["bench", "--tracker-worker", &first, &second]),
        )?;
        let tracker = Self(name);
        docker(
            Command::new("docker")
                .arg("cp")
                .arg(worker)
                .arg(format!("{}:/tmp/tr-harness", tracker.0)),
        )?;
        docker(Command::new("docker").args(["start", &tracker.0]))?;
        Ok(tracker)
    }
}

impl Drop for Tracker {
    fn drop(&mut self) {
        cleanup(&["rm", "-f", &self.0]);
    }
}

fn native_worker(platform: &str) -> Result<PathBuf, HarnessError> {
    let path = std::env::var_os("TR_HARNESS_LINUX")
        .map_or_else(std::env::current_exe, |path| Ok(PathBuf::from(path)))?;
    let machine: u16 = match platform {
        "linux/amd64" => 62,
        "linux/arm64" => 183,
        _ => return Err(error("unsupported benchmark tracker architecture")),
    };
    let mut header = [0; 20];
    File::open(&path)?.read_exact(&mut header)?;
    ensure(
        header.starts_with(b"\x7fELF\x02\x01")
            && header.get(18..20) == Some(machine.to_le_bytes().as_slice()),
        format!("TR_HARNESS_LINUX must point to a native {platform} tr-harness binary"),
    )?;
    Ok(path)
}

pub fn worker(seeders: [SocketAddrV4; 2]) -> Result<(), HarnessError> {
    let [first, second] = seeders;
    ensure(
        first.ip() != second.ip()
            && seeders.iter().all(|seed| {
                seed.ip().octets().starts_with(&[10, 203, 0])
                    && *seed.ip() != TRACKER_IP
                    && seed.port() == 51413
            }),
        "benchmark tracker requires two seeders on its private bridge",
    )?;
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(serve(seeders))
}

async fn serve(seeders: [SocketAddrV4; 2]) -> Result<(), HarnessError> {
    let listener = TcpListener::bind((TRACKER_IP, TRACKER_PORT)).await?;
    let peers = seeders.map(|peer| SocketAddr4 {
        ip: peer.ip().octets(),
        port: peer.port(),
    });
    let peers = Bytes::from(tracker_reply(CompactAddr::encode_v4(&peers)));
    let empty = Bytes::from(tracker_reply(Vec::new()));
    let mut tasks = ReactorTasks::default();
    loop {
        let (socket, remote) = listener.accept().await?;
        while tasks.try_join_next().is_some() {}
        let SocketAddr::V4(remote) = remote else {
            continue;
        };
        if !remote.ip().octets().starts_with(&[10, 203, 0]) {
            continue;
        }
        let body = if seeders.iter().any(|seed| seed.ip() == remote.ip()) {
            empty.clone()
        } else {
            peers.clone()
        };
        tasks
            .spawn(async move {
                let service = service_fn(move |request: Request<Incoming>| {
                    std::future::ready(Ok::<_, std::convert::Infallible>(reply(&request, &body)))
                });
                let connection = http1::Builder::new()
                    .keep_alive(false)
                    .serve_connection(TokioIo::new(socket), service);
                let _ = tokio::time::timeout(std::time::Duration::from_secs(4), connection).await;
            })
            .map_err(error)?;
    }
}

fn reply(request: &Request<Incoming>, body: &Bytes) -> Response<Full<Bytes>> {
    let valid_hash = request.uri().query().is_some_and(|query| {
        query_entries(query)
            .iter()
            .any(|(key, value)| *key == "info_hash" && percent_decode(value).len() == 20)
    });
    if request.uri().path() == "/announce" && valid_hash {
        return Response::new(Full::new(body.clone()));
    }
    let mut response = Response::new(Full::new(Bytes::new()));
    *response.status_mut() = StatusCode::NOT_FOUND;
    response
}

fn tracker_reply(peers: Vec<u8>) -> Vec<u8> {
    encode(&BencValue::Dict(
        [
            (b"interval".to_vec(), BencValue::Int(30)),
            (b"complete".to_vec(), BencValue::Int(2)),
            (b"incomplete".to_vec(), BencValue::Int(0)),
            (b"peers".to_vec(), BencValue::Bytes(peers)),
        ]
        .into(),
    ))
}

pub(crate) struct RunDirectory(PathBuf);

impl RunDirectory {
    pub(crate) fn new(label: &str) -> Result<Self, HarnessError> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(error)?
            .as_nanos();
        let name = format!("tr-{label}-{}-{nanos}", std::process::id());
        let path = std::env::temp_dir().canonicalize()?.join(name);
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        Ok(Self(path))
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    pub(crate) fn name(&self) -> Result<&str, HarnessError> {
        self.0
            .file_name()
            .and_then(OsStr::to_str)
            .ok_or_else(|| error("invalid fixture directory name"))
    }
}

impl Drop for RunDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn daemon_command(
    target: Target,
    options: &LaunchOptions,
    platform: &str,
    uid: &str,
    env: &EnvMode,
    tmpfs: bool,
) -> Result<Command, HarnessError> {
    let base = oracle::command(target, options, env)?;
    let mut run = Command::new(base.get_program());
    run.args([
        "run",
        "--platform",
        platform,
        "--cpus=2",
        "--memory=2048m",
        "--user",
        uid,
    ]);
    run.args([
        "--publish=127.0.0.1::9091",
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
    ]);
    if tmpfs {
        run.args(["--tmpfs", "/tmp:rw,size=1536m,mode=1777"]);
    }
    run.args(base.get_args().skip(1).filter(|arg| *arg != "--rm"));
    Ok(run)
}

pub(super) fn docker(command: &mut Command) -> Result<String, HarnessError> {
    let output = command.output()?;
    ensure(
        output.status.success(),
        format!(
            "Docker {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ),
    )?;
    Ok(String::from_utf8(output.stdout)
        .map_err(error)?
        .trim()
        .to_owned())
}

pub(super) fn cleanup(args: &[&str]) {
    let _ = Command::new("docker")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub(super) struct Network(pub(super) String);

impl Drop for Network {
    fn drop(&mut self) {
        cleanup(&["network", "rm", &self.0]);
    }
}

pub(super) fn time_dh() -> Result<f64, HarnessError> {
    let primed = Dh768::from_private([19; 20]).public_key();
    let t0 = Instant::now();
    for tag in 1..=128_u8 {
        let alice = Dh768::from_private([tag; 20]);
        std::hint::black_box(alice.public_key());
        std::hint::black_box(alice.shared_secret(&primed).map_err(error)?);
    }
    Ok(t0.elapsed().as_secs_f64() * 1000.0 / 128.0)
}

pub(super) fn median(values: impl Iterator<Item = f64>) -> f64 {
    let mut values: Vec<_> = values.collect();
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(f64::NAN)
}
