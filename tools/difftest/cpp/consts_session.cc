// Phase 4 U9a (session.455): the QueueInterval and SaveInterval values as compiled in upstream session.cc.
// session.cc is included verbatim so the anonymous-namespace constants are the real ones;
// built with --allow-multiple-definition against libtransmission.a (see build_lib.sh).
#include "libtransmission/session.cc"

#include <cstdio>

int main()
{
    std::printf(
        "QueueInterval_ms=%lld\nSaveInterval_ms=%lld\n",
        static_cast<long long>(std::chrono::duration_cast<std::chrono::milliseconds>(QueueInterval).count()),
        static_cast<long long>(std::chrono::duration_cast<std::chrono::milliseconds>(SaveInterval).count()));
    return 0;
}
