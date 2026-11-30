# C++ reference (oracle) for the port: Transmission 4.1.4 built from upstream/.
# Build from repo root:
#   docker build -f docker/reference/Dockerfile -t rusty-transmission/reference:4.1.4 .
FROM debian:trixie-slim
ARG JOBS=4
RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential cmake ninja-build pkg-config git ca-certificates \
      libssl-dev libcurl4-openssl-dev python3 gdb locales \
 && for l in da_DK fr_FR ru_RU; do echo "$l.UTF-8 UTF-8" >> /etc/locale.gen; done \
 && locale-gen \
 && rm -rf /var/lib/apt/lists/*
# Source tree stays in the image so tests can be re-run with ctest.
COPY upstream /opt/transmission-src
WORKDIR /opt/transmission-src
# web/public_html holds upstream's prebuilt assets; REBUILD_WEB=OFF uses them as-is.
RUN printf '\nset_source_files_properties(variant-json.cc PROPERTIES COMPILE_OPTIONS "-ffp-contract=off")\n' >> libtransmission/CMakeLists.txt \
 && cmake -S . -B /opt/transmission-build -G Ninja \
      -DCMAKE_BUILD_TYPE=RelWithDebInfo \
      -DCMAKE_C_FLAGS_RELWITHDEBINFO="-O2 -g -DNDEBUG" \
      -DCMAKE_CXX_FLAGS_RELWITHDEBINFO="-O2 -g -DNDEBUG" \
      -DCMAKE_INSTALL_PREFIX=/usr/local \
      -DENABLE_DAEMON=ON -DENABLE_UTILS=ON -DENABLE_TESTS=ON \
      -DENABLE_GTK=OFF -DENABLE_QT=OFF -DENABLE_MAC=OFF -DENABLE_CLI=OFF \
      -DENABLE_NLS=OFF -DINSTALL_DOC=OFF -DINSTALL_WEB=ON -DREBUILD_WEB=OFF \
      -DWITH_CRYPTO=openssl -DWITH_SYSTEMD=OFF \
      -DUSE_SYSTEM_EVENT2=OFF -DUSE_SYSTEM_DEFLATE=OFF -DUSE_SYSTEM_DHT=OFF \
      -DUSE_SYSTEM_MINIUPNPC=OFF -DUSE_SYSTEM_NATPMP=OFF -DUSE_SYSTEM_UTP=OFF \
      -DUSE_SYSTEM_B64=OFF -DUSE_SYSTEM_PSL=OFF \
 && cmake --build /opt/transmission-build -j"${JOBS}" \
 && cmake --install /opt/transmission-build \
 && ln -s /opt/transmission-build/tests /opt/tests
ENV TR_TEST_BUILD=/opt/transmission-build
ENTRYPOINT ["/usr/local/bin/transmission-daemon"]
