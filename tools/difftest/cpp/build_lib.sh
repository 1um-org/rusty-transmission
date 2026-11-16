#!/bin/sh
# Build the C++ replaced-library differential driver (U9a) against the reference build tree (U0 recipe).
# Run inside the reference image (see scripts/difftest-lib.sh):
#   docker run --rm -v <repo>:/w rusty-transmission/reference:4.1.4 sh /w/tools/difftest/cpp/build_lib.sh
# Output: $OUT/cpp-driver-lib (default /w/target/difftest-lib)
set -e
B=/opt/transmission-build
OUT=${OUT:-/w/target/difftest-lib}
mkdir -p "$OUT"
INC="-I/opt/transmission-src -I/opt/transmission-src/third-party/libutp/include -I/opt/transmission-src/third-party/libb64/include -I/opt/transmission-src/third-party/wildmat -I/opt/transmission-src/third-party/madler-crcany -isystem $B/third-party/libdeflate.bld/pfx/include -isystem /opt/transmission-src/third-party/fast_float/include -isystem $B/third-party/libpsl.bld/pfx/include -isystem $B/third-party/libnatpmp.bld/pfx/include -isystem $B/third-party/miniupnp/miniupnpc.bld/pfx/include -isystem $B/third-party/dht.bld/pfx/include -isystem /opt/transmission-src/third-party/rapidjson/include -isystem /opt/transmission-src/third-party/utfcpp/source -isystem /opt/transmission-src/third-party/wide-integer -isystem /opt/transmission-src/third-party/fmt/include -isystem /opt/transmission-src/third-party/small/include -isystem $B/third-party/libevent.bld/pfx/include"
DEFS="-DFMT_HEADER_ONLY=1 -DFMT_USE_EXCEPTIONS=0 -DRAPIDJSON_HAS_STDSTRING=1 -DSMALL_DISABLE_EXCEPTIONS=1 -DWIDE_INTEGER_DISABLE_FLOAT_INTEROP -DWIDE_INTEGER_DISABLE_IOSTREAM -DWIDE_INTEGER_HAS_LIMB_TYPE_UINT64 -DWITH_OPENSSL -DWITH_UTP -DPOSIX -D__TRANSMISSION__ -DMINIUPNP_STATICLIB -DNATPMP_STATICLIB -DWITH_INOTIFY"
c++ -DNDEBUG $DEFS $INC -std=gnu++17 -O1 -g /w/tools/difftest/cpp/driver_lib.cc -o "$OUT/cpp-driver-lib" \
  $B/libtransmission/libtransmission.a $B/third-party/libevent.bld/pfx/lib/libevent.a $B/third-party/libdeflate.bld/pfx/lib/libdeflate.a \
  -lcurl $B/third-party/libpsl.bld/pfx/lib/libpsl.a $B/third-party/libnatpmp.bld/pfx/lib/libnatpmp.a $B/third-party/miniupnp/miniupnpc.bld/pfx/lib/libminiupnpc.a $B/third-party/dht.bld/pfx/lib/libdht.a $B/third-party/libutp.bld/libutp.a $B/third-party/libb64.bld/src/libb64.a -lm $B/third-party/wildmat/libwildmat.a $B/third-party/madler-crcany/libMadlerCrcany.a -lssl -lcrypto -lpthread
echo "built $OUT/cpp-driver-lib"

# session.455: the real compiled QueueInterval/SaveInterval constants of session.cc
c++ -DNDEBUG $DEFS $INC -I$B -std=gnu++17 -O1 /w/tools/difftest/cpp/consts_session.cc -o "$OUT/cpp-consts-session" -Wl,--allow-multiple-definition \
  $B/libtransmission/libtransmission.a $B/third-party/libevent.bld/pfx/lib/libevent.a $B/third-party/libdeflate.bld/pfx/lib/libdeflate.a \
  -lcurl $B/third-party/libpsl.bld/pfx/lib/libpsl.a $B/third-party/libnatpmp.bld/pfx/lib/libnatpmp.a $B/third-party/miniupnp/miniupnpc.bld/pfx/lib/libminiupnpc.a $B/third-party/dht.bld/pfx/lib/libdht.a $B/third-party/libutp.bld/libutp.a $B/third-party/libb64.bld/src/libb64.a -lm $B/third-party/wildmat/libwildmat.a $B/third-party/madler-crcany/libMadlerCrcany.a -lssl -lcrypto -lpthread
echo "built $OUT/cpp-consts-session"
