#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/stat.h>
#include <sys/utsname.h>
#include <sys/wait.h>
#include <unistd.h>

#define BLKROSET   0x125d
#define KSUD_STAGE "/data/user_de/0/df.root/ksud"
#define KSUD       "/data/adb/ksud"
#define PREFS_PATH "/data/user_de/0/df.root/shared_prefs/dfroot.xml"
#define MODULES_DIR "/data/adb/modules"
#define KSU_DIR     "/data/adb/ksu"
#define MRUN_STAGE  "/data/user_de/0/df.root/mrun.sh"
#define MRUN_DEST   "/data/adb/ksu/mrun.sh"

static int pref_true(const char *buf, const char *key)
{
    char needle[64];
    snprintf(needle, sizeof(needle), "name=\"%s\"", key);
    char *p = strstr(buf, needle);
    if (!p) return 0;
    char *tag_end = strchr(p, '>');
    char *v = strstr(p, "value=\"true\"");
    return v && tag_end && v < tag_end;
}

static int read_prefs(char *su_manager, size_t su_manager_size, int *soft_reboot,
                      int *disable_modules)
{
    int fd = open(PREFS_PATH, O_RDONLY);
    if (fd < 0) return -1;

    char buf[4096];
    int n = read(fd, buf, sizeof(buf) - 1);
    close(fd);
    if (n <= 0) return -1;
    buf[n] = '\0';

    char *p = strstr(buf, "name=\"su_manager\">");
    if (!p) return -1;
    p += strlen("name=\"su_manager\">");
    char *end = strchr(p, '<');
    if (!end) return -1;
    size_t len = end - p;
    if (len == 0 || len >= su_manager_size) return -1;
    memcpy(su_manager, p, len);
    su_manager[len] = '\0';

    *soft_reboot = pref_true(buf, "soft_reboot");
    *disable_modules = pref_true(buf, "disable_modules");

    return 0;
}

static int adopt_zygote_env(void)
{
    FILE *f = popen("pidof zygote64 zygote", "r");
    if (!f) return -1;
    int pid = 0;
    fscanf(f, "%d", &pid);
    pclose(f);
    if (!pid) return -1;

    char path[32];
    snprintf(path, sizeof(path), "/proc/%d/environ", pid);
    int fd = open(path, O_RDONLY);
    if (fd < 0) return -1;
    static char buf[16384];
    int n = read(fd, buf, sizeof(buf) - 1);
    close(fd);
    if (n <= 0) return -1;
    buf[n] = '\0';
    for (char *p = buf, *end = buf + n; p < end; p += strlen(p) + 1)
        putenv(p);
    return 0;
}

static int should_ro(const char *name)
{
    size_t len = strlen(name);
    if (!strcmp(name, "super"))  return 1;
    if (!strcmp(name, "misc"))   return 1;
    if (!strcmp(name, "steady")) return 1;
    if (len >= 2 && name[len - 2] == '_' &&
        (name[len - 1] == 'a' || name[len - 1] == 'b'))
        return 1;
    return 0;
}

static int set_partitions_ro(void)
{
    DIR *dir = opendir("/dev/block/by-name");
    if (!dir)
        return -1;

    struct dirent *ent;
    while ((ent = readdir(dir))) {
        if (!should_ro(ent->d_name))
            continue;

        char path[128];
        snprintf(path, sizeof(path), "/dev/block/by-name/%s", ent->d_name);

        int fd = open(path, O_RDONLY);
        if (fd < 0)
            continue;

        struct stat st;
        if (fstat(fd, &st) == 0 && S_ISBLK(st.st_mode)) {
            int on = 1;
            ioctl(fd, BLKROSET, &on);
        }
        close(fd);
    }

    closedir(dir);
    return 0;
}

static int late_load_running(void)
{
    DIR *d = opendir("/proc");
    if (!d)
        return 0;
    struct dirent *e;
    char path[64], buf[256];
    int found = 0;
    while ((e = readdir(d)) != NULL) {
        char *end;
        strtol(e->d_name, &end, 10);
        if (*end) continue;
        snprintf(path, sizeof(path), "/proc/%s/cmdline", e->d_name);
        int fd = open(path, O_RDONLY | O_CLOEXEC);
        if (fd < 0) continue;
        int n = read(fd, buf, sizeof(buf) - 1);
        close(fd);
        if (n <= 0) continue;
        buf[n] = '\0';
        for (int i = 0; i < n; i++)
            if (!buf[i]) buf[i] = ' ';
        if (strstr(buf, "ksud") && strstr(buf, "late-load")) {
            found = 1;
            break;
        }
    }
    closedir(d);
    return found;
}

/* Samsung SM-G9910 (Galaxy S21) runs a non-GKI 5.4 vendor kernel, e.g.
 * 5.4.274-qgki-30957850-abG9910ZHSGHZB1. ksud ships a dedicated module for it
 * and needs to be told its KMI; other S21 firmware still matches G9910. */
static int is_samsung_g9910(void)
{
    struct utsname u;
    if (uname(&u) != 0)
        return 0;
    return !strncmp(u.release, "5.4.", 4) &&
           strstr(u.release, "-qgki-") != NULL &&
           strstr(u.release, "G9910") != NULL;
}

static int run_ctx(const char *ctx, char *const argv[])
{
    pid_t pid = fork();
    if (pid < 0)
        return -1;
    if (pid == 0) {
        if (ctx) {
            int fd = open("/proc/self/attr/exec", O_WRONLY);
            if (fd >= 0) { write(fd, ctx, strlen(ctx)); close(fd); }
        }
        execv(argv[0], argv);
        _exit(127);
    }
    int status;
    waitpid(pid, &status, 0);
    return WIFEXITED(status) ? WEXITSTATUS(status) : -1;
}

static void touch(const char *path)
{
    int fd = open(path, O_CREAT | O_WRONLY, 0666);
    if (fd >= 0)
        close(fd);
}

/* Install the module runner shipped by the app. ksud soft-reboot needs it
 * for refresh-mounts/services, and devices that came from an older build may
 * still have a version whose post-fs-data wait hangs on Zygisk Next. */
static int deploy_mrun(void)
{
    if (mkdir("/data/adb", 0755) && errno != EEXIST)
        return -1;
    if (mkdir(KSU_DIR, 0755) && errno != EEXIST)
        return -1;
    chmod(KSU_DIR, 0755);

    int in = open(MRUN_STAGE, O_RDONLY);
    if (in < 0)
        return -1;
    int out = open(MRUN_DEST ".tmp", O_WRONLY | O_CREAT | O_TRUNC, 0755);
    if (out < 0) {
        close(in);
        return -1;
    }

    char buf[4096];
    ssize_t n;
    int ok = 0;
    while ((n = read(in, buf, sizeof(buf))) > 0) {
        char *p = buf;
        ssize_t left = n;
        while (left > 0) {
            ssize_t w = write(out, p, left);
            if (w <= 0)
                goto done;
            p += w;
            left -= w;
        }
    }
    if (n == 0)
        ok = 1;

done:
    close(in);
    if (close(out) != 0)
        ok = 0;
    if (!ok) {
        unlink(MRUN_DEST ".tmp");
        return -1;
    }
    chmod(MRUN_DEST ".tmp", 0755);
    if (rename(MRUN_DEST ".tmp", MRUN_DEST) != 0) {
        unlink(MRUN_DEST ".tmp");
        return -1;
    }
    return 0;
}

/* Mark every installed module disabled before ksud runs. A broken module
 * otherwise loads on the next boot and bootloops the device. */
static int disable_modules(void)
{
    DIR *dir = opendir(MODULES_DIR);
    if (!dir) {
        /* A manager that has never had a module installed has no MODULES_DIR at all, and this step
         * exists only so that no module is left enabled - which an absent directory already
         * satisfies. Returning -1 here used to cost the entire root: main() touches dfme1 and exits
         * before ksud is ever started, so a user who switched the Modules card off on such a device
         * could not get root at all, and KernelSU with no modules installed is the ordinary state of
         * an untouched install. Anything other than ENOENT - permission, I/O - is a real failure and
         * still aborts. Nothing is logged: bootstrap has no stdout channel, its only voice is the
         * dfm and dfme nodes exp.c polls, and "there was nothing to disable" has nothing to say. */
        if (errno == ENOENT)
            return 0;
        return -1;
    }

    struct dirent *ent;
    while ((ent = readdir(dir))) {
        if (ent->d_name[0] == '.')
            continue;
        char path[256];
        snprintf(path, sizeof(path), MODULES_DIR "/%s/disable", ent->d_name);
        touch(path);
    }
    closedir(dir);
    return 0;
}

int main(void)
{
    touch("/dev/dfm1");
    char su_manager[256];
    int soft_reboot, disable_mods;
    if (read_prefs(su_manager, sizeof(su_manager), &soft_reboot, &disable_mods) != 0) {
        touch("/dev/dfme0");
        return 1;
    }

    if (deploy_mrun() != 0)
        touch("/dev/dfmw2");

    touch("/dev/dfm2");
    if (adopt_zygote_env())
        touch("/dev/dfmw0");

    touch("/dev/dfm3");
    if (set_partitions_ro())
        touch("/dev/dfmw1");

    if (disable_mods) {
        touch("/dev/dfm4");
        if (disable_modules()) {
            touch("/dev/dfme1");
            return 1;
        }
    }

    touch("/dev/dfm5");    
    char *load_argv[8];
    int argc = 0;
    load_argv[argc++] = KSUD_STAGE;
    load_argv[argc++] = "late-load";
    if (is_samsung_g9910()) {
        load_argv[argc++] = "--kmi";
        load_argv[argc++] = "samsung-g9910";
    }
    load_argv[argc++] = "--package-name";
    load_argv[argc++] = su_manager;
    load_argv[argc] = NULL;
    if (run_ctx(NULL, load_argv) == 0) {
        touch("/dev/dfm6");
        if (soft_reboot) {
            while (late_load_running()) sleep(1);
            run_ctx("u:r:ksu:s0", (char *[]){ KSUD, "soft-reboot", NULL });
        }
    } else {
        touch("/dev/dfme2");
    }
        
    return 0;
}
