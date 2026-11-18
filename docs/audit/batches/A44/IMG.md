# A44 IMG notes (image improvements)

## Item 1: OCI labels (done)
`docker/daemon/Dockerfile` runtime stage: added `org.opencontainers.image.{title,description,licenses,revision}` in one `LABEL` after the existing `org.rusty-transmission.git-*` label (unchanged). `revision` = the existing `GIT_COMMIT` build arg. `licenses` = `GPL-2.0-only OR GPL-3.0-only` (COPYING: GPLv2 or GPLv3, "or any future license endorsed by Mnemosyne LLC"; SPDX has no expression for the last part). The source hash is computed in the builder stage from files, so labels cannot enter it; the source-hash logic is untouched.
Left out on purpose: `source` (the only URL in the repo is the upstream submodule in `.gitmodules`, not this project; none invented), `created` (a date build arg would make otherwise identical rebuilds differ and docker-ci builds would carry none), `vendor`. `scripts/docker-build.sh` unchanged.
Check: `docker build --check -f docker/daemon/Dockerfile .` -> "Check complete, no warnings found" (`ci-logs/img-A44-IMG-check.log`). No image was built (COORD builds at the cell gate; gate: `docker image inspect -f '{{json .Config.Labels}}'` shows the four labels).

## Assessment 2: PUID/PGID
Facts: Dockerfile ends `USER $UID:$GID` (1000:1000, build args); entrypoint runs unprivileged and dies if /config is not writable; `docker run --user N:N` with volumes owned by N already works and is smoke-tested (docker-smoke step 5b). A process that starts non-root cannot change its uid, so env-driven PUID/PGID (linuxserver style) is only possible by starting as root, fixing ownership, then dropping privileges (`setpriv` is already in debian:trixie-slim, no new package). That removes the guarantee that the image never runs as root and `Config.User` is non-root (smoke step 1 asserts it).
Verdict: cannot be added without starting as root. Options:
- A. Keep as is; document `--user` / `--build-arg UID= GID=` (zero risk).
- B. Entrypoint guard: if `PUID`/`PGID` is set and differs from `id -u`/`id -g`, exit with a clear message pointing to `--user`; if equal, accept silently. Non-root design intact, helps users migrating from linuxserver images.
- C. Opt-in second target `FROM runtime AS puid` with `USER root` and an entrypoint wrapper (remap via `usermod/groupmod` or just `setpriv --reuid --regid --clear-groups`, chown /config /downloads /watch, then exec the normal entrypoint). Separate tag, default image unchanged. Costs: a second image to build and smoke, a root-running surface.
- D. Change default to root start: rejected (weakens design).
Recommendation: B now, C only if the OWNER wants linuxserver parity.

## Proposed unit (IMG-PUID, option B)
- Title: PUID/PGID guard in the container entrypoint.
- Why: users set PUID/PGID expecting remapping; the image silently ignores them and then fails with permission errors.
- Where: `docker/daemon/entrypoint.sh` (new check before the /config test, ~8 lines), `scripts/docker-smoke.sh` (new step 5c: run with `-e PUID=4242 -e PGID=4242` as default user -> expect exit 1 and the message; with `-e PUID=1000 -e PGID=1000` -> healthy; with `--user 4242:4242 -e PUID=4242 -e PGID=4242` -> healthy), image docs line.
- Deps: none. Size: S.
- Gates: image build both platforms (`scripts/docker-build.sh`), `scripts/docker-smoke.sh` both platforms, docker-ci (entrypoint is in the source hash, so the hash changes).
- Option C variant adds: Dockerfile target `puid`, wrapper script, copy-sources.txt entry, smoke steps as root->drop (id -u of the daemon = PUID, files owned by PUID). Size M.

## Assessment 3: SBOM
Findings: 61 `[[package]]` names in Cargo.lock, 44 vendored dirs, builds are `--offline --locked` from `vendor/`. No cargo-sbom/cargo-cyclonedx/syft installed here and the builder image has no network-free way to get them (they are not vendored). BuildKit `docker build --sbom=true` needs the scanner image `docker/buildkit-syft-scanner` pulled from a registry: not offline, and the SBOM attestation does not survive `--load` into the local store (needs an image-index/registry or OCI output), so it does not fit scripts/docker-build.sh.
Options:
- A. Generate at build time in the builder stage: `cargo metadata --offline --locked --format-version 1` (works from vendor/, no network) piped through a `jq` filter (jq is in the runtime stage; add to builder apt list) producing CycloneDX 1.5 JSON: components = workspace-reachable packages (name, version, purl `pkg:cargo/<name>@<ver>`, license from metadata, sha256 from Cargo.lock `checksum`), dependencies graph from `.resolve.nodes`. Copy to `/usr/share/doc/transmission/sbom.cdx.json` and add label `org.rusty-transmission.sbom-file`. Generated after the source-hash step, from files already hashed, so the hash is unchanged. Runtime Debian packages (libcurl4t64, libssl3t64, jq, tzdata, ca-certificates, base) can be appended in the runtime stage from `dpkg-query -W -f` into the same file or a second `sbom-os.json`.
- B. Same filter run on the host by a script and committed: stale risk; rejected.
- C. BuildKit `--sbom` / external syft in CI: online only; mention as optional for the user's release pipeline.
Recommendation: A, with `cargo tree`-style restriction to `-p daemon -p utils` normal deps (use `cargo metadata --filter-platform` plus resolve graph walk from those two roots in jq, so dev/build-only crates are marked or excluded).

## Proposed unit (IMG-SBOM, option A)
- Title: CycloneDX SBOM inside the daemon image, generated offline.
- Why: handover phase-5 improvement; consumers can audit the vendored crate set and OS packages.
- Where: `docker/daemon/Dockerfile` (builder: `cargo metadata` + jq step after the build, copy to runtime; runtime: dpkg list), new `docker/daemon/sbom.jq` (add to `docker/daemon/copy-sources.txt` only if it must enter the hash and the builder COPY list; else COPY it alone in the builder), `scripts/docker-smoke.sh` step (file exists, valid JSON via jq, `bomFormat == "CycloneDX"`, component count >= number of Cargo.lock packages reachable, contains `daemon` and a known crate such as `serde`), `docker/daemon/Dockerfile.dockerignore` allow-list entry.
- Deps: none (touches Dockerfile; sequence after IMG labels merge).
- Size: M. Risks: jq filter correctness for renamed/duplicate crate versions (key by package id, not name); cargo metadata license field missing for some crates (emit `NOASSERTION` as a license entry omitted).
- Gates: image build both platforms, docker-smoke both platforms, docker-ci (hash must be unchanged for files outside sbom.jq), a determinism check (two builds give an identical sbom file).
