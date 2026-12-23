// Modified by the DirtyFrag fork, 2026-12-23: soft-reboot flow rewritten
// for the SM-G9910 port (mrun.sh stages, lspd/zygiskd handling, LSPosed
// verification from a buffered logcat stream). Ported unchanged from the
// KernelSU-main fork.
// 2026-12-24: single-instance flock so two concurrent `ksud soft-reboot`
// runs cannot race (the race made Zygisk Next disable its own module).
// See README.md, "Non-GKI kernel support (Galaxy S21 SM-G9910)".
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, bail};
use libc::_exit;
use log::{info, warn};
use prop_rs_android::{resetprop::ResetProp, sys_prop};
use rustix::process::{chdir, getuid};

use crate::{
    defs,
    init_event::on_boot_completed,
    ksucalls,
    module::{
        ScriptWait, exec_stage_script, handle_updated_modules, prune_modules,
        regenerate_preinit_rc,
    },
    utils::{self, switch_mnt_ns},
};

/// Every step of a soft reboot lands here (so a silent exit is impossible to
/// hide) and in logcat under the ksud tag.
const SOFT_REBOOT_LOG: &str = "/data/adb/ksu/log/soft-reboot.log";

/// On this port mrun.sh owns the module mounts/services stage, which is why the
/// kernel answers EVENT_SERVICES with "skip" (see
/// kernel-ksu/supercall/dispatch.c). A soft reboot must refresh both mounts and
/// services, and finish modules marked for removal, to apply manager changes.
const MRUN_PATH: &str = "/data/adb/ksu/mrun.sh";

/// A fresh system_server needs more than the `stop` side: zygote restarts,
/// services start in sequence.
const BOOT_TIMEOUT: Duration = Duration::from_secs(120);
/// Module scripts can take a while; refresh must finish before zygote starts.
const MODULE_REFRESH_TIMEOUT: Duration = Duration::from_secs(300);

const ZN_ZYGISKD: &str = "/data/adb/modules/zygisksu/bin/zygiskd";
const ZN_MODULE_DISABLE: &str = "/data/adb/modules/zygisksu/disable";
const ZN_ABORT_MSG: &str = "/data/adb/zygisksu/.abort_msg";
const STOP_STAGE_TIMEOUT: Duration = Duration::from_secs(4);
const DAEMON_STOP_WAIT: Duration = Duration::from_secs(1);
const ZN_DAEMON_WAIT: Duration = Duration::from_secs(5);
const LSPD_PROXY_WAIT: Duration = Duration::from_secs(5);
const SYSTEM_SERVER_STOP_WAIT: Duration = Duration::from_secs(1);
const INJECT_VERIFY_TIMEOUT: Duration = Duration::from_secs(20);
const RUNTIME_ENV_KEYS: &[&str] = &[
    "PATH",
    "BOOTCLASSPATH",
    "ANDROID_ROOT",
    "ANDROID_DATA",
    "ANDROID_ART_ROOT",
    "ANDROID_I18N_ROOT",
    "ANDROID_TZDATA_ROOT",
    "ANDROID_CONSCRYPT_ROOT",
    "ANDROID_STORAGE",
    "ASEC_MOUNTPOINT",
    "EXTERNAL_STORAGE",
];

struct StepLog {
    file: Option<File>,
    started: Instant,
    started_unix: f64,
}

impl StepLog {
    fn new() -> Self {
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(SOFT_REBOOT_LOG)
            .ok()
            .or_else(|| {
                // /data/adb/ksu may not exist yet on a fresh install.
                let parent = Path::new(SOFT_REBOOT_LOG).parent()?;
                std::fs::create_dir_all(parent).ok()?;
                OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(true)
                    .open(SOFT_REBOOT_LOG)
                    .ok()
            });
        let mut log = Self {
            file,
            started: Instant::now(),
            started_unix: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs_f64())
                .unwrap_or(0.0),
        };
        let uid = getuid().as_raw();
        log.step(&format!("=== soft reboot requested (uid={uid}) ==="));
        log
    }

    fn step(&mut self, msg: &str) {
        info!("{msg}");
        if let Some(file) = self.file.as_mut() {
            let _ = writeln!(file, "[{:>7.2}s] {msg}", self.started.elapsed().as_secs_f64());
            let _ = file.flush();
        }
    }

    fn warn(&mut self, msg: &str) {
        warn!("{msg}");
        if let Some(file) = self.file.as_mut() {
            let _ = writeln!(
                file,
                "[{:>7.2}s] WARN {msg}",
                self.started.elapsed().as_secs_f64()
            );
            let _ = file.flush();
        }
    }
}

/// `stop`/`start` are looked up by bare name upstream; a root shell whose PATH
/// came from another process can miss them, and `Command::new()` then fails with
/// ENOENT *after* the daemon has forked (invisible to the manager).
fn find_tool(name: &str) -> Option<PathBuf> {
    for dir in ["/system/bin", "/system/xbin", "/vendor/bin", "/sbin"] {
        let path = Path::new(dir).join(name);
        if path.exists() {
            return Some(path);
        }
    }
    which::which(name).ok()
}

/// Reading the SELinux domain is what explains a `stop` that does nothing:
/// uid 0 in an unlucky domain cannot set `ctl.*` properties at all.
fn selinux_context() -> String {
    std::fs::read_to_string("/proc/self/attr/current")
        .map(|value| value.trim_end_matches(['\0', '\n']).to_string())
        .unwrap_or_else(|_| "unknown".to_string())
}

/// `stop` returns 0 in a domain that may not set `ctl.*`, so the outcome is
/// judged by the pid: a framework that did not go away did not restart.
fn system_server_pids() -> Vec<i32> {
    let mut pids = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return pids;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(|name| name.parse::<i32>().ok()) else {
            continue;
        };
        let Ok(cmdline) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
            continue;
        };
        let cmdline = String::from_utf8_lossy(&cmdline);
        let argv0 = cmdline.split('\0').next().unwrap_or_default();
        if argv0.rsplit('/').next() == Some("system_server") {
            pids.push(pid);
        }
    }
    pids
}

/// Find app_process instances that own Android application zygotes. Restarting
/// system_server alone leaves these alive, so Zygisk modules stay in the old
/// zygote and are not reloaded after a soft reboot.
///
/// Upstream AOSP zygotes keep `--zygote` in their `/proc/<pid>/cmdline` for
/// life. This Samsung build does not: once the zygote finishes specializing
/// itself it rewrites argv0 down to a bare process name (`zygote64`/`zygote`),
/// dropping every flag, so `cmdline` is just that one NUL-terminated token
/// (observed on SM-G9910, `5.4.274-qgki-...-abG9910ZHSGHZB1`). Matching on
/// `--zygote` therefore never finds anything here and `soft_reboot()` aborted
/// every time with "no application zygote processes found". Match the bare
/// name instead, and still exclude the webview zygote, which is not restarted
/// by this path (it is a child of the 64-bit zygote and respawns on its own).
fn zygote_pids() -> Vec<i32> {
    let mut pids = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return pids;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(|name| name.parse::<i32>().ok()) else {
            continue;
        };
        let Ok(cmdline) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
            continue;
        };
        let cmdline = String::from_utf8_lossy(&cmdline);
        let args: Vec<&str> = cmdline.split('\0').filter(|arg| !arg.is_empty()).collect();
        let is_zygote = args.contains(&"--zygote")
            || args
                .first()
                .map(|arg0| {
                    let base = arg0.rsplit('/').next().unwrap_or(arg0);
                    base == "zygote" || base == "zygote64" || base == "zygote32"
                })
                .unwrap_or(false);
        let is_webview = args.iter().any(|arg| arg.contains("webview_zygote"));
        if is_zygote && !is_webview {
            pids.push(pid);
        }
    }
    pids
}

fn wait_for_restarted_system_server(old: &[i32], timeout: Duration) -> Option<Vec<i32>> {
    let deadline = Instant::now() + timeout;
    loop {
        let pids = system_server_pids();
        if pids.iter().any(|pid| !old.contains(pid)) {
            return Some(pids);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn all_pids() -> Vec<i32> {
    let mut pids = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return pids;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if let Some(pid) = name.to_str().and_then(|name| name.parse::<i32>().ok()) {
            pids.push(pid);
        }
    }
    pids
}

fn pid_alive(pid: i32) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    stat.rsplit_once(')')
        .is_some_and(|(_, rest)| !rest.trim_start().starts_with('Z'))
}

fn proc_comm(pid: i32) -> Option<String> {
    std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .ok()
        .map(|value| value.trim().to_string())
}

fn proc_cmdline(pid: i32) -> Option<String> {
    let raw = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    if raw.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(&raw).replace('\0', " "))
}

fn proc_exe(pid: i32) -> Option<String> {
    std::fs::read_link(format!("/proc/{pid}/exe"))
        .ok()
        .map(|path| path.to_string_lossy().into_owned())
}

fn lspd_pids() -> Vec<i32> {
    let mut pids = Vec::new();
    for pid in all_pids() {
        if !pid_alive(pid) {
            continue;
        }
        let comm = proc_comm(pid).unwrap_or_default();
        let cmdline = proc_cmdline(pid).unwrap_or_default();
        // app_process renames its thread (comm) to "main"; the process is
        // still identifiable by argv[0] == "lspd" (padded with spaces).
        let argv0 = cmdline.split_whitespace().next().unwrap_or_default();
        let argv0_base = argv0.rsplit('/').next().unwrap_or(argv0);
        if comm == "lspd"
            || argv0_base == "lspd"
            || cmdline.contains("org.lsposed.lspd.Main")
            || cmdline.contains("zygisk_lsposed/lspd")
        {
            pids.push(pid);
        }
    }
    pids
}

fn zygiskd_pids() -> Vec<i32> {
    let mut pids = Vec::new();
    for pid in all_pids() {
        if !pid_alive(pid) {
            continue;
        }
        let comm = proc_comm(pid).unwrap_or_default();
        let exe = proc_exe(pid).unwrap_or_default();
        let cmdline = proc_cmdline(pid).unwrap_or_default();
        if exe.contains("zygiskd")
            || comm.starts_with("zygiskd")
            || comm == "zn-daemon"
            || comm == "zn-daemon64"
            || (cmdline.contains("/zygisksu/") && cmdline.contains("zygiskd"))
        {
            pids.push(pid);
        }
    }
    pids
}

/// Ask servicemanager whether a service is registered.
/// Returns `None` when `/system/bin/service` is unavailable.
fn service_list_has(name: &str) -> Option<bool> {
    let output = Command::new("/system/bin/service")
        .arg("list")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() && output.stdout.is_empty() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let prefix = format!("{name}:");
    let found = text.lines().any(|line| {
        let line = line.trim();
        let rest = line
            .rsplit_once('\t')
            .map(|(_, rest)| rest.trim_start())
            .unwrap_or(line);
        rest.starts_with(&prefix)
    });
    Some(found)
}

fn wait_for_serial_absent(log: &mut StepLog, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    loop {
        match service_list_has("serial") {
            Some(false) => {
                log.step("serial service is free");
                return;
            }
            Some(true) => {
                if Instant::now() >= deadline {
                    log.warn("serial service is still registered; lspd may fail to install its proxy");
                    return;
                }
            }
            None => {
                log.warn("could not query service list; assuming serial is free");
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn wait_for_lsposed_proxy(log: &mut StepLog, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    let mut lspd_seen_at: Option<Instant> = None;
    let mut last_pids: Vec<i32> = Vec::new();
    let mut probe_failed_since: Option<Instant> = None;
    loop {
        let pids = lspd_pids();
        if !pids.is_empty() {
            last_pids = pids;
            lspd_seen_at.get_or_insert_with(Instant::now);
        }
        if lspd_seen_at.is_some() {
            match service_list_has("serial") {
                Some(true) => {
                    log.step(&format!(
                        "lspd serial proxy registered (lspd pids {last_pids:?})"
                    ));
                    log.step("CHECK lspd_serial_proxy_registered=true");
                    return true;
                }
                Some(false) => {}
                None => {
                    let since = *probe_failed_since.get_or_insert_with(Instant::now);
                    if since.elapsed() >= Duration::from_millis(800) {
                        log.warn("service list unavailable; assuming lspd registered its proxy");
                        log.step("CHECK lspd_serial_proxy_registered=unknown");
                        return true;
                    }
                }
            }
            // LSPosed 2.2.3 registers its "serial" bridge on demand when the
            // new system_server starts, not before. Waiting the full timeout
            // for it only delays the zygote restart; once lspd is up and has
            // had a short grace period to finish server init, let the new
            // framework start and request the bridge.
            if lspd_seen_at.is_some_and(|seen| seen.elapsed() >= Duration::from_millis(700))
                && !last_pids.is_empty()
            {
                log.step(&format!(
                    "lspd started (pids {last_pids:?}); serial proxy requested by new system_server"
                ));
                log.step("CHECK lspd_serial_proxy_registered=deferred");
                return true;
            }
        }
        if Instant::now() >= deadline {
            if lspd_seen_at.is_some() {
                log.warn(&format!(
                    "lspd is running {last_pids:?} but its serial proxy was not observed within {}s",
                    timeout.as_secs()
                ));
            } else {
                log.warn(&format!(
                    "lspd did not start within {}s after mrun services",
                    timeout.as_secs()
                ));
            }
            log.step("CHECK lspd_serial_proxy_registered=false");
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn freeze_zygotes(log: &mut StepLog, pids: &[i32]) -> Vec<i32> {
    let mut frozen = Vec::new();
    for &pid in pids {
        if unsafe { libc::kill(pid, libc::SIGSTOP) } == 0 {
            log.step(&format!("SIGSTOP zygote pid {pid}"));
            frozen.push(pid);
        } else {
            log.warn(&format!(
                "SIGSTOP zygote pid {pid} failed: {}",
                std::io::Error::last_os_error()
            ));
        }
    }
    frozen
}

fn lsposed_module_expected() -> bool {
    let dir = Path::new("/data/adb/modules/zygisk_lsposed");
    dir.join("service.sh").exists() && !dir.join("disable").exists()
}

fn wait_for_pids<F: Fn() -> Vec<i32>>(finder: F, timeout: Duration) -> Vec<i32> {
    let deadline = Instant::now() + timeout;
    loop {
        let pids = finder();
        if !pids.is_empty() || Instant::now() >= deadline {
            return pids;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn wait_for_no_pids<F: Fn() -> Vec<i32>>(finder: F, timeout: Duration) -> Vec<i32> {
    let deadline = Instant::now() + timeout;
    loop {
        let pids = finder();
        if pids.is_empty() || Instant::now() >= deadline {
            return pids;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn wait_pids_gone(pids: &[i32], timeout: Duration) -> Vec<i32> {
    let deadline = Instant::now() + timeout;
    loop {
        let remaining: Vec<i32> = pids
            .iter()
            .copied()
            .filter(|pid| pid_alive(*pid))
            .collect();
        if remaining.is_empty() || Instant::now() >= deadline {
            return remaining;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Pull the Android runtime variables from a live zygote when the caller's
/// environment does not have them (e.g. a shell that did not descend from
/// init's env). LSPosed's lspctl refuses to run without BOOTCLASSPATH, and
/// lspd's app_process needs it to start.
fn ensure_android_runtime_env(log: &mut StepLog) {
    let missing = RUNTIME_ENV_KEYS.iter().any(|key| {
        std::env::var_os(key).map_or(true, |value| value.is_empty())
    });
    if !missing {
        return;
    }
    for pid in zygote_pids() {
        let Ok(raw) = std::fs::read(format!("/proc/{pid}/environ")) else {
            continue;
        };
        let mut adopted = Vec::new();
        for entry in raw.split(|byte| *byte == 0) {
            let Some(split) = entry.iter().position(|byte| *byte == b'=') else {
                continue;
            };
            let Ok(key) = std::str::from_utf8(&entry[..split]) else {
                continue;
            };
            if !RUNTIME_ENV_KEYS.contains(&key) {
                continue;
            }
            let value = String::from_utf8_lossy(&entry[split + 1..]).into_owned();
            if value.is_empty() {
                continue;
            }
            let already_set = std::env::var_os(key).is_some_and(|current| !current.is_empty());
            if already_set {
                continue;
            }
            // SAFETY: soft_reboot is single-threaded here (before any helper
            // threads are started), so mutating the process environment is safe.
            unsafe { std::env::set_var(key, &value) };
            adopted.push(key.to_string());
        }
        if !adopted.is_empty() {
            log.step(&format!(
                "inherited runtime env from zygote {pid}: {}",
                adopted.join(", ")
            ));
        }
        break;
    }
    if std::env::var_os("BOOTCLASSPATH").map_or(true, |value| value.is_empty()) {
        log.warn("BOOTCLASSPATH is still empty; lspctl/lspd may not start");
    }
}

fn run_capture(
    log: &mut StepLog,
    label: &str,
    program: &str,
    args: &[&str],
    timeout: Duration,
) -> Option<String> {
    let mut child = match Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            log.warn(&format!("{label}: spawn {program} failed: {error}"));
            return None;
        }
    };
    let mut stdout = child.stdout.take()?;
    let mut stderr = child.stderr.take()?;
    let stdout_reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        buf
    });
    let stderr_reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr.read_to_end(&mut buf);
        buf
    });
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {}
            Err(error) => {
                log.warn(&format!("{label}: wait failed: {error}"));
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
        if Instant::now() >= deadline {
            log.warn(&format!(
                "{label}: timed out after {}s",
                timeout.as_secs()
            ));
            let _ = child.kill();
            let _ = child.wait();
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let out = stdout_reader.join().unwrap_or_default();
    let err = stderr_reader.join().unwrap_or_default();
    let mut text = String::from_utf8_lossy(&out).into_owned();
    let err_text = String::from_utf8_lossy(&err);
    if !err_text.trim().is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&err_text);
    }
    Some(text)
}

fn log_text(log: &mut StepLog, label: &str, text: &str, max_lines: usize) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        log.step(&format!("{label}: (no output)"));
        return;
    }
    log.step(&format!("{label}:"));
    let lines: Vec<&str> = trimmed.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    for line in &lines[start..] {
        log.step(&format!("  {line}"));
    }
}

fn log_zygisk_module_state(log: &mut StepLog) {
    if Path::new(ZN_MODULE_DISABLE).exists() {
        log.warn("Zygisk Next is DISABLED (module disable file exists); post-fs-data/service scripts will be skipped");
    }
    if let Ok(text) = std::fs::read_to_string(ZN_ABORT_MSG) {
        let text = text.trim();
        if !text.is_empty() {
            log.warn(&format!("Zygisk Next abort message: {text}"));
        }
    }
}

fn clean_stale_zygisk_state(log: &mut StepLog) {
    // A daemon that is gone but left .injecting behind makes the next
    // daemon think the previous injection failed: it aborts and writes the
    // module's disable file. A graceful `zygiskd exit` removes these.
    log_zygisk_module_state(log);
    for marker in [
        "/data/adb/zygisksu/.injecting",
        "/data/adb/zygisksu/.abort_msg",
    ] {
        if Path::new(marker).exists() {
            match std::fs::remove_file(marker) {
                Ok(()) => log.step(&format!("removed stale Zygisk Next marker {marker}")),
                Err(error) => log.warn(&format!("failed to remove {marker}: {error}")),
            }
        }
    }
}

fn terminate_pids(log: &mut StepLog, name: &str, pids: &[i32]) -> bool {
    let mut remaining = pids.to_vec();
    for &pid in &remaining {
        if unsafe { libc::kill(pid, libc::SIGTERM) } == 0 {
            log.step(&format!("SIGTERM {name} pid {pid}"));
        }
    }
    let deadline = Instant::now() + Duration::from_millis(300);
    while Instant::now() < deadline {
        remaining.retain(|pid| pid_alive(*pid));
        if remaining.is_empty() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    for &pid in &remaining {
        if pid_alive(pid) {
            kill9(log, name, pid);
        }
    }
    let deadline = Instant::now() + Duration::from_millis(300);
    while Instant::now() < deadline {
        remaining.retain(|pid| pid_alive(*pid));
        if remaining.is_empty() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    remaining.is_empty()
}

fn stop_module_daemons(log: &mut StepLog) {
    let lspd_left = wait_for_no_pids(lspd_pids, DAEMON_STOP_WAIT);
    if lspd_left.is_empty() {
        log.step("lspd stopped");
    } else {
        log.warn(&format!(
            "lspd still running after emulated-soft-reboot: {lspd_left:?}; terminating"
        ));
        if terminate_pids(log, "lspd", &lspd_left) {
            log.step("lspd stopped after fallback termination");
        } else {
            log.warn("lspd is still alive after SIGKILL");
        }
    }

    let zn_left = wait_for_no_pids(zygiskd_pids, DAEMON_STOP_WAIT);
    if zn_left.is_empty() {
        log.step("zygiskd stopped");
    } else {
        log.warn(&format!(
            "zygiskd still running after emulated-soft-reboot: {zn_left:?}; terminating"
        ));
        if terminate_pids(log, "zygiskd", &zn_left) {
            log.step("zygiskd stopped after fallback termination");
        } else {
            log.warn("zygiskd is still alive after SIGKILL");
        }
    }
    clean_stale_zygisk_state(log);
}

fn wait_for_zygiskd_daemon(log: &mut StepLog) -> bool {
    let pids = wait_for_pids(zygiskd_pids, ZN_DAEMON_WAIT);
    if pids.is_empty() {
        log.warn("zygiskd daemon is not running after refresh-mounts/post-fs-data");
        log_zygisk_module_state(log);
        return false;
    }
    log.step(&format!("zygiskd daemon running: pids {pids:?}"));
    for pid in pids.iter().take(3) {
        log.step(&format!(
            "zygiskd {pid}: comm={:?} exe={:?} cmdline={:?}",
            proc_comm(*pid),
            proc_exe(*pid),
            proc_cmdline(*pid)
        ));
    }
    log_zygisk_module_state(log);
    true
}

fn parse_uint_field(text: &str, key: &str) -> Option<u32> {
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix(key) else {
            continue;
        };
        let Some(value) = rest.trim_start().strip_prefix(':') else {
            continue;
        };
        let digits: String = value
            .trim()
            .chars()
            .take_while(|ch| ch.is_ascii_digit())
            .collect();
        if !digits.is_empty() {
            if let Ok(parsed) = digits.parse::<u32>() {
                return Some(parsed);
            }
        }
    }
    None
}

fn status_loads_lsposed(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim();
        line.starts_with("modules64:") && line.contains("zygisk_lsposed")
    })
}

fn wait_for_zygisk_injection(log: &mut StepLog) -> bool {
    let deadline = Instant::now() + INJECT_VERIFY_TIMEOUT;
    let mut last = String::new();
    loop {
        if let Some(output) = run_capture(
            log,
            "zygiskd status",
            ZN_ZYGISKD,
            &["status"],
            Duration::from_secs(5),
        ) {
            last = output;
            let states = parse_uint_field(&last, "zygote_states");
            let inject_state = parse_uint_field(&last, "inject_state");
            let lsposed_loaded = status_loads_lsposed(&last);
            if states.is_some_and(|value| value >= 1) && lsposed_loaded {
                log.step(&format!(
                    "CHECK zygisk_injection=true zygote_states={} inject_state={:?}",
                    states.unwrap_or(0),
                    inject_state
                ));
                log.step("CHECK zygisk_lsposed_loaded=true");
                log_text(log, "zygiskd status", &last, 40);
                return true;
            }
        }
        if Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    let states = parse_uint_field(&last, "zygote_states");
    log.warn(&format!(
        "Zygisk Next injection was not confirmed within {}s (zygote_states={:?})",
        INJECT_VERIFY_TIMEOUT.as_secs(),
        states
    ));
    log.warn(&format!(
        "CHECK zygisk_injection=false zygote_states={:?} zygisk_lsposed_loaded={}",
        states,
        status_loads_lsposed(&last)
    ));
    log_text(log, "zygiskd status (last)", &last, 40);
    log_zygisk_module_state(log);
    false
}

/// Collects LSPosed logcat lines from a live stream started before the new
/// framework boots. A one-shot `logcat -d` must scan the whole ring buffer and
/// can outlast its timeout on a busy boot, which turned working LSPosed setups
/// into false negatives. The stream is read into memory as it arrives, so the
/// evidence is normally already buffered by the time boot completes.
struct LogcatStream {
    child: Child,
    buffer: Arc<Mutex<Vec<u8>>>,
    ended: Arc<AtomicBool>,
}

impl LogcatStream {
    fn start() -> Option<Self> {
        let mut child = Command::new("/system/bin/logcat")
            .args([
                "-v",
                "epoch",
                "-s",
                "LSPosedService:V",
                "LSPosed:V",
                "LSPosedBridge:V",
                "LSPosedFramework:V",
                "AndroidRuntime:E",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut stdout = child.stdout.take()?;
        let buffer = Arc::new(Mutex::new(Vec::new()));
        let ended = Arc::new(AtomicBool::new(false));
        let sink = Arc::clone(&buffer);
        let done = Arc::clone(&ended);
        std::thread::spawn(move || {
            let mut chunk = [0u8; 4096];
            loop {
                match stdout.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        if let Ok(mut guard) = sink.lock() {
                            guard.extend_from_slice(&chunk[..read]);
                        }
                    }
                }
            }
            done.store(true, Ordering::Relaxed);
        });
        Some(Self {
            child,
            buffer,
            ended,
        })
    }

    fn snapshot(&self) -> String {
        self.buffer
            .lock()
            .map(|guard| String::from_utf8_lossy(&guard).into_owned())
            .unwrap_or_default()
    }

    fn ended(&self) -> bool {
        self.ended.load(Ordering::Relaxed)
    }
}

impl Drop for LogcatStream {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn verify_lsposed(log: &mut StepLog, stream: Option<&LogcatStream>) {
    let pids = lspd_pids();
    log.step(&format!(
        "CHECK lspd_running={} pids={pids:?}",
        !pids.is_empty()
    ));
    for pid in pids.iter().take(3) {
        log.step(&format!(
            "lspd {pid}: comm={:?} cmdline={:?}",
            proc_comm(*pid),
            proc_cmdline(*pid)
        ));
    }
    let Some(stream) = stream else {
        log.warn("LSPosed logcat stream was not started; service and bridge not confirmed");
        log.step("CHECK lsposed_service_started=unknown");
        log.step("CHECK lsposed_serial_registration=unknown");
        log.step("CHECK lsposed_system_server_bridge=unknown");
        log.step("CHECK lsposed_secret_code_receiver=unknown");
        return;
    };
    // Evidence is normally already in the stream when boot completes; if lspd
    // or the bridge is still finishing, watch the stream for up to 3s more.
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut logcat = String::new();
    let mut service_started;
    let mut proxy_ok;
    let mut bridge_ok;
    let mut receiver_ok;
    let mut stream_ended;
    loop {
        let raw_logcat = stream.snapshot();
        // Only count lines from this soft reboot; an old cycle's "starting
        // server" must not make a failing run look healthy.
        logcat = raw_logcat
            .lines()
            .filter(|line| {
                let timestamp = line
                    .split_whitespace()
                    .next()
                    .and_then(|value| value.parse::<f64>().ok())
                    .unwrap_or(0.0);
                timestamp >= log.started_unix - 0.5
            })
            .collect::<Vec<_>>()
            .join("\n");
        service_started = logcat.contains("starting server")
            || logcat.contains("starting lspd")
            || logcat.contains("started lspd")
            || logcat.contains("LSPSystemServerService");
        proxy_ok = logcat.contains("onRegistration: serial")
            || logcat.contains("Register serial")
            || logcat.contains("LSPSystemServerService");
        bridge_ok = logcat.contains("sent service to bridge")
            || logcat.contains("system server context dispatched")
            || logcat.contains("received system context");
        // v2.2.3 logs "system server context dispatched" from LSPosedBridge;
        // older builds logged "received system context".
        receiver_ok = logcat.contains("system server context dispatched")
            || logcat.contains("received system context");
        stream_ended = stream.ended();
        if (service_started && bridge_ok) || stream_ended || Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // A live stream that saw nothing during the whole window is real evidence
    // of failure. A stream that died early leaves the missing checks unknown
    // instead of reporting a false negative.
    let conclusive = (service_started && bridge_ok) || !stream_ended;
    if !conclusive {
        log.warn("LSPosed logcat stream ended before the bridge was confirmed; reporting unknown");
    }
    let verdict = |ok: bool| -> &'static str {
        if ok {
            "true"
        } else if conclusive {
            "false"
        } else {
            "unknown"
        }
    };
    log.step(&format!(
        "CHECK lsposed_service_started={}",
        verdict(service_started)
    ));
    log.step(&format!(
        "CHECK lsposed_serial_registration={}",
        verdict(proxy_ok)
    ));
    log.step(&format!(
        "CHECK lsposed_system_server_bridge={}",
        verdict(bridge_ok)
    ));
    log.step(&format!(
        "CHECK lsposed_secret_code_receiver={}",
        verdict(receiver_ok)
    ));
    let relevant: Vec<&str> = logcat
        .lines()
        .filter(|line| {
            let lower = line.to_ascii_lowercase();
            lower.contains("lsposed")
                || lower.contains("lspd")
                || lower.contains("serial")
                || lower.contains("bridge")
                || lower.contains("system context")
                || lower.contains("starting server")
                || lower.contains("uncaught exception")
        })
        .collect();
    let start = relevant.len().saturating_sub(50);
    if relevant.is_empty() {
        log.step("logcat LSPosed: (no matching lines)");
    } else {
        log.step("logcat LSPosed (tail):");
        for line in &relevant[start..] {
            log.step(&format!("  {line}"));
        }
    }
}

fn spawn_logged(log: &mut StepLog, label: &str, program: &Path, args: &[&str]) -> Option<Child> {
    log.step(&format!(
        "{label}: {} {}",
        program.display(),
        args.join(" ")
    ));
    let mut cmd = Command::new(program);
    cmd.args(args);
    // Whatever stop/start print lands in the same file: their diagnostics are
    // the only clue when the framework refuses to go down.
    if let Ok(output) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(SOFT_REBOOT_LOG)
    {
        match output.try_clone() {
            Ok(errors) => {
                cmd.stdout(Stdio::from(output));
                cmd.stderr(Stdio::from(errors));
            }
            Err(_) => {
                cmd.stdout(Stdio::from(output));
            }
        }
    }
    match cmd.spawn() {
        Ok(child) => Some(child),
        Err(error) => {
            log.warn(&format!("{label} failed to start: {error}"));
            None
        }
    }
}

fn wait_child(log: &mut StepLog, label: &str, child: &mut Child, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    log.step(&format!("{label} exited 0"));
                } else {
                    log.warn(&format!("{label} exited with {status}"));
                }
                return status.success();
            }
            Ok(None) => {}
            Err(error) => {
                log.warn(&format!("{label} wait failed: {error}"));
                return false;
            }
        }
        if Instant::now() >= deadline {
            log.warn(&format!(
                "{label} still running after {}s",
                timeout.as_secs()
            ));
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn kill9(log: &mut StepLog, name: &str, pid: i32) -> bool {
    if unsafe { libc::kill(pid, libc::SIGKILL) } == 0 {
        log.step(&format!("SIGKILL {name} pid {pid}"));
        true
    } else {
        log.warn(&format!(
            "kill {name} pid {pid} failed: {}",
            std::io::Error::last_os_error()
        ));
        false
    }
}

fn run_mrun(log: &mut StepLog, command: &str, timeout: Duration) -> bool {
    let Some(mut child) = spawn_logged(
        log,
        &format!("mrun {command}"),
        Path::new("/system/bin/sh"),
        &[MRUN_PATH, command],
    ) else {
        return false;
    };
    wait_child(log, &format!("mrun {command}"), &mut child, timeout)
}

const fn resetprop() -> ResetProp {
    ResetProp {
        skip_svc: true,
        persistent: false,
        persist_only: false,
        verbose: false,
        show_context: false,
        rebuild: false,
    }
}

fn set_boot_completed(value: &str) -> Result<()> {
    sys_prop::init().context("Failed to initialize system property API")?;
    resetprop()
        .set("sys.boot_completed", value)
        .with_context(|| format!("Failed to set sys.boot_completed to {value}"))?;
    Ok(())
}

fn reset_boot_completed() -> Result<()> {
    // Set prop value to 0 in advance to ensure resetprop -w works
    info!("reset boot complete prop to 0");
    set_boot_completed("0")
}

/// Returns `true` when the framework flipped the prop, `false` when the timeout
/// ran out. There is no unbounded wait: a framework that comes up without ever
/// setting `sys.boot_completed` (observed when a module kills a service during
/// startup) used to park this process here forever, and the module services at
/// the end of the restart never ran until the next real boot.
fn wait_for_boot_completed(timeout: Duration) -> Result<bool> {
    sys_prop::init().context("Failed to initialize system property API")?;
    let rp = resetprop();
    info!("waiting for boot complete (max {}s)", timeout.as_secs());
    let changed = rp
        .wait("sys.boot_completed", Some("0"), Some(timeout))
        .context("wait for sys.boot_completed failed")?;
    Ok(changed)
}

/// Single-instance lock for `ksud soft-reboot`.
///
/// DirtyFrag's bootstrap and the manager can ask for a soft reboot within a
/// few seconds of each other. Two concurrent runs each stop lspd/zygiskd, run
/// post-fs-data (which starts a second zygiskd) and kill the same zygotes;
/// Zygisk Next then sees an injection it did not finish, writes its abort
/// message and marks its module disabled. The second run is refused here.
/// The flock is tied to the open file description: the forks in
/// `daemonize_with` keep it, it is released when the daemon (or the refused
/// caller) exits, and a crash cannot leave a stale lock behind.
const SOFT_REBOOT_LOCK: &str = "/data/adb/ksu/soft-reboot.lock";

struct SoftRebootLock {
    _file: File,
}

fn acquire_soft_reboot_lock() -> Result<SoftRebootLock> {
    if let Some(parent) = Path::new(SOFT_REBOOT_LOCK).parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create {} failed", parent.display()))?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .open(SOFT_REBOOT_LOCK)
        .with_context(|| format!("open {SOFT_REBOOT_LOCK} failed"))?;
    let ret = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if ret != 0 {
        let error = std::io::Error::last_os_error();
        if error.kind() == std::io::ErrorKind::WouldBlock {
            let msg = "another soft reboot is already in progress; refusing this one";
            warn!("{msg}");
            bail!("{msg}");
        }
        return Err(error).with_context(|| format!("flock({SOFT_REBOOT_LOCK}) failed"));
    }
    // The pid is informational only; the lock is the flock itself.
    let _ = file.set_len(0);
    let _ = writeln!(file, "{}", std::process::id());
    let _ = file.flush();
    Ok(SoftRebootLock { _file: file })
}

/// Restart the application zygotes after refreshing modules. Restarting only
/// system_server leaves the old zygotes alive, so Zygisk modules are not
/// reloaded even though their service scripts ran.
pub fn soft_reboot() -> Result<()> {
    // --- preflight: everything here runs before the daemon fork, so the
    // --- caller (manager / terminal) actually sees the exit status.
    if getuid().as_raw() != 0 {
        let msg = format!(
            "soft reboot needs uid 0, running as uid {}",
            getuid().as_raw()
        );
        warn!("{msg}");
        bail!("{msg}");
    }

    // Refuse a second run before it touches the log file or any daemon.
    let _lock = acquire_soft_reboot_lock()?;

    let mut log = StepLog::new();

    // Avoid restarting the framework against a mismatched kernel: the manager
    // would report a version error anyway.
    if let Err(error) = ksucalls::ensure_uapi_version_matched() {
        log.warn(&format!("{error:#}, soft reboot refused"));
        bail!("{error:#}");
    }

    if !Path::new(MRUN_PATH).exists() {
        let msg = format!("{MRUN_PATH} is missing; refusing a soft reboot without module refresh");
        log.warn(&msg);
        bail!(msg);
    }

    // Used only as a recovery attempt if init does not restart system_server
    // after the zygote processes are killed.
    let start = find_tool("start");

    // --- detach: the calling shell (and the manager) die with the framework.
    utils::daemonize_with(true, || -> Result<()> {
        if let Err(error) = switch_mnt_ns(1) {
            warn!("switch_mnt_ns(1) failed: {error:#} (continuing)");
        }
        if let Err(error) = chdir("/") {
            warn!("chdir(/) failed: {error:#}");
        }
        Ok(())
    })?;

    log.step("refreshing modules before zygote restart");
    log.step(&format!("context: {}", selinux_context()));

    ensure_android_runtime_env(&mut log);

    // Stop module daemons first (Zygisk Next: zygiskd exit, LSPosed: lspctl
    // stop). They are started again by post-fs-data.sh during refresh-mounts
    // and service.sh while the new framework boots. Give lspctl enough time
    // (app_process startup) and verify the old daemons actually exited:
    // a surviving lspd keeps the /data/adb/lspd/lock flock and the "serial"
    // binder name, so the new lspd would either exit immediately or never
    // receive system_server's bridge request.
    log.step("stopping module services (emulated-soft-reboot)");
    if let Err(error) = exec_stage_script(
        "emulated-soft-reboot",
        ScriptWait::Until(Instant::now() + STOP_STAGE_TIMEOUT),
    ) {
        log.warn(&format!("emulated-soft-reboot scripts failed: {error:#}"));
    }
    stop_module_daemons(&mut log);

    // Start collecting LSPosed's log lines now, before lspd restarts. The
    // stream stays in memory so verification after boot does not depend on a
    // slow one-shot logcat dump.
    let lsposed_log = if lsposed_module_expected() {
        let stream = LogcatStream::start();
        if stream.is_none() {
            log.warn("could not start LSPosed logcat stream");
        }
        stream
    } else {
        None
    };

    // A full boot applies install/update/removal before anything else (see
    // on_post_fs_data): modules_update/<id> is moved onto modules/<id>, then
    // modules marked `remove` are deleted. A soft reboot skipped both, so a
    // freshly installed/updated module (e.g. one whose install just copied
    // its files into modules_update/) stayed on its old, possibly-empty
    // modules/<id> forever and kept showing "needs reboot" even though
    // mounts and services were otherwise refreshed successfully.
    if let Err(error) = handle_updated_modules() {
        log.warn(&format!("handle updated modules failed: {error:#}"));
    }
    if let Err(error) = prune_modules() {
        log.warn(&format!("prune modules failed: {error:#}"));
    }
    if let Err(error) = regenerate_preinit_rc() {
        log.warn(&format!("regenerate preinit rc failed: {error:#}"));
    }

    let old = system_server_pids();
    log.step(&format!("system_server before: {old:?}"));

    let zygotes = zygote_pids();
    log.step(&format!("zygote processes before: {zygotes:?}"));
    if zygotes.is_empty() {
        log.warn("no application zygote processes found; refusing a partial soft reboot");
        log.step("done (failed)");
        drop(lsposed_log);
        unsafe { _exit(1) };
    }

    if let Err(error) = reset_boot_completed() {
        log.warn(&format!("reset sys.boot_completed failed: {error:#}"));
    }

    // Stop the framework first, like a normal soft reboot, but keep the old
    // zygotes frozen so init does not start the next framework until LSPosed's
    // proxy is registered. Killing the old system_server releases the real
    // "serial" service; lspd's addService("serial", proxy) then succeeds while
    // no system_server exists, and the next system_server finds the proxy
    // already registered. Before this order lspd raced a booting system_server:
    // if the real "serial" service was already there, lspd's addService threw
    // and the daemon exited.
    let frozen = freeze_zygotes(&mut log, &zygotes);
    if frozen.is_empty() {
        log.warn("could not freeze any zygote; aborting before stopping the framework");
        log.step("done (failed)");
        drop(lsposed_log);
        unsafe { _exit(1) };
    }

    log.step("stopping old system_server");
    for &pid in &old {
        if pid_alive(pid) {
            kill9(&mut log, "old system_server", pid);
        }
    }
    let stale_servers = wait_pids_gone(&old, SYSTEM_SERVER_STOP_WAIT);
    if !stale_servers.is_empty() {
        log.warn(&format!(
            "old system_server still alive: {stale_servers:?}; killing again"
        ));
        for pid in &stale_servers {
            kill9(&mut log, "old system_server", *pid);
        }
        let still = wait_pids_gone(&stale_servers, SYSTEM_SERVER_STOP_WAIT);
        if !still.is_empty() {
            log.warn(&format!("old system_server did not exit: {still:?}"));
        }
    }
    wait_for_serial_absent(&mut log, Duration::from_secs(1));

    // Mount module changes only after system_server is gone. mrun's
    // post-fs-data phase starts Zygisk Next's daemon, and LSPosed's
    // post-fs-data.sh (if present) starts lspd; serial is free now. The new
    // zygotes must inherit this mount view before they start.
    if !run_mrun(&mut log, "refresh-mounts-init", Duration::from_secs(60)) {
        log.warn("module mount refresh failed; restarting the framework anyway");
    } else {
        let _ = wait_for_zygiskd_daemon(&mut log);
    }

    // Start module service scripts too (LSPosed's service.sh retries lspd if
    // post-fs-data.sh was blocked; Zygisk Next's service.sh sets up its cleanup
    // hook), then wait until lspd has installed its "serial" proxy.
    log.step("starting module services before framework start");
    if !run_mrun(&mut log, "services", Duration::from_secs(30)) {
        log.warn("module service scripts did not finish successfully");
    }
    if lsposed_module_expected() {
        let _ = wait_for_lsposed_proxy(&mut log, LSPD_PROXY_WAIT);
    } else {
        log.warn("LSPosed module is missing or disabled; not waiting for lspd proxy");
    }

    // Release the frozen zygotes: init restarts them and the new
    // system_server boots against LSPosed's already-registered proxy.
    let mut killed = 0;
    for &pid in &frozen {
        if kill9(&mut log, "zygote", pid) {
            killed += 1;
        }
    }
    for &pid in &zygotes {
        if !frozen.contains(&pid) && pid_alive(pid) && kill9(&mut log, "zygote", pid) {
            killed += 1;
        }
    }
    log.step(&format!(
        "signalled {killed}/{} zygotes ({} frozen)",
        zygotes.len(),
        frozen.len()
    ));
    if killed == 0 {
        log.warn("could not signal any old zygote; init may already have restarted the framework");
    }

    let mut restarted = wait_for_restarted_system_server(&old, BOOT_TIMEOUT);
    if restarted.is_none() {
        log.warn("init did not start a new system_server; trying start");
        if let Some(start) = start.as_deref() {
            if let Some(mut child) = spawn_logged(&mut log, "start", start, &[]) {
                wait_child(&mut log, "start", &mut child, Duration::from_secs(30));
            }
        }
        restarted = wait_for_restarted_system_server(&old, BOOT_TIMEOUT);
    }

    match restarted {
        Some(pids) => {
            log.step(&format!("framework back: system_server {pids:?}"));
            match wait_for_boot_completed(BOOT_TIMEOUT) {
                Ok(true) => log.step("boot completed"),
                Ok(false) => log.warn(
                    "sys.boot_completed did not flip within the timeout; verifying modules anyway",
                ),
                Err(error) => log.warn(&format!("wait for boot completed failed: {error:#}")),
            }
            on_boot_completed();
            log.step("verifying Zygisk Next injection and LSPosed service");
            let _ = wait_for_zygisk_injection(&mut log);
            verify_lsposed(&mut log, lsposed_log.as_ref());
        }
        None => {
            log.warn("no replacement system_server after zygote restart; manual recovery is needed");
            if let Err(error) = set_boot_completed("1") {
                log.warn(&format!("restore sys.boot_completed failed: {error:#}"));
            }
            log.step("done (failed)");
            drop(lsposed_log);
            unsafe { _exit(1) };
        }
    }

    drop(lsposed_log);
    log.step("done");
    unsafe {
        _exit(0);
    }
}
