# Phase 4 UA: real-torrent acceptance script (`scripts/real-torrent.sh`), local validation

Run 2026-11-16 (host macOS, Docker, both images aarch64; Rust daemon = `target/linux/release/transmission-daemon`, 3 887 960 bytes, built 22:51; reference = `rusty-transmission/reference:4.1.4`). Tool input for the coordinator. Per D-168 nothing here touched a public tracker, swarm, website or DHT node: the selftest runs on an `--internal` Docker network `ua-net` (checked and logged on every run). **X8 (public download) is NOT done**; this unit delivers and validates the script that does it.

Files: `scripts/real-torrent.sh` (orchestration), `tools/realtorrent/rt_driver.py` (helper: bencode/info-hash, RPC flow, checksums, selftest payload; runs in a container on the test network, or on the host with `python3 -I` for `info`, `settings`, `compare`). Logs: `ci-logs/real-torrent-selftest-both.log`, `-selftest-seeder-rust.log`, `-selftest-webseed-rust.log`, and the two negative tests `-neg-infohash.log`, `-neg-checksum.log`. Machine readable results (not committed): `target/real-torrent/<tag>/result-<impl>.json`.

## 0. Default torrent (the public acceptance test)

| field | value |
|---|---|
| name | Sintel (Blender Foundation open movie), 11 files, 129 302 391 bytes; `Sintel.mp4` 129 241 752 bytes, ten `Sintel.<lang>.srt` subtitles, `poster.jpg` |
| piece length | 131 072 (128 KiB) |
| source (.torrent) | https://webtorrent.io/torrents/sintel.torrent (linked from the webtorrent.io home page); committed copy `tools/realtorrent/sintel.torrent`, sha256 `4c8fdad0414b4767546a0f92fe3d660a66edc32471874e7a1cfa97120317b84a`, checked by the script before use |
| info-hash | `08ada5a7a6183aae1e09d831df6748d566095a10` (computed with `rt_driver.py info`; the script requires it) |
| web seed | `https://webtorrent.io/torrents/` (BEP 19; checked on 2026-11-16: all 11 files answer HTTP 200 at `…/torrents/Sintel/<file>` with the exact sizes of the torrent; headers only, no payload downloaded) |
| tracker | `udp://tracker.leechers-paradise.org:6969` (from the torrent; may be dead, the web seed and DHT/PEX cover it) |
| licence | Creative Commons Attribution 3.0 (Blender Foundation); project and credits: https://durian.blender.org/ |
| publisher checksums | none obtained: the Internet Archive item `Sintel` (https://archive.org/details/Sintel, `Sintel_files.xml` fetched and read) is a different 1.8 GB item with different files (`sintel-2048-*`), not usable |
| infohash cross-check | **not independent.** The info-hash comes from the webtorrent.io .torrent only; a web search for the hash found no second source, and the durian.blender.org page carries no torrent or magnet link. The check guards the committed file, not the publisher. A second source remains an open item for the user. |

Candidates considered: (1) Sintel, chosen: small enough, multi-file, CC BY 3.0, web seed reachable. (2) The IA `Sintel` item: CC-licensed, has IA web seeds, but 1.8 GB (over the size limit) and 12 files. (3) An IA public-domain item (`<id>_archive.torrent` plus `<id>_files.xml`, see section 1), not fetched: only needed if Sintel is rejected.

## 1. Usage for the real run

```
scripts/real-torrent.sh                 # public test, default torrent (section 0); Rust and reference daemons
scripts/real-torrent.sh <image>         # Phase 5: the Rust daemon runs from <image>
```

Optional env: `DEADLINE=1800`, `IMPL=both` (default), `KEEP=1`. Own torrent: `TORRENT_URL=https://<host>/<path>/<id>_archive.torrent EXPECT_INFOHASH=<40 hex digits, from a trusted second source> EXPECT_CHECKSUMS=/path/to/checksums.txt scripts/real-torrent.sh`. Cost of the default run: about 129 MB downloaded per implementation (reference, then Rust) from the web seed, a few minutes each; up to about 260 MB of Docker volumes at a time; containers, volumes and network removed on every exit path. The last line is `REAL-TORRENT PASS` or `REAL-TORRENT FAIL: <reason>`; exit 0 only on PASS (Ctrl-C, timeouts, missing images and info-hash mismatch are FAIL).

Inputs (all env, `scripts/real-torrent.sh --help` prints them): `TORRENT_URL` (fetched on the host with curl, 60 s) or `TORRENT_FILE` (default: `tools/realtorrent/sintel.torrent`); `EXPECT_INFOHASH` (default: the Sintel hash, only when no torrent is given; required otherwise; compared before any container starts, and again by the driver before `torrent_add`); `EXPECT_CHECKSUMS` (optional, lines `<algo> <hash> <path>`, algo is any hashlib name or `crc32`, path relative to the torrent's top directory, `#` comments and blank lines allowed; files in the torrent but not in the list and list entries not in the torrent are logged, not failed; at least one entry must match and none may mismatch); `IMPL=rust|ref|both` (default both; the cross-check needs both); `BIN_DIR` (default `target/linux/release`, mounted read-only at `/rt` in `RS_RUN_IMAGE`, default `rusty-transmission/dev:latest`) or `IMAGE` (Phase 5: a runtime image containing `transmission-daemon` on `PATH`; BIN_DIR is then ignored); `REF_IMAGE` (default `rusty-transmission/reference:4.1.4`; also the driver image, it needs python3 and coreutils `timeout`, override with `DRIVER_IMAGE`); `NETWORK` (attach to an existing network; default is a fresh normal bridge `ua-real-<tag>`, removed at the end); `DEADLINE` (default 1800 s per implementation); `KEEP=1` (leave everything for inspection); `TAG`; `DHT/PEX/LPD/UTP` (real-run discovery settings, defaults 1/1/0/1; forced to 0 in the selftest).

Per implementation (reference first, then Rust): fresh volumes and container (`ua-ref`, `ua-rust`), settings from `docker/swarm/settings.json` plus the overrides above, wait for RPC, `torrent_add` (base64 metainfo, session-id handshake), poll every 0.5 s, log every 5 s (progress, peers connected and sending, web seeds sending, rate, bytes), then at 100 % `torrent_verify` and wait until checking ends, and require: `percentDone` 1, `haveValid` = total size, `error` 0, `corruptEver` 0, RPC file count and per-file `bytes_completed`, every file present with the right size, no leftover `.part` file, SHA-256 of every file (plus the algorithms in EXPECT_CHECKSUMS) against the list, `torrent_stop` reaching status stopped. Then `docker stop` (SIGTERM to the daemon, PID 1) and the exit code must be 0; the daemon log tail goes into the log; container and volumes are removed. Finally per-file SHA-256 must be identical between the two implementations. Output ends with `REAL-TORRENT PASS` or `REAL-TORRENT FAIL: <reasons>` (exit 0 / 1). The trap removes containers, volumes and the network on any exit (unless `KEEP=1`).

Notes for the real run: the daemons' RPC port is never published; incoming peer connections are not possible (no published peer port, no port forwarding), so the peers are outbound-only, web seeds and trackers work normally. Run order is sequential, the second implementation therefore sees the swarm after the first (it may find more seeds, never fewer for this purpose). Reference needs the image from the U5 base; Phase 5 passes `IMAGE=<final image>` for the Rust side.

**Suggested public-domain source class (nothing was downloaded).** An Internet Archive item that is explicitly public domain (for example a NASA or other public-domain US government audio/image/text collection item, or a Public Domain Mark item) with several files and a total of a few tens of MB. IA publishes, for every item `<id>`: the torrent `https://archive.org/download/<id>/<id>_archive.torrent` (web seeds are IA's own servers, so it completes even with no peers) and the file list with checksums `https://archive.org/download/<id>/<id>_files.xml` (per file `md5`, `crc32`, `sha1`). Convert with a one-liner, for example `python3 -c 'import sys,xml.etree.ElementTree as E; [print("sha1", f.findtext("sha1"), f.get("name")) for f in E.parse(sys.argv[1]).getroot() if f.findtext("sha1")]' <id>_files.xml > checksums.txt` (files not in the torrent are only noted). Record item URL, licence statement and the info-hash (take it from the item page or compute with `python3 -I tools/realtorrent/rt_driver.py info x.torrent`, and obtain it independently, otherwise the check proves nothing). Pick an item whose torrent has no more than a few hundred MB; avoid items marked `private` and items under copyright restrictions. The selection and the licence record belong to the user or Phase 5.

## 2. Selftest (`--local-selftest [--variant both|seeder|webseed]`)

Builds on `ua-net` (internal): `ua-tracker` (`tools/swarm/tracker.py`, interval 10 s), `ua-web` (`tools/swarm/webseed.py`, Range support, per-client byte counters; serves the `ua-payload` volume), `ua-seeder` (reference daemon seeding the payload, listed by the tracker before the test starts). Payload `ua-selftest`: 7 files, 31 659 427 bytes, piece 256 KiB (121 pieces), generated by seeded `random.Random`: `a.bin` 9 437 189, `sub/b.bin` 7 654 321, `sub/deep/c.dat` 5 000 017, `d.txt` 1 234 567, `e.bin` 4 999 999, `sub/odd name ü.bin` 3 333 333 (space and non-ASCII in a web seed URL), `one.bin` 1. Torrent made by `transmission-create` (announce `http://ua-tracker:6969/announce`, `-w http://ua-web:8080/`); info-hash `0bb38b28bee19cc156b837ac10094f1786519b38` (same with or without the web seed). `EXPECT_CHECKSUMS` is written from the source files (sha256). `both` throttles the web seed to 400 kB/s per connection so the seeder's peer connection carries data too.

### 2.1 Results

| variant | impl | to 100 % | from peers (bytes, sampled) | from web seed (server count) | verify | checks | SIGTERM exit | result |
|---|---|---|---|---|---|---|---|---|
| both (seeder + web seed) | reference | 12.1 s | 17 454 499 | 14 204 928 | 0.10 s | all ok | 0 | PASS |
| both | **Rust** | 11.6 s | 17 749 411 | 13 910 016 | 0.12 s | all ok | 0 | PASS |
| seeder only | Rust | 12.1 s | 31 659 427 | none (no web seed) | 0.10 s | all ok | 0 | PASS |
| web seed only | Rust | 3.5 s | none (no seeder) | 31 659 427 | 0.10 s | all ok | 0 | PASS |

All rows: `percentDone` 1, `haveValid` 31 659 427 of 31 659 427, `error` 0, `corruptEver` 0, 7 of 7 files with the right size, no leftover files, SHA-256 of all 7 files equal to the source list (7 matched, 0 mismatched). `both`: the per-file SHA-256 are identical between the reference and the Rust daemon (`compared 7 files: SHA-256 identical`). `downloaded_ever` equals the total in every run. The 12 s of the peer runs is the seeder's 10 s rechoke start-up latency (same for the reference, see U5-swarm.md section 2); web-seed-only needs no rechoke. Rust is on par with the reference (11.6 s against 12.1 s).

Verify time is about 0.1 s because the data are in the page cache (`verify-ran` confirms the status passed through checking). Sampled peer bytes are sums of `bytes_to_client` seen every 0.5 s, so slightly below the real value; the web seed numbers are the server's counts.

### 2.2 The script itself fails when it should

- `neg-infohash` (`TORRENT_FILE` with a wrong `EXPECT_INFOHASH`): `REAL-TORRENT FAIL: info-hash 0bb3... differs from EXPECT_INFOHASH 0000... (nothing was added)`, no daemon started.
- `neg-checksum` (`UA_BAD_CHECKSUM=1` selftest hook corrupts the first expected hash): `CHECK FAIL expected-checksums: 6 matched, 1 mismatched: sha256 a.bin ...` then `REAL-TORRENT FAIL: rust: download/verify checks failed`.
- First draft run: `torrent_stop` right after the RPC returns still shows `seeding` for both daemons (the pause is applied a moment later on the session thread); the script now polls up to 10 s for stopped. Identical in the reference, not a finding.

### 2.3 Leftovers

After every run `docker ps -a`, `docker network ls` and `docker volume ls` show no `ua-*` object (checked after each of the runs above). The helper directory `target/real-torrent/<tag>/` stays on the host (git-ignored, `target/`).

## 3. Findings

None. The Rust daemon passed every selftest variant, including the multi-source one (peer and web seed together) and a clean SIGTERM exit 0. Caveat: the binary tested is the `22:51` build, which predates the F-U5-1 / F-U5-2 fix commit (`7a83ee1`, 23:11) if it was not rebuilt since; F-U5-1 is intermittent under multi-peer transfers and did not trigger in the five Rust downloads here (single seeder peer plus web seed). Rerun the selftest on the rebuilt binary before closing the phase (`scripts/real-torrent.sh --local-selftest`, about 1 minute; add `--variant seeder` and `--variant webseed` with `IMPL=rust`).

Limits: the local payload is random data (the real run covers real file types, long names, many small files, real tracker/web-seed behaviour); peers are outbound-only in a real run; no uTP/DHT in the selftest (internal network has no route, see U5-swarm.md section 2.4).

## 4. UA2 revision: one-command public test and local validation (2026-11-16)

Changes: no-argument run against the default torrent (section 0; `tools/realtorrent/sintel.torrent` committed, file sha256 checked, `EXPECT_INFOHASH` defaulted); first positional argument = image (same as `IMAGE=`, wins over the env); `--help` prints the header; the verdict is exactly the last output line `REAL-TORRENT PASS` / `REAL-TORRENT FAIL: <reason>` (no timestamp prefix); SIGINT, SIGTERM and SIGHUP are trapped and reported as FAIL (130/143/129), the EXIT trap still removes containers, volumes and network (not tested by sending a real Ctrl-C, see below).

Validation, run locally (no public network; the default-torrent run was made on an internal network, see below). Log of these runs: `ci-logs/real-torrent-p4-ua2.log`.

| run | result | exit |
|---|---|---|
| `--local-selftest` (both) | PASS, 7 files, SHA-256 identical ref/rust | 0 |
| `--local-selftest --variant seeder` | PASS | 0 |
| `--local-selftest --variant webseed` | PASS | 0 |
| `DEADLINE=1 --local-selftest` (forced: timeout) | FAIL, reference and Rust both | 1 |
| `UA_BAD_CHECKSUM=1 --local-selftest --variant seeder` (forced: bad expected hash) | FAIL, `CHECK FAIL` on both | 1 |
| no args, `EXPECT_INFOHASH=0000…` (wrong info-hash) | FAIL, `nothing was added`, no container started | 1 |
| `scripts/real-torrent.sh no-such-image:p5` | FAIL, `IMAGE … not found` | 1 |
| `TORRENT_FILE=… ` without `EXPECT_INFOHASH` | FAIL, `EXPECT_INFOHASH is required …` | 1 |
| no args, `NETWORK=` an `--internal` network with no route (`IMPL=ref`, `DEADLINE=20`): default torrent fetched and info-hash matched, web seed unreachable | FAIL on the deadline, after `CHECK ok torrent` | 1 |
| `--help` | prints the header, exit 0; `--bogus` and two image arguments: usage error | 0 / 2 / 2 |
| `bash -n` (also `/bin/bash` 3.2 on this host) | OK | |

After every run `docker ps -a`, `docker volume ls` and `docker network ls` showed no `ua-*` object.

Not done here, by design or not possible locally: the public run of the default torrent (the user's step: `scripts/real-torrent.sh`, contacts the web seed, tracker and DHT); a Phase 5 run with `IMAGE=` (the final image does not exist yet); a real SIGINT (only the trap code path exists; the offline run exercised FAIL + cleanup, not an interrupt). The Rust binary used in the selftests is `target/linux/release/transmission-daemon` as it was on disk (dated 03:33, not rebuilt for this unit).
