// Regression test for BUG-61: read_file_or_die on a missing path must name the errno text.
// Build: c++ -std=gnu++17 harness_errno_test.cc -o harness_errno_test
#include <sys/wait.h>
#include <unistd.h>

#include "harness_common.h"

#include <cstdio>
#include <string>

int main()
{
    int fds[2];
    if (pipe(fds) != 0)
    {
        return 1;
    }
    auto const pid = fork();
    if (pid == 0)
    {
        dup2(fds[1], 2);
        close(fds[0]);
        close(fds[1]);
        read_file_or_die("/nonexistent-harness-errno-test/missing");
        _exit(0);
    }
    close(fds[1]);
    auto out = std::string{};
    char buf[256];
    for (ssize_t n; (n = read(fds[0], buf, sizeof(buf))) > 0;)
    {
        out.append(buf, static_cast<size_t>(n));
    }
    int st = 0;
    waitpid(pid, &st, 0);
    std::printf("exit=%d stderr=%s", WIFEXITED(st) ? WEXITSTATUS(st) : -1, out.c_str());
    if (!WIFEXITED(st) || WEXITSTATUS(st) != 2 || out.find("No such file") == std::string::npos)
    {
        std::puts("FAIL: stderr lacks \"No such file\"");
        return 1;
    }
    std::puts("PASS");
    return 0;
}
