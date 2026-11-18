# HK-15 fixer note
- entrypoint.sh: PUID/PGID set and different from `id -u`/`id -g` -> exit 1, message points to `--user`; equal accepted; check runs before the /config test; no root start.
- docker-smoke.sh: new step 5c (PUID=4242/PGID=4242 default user -> exit 1 + message; PUID=1000/PGID=1000 healthy; `--user 4242:4242` + PUID/PGID=4242 healthy).
- docs/docker.md: PUID/PGID paragraph and smoke description.
- Tests: `bash -n`/`sh -n`; guard run on host shell (PUID=4242 -> rc 1, equal values pass the guard); step 5c runs in the HKIMG arm64 smoke (ci-logs/smoke-A47-HKIMG-arm64.log).
