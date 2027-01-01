/* Stands between a test program and the system, so that a test can count and refuse what the system is asked for.
 *
 * SQLite and Rust hide whether a commit has really asked the system to put it on the storage, and a full storage can't
 * be made without the rights of an administrator. This library is loaded into a child process of a test, never into the
 * app. It looks only at files whose descriptor is above 2, so the child can always tell its parent what has happened.
 *
 * STORE_TEST_LOG     a file that gets a line for each time something is put on the storage, and for each refused write
 * STORE_TEST_REFUSE  the number of the first write that is refused, counted from 0; all later ones are refused, too
 * STORE_TEST_ERROR   the error it is refused with, or 0 to end the child at that write, as Android can end the app
 * A new name for a file counts as a write.
 * STORE_TEST_FREED_BY  a file whose deletion makes room again, so that nothing is refused after it
 * STORE_TEST_REFUSE_WHEN  if set, count and refuse writes only while the file named by this variable exists
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/uio.h>
#include <unistd.h>

#ifdef __APPLE__
#define REAL(name) name
#define REPLACE(result, name, ...) \
    static result my_##name(__VA_ARGS__); \
    __attribute__((used, section("__DATA,__interpose"))) static struct { \
        const void *mine, *real; \
    } replace_##name = {(const void *)my_##name, (const void *)name}; \
    static result my_##name(__VA_ARGS__)
#else
#include <dlfcn.h>
#define REAL(name) ((__typeof__(&name))dlsym(RTLD_NEXT, #name))
#define REPLACE(result, name, ...) result name(__VA_ARGS__)
#endif

static void note(const char *what) {
    const char *path = getenv("STORE_TEST_LOG");
    if (!path) return;
    int log = open(path, O_WRONLY | O_CREAT | O_APPEND, 0600);
    if (log < 0) abort();
    if (REAL(write)(log, what, strlen(what)) != (ssize_t)strlen(what)) abort();
    close(log);
}

static atomic_int freed;

static int refused(int file) {
    static atomic_int count;
    const char *first = getenv("STORE_TEST_REFUSE");
    if (!first || file <= 2 || freed) return 0;
    const char *marker = getenv("STORE_TEST_REFUSE_WHEN");
    if (marker && access(marker, F_OK) != 0) return 0;
    if (atomic_fetch_add(&count, 1) < atoi(first)) return 0;
    note("refused\n");
    int error = atoi(getenv("STORE_TEST_ERROR"));
    if (!error) _exit(0);
    errno = error;
    return 1;
}

REPLACE(ssize_t, write, int file, const void *bytes, size_t length) {
    return refused(file) ? -1 : REAL(write)(file, bytes, length);
}

REPLACE(ssize_t, pwrite, int file, const void *bytes, size_t length, off_t at) {
    return refused(file) ? -1 : REAL(pwrite)(file, bytes, length, at);
}

REPLACE(int, rename, const char *from, const char *to) {
    return refused(3) ? -1 : REAL(rename)(from, to);
}

REPLACE(int, unlink, const char *path) {
    int done = REAL(unlink)(path);
    const char *freeing = getenv("STORE_TEST_FREED_BY");
    size_t length = strlen(path), end = freeing ? strlen(freeing) : 0;
    if (done == 0 && end && length >= end && !strcmp(path + length - end, freeing)) freed = 1;
    return done;
}

/* Nothing is really put on the storage. A test can count it but can't cut the power, and those that open a thousand stores
 * would take minutes. */
REPLACE(int, fsync, int file) {
    (void)file;
    note("sync\n");
    return 0;
}

#ifdef __APPLE__
/* The way in which SQLite asks for the same on Apple's computers, where fsync leaves the bytes in the drive's memory. */
REPLACE(int, fcntl, int file, int what, ...) {
    va_list rest;
    va_start(rest, what);
    void *value = va_arg(rest, void *);
    va_end(rest);
    if (what == F_FULLFSYNC) return my_fsync(file);
    return fcntl(file, what, value);
}
#else
REPLACE(int, fdatasync, int file) {
    return fsync(file);
}

REPLACE(ssize_t, pwrite64, int file, const void *bytes, size_t length, off64_t at) {
    return refused(file) ? -1 : REAL(pwrite64)(file, bytes, length, at);
}
#endif
