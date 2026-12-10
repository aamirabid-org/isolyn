#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

/* Trusted verifier helper. It is never registered as a guest artifact. */
int main(int argc, char **argv) {
    const char *disposable = getenv("ISOLYN_DISPOSABLE_LINUX");
    if (argc != 3 || !disposable || strcmp(disposable, "1") || geteuid() != 0) {
        return 2;
    }

    int cpu = strcmp(argv[1], "cpu") == 0;
    if (!cpu && strcmp(argv[1], "pids") != 0) {
        return 2;
    }

    int group = open(argv[2], O_WRONLY | O_CLOEXEC | O_NOFOLLOW);
    if (group < 0 || write(group, "0", 1) != 1) {
        perror("enter workload cgroup");
        return 2;
    }
    close(group);

    pid_t children[128];
    size_t count = 0;
    int fork_error = 0;
    size_t limit = cpu ? 2 : sizeof(children) / sizeof(children[0]);
    while (count < limit) {
        pid_t child = fork();
        if (child == 0) {
            if (cpu) {
                for (;;) {
                }
            }
            for (;;) {
                pause();
            }
        }
        if (child < 0) {
            fork_error = errno;
            break;
        }
        children[count++] = child;
    }

    printf("mode=%s host_children=%zu host_fork_errno=%d\n", argv[1], count, fork_error);
    fflush(stdout);

    char ignored;
    while (read(STDIN_FILENO, &ignored, 1) < 0 && errno == EINTR) {
    }
    for (size_t i = 0; i < count; ++i) {
        kill(children[i], SIGTERM);
    }
    for (size_t i = 0; i < count; ++i) {
        while (waitpid(children[i], NULL, 0) < 0 && errno == EINTR) {
        }
    }
    return (cpu ? count == 2 && fork_error == 0 : fork_error == EAGAIN) ? 0 : 1;
}
