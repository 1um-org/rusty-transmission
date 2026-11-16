/* LD_PRELOAD shim: freezes the wall clock (time, gettimeofday, clock_gettime(CLOCK_REALTIME)) at a fixed second,
 * so that "N days ago" style output of transmission-remote is identical across runs (Phase 4 U9a). */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <sys/time.h>
#include <time.h>

#define FIXED 1700000100L

time_t time(time_t* t)
{
    if (t != NULL)
    {
        *t = FIXED;
    }
    return FIXED;
}

int gettimeofday(struct timeval* tv, void* tz)
{
    (void)tz;
    if (tv != NULL)
    {
        tv->tv_sec = FIXED;
        tv->tv_usec = 0;
    }
    return 0;
}

int clock_gettime(clockid_t clk, struct timespec* ts)
{
    static int (*real)(clockid_t, struct timespec*);
    if (real == NULL)
    {
        real = (int (*)(clockid_t, struct timespec*))dlsym(RTLD_NEXT, "clock_gettime");
    }
    int const r = real(clk, ts);
    if (clk == CLOCK_REALTIME && ts != NULL)
    {
        ts->tv_sec = FIXED;
        ts->tv_nsec = 0;
    }
    return r;
}
