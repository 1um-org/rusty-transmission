# HK-36 note: docker-ci.sh / docker-build.sh image name and product-tag guard (B103-hk36)

Cause: `scripts/docker-ci.sh` read `IMAGE_REPO` for its stale check and smoke but called `scripts/docker-build.sh` without it; docker-build builds `${TAG_PREFIX}${IMAGE:-rusty-transmission/transmission}`. A gate run with only `IMAGE_REPO=swb-gdc` therefore built and retagged the product image `:arm64` and `:latest` (evidence: `git show bb8efb0b:ci-logs/gdc-B101g-try1.stdout`, `git show 32648f94:docs/audit/batches/B101/GATE2.md` F1).

Fix:
- docker-ci.sh: one name `REPO` = `IMAGE_REPO` or `IMAGE` (default product repo); both set and different -> `DOCKER-CI FAIL: IMAGE and IMAGE_REPO differ`, exit 2. `REPO` goes to docker-build.sh as `IMAGE=$REPO TAG_PREFIX=`, to the stale check and to the smoke (`$REPO:<arch>`).
- Guard in both scripts: repo `rusty-transmission/transmission` is refused (exit 2) unless `ALLOW_PRODUCT_TAG=1` (docker-ci's `DOCKER_CI_CHECK_ONLY` negative-check hook tags nothing and is exempt).
- `DRY_RUN=1` in both: prints resolved repo, tags and the `:latest` decision; builds and tags nothing; docker-ci does not touch its log.

Callers changed (scripts/ and docker/ have no other caller; real-torrent.sh untouched): `docs/docker.md` (commands now carry `ALLOW_PRODUCT_TAG=1`, cell example, flag text), `handover/owner-handover.md` and `handover/schedule-4.md` (final product docker-ci lines carry `ALLOW_PRODUCT_TAG=1`). Open: the COORD's gate wrappers (outside the repo tree) that build the product image on purpose must export the flag; ones using `IMAGE_REPO=swb-*` need nothing.

Product image ids (`docker images rusty-transmission/transmission`), before and after the checks: `arm64 d560810d7af5`, `latest d560810d7af5`, `amd64 cf1e960a8d81`; identical. No docker build, tag or removal was run. `bash -n` OK on both; shellcheck not installed.

Dry-run outputs (a worktree has no `upstream/web`, hence the harmless `find` line in docker-ci's hash):

```
## (a) IMAGE_REPO=swb-x only
10:38:47 # commit=3a7512010c13548b084dfb31ba37ee6e227cad1e dirty=dirty source-hash=2aa2535fbbdaae0e7d7fdce464bf73809f2df9bb112c36d67143fe6c698e040d
10:38:47 # DRY_RUN repo=swb-x allow_product_tag=0 platforms=linux/arm64 linux/amd64
10:38:47 DRY_RUN linux/arm64: docker-build IMAGE=swb-x TAG_PREFIX= -> swb-x:arm64; stale check and smoke on swb-x:arm64
10:38:47 DRY_RUN linux/amd64: docker-build IMAGE=swb-x TAG_PREFIX= -> swb-x:amd64; stale check and smoke on swb-x:amd64
10:38:47 DRY_RUN docker-build would tag swb-x:latest to the host-native arch image
DOCKER-CI PASS
rc=0
## (a2) IMAGE_REPO=swb-x, build script alone via IMAGE=swb-x
docker-build: DRY_RUN repo=swb-x allow_product_tag=0
docker-build: DRY_RUN would build linux/arm64 -> swb-x:arm64
docker-build: DRY_RUN would build linux/amd64 -> swb-x:amd64
docker-build: DRY_RUN would tag swb-x:latest from swb-x:arm64 (if that image exists)
rc=0
## (b) default, no flag
docker-ci: refusing to tag the product image rusty-transmission/transmission:* (set ALLOW_PRODUCT_TAG=1 to do it on purpose, or IMAGE_REPO=<other-repo>)
DOCKER-CI FAIL: product tag not allowed
rc=2
docker-build: refusing to tag the product image rusty-transmission/transmission:* (set ALLOW_PRODUCT_TAG=1 to build it on purpose, or IMAGE=<other-repo>)
rc=2
## (c) ALLOW_PRODUCT_TAG=1
10:38:51 # commit=3a7512010c13548b084dfb31ba37ee6e227cad1e dirty=dirty source-hash=2aa2535fbbdaae0e7d7fdce464bf73809f2df9bb112c36d67143fe6c698e040d
10:38:51 # DRY_RUN repo=rusty-transmission/transmission allow_product_tag=1 platforms=linux/arm64 linux/amd64
10:38:51 DRY_RUN linux/arm64: docker-build IMAGE=rusty-transmission/transmission TAG_PREFIX= -> rusty-transmission/transmission:arm64; stale check and smoke on rusty-transmission/transmission:arm64
10:38:51 DRY_RUN linux/amd64: docker-build IMAGE=rusty-transmission/transmission TAG_PREFIX= -> rusty-transmission/transmission:amd64; stale check and smoke on rusty-transmission/transmission:amd64
10:38:51 DRY_RUN docker-build would tag rusty-transmission/transmission:latest to the host-native arch image
DOCKER-CI PASS
rc=0
docker-build: DRY_RUN repo=rusty-transmission/transmission allow_product_tag=1
docker-build: DRY_RUN would build linux/arm64 -> rusty-transmission/transmission:arm64
docker-build: DRY_RUN would tag rusty-transmission/transmission:latest from rusty-transmission/transmission:arm64 (if that image exists)
rc=0
## (d) IMAGE and IMAGE_REPO differ
docker-ci: IMAGE_REPO=swb-x and IMAGE=swb-y differ; set one of them (one image name for build, check and smoke)
DOCKER-CI FAIL: IMAGE and IMAGE_REPO differ
rc=2
```
