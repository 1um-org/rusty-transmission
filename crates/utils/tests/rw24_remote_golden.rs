// RW-24 golden tests: `transmission-remote` output and request bytes against an in-process stub RPC server on 127.0.0.1.
// Not translated from upstream. Goldens live in tests/rw24_golden/; RW24_BLESS=1 rewrites them from the current binary.
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

const TORRENTS: &str = r#"[{"id":1,"name":"Ubuntu 22.04 desktop amd64.iso","addedDate":1700000000,"activityDate":1700000100,"doneDate":0,"startDate":1700000001,"dateCreated":1690000000,"bandwidthPriority":0,"comment":"a comment","creator":"Transmission/4.1.4","corruptEver":0,"desiredAvailable":1000,"downloadDir":"/downloads","downloadedEver":4700000000,"downloadLimit":100,"downloadLimited":true,"error":0,"errorString":"","eta":3600,"group":"grp1","hashString":"abcdef0123456789abcdef0123456789abcdef01","haveUnchecked":0,"haveValid":3133333333,"honorsSessionLimits":true,"isFinished":false,"isPrivate":false,"labels":["one","two words"],"leftUntilDone":1566666667,"magnetLink":"magnet:?xt=urn:btih:abcdef0123456789abcdef0123456789abcdef01&dn=x","peersConnected":25,"peersGettingFromUs":1,"peersSendingToUs":19,"peer-limit":50,"percentDone":0.5,"pieceCount":100,"pieceSize":262144,"rateDownload":1234,"rateUpload":56789,"recheckProgress":0,"secondsDownloading":3600,"secondsSeeding":61,"seedIdleMode":0,"seedIdleLimit":30,"seedRatioMode":0,"seedRatioLimit":2.0,"sizeWhenDone":4700000000,"source":"src","status":4,"totalSize":4700000000,"uploadedEver":123456789,"uploadLimit":50,"uploadLimited":false,"uploadRatio":1.5,"webseeds":["http://w.example/a"],"webseedsSendingToUs":0,"queuePosition":0,"pieces":"AAECAwQFBgcICQoLDA==","files":[{"name":"dir/file0.bin","length":4700000000,"bytesCompleted":2350000000}],"priorities":[0],"wanted":[true],"peers":[{"address":"10.0.0.1","port":6881,"clientName":"Transmission 4.1.4","flagStr":"UDE","progress":0.5,"rateToClient":1000,"rateToPeer":2000,"isUTP":false,"isEncrypted":true}],"trackerStats":[{"announceState":0,"downloadCount":12345,"hasAnnounced":true,"hasScraped":false,"host":"http://t0.example:6969","id":0,"isBackup":false,"lastAnnouncePeerCount":50,"lastAnnounceResult":"Success","lastAnnounceStartTime":1700000000,"lastAnnounceSucceeded":true,"lastAnnounceTime":1700000000,"lastAnnounceTimedOut":false,"lastScrapeResult":"","lastScrapeStartTime":0,"lastScrapeSucceeded":false,"lastScrapeTime":0,"lastScrapeTimedOut":false,"leecherCount":33,"nextAnnounceTime":1700001800,"nextScrapeTime":0,"scrapeState":0,"seederCount":1000,"tier":0}]},{"id":2,"name":"café €.mkv","addedDate":951782400,"activityDate":0,"doneDate":1700000000,"startDate":0,"dateCreated":0,"bandwidthPriority":1,"comment":"","creator":"","corruptEver":0,"desiredAvailable":0,"downloadDir":"/data/with space/","downloadedEver":1500,"downloadLimit":0,"downloadLimited":false,"error":2,"errorString":"tracker gave an error","eta":-1,"group":"","hashString":"abcdef0123456789abcdef0123456789abcdef02","haveUnchecked":0,"haveValid":1500,"honorsSessionLimits":false,"isFinished":true,"isPrivate":true,"labels":[],"leftUntilDone":0,"magnetLink":"magnet:?xt=urn:btih:abcdef0123456789abcdef0123456789abcdef02","peersConnected":0,"peersGettingFromUs":0,"peersSendingToUs":0,"peer-limit":200,"percentDone":1,"pieceCount":1,"pieceSize":16384,"rateDownload":0,"rateUpload":0,"recheckProgress":0,"secondsDownloading":0,"secondsSeeding":86400,"seedIdleMode":1,"seedIdleLimit":1,"seedRatioMode":2,"seedRatioLimit":0.1,"sizeWhenDone":1500,"source":"","status":6,"totalSize":1500,"uploadedEver":0,"uploadLimit":1234,"uploadLimited":true,"uploadRatio":0.0,"webseeds":[],"webseedsSendingToUs":0,"queuePosition":1,"pieces":"AA==","files":[{"name":"x.txt","length":1500,"bytesCompleted":1500}],"priorities":[1],"wanted":[false],"peers":[],"trackerStats":[]}]"#;

const SESSION: &str = r#"{"alt-speed-down":50,"alt-speed-enabled":false,"alt-speed-time-begin":540,"alt-speed-time-day":127,"alt-speed-time-enabled":true,"alt-speed-time-end":1020,"alt-speed-up":50,"cache-size-mib":4,"config-dir":"/config/dir","dht-enabled":true,"download-dir":"/downloads","encryption":"preferred","idle-seeding-limit":30,"idle-seeding-limit-enabled":false,"lpd-enabled":false,"peer-limit-global":200,"peer-port":51413,"pex-enabled":true,"port-forwarding-enabled":true,"rpc-version":18,"rpc-version-minimum":14,"seedRatioLimit":2.0,"seedRatioLimited":false,"speed-limit-down":100,"speed-limit-down-enabled":false,"speed-limit-up":100,"speed-limit-up-enabled":true,"start-added-torrents":true,"trash-original-torrent-files":false,"utp-enabled":true,"version":"4.1.4 (abcdef)"}"#;

const STATS: &str = r#"{"activeTorrentCount":3,"downloadSpeed":1234,"pausedTorrentCount":1,"torrentCount":4,"uploadSpeed":56789,"cumulative-stats":{"downloadedBytes":4700000000,"filesAdded":1,"secondsActive":3600,"sessionCount":12,"uploadedBytes":1500},"current-stats":{"downloadedBytes":123456789,"filesAdded":0,"secondsActive":59,"sessionCount":1,"uploadedBytes":999}}"#;

fn between<'a>(s: &'a str, a: &str) -> Option<&'a str> {
    let i = s.find(a)? + a.len();
    Some(&s[i..])
}

fn answer(body: &str) -> String {
    let tag: String = between(body, "\"tag\":")
        .map(|r| {
            r.trim_start()
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect()
        })
        .unwrap_or_default();
    let args = if body.contains("torrent-get") {
        format!("{{\"torrents\":{TORRENTS}}}")
    } else if body.contains("session-get") {
        SESSION.to_string()
    } else if body.contains("session-stats") {
        STATS.to_string()
    } else {
        "{}".to_string()
    };
    let tag = if tag.is_empty() {
        String::new()
    } else {
        format!(",\"tag\":{tag}")
    };
    format!("{{\"arguments\":{args},\"result\":\"success\"{tag}}}")
}

struct Stub {
    port: u16,
    log: Arc<Mutex<Vec<String>>>,
}

fn start_stub(challenge: bool) -> Stub {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let log = Arc::new(Mutex::new(Vec::new()));
    let log2 = log.clone();
    std::thread::spawn(move || {
        for conn in l.incoming() {
            let Ok(mut c) = conn else { continue };
            let mut data = Vec::new();
            let mut tmp = [0u8; 4096];
            while let Ok(n) = c.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                data.extend_from_slice(&tmp[..n]);
                let Some(h) = data.windows(4).position(|w| w == b"\r\n\r\n") else {
                    continue;
                };
                let head = String::from_utf8_lossy(&data[..h]).to_string();
                let clen = head
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                    })
                    .unwrap_or(0);
                if data.len() < h + 4 + clen {
                    continue;
                }
                let body = String::from_utf8_lossy(&data[h + 4..h + 4 + clen]).to_string();
                let mut norm = String::new();
                for line in head.lines() {
                    if line.to_ascii_lowercase().starts_with("host:") {
                        norm.push_str("Host: 127.0.0.1:PORT\n");
                    } else if line.to_ascii_lowercase().starts_with("accept-encoding:") {
                        norm.push_str("Accept-Encoding: <supported>\n");
                    } else {
                        norm.push_str(line);
                        norm.push('\n');
                    }
                }
                log2.lock().unwrap().push(format!("{norm}\n{body}\n---\n"));
                let lower = head.to_ascii_lowercase();
                let resp = if challenge && !lower.contains("\nauthorization:") {
                    "HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"x\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
                } else if lower.contains("x-transmission-session-id:") {
                    let b = answer(&body);
                    format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}", b.len())
                } else {
                    "HTTP/1.1 409 Conflict\r\nX-Transmission-Session-Id: rw24session\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
                };
                let _ = c.write_all(resp.as_bytes());
                break;
            }
        }
    });
    Stub { port, log }
}

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/rw24_golden")
        .join(name)
}

fn check(name: &str, args: &[&str]) {
    check_with(name, args, false, false);
}

// `challenge`: the stub answers 401 + WWW-Authenticate until the request carries an Authorization header.
// `refused`: nothing listens on the port (the stub's port is closed again before the run).
// Replace the port only where it is a port: after the host `127.0.0.1:` (HK-33). A plain
// replace of the digits also hit data such as the hashString "abcdef0123456789" with port 3456.
fn norm_port(s: &str, port: u16) -> String {
    s.replace(&format!("127.0.0.1:{port}"), "127.0.0.1:PORT")
}

#[test]
fn norm_port_only_in_port_context() {
    assert_eq!(
        norm_port("\"hashString\": \"abcdef0123456789\"", 3456),
        "\"hashString\": \"abcdef0123456789\""
    );
    assert_eq!(
        norm_port(
            "http://127.0.0.1:3456/transmission/rpc/ 3456 abcdef0123456789",
            3456
        ),
        "http://127.0.0.1:PORT/transmission/rpc/ 3456 abcdef0123456789"
    );
    assert_eq!(
        norm_port("Host: 127.0.0.1:3456", 3456),
        "Host: 127.0.0.1:PORT"
    );
}

fn check_with(name: &str, args: &[&str], challenge: bool, refused: bool) {
    let stub = start_stub(challenge);
    let port = if refused {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    } else {
        stub.port
    };
    let out = Command::new(env!("CARGO_BIN_EXE_transmission-remote"))
        .arg(format!("127.0.0.1:{port}"))
        .args(args)
        .env("TZ", "UTC")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let got = format!(
        "args: {}\nexit: {}\n--- stdout\n{}--- stderr\n{}--- requests\n{}",
        args.join(" "),
        out.status.code().unwrap_or(-1),
        norm_port(&String::from_utf8_lossy(&out.stdout), port),
        norm_port(&String::from_utf8_lossy(&out.stderr), port),
        stub.log.lock().unwrap().concat()
    );
    let p = golden_path(name);
    if std::env::var("RW24_BLESS").is_ok() {
        std::fs::write(&p, &got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    assert_eq!(got, want, "golden {name}");
}

#[test]
fn golden_list() {
    check("list.txt", &["-l"]);
}

#[test]
fn golden_list_json() {
    check("list_json.txt", &["-j", "-l"]);
}

#[test]
fn golden_session_info() {
    check("si.txt", &["-si"]);
}

#[test]
fn golden_session_stats() {
    check("st.txt", &["-st"]);
}

#[test]
fn golden_torrent_info() {
    check("info.txt", &["-t", "1,2", "-i"]);
}

#[test]
fn golden_torrent_info_files_peers_trackers() {
    check("info_fpt.txt", &["-t", "1", "-if", "-ip", "-it"]);
}

#[test]
fn golden_session_set_and_auth() {
    check_with(
        "auth_set.txt",
        &["-n", "user:pw", "--no-torrent-done-script", "-d", "100"],
        true,
        false,
    );
}

#[test]
fn golden_auth_password_with_colon() {
    check_with("auth_colon.txt", &["-n", "u:p:w", "-l"], true, false);
}

#[test]
fn golden_auth_user_only() {
    check_with("auth_user_only.txt", &["-n", "u", "-l"], true, false);
}

#[test]
fn golden_auth_missing_is_401() {
    check_with("auth_401.txt", &["-l"], true, false);
}

#[test]
fn golden_connection_refused() {
    check_with("refused.txt", &["-l"], false, true);
}

#[test]
fn golden_session_set_on() {
    check(
        "set_s1.txt",
        &[
            "-p",
            "5000",
            "-P",
            "-o",
            "-x",
            "-y",
            "-m",
            "-e",
            "8",
            "-er",
            "-gsr",
            "1.5",
            "-gisl",
            "10",
            "-c",
            "/inc",
            "--utp",
            "--alt-speed",
            "--alt-speed-scheduler",
            "--torrent-done-script",
            "/bin/x",
            "--torrent-done-seeding-script",
            "/bin/y",
            "--trash-torrent",
            "--start-paused",
        ],
    );
}

#[test]
fn golden_session_set_off() {
    check(
        "set_s2.txt",
        &[
            "-O",
            "-X",
            "-Y",
            "-M",
            "-ep",
            "--no-global-seedratio",
            "--no-global-idle-seeding-limit",
            "--no-utp",
            "--no-alt-speed",
            "--no-alt-speed-scheduler",
            "-C",
            "--no-torrent-done-script",
            "--no-torrent-done-seeding-script",
            "--no-trash-torrent",
            "--no-start-paused",
        ],
    );
}

#[test]
fn golden_session_set_values() {
    check(
        "set_s3.txt",
        &[
            "--encryption-tolerated",
            "--alt-speed-downlimit",
            "5",
            "--alt-speed-uplimit",
            "6",
            "--alt-speed-time-begin",
            "0930",
            "--alt-speed-time-end",
            "1700",
            "--alt-speed-days",
            "1-5",
            "--preferred-transports",
            "utp,tcp",
        ],
    );
}

#[test]
fn golden_session_limits_on() {
    check(
        "set_s4.txt",
        &[
            "-d",
            "100",
            "-u",
            "50",
            "-pr",
            "20",
            "--sequential-download",
            "3",
        ],
    );
}

#[test]
fn golden_session_limits_off() {
    check("set_s5.txt", &["-D", "-U", "--no-sequential-download"]);
}

#[test]
fn golden_torrent_set_on() {
    check(
        "set_t1.txt",
        &[
            "-t",
            "1",
            "-d",
            "100",
            "-u",
            "50",
            "-pr",
            "20",
            "--honor-session",
            "--seedratio",
            "2.5",
            "--idle-seeding-limit",
            "9",
            "--tracker-add",
            "http://a",
            "--tracker-add",
            "http://b",
            "--tracker-remove",
            "3",
            "--sequential-download",
            "3",
        ],
    );
}

#[test]
fn golden_torrent_set_off() {
    check(
        "set_t2.txt",
        &[
            "-t",
            "1",
            "-D",
            "-U",
            "--no-honor-session",
            "--seedratio-default",
            "--default-idle-seeding-limit",
            "-g",
            "1-2",
            "-G",
            "3",
            "--priority-high",
            "4",
            "--priority-normal",
            "5",
            "--priority-low",
            "6",
            "--bandwidth-low",
            "-L",
            "a,b",
            "--bandwidth-group",
            "g1",
            "--no-sequential-download",
        ],
    );
}

#[test]
fn golden_torrent_set_unlimited() {
    check(
        "set_t3.txt",
        &[
            "-t",
            "1",
            "--no-seedratio",
            "--no-idle-seeding-limit",
            "--bandwidth-high",
            "--no-bandwidth-group",
        ],
    );
}

#[test]
fn golden_torrent_set_normal() {
    check("set_t4.txt", &["-t", "1", "--bandwidth-normal", "-pr", "5"]);
}

#[test]
fn golden_session_set_errors() {
    check(
        "set_e1.txt",
        &["-pr", "x", "-e", "y", "-gsr", "z", "-gisl", "q"],
    );
}

#[test]
fn golden_torrent_set_errors() {
    check(
        "set_e2.txt",
        &["-t", "1", "-tr", "x", "-sr", "y", "-isl", "z"],
    );
}

#[test]
fn golden_add_magnet_set() {
    check(
        "set_add.txt",
        &[
            "-a",
            "magnet:?xt=urn:btih:abcdef0123456789abcdef0123456789abcdef01",
            "--sequential-download",
            "2",
            "-g",
            "1",
            "-G",
            "2",
            "-L",
            "a",
            "--tracker-add",
            "http://a",
            "--bandwidth-high",
            "--priority-low",
            "3",
            "--bandwidth-group",
            "g",
        ],
    );
}

#[test]
fn golden_torrent_remove() {
    check("req_r.txt", &["-t", "1", "-r"]);
}

#[test]
fn golden_torrent_remove_delete() {
    check("req_rd.txt", &["-t", "1", "--remove-and-delete"]);
}

#[test]
fn golden_torrent_start() {
    check("req_start.txt", &["-t", "1", "-s"]);
}

#[test]
fn golden_torrent_stop() {
    check("req_stop.txt", &["-t", "1", "-S"]);
}

#[test]
fn golden_torrent_verify() {
    check("req_v.txt", &["-t", "1", "-v"]);
}

#[test]
fn golden_torrent_reannounce() {
    check("req_reannounce.txt", &["-t", "1", "--reannounce"]);
}

#[test]
fn golden_port_test() {
    check("req_pt.txt", &["-pt"]);
}

#[test]
fn golden_blocklist_update() {
    check("req_bl.txt", &["--blocklist-update"]);
}

#[test]
fn golden_list_groups() {
    check("req_groups.txt", &["--list-groups"]);
}

#[test]
fn golden_exit_session() {
    check("req_exit.txt", &["--exit"]);
}

#[test]
fn golden_torrent_move() {
    check("req_move.txt", &["-t", "1", "--move", "/x"]);
}

#[test]
fn golden_torrent_find() {
    check("req_find.txt", &["-t", "1", "--find", "/y"]);
}

#[test]
fn golden_torrent_rename() {
    check(
        "req_rename.txt",
        &["-t", "1", "--path", "foo", "--rename", "bar"],
    );
}
