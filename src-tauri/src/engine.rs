//! The container engine: Podman (since 1.2.0 the only supported engine, on
//! Windows and macOS via the `podman` CLI and its machine). Starts Podman on
//! demand and knows its connection endpoints.
//!
//! Up to 1.1.x the app also supported Docker Desktop; the choice was stored in
//! `engine.json` in the app config directory (`{"engine":"docker"}`) or, on
//! Windows, in the registry value `HKCU\Software\Code-Pruefer\Engine`
//! (written by the installer). A stored "docker" is migrated to Podman: the
//! app shows a one-time notice ([`EngineChoice::docker_migration`]) until
//! [`acknowledge_migration`] writes `{"engine":"podman","dockerNoticeShown":true}`.
//! The installer of 1.2.0 always writes "podman" and, if the previous value
//! was "docker", also `EngineMigratedFrom` = "docker". Docker Desktop itself
//! is never touched.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::podman_setup;

/// The only engine since 1.2.0 (kept as a type for the frontend).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    #[default]
    Podman,
}

/// Display name of the engine in messages.
pub const ENGINE_NAME: &str = "Podman";
/// Official download and installation instructions (macOS: .pkg installer).
pub const DOWNLOAD_URL: &str = "https://podman.io/";

/// An engine value stored by 1.1.x or later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stored {
    Podman,
    /// Docker Desktop (1.1.x), migrated to Podman.
    Docker,
}

impl Stored {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "docker" => Some(Self::Docker),
            "podman" => Some(Self::Podman),
            _ => None,
        }
    }
}

/// Where the stored engine value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ChoiceSource {
    Config,
    Registry,
    Default,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineChoice {
    pub engine: Engine,
    pub source: ChoiceSource,
    /// Docker Desktop was chosen before 1.2.0 and the one-time notice
    /// „Ab 1.2.0 nutzt der Code-Prüfer Podman“ has not been confirmed yet.
    pub docker_migration: bool,
}

/// What config file and registry say (input of [`resolve`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Saved {
    /// `engine.json`: stored value and whether the notice was confirmed.
    pub config: Option<(Stored, bool)>,
    /// Registry value `Engine` (Windows installer).
    pub registry: Option<Stored>,
    /// Registry value `EngineMigratedFrom` is "docker" (installer 1.2.0
    /// replaced an earlier "docker").
    pub registry_migrated_from_docker: bool,
}

pub const CONFIG_FILE: &str = "engine.json";
pub const REGISTRY_KEY: &str = r"Software\Code-Pruefer";
pub const REGISTRY_VALUE: &str = "Engine";
pub const REGISTRY_MIGRATED_VALUE: &str = "EngineMigratedFrom";

const POLL_INTERVAL: Duration = Duration::from_secs(2);
/// How long to wait for the API after launching the engine.
const START_TIMEOUT: Duration = Duration::from_secs(120);
/// `podman machine init` downloads a VM image on first use.
const PODMAN_INIT_TIMEOUT: Duration = Duration::from_secs(20 * 60);
const PODMAN_CMD_TIMEOUT: Duration = Duration::from_secs(5 * 60);
const PODMAN_QUERY_TIMEOUT: Duration = Duration::from_secs(15);

static CONFIG_DIR: OnceLock<PathBuf> = OnceLock::new();
/// Podman's API endpoint as reported by `podman machine inspect`
/// (Windows: named pipe, macOS: unix socket of the machine).
static PODMAN_PIPE: Mutex<Option<String>> = Mutex::new(None);
static PODMAN_PIPE_QUERIED: AtomicBool = AtomicBool::new(false);
static STARTING: AtomicBool = AtomicBool::new(false);

/// Sets the app config directory (called once at app start).
pub fn init(config_dir: PathBuf) {
    let _ = CONFIG_DIR.set(config_dir);
}

/// The app config directory, if known.
pub fn config_dir() -> Option<&'static Path> {
    CONFIG_DIR.get().map(PathBuf::as_path)
}

/// The engine is always Podman; `docker_migration` says whether the user
/// chose Docker Desktop before 1.2.0 and has not seen the notice yet. An
/// app setting wins over the registry (as in 1.1.x): who switched to Podman
/// in the app gets no notice. Pure, unit-tested.
pub fn resolve(saved: &Saved) -> EngineChoice {
    let source = if saved.config.is_some() {
        ChoiceSource::Config
    } else if saved.registry.is_some() {
        ChoiceSource::Registry
    } else {
        ChoiceSource::Default
    };
    let docker_migration = match saved.config {
        Some((stored, notice_shown)) => stored == Stored::Docker && !notice_shown,
        None => saved.registry == Some(Stored::Docker) || saved.registry_migrated_from_docker,
    };
    EngineChoice {
        engine: Engine::Podman,
        source,
        docker_migration,
    }
}

/// The effective engine choice.
pub fn current() -> EngineChoice {
    let (registry, registry_migrated_from_docker) = read_registry();
    resolve(&Saved {
        config: config_dir().and_then(read_config),
        registry,
        registry_migrated_from_docker,
    })
}

/// Confirms the one-time Docker-to-Podman notice: stores Podman with the
/// notice marked as shown.
pub fn acknowledge_migration() -> Result<EngineChoice, String> {
    let dir = config_dir().ok_or_else(|| "Konfigurationsordner ist nicht bekannt.".to_string())?;
    write_config(dir, Stored::Podman, true)?;
    Ok(current())
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConfigFile {
    engine: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    docker_notice_shown: bool,
}

fn parse_config(json: &str) -> Option<(Stored, bool)> {
    let c = serde_json::from_str::<ConfigFile>(json).ok()?;
    Some((Stored::parse(&c.engine)?, c.docker_notice_shown))
}

fn read_config(dir: &Path) -> Option<(Stored, bool)> {
    parse_config(&std::fs::read_to_string(dir.join(CONFIG_FILE)).ok()?)
}

fn write_config(dir: &Path, stored: Stored, docker_notice_shown: bool) -> Result<(), String> {
    let engine = match stored {
        Stored::Podman => "podman",
        Stored::Docker => "docker",
    };
    let json = serde_json::to_string_pretty(&ConfigFile {
        engine: engine.into(),
        docker_notice_shown,
    })
    .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir)
        .and_then(|_| std::fs::write(dir.join(CONFIG_FILE), json))
        .map_err(|e| format!("Einstellung konnte nicht gespeichert werden: {e}"))
}

/// Registry values `Engine` and `EngineMigratedFrom` == "docker".
#[cfg(windows)]
fn read_registry() -> (Option<Stored>, bool) {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(REGISTRY_KEY) else {
        return (None, false);
    };
    let engine = key
        .get_value::<String, _>(REGISTRY_VALUE)
        .ok()
        .and_then(|v| Stored::parse(&v));
    let migrated = key
        .get_value::<String, _>(REGISTRY_MIGRATED_VALUE)
        .ok()
        .and_then(|v| Stored::parse(&v))
        == Some(Stored::Docker);
    (engine, migrated)
}

#[cfg(not(windows))]
fn read_registry() -> (Option<Stored>, bool) {
    (None, false)
}

// ---------------------------------------------------------------------------
// Connection endpoints

pub fn is_podman_host(host: &str) -> bool {
    host.to_ascii_lowercase().contains("podman")
}

/// Orders `hosts` so Podman's own endpoints come first (stable), dropping
/// duplicates. Generic endpoints (`docker.sock`, `docker_engine` pipe) stay
/// as fallback: Podman can serve them too; whether the answer really comes
/// from Podman is checked on connect (`runner::docker::try_host`).
pub fn prefer_podman(hosts: Vec<String>) -> Vec<String> {
    let (podman, other): (Vec<String>, Vec<String>) =
        hosts.into_iter().partition(|h| is_podman_host(h));
    let mut out: Vec<String> = Vec::new();
    for h in podman.into_iter().chain(other) {
        if !out.contains(&h) {
            out.push(h);
        }
    }
    out
}

/// Converts a Windows pipe path (`\\.\pipe\podman-machine-default`) into a
/// bollard host (`npipe:////./pipe/podman-machine-default`).
pub fn pipe_path_to_host(path: &str) -> Option<String> {
    const PREFIX: &str = "//./pipe/";
    let p = path.trim().replace('\\', "/");
    if p.len() <= PREFIX.len() || !p.to_ascii_lowercase().starts_with(PREFIX) {
        return None;
    }
    Some(format!("npipe://{p}"))
}

/// Converts the machine's API socket path on macOS (Podman 5:
/// `$TMPDIR/podman/podman-machine-default-api.sock`) into a bollard host.
pub fn socket_path_to_host(path: &str) -> Option<String> {
    let p = path.trim();
    (p.starts_with('/') && p.len() > 1).then(|| format!("unix://{p}"))
}

/// Podman endpoint from one line of `podman machine inspect` output.
fn podman_endpoint_to_host(line: &str) -> Option<String> {
    if cfg!(windows) {
        pipe_path_to_host(line)
    } else {
        socket_path_to_host(line)
    }
}

/// The Podman endpoint found by the last `podman machine inspect`, if any.
pub fn discovered_podman_host() -> Option<String> {
    PODMAN_PIPE.lock().ok().and_then(|g| g.clone())
}

/// On Windows and macOS, asks Podman once for its endpoint (pipe or socket)
/// so `candidate_hosts` can use it. No-op elsewhere.
pub async fn ensure_podman_pipe() {
    if !cfg!(any(windows, target_os = "macos")) {
        return;
    }
    if PODMAN_PIPE_QUERIED.swap(true, Ordering::SeqCst) {
        return;
    }
    refresh_podman_pipe(None).await;
}

async fn refresh_podman_pipe(machine: Option<&str>) {
    if !cfg!(any(windows, target_os = "macos")) {
        return;
    }
    let Some(podman) = podman_path() else {
        return;
    };
    let query = if cfg!(windows) {
        PODMAN_PIPE_QUERY
    } else {
        PODMAN_SOCKET_QUERY
    };
    let mut args = strings(query);
    args.extend(machine.map(String::from));
    if let Ok(out) = run_cmd(&podman, &args, PODMAN_QUERY_TIMEOUT).await {
        if let Some(host) = String::from_utf8_lossy(&out.stdout)
            .lines()
            .find_map(podman_endpoint_to_host)
        {
            if let Ok(mut g) = PODMAN_PIPE.lock() {
                *g = Some(host);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Locating the engines

/// First `name` in an absolute `PATH` entry; relative entries (`.`, empty)
/// are skipped, so a program in the working directory is never started.
pub fn find_on_path(name: &str) -> Option<PathBuf> {
    find_in(name, &std::env::var_os("PATH")?)
}

fn find_in(name: &str, paths: &std::ffi::OsStr) -> Option<PathBuf> {
    let exe = if cfg!(windows) { ".exe" } else { "" };
    std::env::split_paths(paths)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(format!("{name}{exe}")))
        .find(|p| p.is_file())
}

fn program_files() -> Vec<PathBuf> {
    ["ProgramW6432", "ProgramFiles"]
        .iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .collect()
}

/// `InstallDir` of the Podman MSI installer (`HKCU`/`HKLM\SOFTWARE\Podman`).
#[cfg(windows)]
fn podman_registry_dirs() -> Vec<PathBuf> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .filter_map(|root| {
            RegKey::predef(root)
                .open_subkey(r"SOFTWARE\Podman")
                .ok()?
                .get_value::<String, _>("InstallDir")
                .ok()
        })
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .collect()
}

/// Default locations of the `podman` CLI besides PATH. Windows: the MSI
/// installer (Podman 5.7+: per user `%LOCALAPPDATA%\Programs\Podman`, per
/// machine `%ProgramFiles%\Podman`) and the older setup.exe
/// (`%ProgramFiles%\RedHat\Podman`); macOS: the .pkg installer and Homebrew
/// (GUI apps on macOS do not inherit the shell's PATH).
pub fn podman_candidates() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        #[cfg(windows)]
        candidates.extend(
            podman_registry_dirs()
                .into_iter()
                .map(|d| d.join("podman.exe")),
        );
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(local)
                    .join("Programs")
                    .join("Podman")
                    .join("podman.exe"),
            );
        }
        for pf in program_files() {
            candidates.push(pf.join("Podman").join("podman.exe"));
            candidates.push(pf.join("RedHat").join("Podman").join("podman.exe"));
        }
    } else if cfg!(target_os = "macos") {
        for p in [
            "/opt/podman/bin/podman",
            "/opt/homebrew/bin/podman",
            "/usr/local/bin/podman",
        ] {
            candidates.push(p.into());
        }
    }
    candidates
}

/// The `podman` CLI (a real file): PATH first, then [`podman_candidates`].
/// `None` means Podman is not installed.
pub fn podman_path() -> Option<PathBuf> {
    find_on_path("podman").or_else(|| podman_candidates().into_iter().find(|p| p.is_file()))
}

// ---------------------------------------------------------------------------
// Podman machine handling

const PODMAN_LIST: &[&str] = &["machine", "list", "--format", "{{.Name}}"];
const PODMAN_PIPE_QUERY: &[&str] = &[
    "machine",
    "inspect",
    "--format",
    "{{.ConnectionInfo.PodmanPipe.Path}}",
];
const PODMAN_SOCKET_QUERY: &[&str] = &[
    "machine",
    "inspect",
    "--format",
    "{{.ConnectionInfo.PodmanSocket.Path}}",
];

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| s.to_string()).collect()
}

/// Picks the machine to start from `podman machine list --format {{.Name}}`
/// output: the default (marked with `*`) or else the first one.
pub fn pick_machine(list_output: &str) -> Option<String> {
    let names: Vec<&str> = list_output
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let chosen = names
        .iter()
        .find(|n| n.ends_with('*'))
        .or_else(|| names.first())?;
    Some(chosen.trim_end_matches('*').trim().to_string())
}

/// Podman CLI calls needed to get a running machine.
pub fn podman_start_steps(machine: Option<&str>) -> Vec<Vec<String>> {
    match machine {
        None => vec![
            strings(&["machine", "init"]),
            strings(&["machine", "start"]),
        ],
        Some(name) => vec![strings(&["machine", "start", name])],
    }
}

// ---------------------------------------------------------------------------
// Starting the engine

/// What [`ensure_running_with`] needs from the outside world; the real
/// implementation is [`RealOps`], tests simulate Podman.
pub trait EngineOps: Sync {
    type Client: Send;
    /// Connects with retries ([`crate::runner::docker::connect`]).
    fn connect(&self) -> impl Future<Output = Result<Self::Client, String>> + Send;
    /// One quick connection attempt while the engine starts.
    fn poll(&self) -> impl Future<Output = Result<Self::Client, String>> + Send;
    /// Whether the `podman` CLI exists ([`podman_path`]).
    fn installed(&self) -> bool;
    /// Starts the Podman machine; `Ok(Some(note))` is a non-fatal message.
    fn launch(
        &self,
        on_message: &mut (dyn FnMut(String) + Send),
    ) -> impl Future<Output = Result<Option<String>, String>> + Send;
    /// Asks Podman for its endpoint again (it may change on start).
    fn refresh_podman(&self) -> impl Future<Output = ()> + Send;
}

/// The real engine: bollard connections and the launch code below.
pub struct RealOps;

impl EngineOps for RealOps {
    type Client = bollard::Docker;

    async fn connect(&self) -> Result<bollard::Docker, String> {
        crate::runner::docker::connect()
            .await
            .map_err(|e| e.to_string())
    }

    async fn poll(&self) -> Result<bollard::Docker, String> {
        crate::runner::docker::connect_quick()
            .await
            .map_err(|e| e.to_string())
    }

    fn installed(&self) -> bool {
        podman_path().is_some()
    }

    async fn launch(
        &self,
        on_message: &mut (dyn FnMut(String) + Send),
    ) -> Result<Option<String>, String> {
        launch(on_message).await
    }

    async fn refresh_podman(&self) {
        refresh_podman_pipe(None).await;
    }
}

/// Timing of [`ensure_running_with`].
#[derive(Debug, Clone, Copy)]
pub struct StartTiming {
    pub poll_interval: Duration,
    pub timeout: Duration,
}

pub const START_TIMING: StartTiming = StartTiming {
    poll_interval: POLL_INTERVAL,
    timeout: START_TIMEOUT,
};

/// Makes sure Podman answers: connects (with retries) and otherwise starts
/// the Podman machine and waits for its API, reporting German status
/// messages („Podman wird gestartet …“). Without the `podman` CLI nothing is
/// started: the error only says that Podman is missing (no connection
/// details). `starting` keeps a second caller (double click, run and AI at
/// once) from launching it twice; that caller only waits. Returns a
/// connected client or a German error message.
pub async fn ensure_running_with<O: EngineOps>(
    ops: &O,
    timing: StartTiming,
    starting: &AtomicBool,
    on_message: &mut (dyn FnMut(String) + Send),
) -> Result<O::Client, String> {
    let first_error = match ops.connect().await {
        Ok(c) => return Ok(c),
        Err(e) => e,
    };
    if !ops.installed() {
        return Err(not_installed());
    }
    let name = ENGINE_NAME;
    on_message(format!("{name} wird gestartet …"));
    let launch_note = if starting.swap(true, Ordering::SeqCst) {
        None
    } else {
        let r = ops.launch(on_message).await;
        starting.store(false, Ordering::SeqCst);
        match r {
            Ok(note) => note,
            Err(e) => return Err(format!("{e} (Verbindungsversuch: {first_error})")),
        }
    };

    let started = Instant::now();
    loop {
        ops.refresh_podman().await;
        let last_error = match ops.poll().await {
            Ok(c) => return Ok(c),
            Err(e) => e,
        };
        let waited = started.elapsed();
        if waited >= timing.timeout {
            let mut msg = format!(
                "{name} wurde gestartet, antwortet aber nach {} s noch nicht. Bitte „Erneut \
                 prüfen“ klicken; hilft das nicht, den Computer neu starten.",
                waited.as_secs()
            );
            if let Some(note) = launch_note {
                msg.push_str(&format!(" Meldung: {note}"));
            }
            // What the last connection attempt said (per endpoint), so the
            // cause is visible and can be reported.
            msg.push_str(&format!(" Letzter Verbindungsversuch: {last_error}"));
            return Err(msg);
        }
        on_message(format!("{name} wird gestartet … ({} s)", waited.as_secs()));
        tokio::time::sleep(timing.poll_interval).await;
    }
}

/// Podman answers (started if needed); returns a client for it.
/// Used by runs and test generation, so they do not depend on the
/// frontend's (possibly stale) engine status.
pub async fn ensure_running(
    mut on_message: impl FnMut(String) + Send,
) -> Result<bollard::Docker, String> {
    ensure_running_with(&RealOps, START_TIMING, &STARTING, &mut on_message).await
}

/// Starts Podman and waits until its API answers, reporting German status
/// messages. Returns a German error message on failure.
pub async fn start(mut on_message: impl FnMut(String) + Send) -> Result<(), String> {
    ensure_running_with(&RealOps, START_TIMING, &STARTING, &mut on_message)
        .await
        .map(|_| ())
}

/// German message: Podman is not installed (Windows: bundled installer,
/// macOS: podman.io).
pub fn not_installed() -> String {
    if cfg!(windows) {
        format!(
            "Podman ist nicht installiert. Bitte „Podman installieren“ klicken (ohne \
             Administratorrechte) oder Podman von {DOWNLOAD_URL} installieren."
        )
    } else if cfg!(target_os = "macos") {
        format!(
            "Podman ist nicht installiert. Bitte den Installer (.pkg) von {DOWNLOAD_URL} \
             installieren und danach „Erneut prüfen“ klicken."
        )
    } else {
        "Podman ist nicht installiert. Bitte Podman über die Paketverwaltung installieren \
         (z. B. „sudo apt install podman“)."
            .to_string()
    }
}

/// Starts the Podman machine. `Ok(Some(note))` carries a non-fatal message
/// (e.g. "already running") to show if the API never comes up.
async fn launch(on_message: &mut (dyn FnMut(String) + Send)) -> Result<Option<String>, String> {
    if !cfg!(any(windows, target_os = "macos")) {
        // Linux: Podman is a system/user service; starting it needs root
        // or systemd specifics, so we leave that to the user.
        return Err(
            "Automatischer Start ist unter Linux nicht vorgesehen. Bitte Podman starten \
             (z. B. „systemctl --user start podman.socket“)."
                .to_string(),
        );
    }
    let podman = podman_path().ok_or_else(not_installed)?;
    let list = run_cmd(&podman, &strings(PODMAN_LIST), PODMAN_QUERY_TIMEOUT).await?;
    if !list.status.success() {
        return Err(format!(
            "„podman machine list“ ist fehlgeschlagen: {}",
            output_detail(&list)
        ));
    }
    let machine = pick_machine(&String::from_utf8_lossy(&list.stdout));
    if machine.is_none() && cfg!(windows) {
        // `podman machine init` needs WSL2; Podman no longer installs it.
        if let Some(msg) = podman_setup::wsl_missing().await {
            return Err(msg);
        }
    }
    let mut note = None;
    for step in podman_start_steps(machine.as_deref()) {
        let is_init = step.get(1).map(String::as_str) == Some("init");
        let timeout = if is_init {
            on_message(
                "Podman-Maschine wird eingerichtet (einmalig, kann einige Minuten dauern) …".into(),
            );
            PODMAN_INIT_TIMEOUT
        } else {
            on_message("Podman wird gestartet …".into());
            PODMAN_CMD_TIMEOUT
        };
        let out = run_cmd(&podman, &step, timeout).await?;
        if !out.status.success() {
            let detail = output_detail(&out);
            if is_init {
                let mut msg =
                    format!("Die Podman-Maschine konnte nicht eingerichtet werden: {detail}");
                if cfg!(windows) {
                    msg.push(' ');
                    msg.push_str(podman_setup::WSL_HINT);
                }
                return Err(msg);
            }
            // e.g. "already running" – the poll decides.
            note = Some(detail);
        }
    }
    refresh_podman_pipe(machine.as_deref()).await;
    Ok(note)
}

const PODMAN_INFO: &[&str] = &[
    "info",
    "--format",
    "cgroup={{.Host.CgroupsVersion}} controllers={{.Host.CgroupControllers}} \
     rootless={{.Host.Security.Rootless}}",
];

/// `podman info` in one line (cgroup version, controllers, rootless) as
/// extra diagnosis for a limits error; `None` without CLI or on failure.
/// Not decisive: setups whose probe container works can report no
/// controllers here.
pub async fn podman_info_summary() -> Option<String> {
    let podman = podman_path()?;
    let out = run_cmd(&podman, &strings(PODMAN_INFO), PODMAN_QUERY_TIMEOUT)
        .await
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !text.is_empty()).then_some(text)
}

/// Version of the installed Podman CLI (`podman --version`).
pub async fn podman_version() -> Option<(u32, u32, u32)> {
    let podman = podman_path()?;
    let out = run_cmd(&podman, &strings(&["--version"]), PODMAN_QUERY_TIMEOUT)
        .await
        .ok()?;
    podman_setup::parse_podman_version(&String::from_utf8_lossy(&out.stdout))
}

// ---------------------------------------------------------------------------
// „Podman-Umgebung reparieren“

/// Result of a successful repair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Repaired {
    /// New machine (rootless) whose probe container works.
    Recreated,
    /// The new rootless machine still lacked the controllers; the machine
    /// now runs rootful (containers still run as 1000:1000 without
    /// capabilities, network or writable root file system).
    Rootful,
}

/// What [`repair_with`] needs from the outside world; the real
/// implementation is [`RealRepair`], tests use a simulation.
pub trait RepairOps: Sync {
    /// Runs `podman <args>`; `Err` with the German detail on failure.
    fn podman(
        &self,
        args: Vec<String>,
        timeout: Duration,
    ) -> impl Future<Output = Result<(), String>> + Send;
    /// The machine to repair (default or first), `None` if there is none.
    fn machine(&self) -> impl Future<Output = Result<Option<String>, String>> + Send;
    /// Windows: German hint if WSL2 is not ready.
    fn wsl_missing(&self) -> impl Future<Output = Option<String>> + Send;
    /// Connects to the started machine, loads the bundled images and starts
    /// the probe container: `Ok(None)` limits work, `Ok(Some(msg))` limits
    /// missing (German message), `Err` anything else.
    fn start_and_probe(
        &self,
        machine: &str,
        on_message: &mut (dyn FnMut(String) + Send),
    ) -> impl Future<Output = Result<Option<String>, String>> + Send;
}

/// Default machine name of `podman machine init`.
pub const DEFAULT_MACHINE: &str = "podman-machine-default";

/// Re-creates the Podman machine (only after the user confirmed: its
/// containers and images are deleted): stop, remove, init with the
/// installed Podman (machines from Podman >= 6.2 get the cgroup controllers
/// on WSL >= 2.9), start, probe. If the controllers are still missing, the
/// machine is switched to rootful (`podman machine set --rootful`) and
/// probed again. The limits are never left out: if the probe still fails,
/// the repair fails with the message.
pub async fn repair_with<O: RepairOps>(
    ops: &O,
    on_message: &mut (dyn FnMut(String) + Send),
) -> Result<Repaired, String> {
    let existing = ops.machine().await?;
    let name = existing
        .clone()
        .unwrap_or_else(|| DEFAULT_MACHINE.to_string());
    if let Some(m) = &existing {
        on_message("Podman-Maschine wird angehalten …".into());
        // Already stopped is fine.
        let _ = ops
            .podman(strings(&["machine", "stop", m]), PODMAN_CMD_TIMEOUT)
            .await;
        on_message("Alte Podman-Maschine wird entfernt …".into());
        ops.podman(
            strings(&["machine", "rm", "--force", m]),
            PODMAN_CMD_TIMEOUT,
        )
        .await
        .map_err(|e| format!("Die alte Podman-Maschine ließ sich nicht entfernen: {e}"))?;
    }
    if cfg!(windows) {
        if let Some(msg) = ops.wsl_missing().await {
            return Err(msg);
        }
    }
    on_message("Neue Podman-Maschine wird eingerichtet (kann einige Minuten dauern) …".into());
    ops.podman(strings(&["machine", "init", &name]), PODMAN_INIT_TIMEOUT)
        .await
        .map_err(|e| format!("Die Podman-Maschine konnte nicht eingerichtet werden: {e}"))?;
    on_message("Podman wird gestartet …".into());
    ops.podman(strings(&["machine", "start", &name]), PODMAN_CMD_TIMEOUT)
        .await
        .map_err(|e| format!("Die neue Podman-Maschine startet nicht: {e}"))?;
    let Some(first) = ops.start_and_probe(&name, on_message).await? else {
        return Ok(Repaired::Recreated);
    };
    on_message(
        "Auch die neue Maschine kann die Grenzen nicht setzen – sie wird auf „rootful“ \
         umgestellt …"
            .into(),
    );
    ops.podman(strings(&["machine", "stop", &name]), PODMAN_CMD_TIMEOUT)
        .await
        .map_err(|e| format!("Die Podman-Maschine ließ sich nicht anhalten: {e} ({first})"))?;
    ops.podman(
        strings(&["machine", "set", "--rootful", &name]),
        PODMAN_CMD_TIMEOUT,
    )
    .await
    .map_err(|e| format!("„podman machine set --rootful“ ist fehlgeschlagen: {e} ({first})"))?;
    ops.podman(strings(&["machine", "start", &name]), PODMAN_CMD_TIMEOUT)
        .await
        .map_err(|e| format!("Die Podman-Maschine startet nicht: {e}"))?;
    match ops.start_and_probe(&name, on_message).await? {
        None => Ok(Repaired::Rootful),
        Some(msg) => Err(format!(
            "Die Podman-Umgebung wurde neu angelegt und auf „rootful“ umgestellt, kann die \
             Grenzen aber weiterhin nicht setzen. Bitte WSL aktualisieren („wsl --update“) und \
             den Computer neu starten. {msg}"
        )),
    }
}

/// The real [`RepairOps`].
pub struct RealRepair {
    pub podman: PathBuf,
}

impl RepairOps for RealRepair {
    async fn podman(&self, args: Vec<String>, timeout: Duration) -> Result<(), String> {
        let out = run_cmd(&self.podman, &args, timeout).await?;
        if out.status.success() {
            Ok(())
        } else {
            Err(output_detail(&out))
        }
    }

    async fn machine(&self) -> Result<Option<String>, String> {
        let list = run_cmd(&self.podman, &strings(PODMAN_LIST), PODMAN_QUERY_TIMEOUT).await?;
        if !list.status.success() {
            return Err(format!(
                "„podman machine list“ ist fehlgeschlagen: {}",
                output_detail(&list)
            ));
        }
        Ok(pick_machine(&String::from_utf8_lossy(&list.stdout)))
    }

    async fn wsl_missing(&self) -> Option<String> {
        podman_setup::wsl_missing().await
    }

    async fn start_and_probe(
        &self,
        machine: &str,
        on_message: &mut (dyn FnMut(String) + Send),
    ) -> Result<Option<String>, String> {
        refresh_podman_pipe(Some(machine)).await;
        let docker = ensure_running(&mut *on_message).await?;
        crate::runner::reset_limits_probe();
        on_message("Prüf-Umgebungen werden in Podman geladen …".into());
        let report = crate::runner::images::prepare_all(&docker, |_| {}).await;
        if let Some(e) = report.errors.first() {
            return Err(format!("Die Prüf-Umgebungen ließen sich nicht laden: {e}"));
        }
        on_message("Prüfe die Grenzen der Prüf-Container …".into());
        match crate::runner::probe_present_image(&docker).await {
            Ok(true) => Ok(None),
            Ok(false) => Err(
                "Die Prüf-Umgebungen fehlen (kein Image zum Prüfen der Grenzen). Bitte \
                 „Images aktualisieren“ klicken."
                    .to_string(),
            ),
            Err(crate::runner::RunnerError::Limits(msg)) => Ok(Some(msg)),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// Stops the default Podman machine (before an update of Podman itself);
/// errors are ignored (the machine may not exist or not run).
pub async fn stop_machine() {
    if let Some(podman) = podman_path() {
        let _ = run_cmd(
            &podman,
            &strings(&["machine", "stop", DEFAULT_MACHINE]),
            Duration::from_secs(120),
        )
        .await;
    }
}

/// „Podman-Umgebung reparieren“ (Windows/macOS, after confirmation in the
/// app). See [`repair_with`].
pub async fn repair(mut on_message: impl FnMut(String) + Send) -> Result<Repaired, String> {
    if !cfg!(any(windows, target_os = "macos")) {
        return Err(
            "Die Reparatur der Podman-Maschine gibt es nur unter Windows und macOS.".to_string(),
        );
    }
    let podman = podman_path().ok_or_else(not_installed)?;
    if STARTING.swap(true, Ordering::SeqCst) {
        return Err("Podman wird gerade gestartet – bitte danach erneut versuchen.".to_string());
    }
    let r = repair_with(&RealRepair { podman }, &mut on_message).await;
    STARTING.store(false, Ordering::SeqCst);
    r
}

/// stderr of a failed command, else stdout, else the exit code.
fn output_detail(out: &std::process::Output) -> String {
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if !err.is_empty() {
        return err;
    }
    let std = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !std.is_empty() {
        return std;
    }
    match out.status.code() {
        Some(c) => format!("Exit-Code {c}"),
        None => "ohne Exit-Code beendet".to_string(),
    }
}

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Runs a CLI command without a console window and captures its output.
pub(crate) async fn run_cmd(
    program: &Path,
    args: &[String],
    timeout: Duration,
) -> Result<std::process::Output, String> {
    let mut cmd = tokio::process::Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let shown = format!("{} {}", program.display(), args.join(" "));
    match tokio::time::timeout(timeout, cmd.output()).await {
        Ok(Ok(out)) => Ok(out),
        Ok(Err(e)) => Err(format!("„{shown}“ konnte nicht ausgeführt werden: {e}")),
        Err(_) => Err(format!(
            "Zeitüberschreitung nach {} s bei „{shown}“.",
            timeout.as_secs()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn path_lookup_skips_relative_entries() {
        let dir = std::env::temp_dir().join(format!("cp-path-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(dir.join("bin").join("podman"), "").unwrap();
        let cwd = std::env::current_dir().unwrap();
        // A relative entry that would resolve to the planted file.
        let rel = pathdiff(&dir.join("bin"), &cwd);
        let paths = std::env::join_paths([rel.clone(), PathBuf::from("/nonexistent")]).unwrap();
        assert_eq!(find_in("podman", &paths), None, "{rel:?}");
        let paths = std::env::join_paths([dir.join("bin")]).unwrap();
        assert_eq!(
            find_in("podman", &paths),
            Some(dir.join("bin").join("podman"))
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `target` relative to `base` (both absolute), via "..".
    #[cfg(unix)]
    fn pathdiff(target: &Path, base: &Path) -> PathBuf {
        let mut rel = PathBuf::new();
        for _ in base.components().skip(1) {
            rel.push("..");
        }
        rel.join(target.strip_prefix("/").unwrap())
    }

    #[test]
    fn parse_is_lenient() {
        assert_eq!(Stored::parse(" Podman\r\n"), Some(Stored::Podman));
        assert_eq!(Stored::parse("DOCKER"), Some(Stored::Docker));
        assert_eq!(Stored::parse("lxc"), None);
        assert_eq!(Stored::parse(""), None);
    }

    fn saved(config: Option<(Stored, bool)>, registry: Option<Stored>, migrated: bool) -> Saved {
        Saved {
            config,
            registry,
            registry_migrated_from_docker: migrated,
        }
    }

    #[test]
    fn engine_is_always_podman_with_source() {
        for (s, source) in [
            (
                saved(Some((Stored::Docker, false)), None, false),
                ChoiceSource::Config,
            ),
            (
                saved(None, Some(Stored::Podman), false),
                ChoiceSource::Registry,
            ),
            (saved(None, None, false), ChoiceSource::Default),
        ] {
            let c = resolve(&s);
            assert_eq!((c.engine, c.source), (Engine::Podman, source));
        }
    }

    #[test]
    fn docker_choice_is_migrated_with_a_one_time_notice() {
        // App setting "docker" (1.1.x), not confirmed yet.
        assert!(resolve(&saved(Some((Stored::Docker, false)), None, false)).docker_migration);
        // Confirmed: no notice any more.
        assert!(
            !resolve(&saved(
                Some((Stored::Podman, true)),
                Some(Stored::Podman),
                true
            ))
            .docker_migration
        );
        // Installer 1.1.x wrote "docker" (no app setting) …
        assert!(resolve(&saved(None, Some(Stored::Docker), false)).docker_migration);
        // … installer 1.2.0 replaced it by "podman" and noted the migration.
        assert!(resolve(&saved(None, Some(Stored::Podman), true)).docker_migration);
        // Who chose Podman in the app (1.1.x) sees no notice, whatever the
        // installer stored.
        assert!(
            !resolve(&saved(
                Some((Stored::Podman, false)),
                Some(Stored::Docker),
                true
            ))
            .docker_migration
        );
        // Fresh installation.
        assert!(!resolve(&saved(None, Some(Stored::Podman), false)).docker_migration);
        assert!(!resolve(&saved(None, None, false)).docker_migration);
    }

    #[test]
    fn config_file_roundtrip() {
        let dir =
            std::env::temp_dir().join(format!("code-pruefer-engine-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(read_config(&dir), None);
        write_config(&dir, Stored::Docker, false).unwrap();
        assert_eq!(read_config(&dir), Some((Stored::Docker, false)));
        let raw = std::fs::read_to_string(dir.join(CONFIG_FILE)).unwrap();
        assert!(!raw.contains("dockerNoticeShown"), "{raw}");
        write_config(&dir, Stored::Podman, true).unwrap();
        assert_eq!(read_config(&dir), Some((Stored::Podman, true)));
        let raw = std::fs::read_to_string(dir.join(CONFIG_FILE)).unwrap();
        assert!(
            raw.contains("\"podman\"") && raw.contains("\"dockerNoticeShown\": true"),
            "{raw}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn invalid_config_is_ignored() {
        assert_eq!(parse_config("{\"engine\":\"rkt\"}"), None);
        assert_eq!(parse_config("kaputt"), None);
        // 1.1.x files have no notice flag.
        assert_eq!(
            parse_config("{\"engine\":\"docker\"}"),
            Some((Stored::Docker, false))
        );
    }

    #[test]
    fn choice_serializes_for_frontend() {
        let v = serde_json::to_value(resolve(&saved(None, Some(Stored::Docker), false))).unwrap();
        assert_eq!(v["engine"], "podman");
        assert_eq!(v["source"], "registry");
        assert_eq!(v["dockerMigration"], true);
    }

    #[test]
    fn podman_endpoints_come_first() {
        let hosts = vec![
            "npipe:////./pipe/docker_engine".to_string(),
            "npipe:////./pipe/podman-machine-default".to_string(),
            "npipe:////./pipe/podman-machine-default".to_string(),
        ];
        assert_eq!(
            prefer_podman(hosts),
            vec![
                "npipe:////./pipe/podman-machine-default",
                "npipe:////./pipe/docker_engine"
            ]
        );
    }

    #[test]
    fn pipe_paths_become_npipe_hosts() {
        assert_eq!(
            pipe_path_to_host("\\\\.\\pipe\\podman-machine-default\r\n").as_deref(),
            Some("npipe:////./pipe/podman-machine-default")
        );
        assert_eq!(
            pipe_path_to_host("//./pipe/my-machine").as_deref(),
            Some("npipe:////./pipe/my-machine")
        );
        assert_eq!(pipe_path_to_host("<no value>"), None);
        assert_eq!(pipe_path_to_host(""), None);
        assert_eq!(pipe_path_to_host("\\\\.\\pipe\\"), None);
    }

    #[test]
    fn socket_paths_become_unix_hosts() {
        assert_eq!(
            socket_path_to_host("/var/folders/x/T/podman/podman-machine-default-api.sock\n")
                .as_deref(),
            Some("unix:///var/folders/x/T/podman/podman-machine-default-api.sock")
        );
        assert_eq!(socket_path_to_host("<no value>"), None);
        assert_eq!(socket_path_to_host("/"), None);
        assert_eq!(socket_path_to_host(""), None);
    }

    #[test]
    fn machine_selection_prefers_default() {
        assert_eq!(pick_machine(""), None);
        assert_eq!(pick_machine("\n  \n"), None);
        assert_eq!(
            pick_machine("other\npodman-machine-default*\n").as_deref(),
            Some("podman-machine-default")
        );
        assert_eq!(pick_machine("a\r\nb\r\n").as_deref(), Some("a"));
    }

    #[test]
    fn podman_steps_init_only_without_machine() {
        assert_eq!(
            podman_start_steps(None),
            vec![vec!["machine", "init"], vec!["machine", "start"]]
        );
        assert_eq!(
            podman_start_steps(Some("dev")),
            vec![vec!["machine", "start", "dev"]]
        );
    }

    /// Simulated engine: answers after `up_after` connection attempts once
    /// launched (or at once with `running`).
    struct SimEngine {
        running: bool,
        installed: bool,
        up_after: usize,
        launch_error: Option<String>,
        log: Mutex<Vec<String>>,
    }

    impl SimEngine {
        fn new(running: bool, up_after: usize) -> Self {
            Self {
                running,
                installed: true,
                up_after,
                launch_error: None,
                log: Mutex::new(Vec::new()),
            }
        }
        fn log(&self) -> Vec<String> {
            self.log.lock().unwrap().clone()
        }
        fn count(&self, what: &str) -> usize {
            self.log().iter().filter(|l| *l == what).count()
        }
    }

    impl EngineOps for SimEngine {
        type Client = &'static str;

        async fn connect(&self) -> Result<&'static str, String> {
            self.log.lock().unwrap().push("connect".into());
            if self.running {
                Ok("client")
            } else {
                Err("Keine laufende Container-Engine gefunden (x).".into())
            }
        }

        async fn poll(&self) -> Result<&'static str, String> {
            let mut log = self.log.lock().unwrap();
            log.push("poll".into());
            let polls = log.iter().filter(|l| *l == "poll").count();
            if polls >= self.up_after {
                Ok("client")
            } else {
                Err("noch nicht".into())
            }
        }

        fn installed(&self) -> bool {
            self.installed
        }

        async fn launch(
            &self,
            on_message: &mut (dyn FnMut(String) + Send),
        ) -> Result<Option<String>, String> {
            self.log.lock().unwrap().push("launch".into());
            on_message("Podman-Maschine wird gestartet …".into());
            match &self.launch_error {
                Some(e) => Err(e.clone()),
                None => Ok(None),
            }
        }

        async fn refresh_podman(&self) {
            self.log.lock().unwrap().push("refresh".into());
        }
    }

    const FAST: StartTiming = StartTiming {
        poll_interval: Duration::from_millis(1),
        timeout: Duration::from_millis(200),
    };

    /// Simulated repair: records the podman calls; `probes` are the
    /// results of the probe after each start (`true`: limits work).
    struct SimRepair {
        machine: Option<&'static str>,
        probes: Mutex<Vec<bool>>,
        calls: Mutex<Vec<String>>,
        fail_on: Option<&'static str>,
    }

    impl SimRepair {
        fn new(machine: Option<&'static str>, probes: &[bool]) -> Self {
            Self {
                machine,
                probes: Mutex::new(probes.iter().rev().copied().collect()),
                calls: Mutex::new(Vec::new()),
                fail_on: None,
            }
        }
        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl RepairOps for SimRepair {
        async fn podman(&self, args: Vec<String>, _t: Duration) -> Result<(), String> {
            let call = args.join(" ");
            self.calls.lock().unwrap().push(call.clone());
            match self.fail_on {
                Some(f) if call.starts_with(f) => Err("kaputt".into()),
                _ => Ok(()),
            }
        }
        async fn machine(&self) -> Result<Option<String>, String> {
            Ok(self.machine.map(str::to_string))
        }
        async fn wsl_missing(&self) -> Option<String> {
            None
        }
        async fn start_and_probe(
            &self,
            machine: &str,
            _m: &mut (dyn FnMut(String) + Send),
        ) -> Result<Option<String>, String> {
            self.calls.lock().unwrap().push(format!("probe {machine}"));
            let ok = self.probes.lock().unwrap().pop().expect("probe");
            Ok((!ok).then(|| "Grenzen fehlen".to_string()))
        }
    }

    fn repair_sim(sim: &SimRepair) -> Result<Repaired, String> {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(repair_with(sim, &mut |_| {}))
    }

    #[test]
    fn repair_recreates_the_machine_and_probes() {
        let sim = SimRepair::new(Some("podman-machine-default"), &[true]);
        assert_eq!(repair_sim(&sim), Ok(Repaired::Recreated));
        assert_eq!(
            sim.calls(),
            vec![
                "machine stop podman-machine-default",
                "machine rm --force podman-machine-default",
                "machine init podman-machine-default",
                "machine start podman-machine-default",
                "probe podman-machine-default",
            ]
        );
        // No machine yet: only init + start + probe.
        let sim = SimRepair::new(None, &[true]);
        assert_eq!(repair_sim(&sim), Ok(Repaired::Recreated));
        assert_eq!(sim.calls()[0], format!("machine init {DEFAULT_MACHINE}"));
    }

    #[test]
    fn repair_falls_back_to_rootful_but_never_drops_limits() {
        let sim = SimRepair::new(Some("dev"), &[false, true]);
        assert_eq!(repair_sim(&sim), Ok(Repaired::Rootful));
        let calls = sim.calls();
        assert_eq!(
            &calls[4..],
            &[
                "probe dev",
                "machine stop dev",
                "machine set --rootful dev",
                "machine start dev",
                "probe dev",
            ]
        );
        // Still no limits: an error, never a run without limits.
        let sim = SimRepair::new(Some("dev"), &[false, false]);
        let e = repair_sim(&sim).unwrap_err();
        assert!(e.contains("rootful") && e.contains("Grenzen fehlen"), "{e}");
        // A failing step stops the repair with its reason.
        let mut sim = SimRepair::new(Some("dev"), &[]);
        sim.fail_on = Some("machine init");
        let e = repair_sim(&sim).unwrap_err();
        assert!(
            e.contains("nicht eingerichtet") && e.contains("kaputt"),
            "{e}"
        );
        assert!(!sim.calls().iter().any(|c| c.starts_with("probe")));
    }

    fn ensure(sim: &SimEngine) -> (Result<&'static str, String>, Vec<String>) {
        let starting = AtomicBool::new(false);
        let mut messages = Vec::new();
        let r = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(ensure_running_with(sim, FAST, &starting, &mut |m| {
                messages.push(m)
            }));
        assert!(!starting.load(Ordering::SeqCst));
        (r, messages)
    }

    #[test]
    fn ensure_running_is_a_no_op_when_engine_answers() {
        let sim = SimEngine::new(true, 0);
        let (r, messages) = ensure(&sim);
        assert_eq!(r.unwrap(), "client");
        assert!(messages.is_empty());
        assert_eq!(sim.log(), vec!["connect"]);
    }

    #[test]
    fn ensure_running_starts_podman_and_refreshes_its_endpoint() {
        let sim = SimEngine::new(false, 3);
        let (r, messages) = ensure(&sim);
        assert_eq!(r.unwrap(), "client");
        assert_eq!(messages[0], "Podman wird gestartet …");
        assert!(messages
            .iter()
            .any(|m| m.starts_with("Podman wird gestartet … (")));
        assert_eq!(sim.count("launch"), 1);
        assert_eq!(sim.count("poll"), 3);
        // The endpoint is asked for before every poll.
        assert_eq!(sim.count("refresh"), sim.count("poll"));
    }

    #[test]
    fn missing_podman_is_reported_without_start_or_connection_details() {
        let mut sim = SimEngine::new(false, 1);
        sim.installed = false;
        let (r, messages) = ensure(&sim);
        let e = r.unwrap_err();
        assert_eq!(e, not_installed());
        assert!(e.starts_with("Podman ist nicht installiert."), "{e}");
        assert!(!e.contains("Keine laufende"), "{e}");
        assert!(messages.is_empty(), "{messages:?}");
        assert_eq!(sim.count("launch"), 0);
        assert_eq!(sim.count("poll"), 0);
    }

    #[test]
    fn ensure_running_reports_launch_errors_and_timeouts() {
        let mut sim = SimEngine::new(false, usize::MAX);
        sim.launch_error = Some("WSL2 fehlt.".into());
        let (r, _) = ensure(&sim);
        let e = r.unwrap_err();
        assert!(
            e.starts_with("WSL2 fehlt. (Verbindungsversuch: Keine laufende"),
            "{e}"
        );
        assert_eq!(sim.count("poll"), 0);

        let sim = SimEngine::new(false, usize::MAX);
        let (r, _) = ensure(&sim);
        let e = r.unwrap_err();
        assert!(e.contains("Podman wurde gestartet, antwortet aber"), "{e}");
        assert!(
            e.ends_with(" Letzter Verbindungsversuch: noch nicht"),
            "{e}"
        );
        assert!(sim.count("poll") >= 2);
    }

    #[test]
    fn ensure_running_waits_for_a_start_in_progress() {
        // Another caller is launching the engine: only wait, no 2nd launch.
        let sim = SimEngine::new(false, 2);
        let starting = AtomicBool::new(true);
        let r = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(ensure_running_with(&sim, FAST, &starting, &mut |_| {}));
        assert_eq!(r.unwrap(), "client");
        assert_eq!(sim.count("launch"), 0);
        assert!(
            starting.load(Ordering::SeqCst),
            "the other caller resets it"
        );
    }

    #[test]
    fn messages_are_german_and_actionable() {
        let m = not_installed();
        assert!(m.contains("Podman ist nicht installiert"));
        if cfg!(any(windows, target_os = "macos")) {
            assert!(m.contains("https://podman.io/"));
        }
    }

    #[cfg(unix)]
    #[test]
    fn failed_commands_are_described() {
        use std::os::unix::process::ExitStatusExt;
        let out = |code: i32, stdout: &str, stderr: &str| std::process::Output {
            status: std::process::ExitStatus::from_raw(code << 8),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        };
        assert_eq!(output_detail(&out(1, "x", " kaputt \n")), "kaputt");
        assert_eq!(output_detail(&out(1, "nur stdout", "")), "nur stdout");
        assert_eq!(output_detail(&out(125, "", "")), "Exit-Code 125");
    }
}
