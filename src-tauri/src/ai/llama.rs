//! llama.cpp `llama-server` as a sidecar process.
//!
//! Release builds ship the official llama.cpp binaries (version and SHA-256
//! pinned in `scripts/fetch-llama-server.sh`) in `<resource_dir>/llama/`.
//! The server listens on 127.0.0.1 on a free port and requires a random API
//! key (passed in the environment, not on the command line), so other local
//! programs cannot use it. Before the first request the app checks that the
//! answering server is its own: a random model alias (`--alias`) must come
//! back from the authenticated `/v1/models`. One server runs at a time (for
//! one model); it is restarted when the model changes and killed on cancel
//! and when the app exits. If the app itself dies, a Windows job object
//! kills the server with it; on macOS/Linux the next app start kills a
//! leftover server found via its pid file (after checking its executable).
//!
//! Models without a verified catalog hash (imported, unpinned) run with
//! llama.cpp's built-in ChatML template instead of the Jinja template in
//! the file ([`ChatTemplate`]).

use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_util::sync::CancellationToken;

use super::{AiError, HangKind, RuntimeFailure, RuntimeFault};
use crate::runner::languages::{override_from, DEV_OVERRIDES};

/// Pinned llama.cpp release (same as `version` in
/// `scripts/fetch-llama-server.sh`, which also holds the SHA-256 per asset).
pub const LLAMA_CPP_VERSION: &str = "b11700";
/// Subdirectory of the resource dir with llama-server and its libraries.
pub const RUNTIME_SUBDIR: &str = "llama";
/// Path to a llama-server binary (debug builds only, e.g. on Linux).
pub const SERVER_ENV: &str = "CODE_PRUEFER_LLAMA_SERVER";
/// Context size in tokens (prompt + answer) at least.
pub const CTX_SIZE: u32 = 8192;
/// Context per parallel slot; with `--kv-unified` the slots share one pool,
/// so a single long request can still use the whole context. Sized so that
/// a repair round of [`MAX_PARALLEL_REQUESTS`] solutions fits at the same
/// time: per solution at most about 2 500 prompt tokens (multi-file task
/// with layout and context) + 1 600 old answer + 1 600 new answer
/// (`SOLUTION_MAX_TOKENS_FILES`) = 5 700 < 6 144; 3 × 6 144 = 18 432 tokens
/// in total. KV cache of a 7B model (28 layers, 4 KV heads × 128, f16):
/// 56 KiB per token, about 1 GiB for 18 432 tokens (half with q8_0).
pub const CTX_PER_SLOT: u32 = 6144;
/// At most this many requests run in llama-server at the same time
/// (`--parallel`, one per solution); further requests wait for a slot.
pub const MAX_PARALLEL_REQUESTS: usize = 3;
/// Upper bound of llama-server's prompt cache in RAM (`--cache-ram`, MiB;
/// default of the pinned build: 8 192), so that model, KV cache and three
/// sandbox containers fit next to each other.
pub const CACHE_RAM_MIB: u32 = 1024;

/// Server slots for `solutions` candidate solutions: one each, at least 1,
/// at most [`MAX_PARALLEL_REQUESTS`]. Pure.
pub fn server_slots(solutions: usize) -> usize {
    solutions.clamp(1, MAX_PARALLEL_REQUESTS)
}
/// llama-server opens its HTTP port before it loads the model and answers
/// `/health` with 503 ("Loading model") meanwhile (b11700
/// tools/server/server.cpp, server-http.cpp). No answer at all for this
/// long while the process lives: it is broken, the start is given up.
const HEALTH_TIMEOUT: Duration = Duration::from_secs(120);
/// Upper limit while it answers "loading": a 7B model (about 4.7 GB) read
/// cold from a slow disk, or after a crash for lack of memory while the
/// system still swaps, can take several minutes (20 MB/s: about 4 min).
const LOAD_TIMEOUT: Duration = Duration::from_secs(600);
const HEALTH_INTERVAL: Duration = Duration::from_millis(300);

/// Whether to give up waiting for the model to load: after
/// [`LOAD_TIMEOUT`], or after [`HEALTH_TIMEOUT`] without any "loading"
/// answer (`silent`: since the last one, or since the start). Pure.
fn load_gives_up(waited: Duration, silent: Duration) -> bool {
    waited >= LOAD_TIMEOUT || silent >= HEALTH_TIMEOUT
}
/// Lines of server log kept for error messages.
const STDERR_LINES: usize = 40;
/// Windows `STATUS_DLL_NOT_FOUND` (0xC0000135) as exit code.
const STATUS_DLL_NOT_FOUND: i32 = 0xC000_0135_u32 as i32;
/// Environment variable llama-server reads the API key from (b11700:
/// `--api-key`, "env: LLAMA_API_KEY").
pub const API_KEY_ENV: &str = "LLAMA_API_KEY";
/// Pid file of the running server in the app data directory.
pub const PID_FILE: &str = "llama-server.pid";

static RESOURCE_DIR: OnceLock<PathBuf> = OnceLock::new();
static STATE_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Sets the app's resource directory (called once at app start).
pub fn init_resource_dir(dir: PathBuf) {
    let _ = RESOURCE_DIR.set(dir);
}

/// Sets the directory for the pid file and kills a server left over from a
/// crashed app (called once at app start).
pub fn init_state_dir(dir: PathBuf) {
    let pid_file = dir.join(PID_FILE);
    if let Ok(binary) = server_path() {
        if let Some(pid) = kill_stale(&pid_file, &binary) {
            eprintln!("llama-server: übrig gebliebenen Prozess {pid} beendet");
        }
    }
    let _ = STATE_DIR.set(dir);
}

pub fn server_binary_name() -> &'static str {
    if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    }
}

/// Finds llama-server: the dev override (if allowed) or
/// `<resource_dir>/llama/llama-server[.exe]`. Pure apart from `is_file`.
pub fn locate_server(
    resource_dir: Option<&Path>,
    env_override: Option<String>,
    allow_override: bool,
) -> Result<PathBuf, AiError> {
    if let Some(p) = override_from(env_override, "", allow_override) {
        let p = PathBuf::from(p);
        return if p.is_file() {
            Ok(p)
        } else {
            Err(AiError::RuntimeMissing(format!(
                "{SERVER_ENV}={} existiert nicht",
                p.display()
            )))
        };
    }
    let Some(dir) = resource_dir else {
        return Err(AiError::RuntimeMissing("Ressourcenordner unbekannt".into()));
    };
    let p = dir.join(RUNTIME_SUBDIR).join(server_binary_name());
    if p.is_file() {
        Ok(p)
    } else {
        Err(AiError::RuntimeMissing(format!("gesucht: {}", p.display())))
    }
}

pub fn server_path() -> Result<PathBuf, AiError> {
    locate_server(
        RESOURCE_DIR.get().map(PathBuf::as_path),
        std::env::var(SERVER_ENV).ok(),
        DEV_OVERRIDES,
    )
}

/// Total context for `parallel` slots: `parallel` × [`CTX_PER_SLOT`], at
/// least [`CTX_SIZE`].
pub fn ctx_size(parallel: usize) -> u32 {
    (parallel.max(1) as u32 * CTX_PER_SLOT).max(CTX_SIZE)
}

/// llama-server's answer when prompt and answer do not fit into the
/// context („Context size has been exceeded.“, „the request exceeds the
/// available context size“). Pure, unit-tested.
pub fn context_exceeded(body: &str) -> bool {
    let b = body.to_ascii_lowercase();
    b.contains("context size") && b.contains("exceed")
}

/// Threads for prompt processing (batches): the physical cores, like
/// [`thread_count`]. Measured with the pinned build on a CPU: hyper-threads
/// brought nothing for the prompt either, and more threads than cores made
/// it about 8 % slower.
pub fn batch_thread_count() -> usize {
    thread_count()
}

/// Threads for inference: the physical cores (hyper-threads do not help).
pub fn thread_count() -> usize {
    sysinfo::System::physical_core_count()
        .ok()
        .or_else(|| std::thread::available_parallelism().ok().map(|n| n.get()))
        .unwrap_or(4)
        .clamp(1, 32)
}

/// Which chat template llama-server uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatTemplate {
    /// The Jinja template in the GGUF file (catalog models with verified
    /// SHA-256: Qwen, ChatML).
    FromModel,
    /// llama.cpp's built-in ChatML template (`--chat-template chatml`); the
    /// file's template is not even parsed. For models without a verified
    /// hash, whose template could be anything.
    BuiltinChatml,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServerConfig {
    pub model: PathBuf,
    pub port: u16,
    /// Not on the command line: [`API_KEY_ENV`] (see [`server_env`]).
    pub api_key: String,
    /// Random model name; `/v1/models` must return it ([`is_our_server`]).
    pub alias: String,
    pub template: ChatTemplate,
    pub threads: usize,
    pub threads_batch: usize,
    /// Parallel slots (solutions generated at the same time).
    pub parallel: usize,
    /// KV cache as q8_0 (half the memory of f16, but about 20 % slower
    /// prompt processing): only when memory is short ([`kv_quant_needed`]).
    /// Needs a head size that is a multiple of 32; otherwise the start is
    /// retried without.
    pub kv_quant: bool,
}

/// Command line of llama-server. Every flag was checked against
/// `llama-server --help` of the pinned build (b11700): `--flash-attn
/// on|off|auto`, `--cache-type-k/-v` (q8_0 allowed), `--threads-batch`,
/// `--parallel`, `--kv-unified`, `--alias`, `--chat-template chatml`
/// (built-in template; with jinja on, the name selects llama.cpp's own
/// ChatML source, the model's template is not read: common/chat.cpp
/// `common_chat_templates_init`). The API key is not an argument (visible
/// to other processes) but [`API_KEY_ENV`].
pub fn server_args(c: &ServerConfig) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "-m".into(),
        c.model.display().to_string(),
        "--host".into(),
        "127.0.0.1".into(),
        "--port".into(),
        c.port.to_string(),
        "--alias".into(),
        c.alias.clone(),
        "--ctx-size".into(),
        ctx_size(c.parallel).to_string(),
        "--threads".into(),
        c.threads.to_string(),
        "--threads-batch".into(),
        c.threads_batch.to_string(),
        // Solutions are generated at the same time (continuous batching):
        // on a CPU, memory bandwidth limits, so N sequences cost little
        // more than one. One KV pool for all slots, so every slot can use
        // the whole context (without it each slot gets ctx / N).
        "--parallel".into(),
        c.parallel.max(1).to_string(),
        "--kv-unified".into(),
        "--cache-ram".into(),
        CACHE_RAM_MIB.to_string(),
        "--flash-attn".into(),
        "on".into(),
        "--jinja".into(),
        "--no-webui".into(),
        // Never download anything (e.g. via -hf); models come from us.
        "--offline".into(),
        // Log for the app's log file (applog.rs): info level at most –
        // llama-server writes request and answer bodies only at debug
        // level (5; tools/server/server-http.cpp `log_server_request`) –
        // without colour codes, with time and level prefix.
        "--log-verbosity".into(),
        "3".into(),
        "--log-colors".into(),
        "off".into(),
        "--log-timestamps".into(),
        "--log-prefix".into(),
    ];
    if c.template == ChatTemplate::BuiltinChatml {
        args.extend(["--chat-template".into(), "chatml".into()]);
    }
    // No GPU offload on Windows/Linux (CPU build); Metal on macOS is used
    // automatically by the official build.
    if !cfg!(target_os = "macos") {
        args.extend(["--n-gpu-layers".into(), "0".into()]);
    }
    if c.kv_quant {
        // Half the memory of the f16 default: only when memory is short.
        for flag in ["--cache-type-k", "--cache-type-v"] {
            args.extend([flag.into(), "q8_0".into()]);
        }
    }
    args
}

/// Free memory beyond the model file below which the KV cache is
/// quantized: the f16 cache of all slots needs up to about 1 GB (7B model,
/// 18k tokens), plus room for the containers of the check.
pub const KV_QUANT_HEADROOM: u64 = 2 * 1024 * 1024 * 1024;

/// Whether the KV cache is stored as q8_0: only if the available memory
/// (0 = unknown → f16) is below the model size plus [`KV_QUANT_HEADROOM`].
/// q8_0 costs about 20–24 % of the prompt throughput, f16 is the default.
/// Pure.
pub fn kv_quant_needed(available_bytes: u64, model_bytes: u64) -> bool {
    available_bytes > 0 && available_bytes < model_bytes.saturating_add(KV_QUANT_HEADROOM)
}

/// Memory available now (0 if unknown).
fn available_memory() -> u64 {
    use sysinfo::{MemoryRefreshKind, RefreshKind, System};
    System::new_with_specifics(RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()))
        .map(|sys| sys.available_memory())
        .unwrap_or(0)
}

/// Environment changes for llama-server: the API key, and no inherited
/// `LLAMA_*` variables (llama.cpp reads options such as `LLAMA_ARG_HOST`
/// from the environment). Returns (variables to remove, variables to set).
pub fn server_env(
    c: &ServerConfig,
    inherited: impl IntoIterator<Item = String>,
) -> (Vec<String>, Vec<(String, String)>) {
    let remove = inherited
        .into_iter()
        .filter(|k| k.to_ascii_uppercase().starts_with("LLAMA_"))
        .collect();
    (remove, vec![(API_KEY_ENV.into(), c.api_key.clone())])
}

/// Whether the `/v1/models` answer names our random alias (OpenAI format
/// `data[].id`, llama.cpp `models[].name`/`model`, plus `aliases`).
pub fn is_our_server(models_json: &Value, alias: &str) -> bool {
    let named = |m: &Value| {
        ["id", "name", "model"]
            .iter()
            .any(|k| m.get(k).and_then(Value::as_str) == Some(alias))
            || m.get("aliases")
                .and_then(Value::as_array)
                .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(alias)))
    };
    ["data", "models"].iter().any(|list| {
        models_json
            .get(list)
            .and_then(Value::as_array)
            .is_some_and(|ms| ms.iter().any(named))
    })
}

/// Contents of the pid file: process id and executable, so a reused pid
/// of another program is never killed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PidRecord {
    pub pid: u32,
    pub exe: PathBuf,
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Kills the server recorded in `pid_file` if that process still runs
/// *our* llama-server binary (`binary`), then removes the file. Returns the
/// killed pid.
pub fn kill_stale(pid_file: &Path, binary: &Path) -> Option<u32> {
    let record: Option<PidRecord> = std::fs::read(pid_file)
        .ok()
        .and_then(|raw| serde_json::from_slice(&raw).ok());
    let _ = std::fs::remove_file(pid_file);
    let record = record?;
    if !same_file(&record.exe, binary) {
        return None;
    }
    let pid = sysinfo::Pid::from_u32(record.pid);
    let mut system = sysinfo::System::new().ok()?;
    system.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::Some(&[pid]),
        true,
        sysinfo::ProcessRefreshKind::nothing().with_exe(sysinfo::UpdateKind::Always),
    );
    let process = system.process(pid)?;
    if !process.exe().is_some_and(|exe| same_file(exe, binary)) {
        return None;
    }
    // Its own process group (see `start_server`): end the whole group.
    #[cfg(unix)]
    // SAFETY: plain syscall; the pid was just verified to be our server.
    unsafe {
        libc::kill(-(record.pid as libc::pid_t), libc::SIGKILL);
    }
    process.kill();
    Some(record.pid)
}

fn pid_file() -> Option<PathBuf> {
    STATE_DIR.get().map(|d| d.join(PID_FILE))
}

fn write_pid_file(pid: u32, binary: &Path) {
    if let Some(path) = pid_file() {
        let record = PidRecord {
            pid,
            exe: binary.to_path_buf(),
        };
        if let Ok(raw) = serde_json::to_vec(&record) {
            let _ = std::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")));
            let _ = std::fs::write(path, raw);
        }
    }
}

/// Removes the pid file if it still belongs to `pid` (a newer server may
/// already have written its own).
fn remove_pid_file_for(pid: u32) {
    if let Some(path) = pid_file() {
        let record: Option<PidRecord> = std::fs::read(&path)
            .ok()
            .and_then(|raw| serde_json::from_slice(&raw).ok());
        if record.is_none_or(|r| r.pid == pid) {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// The server refused the quantized KV cache (head size not a multiple of
/// the q8_0 block size, e.g. tiny test models).
pub fn kv_quant_unsupported(log_tail: &str) -> bool {
    log_tail.contains("cache type") && log_tail.contains("does not divide")
}

/// 32 random bytes as hex.
pub fn random_api_key() -> Result<String, AiError> {
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf)
        .map_err(|e| AiError::Start(format!("Zufallszahlen nicht verfügbar: {e}")))?;
    Ok(super::hex(&buf))
}

/// A random model alias (identity check of the server, [`is_our_server`]).
pub fn random_alias() -> Result<String, AiError> {
    let mut buf = [0u8; 16];
    getrandom::fill(&mut buf)
        .map_err(|e| AiError::Start(format!("Zufallszahlen nicht verfügbar: {e}")))?;
    Ok(format!("code-pruefer-{}", super::hex(&buf)))
}

/// A free TCP port on 127.0.0.1 (released again before llama-server binds
/// it; a failed bind shows up as a start error, and a foreign program that
/// grabs the port in between is detected by the alias check).
pub fn free_port() -> Result<u16, AiError> {
    std::net::TcpListener::bind(("127.0.0.1", 0))
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .map_err(|e| AiError::Start(format!("Kein freier Port: {e}")))
}

/// German explanation for an early exit of llama-server.
pub fn explain_exit(code: Option<i32>, log_tail: &str) -> String {
    if code == Some(STATUS_DLL_NOT_FOUND) {
        return "Eine benötigte Systembibliothek fehlt. Bitte die „Microsoft Visual C++ \
                Redistributable (x64)“ von Microsoft installieren \
                (https://aka.ms/vs/17/release/vc_redist.x64.exe) und es erneut versuchen."
            .into();
    }
    let lower = log_tail.to_ascii_lowercase();
    let hint = if lower.contains("failed to load model")
        || lower.contains("error loading model")
        || lower.contains("invalid magic")
    {
        " Die Modelldatei ist beschädigt oder passt nicht zu dieser KI-Laufzeit."
    } else if lower.contains("bind") || lower.contains("address already in use") {
        " Der Port war belegt – bitte erneut versuchen."
    } else if lower.contains("illegal instruction") {
        " Der Prozessor unterstützt die nötigen Befehle (z. B. AVX2) nicht."
    } else {
        ""
    };
    let code = code.map_or("unbekannt".to_string(), |c| c.to_string());
    let tail: String = log_tail
        .lines()
        .rev()
        .take(5)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n");
    format!("llama-server wurde beendet (Exit-Code {code}).{hint}\n{tail}")
        .trim_end()
        .to_string()
}

// ---------------------------------------------------------------------------
// Classification of runtime failures

/// Why the server process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitReason {
    /// By itself (crash, killed by the system or another program).
    Natural,
    /// Killed by the app because it hung.
    Hung { silent_secs: u64, what: HangKind },
    /// Stopped by the app on purpose (model change, delete, app exit): no
    /// restart.
    Stopped,
    /// Killed by the app to start it again (reuse check failed, another
    /// request saw it break): the requests on it may be repeated.
    Restarted,
}

/// How the server process ended.
#[derive(Debug, Clone, PartialEq)]
pub struct ExitInfo {
    pub code: Option<i32>,
    pub signal: Option<i32>,
    pub reason: ExitReason,
    /// Last log lines (see [`tail_lines`]).
    pub log_tail: Vec<String>,
}

impl ExitInfo {
    pub fn from_status(status: &std::process::ExitStatus, reason: ExitReason) -> Self {
        #[cfg(unix)]
        let signal = {
            use std::os::unix::process::ExitStatusExt;
            status.signal()
        };
        #[cfg(not(unix))]
        let signal = None;
        Self {
            code: status.code(),
            signal,
            reason,
            log_tail: Vec::new(),
        }
    }
}

/// Kind of a failed HTTP transport (no answer at all).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportKind {
    /// Connection refused: nothing listens on the port.
    Refused,
    /// The connection broke (reset, closed before the answer).
    Lost(String),
}

/// Kind of a reqwest transport error: refused connections (`is_connect`,
/// or `ConnectionRefused` in the source chain) or a lost connection
/// (everything else, with the io error kind if there is one).
pub fn transport_kind(e: &reqwest::Error) -> TransportKind {
    let mut io_kind = None;
    let mut source = std::error::Error::source(e);
    while let Some(s) = source {
        if let Some(io) = s.downcast_ref::<std::io::Error>() {
            io_kind = Some(io.kind());
        }
        source = s.source();
    }
    if e.is_connect() || io_kind == Some(std::io::ErrorKind::ConnectionRefused) {
        return TransportKind::Refused;
    }
    let what = match io_kind {
        Some(k) => format!("{k:?}"),
        None if e.is_timeout() => "Zeitüberschreitung".into(),
        None if e.is_body() || e.is_decode() => "Antwort unvollständig".into(),
        None => "Verbindung getrennt".into(),
    };
    TransportKind::Lost(what)
}

/// Windows NTSTATUS exit codes of crashes.
const STATUS_ACCESS_VIOLATION: i32 = 0xC000_0005_u32 as i32;
const STATUS_STACK_BUFFER_OVERRUN: i32 = 0xC000_0409_u32 as i32;
const STATUS_STACK_OVERFLOW: i32 = 0xC000_00FD_u32 as i32;
const STATUS_ILLEGAL_INSTRUCTION: i32 = 0xC000_001D_u32 as i32;

/// German explanation for a crash of the running server (exit code on
/// Windows, signal on macOS/Linux; else hints from the log). Pure.
pub fn explain_crash(code: Option<i32>, signal: Option<i32>, log_tail: &str) -> String {
    let text = match (code, signal) {
        (Some(STATUS_ACCESS_VIOLATION), _) => {
            "Speicherzugriffsfehler in der KI-Laufzeit (häufig zu wenig Arbeitsspeicher oder \
             ein Fehler der Laufzeit)."
        }
        (Some(STATUS_STACK_BUFFER_OVERRUN), _) => {
            "Die KI-Laufzeit hat sich wegen eines internen Fehlers selbst beendet."
        }
        (Some(STATUS_STACK_OVERFLOW), _) => "Stapelüberlauf in der KI-Laufzeit.",
        (Some(STATUS_ILLEGAL_INSTRUCTION), _) | (None, Some(4)) => {
            "Der Prozessor unterstützt einen benötigten Befehl nicht (z. B. AVX2)."
        }
        (Some(STATUS_DLL_NOT_FOUND), _) => {
            "Eine benötigte Systembibliothek fehlt (Microsoft Visual C++ Redistributable)."
        }
        (None, Some(9)) => {
            "Sie wurde vom Betriebssystem beendet, vermutlich wegen Speichermangel. Bitte \
             andere Programme schließen oder ein kleineres Modell wählen."
        }
        (None, Some(11)) => {
            "Speicherzugriffsfehler in der KI-Laufzeit (häufig zu wenig Arbeitsspeicher oder \
             ein Fehler der Laufzeit)."
        }
        (None, Some(6)) => "Die KI-Laufzeit hat sich wegen eines internen Fehlers selbst beendet.",
        _ => "",
    };
    if !text.is_empty() {
        return text.into();
    }
    let lower = log_tail.to_ascii_lowercase();
    if lower.contains("out of memory") || lower.contains("failed to allocate") {
        "Zu wenig Arbeitsspeicher.".into()
    } else {
        String::new()
    }
}

/// Last at most 5 lines of a log, each at most 200 characters, redacted
/// (for messages).
pub fn tail_lines(log: &[String]) -> Vec<String> {
    let mut last: Vec<&String> = log
        .iter()
        .rev()
        .filter(|l| !l.trim().is_empty())
        .take(5)
        .collect();
    last.reverse();
    last.into_iter()
        .map(|l| {
            let r = crate::applog::redact(l);
            if r.chars().count() > 200 {
                let mut cut: String = r.chars().take(199).collect();
                cut.push('…');
                cut
            } else {
                r
            }
        })
        .collect()
}

/// What failed, by priority: how the process ended > a hang verdict >
/// the kind of transport error. Pure.
pub fn classify(
    exit: Option<&ExitInfo>,
    hung: Option<(u64, HangKind)>,
    transport: Option<TransportKind>,
) -> RuntimeFault {
    if let Some(e) = exit {
        return match e.reason {
            ExitReason::Hung { silent_secs, what } => RuntimeFault::Hung { silent_secs, what },
            ExitReason::Stopped => RuntimeFault::Stopped,
            ExitReason::Restarted => {
                RuntimeFault::ConnectionLost("KI-Laufzeit wird neu gestartet".into())
            }
            ExitReason::Natural => RuntimeFault::Crashed {
                code: e.code,
                signal: e.signal,
                explanation: explain_crash(e.code, e.signal, &e.log_tail.join("\n")),
                log_tail: e.log_tail.clone(),
            },
        };
    }
    if let Some((silent_secs, what)) = hung {
        return RuntimeFault::Hung { silent_secs, what };
    }
    match transport {
        Some(TransportKind::Refused) => RuntimeFault::Unreachable,
        Some(TransportKind::Lost(m)) => RuntimeFault::ConnectionLost(m),
        None => RuntimeFault::ConnectionLost(String::new()),
    }
}

/// Address and key of the running server.
#[derive(Debug, Clone)]
pub struct Endpoint {
    pub base_url: String,
    pub api_key: String,
}

/// State of a server instance, published by its monitor task.
#[derive(Debug, Clone, PartialEq)]
pub enum ServerHealth {
    Running,
    /// Found hanging; it is being killed.
    Hung {
        silent_secs: u64,
        what: HangKind,
    },
    /// The process has ended.
    Exited(ExitInfo),
}

/// What the server was started with; a running server is reused only for
/// the same values.
#[derive(Debug, Clone, PartialEq)]
pub struct ServerSpec {
    pub model: PathBuf,
    pub parallel: usize,
    pub template: ChatTemplate,
}

/// One started server: how to reach it, its number (epoch, counts up with
/// every start) and its state. Cheap to clone.
#[derive(Debug, Clone)]
pub struct Instance {
    pub endpoint: Endpoint,
    pub epoch: u64,
    health: tokio::sync::watch::Receiver<ServerHealth>,
    /// Requests in flight (inference checks only run while > 0).
    busy: Arc<AtomicUsize>,
}

impl Instance {
    /// An endpoint without a monitor (tests, `LlamaClient::new`): its
    /// state never changes.
    pub fn detached(endpoint: Endpoint) -> Self {
        let (_, health) = tokio::sync::watch::channel(ServerHealth::Running);
        Self {
            endpoint,
            epoch: 0,
            health,
            busy: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn alive(&self) -> bool {
        matches!(*self.health.borrow(), ServerHealth::Running)
    }

    pub fn health(&self) -> ServerHealth {
        self.health.borrow().clone()
    }
}

/// Counts a request as in flight while it lives.
struct BusyGuard(Arc<AtomicUsize>);

impl BusyGuard {
    fn new(busy: &Arc<AtomicUsize>) -> Self {
        busy.fetch_add(1, AtomicOrdering::SeqCst);
        Self(busy.clone())
    }
}

impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, AtomicOrdering::SeqCst);
    }
}

/// Waits until the instance is no longer running (hang or exit). Never
/// returns for an instance without a monitor.
async fn wait_fault(health: &mut tokio::sync::watch::Receiver<ServerHealth>) -> ServerHealth {
    loop {
        let now = health.borrow_and_update().clone();
        if now != ServerHealth::Running {
            return now;
        }
        if health.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

/// Waits up to `wait` for the process to have ended.
async fn wait_exit(
    health: &mut tokio::sync::watch::Receiver<ServerHealth>,
    wait: Duration,
) -> Option<ExitInfo> {
    let exited = |h: &ServerHealth| match h {
        ServerHealth::Exited(e) => Some(e.clone()),
        _ => None,
    };
    let r = tokio::time::timeout(
        wait,
        health.wait_for(|h| matches!(h, ServerHealth::Exited(_))),
    )
    .await
    .ok()
    .and_then(|r| r.ok().and_then(|h| exited(&h)));
    r.or_else(|| exited(&health.borrow()))
}

/// After a transport error: how long to wait for the exit status (a
/// crashing process closes its sockets a moment before it is reaped).
const EXIT_WAIT: Duration = Duration::from_secs(1);

/// Classifies a fault seen while waiting for an answer.
async fn fault_of(
    seen: ServerHealth,
    health: &mut tokio::sync::watch::Receiver<ServerHealth>,
    transport: Option<TransportKind>,
) -> RuntimeFault {
    match seen {
        ServerHealth::Exited(e) => classify(Some(&e), None, transport),
        ServerHealth::Hung { silent_secs, what } => {
            let exit = wait_exit(health, EXIT_WAIT).await;
            classify(exit.as_ref(), Some((silent_secs, what)), transport)
        }
        ServerHealth::Running => {
            let exit = wait_exit(health, EXIT_WAIT).await;
            classify(exit.as_ref(), None, transport)
        }
    }
}

struct Running {
    spec: ServerSpec,
    instance: Instance,
    /// Ends the process (monitor task).
    kill: CancellationToken,
    /// Why the app kills it (read by the monitor).
    reason: Arc<Mutex<ExitReason>>,
    /// Kills the server with the app (Windows).
    #[cfg(windows)]
    _job: Option<crate::proc_guard::KillJob>,
}

/// A started server (child process and how to reach it).
struct Started {
    child: tokio::process::Child,
    endpoint: Endpoint,
    epoch: u64,
    log: Arc<Mutex<VecDeque<String>>>,
    #[cfg(windows)]
    job: Option<crate::proc_guard::KillJob>,
}

static SERVER: tokio::sync::Mutex<Option<Running>> = tokio::sync::Mutex::const_new(None);
/// Number of the next server instance.
static NEXT_EPOCH: AtomicU64 = AtomicU64::new(1);

/// Client for probes and the start (whole request limited to `timeout`).
fn probe_http(timeout: Duration) -> Result<reqwest::Client, AiError> {
    reqwest::Client::builder()
        // Never route 127.0.0.1 through a configured proxy.
        .no_proxy()
        .timeout(timeout)
        .build()
        .map_err(|e| AiError::Http(e.to_string()))
}

/// Connecting to llama-server on 127.0.0.1 takes milliseconds.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Client for requests to the model: only the connection is limited in
/// time; a long answer is not an error (hangs are found by the monitor).
///
/// No idle connections are kept: llama-server (cpp-httplib) closes an idle
/// keep-alive connection after about 5 s and after 100 requests, reqwest
/// keeps it for 90 s; a request on a connection the server just closed
/// breaks ("connection closed before message completed") and would count
/// as a runtime fault. A new connection to 127.0.0.1 costs well under a
/// millisecond, an answer seconds; a shorter idle timeout would still race
/// with the server's request limit.
fn local_http() -> Result<reqwest::Client, AiError> {
    reqwest::Client::builder()
        .no_proxy()
        .connect_timeout(CONNECT_TIMEOUT)
        .pool_max_idle_per_host(0)
        .build()
        .map_err(|e| AiError::Http(e.to_string()))
}

/// Starts llama-server for `model` with `parallel` slots (or reuses the
/// running one) and waits until the model is loaded.
pub async fn ensure_running(
    model: &Path,
    parallel: usize,
    template: ChatTemplate,
    cancel: &CancellationToken,
    mut on_status: impl FnMut(String),
) -> Result<Instance, AiError> {
    let spec = ServerSpec {
        model: model.to_path_buf(),
        parallel: parallel.max(1),
        template,
    };
    let mut guard = SERVER.lock().await;
    if let Some(r) = guard.as_ref() {
        if r.spec == spec && r.instance.alive() {
            match reuse_check(&r.instance).await {
                Ok(()) => {
                    crate::applog::event(
                        "wiederverwendung",
                        &format!("KI-Laufzeit #{} wird weiter genutzt", r.instance.epoch),
                    );
                    return Ok(r.instance.clone());
                }
                Err(why) => {
                    crate::applog::event(
                        "wiederverwendung",
                        &format!(
                            "KI-Laufzeit #{} antwortet nicht ({why}); sie wird neu gestartet",
                            r.instance.epoch
                        ),
                    );
                    if let Some(old) = guard.take() {
                        stop(old, ExitReason::Restarted).await;
                    }
                }
            }
        }
    }
    start_locked(&mut guard, &spec, cancel, &mut on_status).await
}

/// Starts a new server in place of the current one (held lock).
async fn start_locked(
    guard: &mut tokio::sync::MutexGuard<'_, Option<Running>>,
    spec: &ServerSpec,
    cancel: &CancellationToken,
    on_status: &mut impl FnMut(String),
) -> Result<Instance, AiError> {
    if let Some(old) = guard.take() {
        let reason = if old.spec == *spec && !old.instance.alive() {
            ExitReason::Restarted
        } else {
            ExitReason::Stopped
        };
        stop(old, reason).await;
    }
    let binary = server_path()?;
    on_status("KI-Modell wird geladen …".into());
    let model_bytes = std::fs::metadata(&spec.model).map(|m| m.len()).unwrap_or(0);
    let mut kv_quant = kv_quant_needed(available_memory(), model_bytes);
    loop {
        let config = ServerConfig {
            model: spec.model.clone(),
            port: free_port()?,
            api_key: random_api_key()?,
            alias: random_alias()?,
            template: spec.template,
            threads: thread_count(),
            threads_batch: batch_thread_count(),
            parallel: spec.parallel,
            kv_quant,
        };
        let result = start_server(&binary, &config, cancel, on_status).await;
        if result.is_err() {
            crate::applog::remove_secret(&config.api_key);
        }
        match result {
            Ok(started) => {
                let running = supervise(started, spec.clone(), REAL_TIMING);
                let instance = running.instance.clone();
                **guard = Some(running);
                return Ok(instance);
            }
            Err(StartFailure::KvQuant) if kv_quant => kv_quant = false,
            Err(StartFailure::KvQuant) => {
                return Err(AiError::Start(
                    "Der KV-Cache konnte nicht angelegt werden.".into(),
                ))
            }
            Err(StartFailure::Error(e)) => return Err(e),
        }
    }
}

/// Hands a started server to its monitor task.
fn supervise(started: Started, spec: ServerSpec, timing: Timing) -> Running {
    let kill = CancellationToken::new();
    let reason = Arc::new(Mutex::new(ExitReason::Natural));
    let (tx, rx) = tokio::sync::watch::channel(ServerHealth::Running);
    let instance = Instance {
        endpoint: started.endpoint.clone(),
        epoch: started.epoch,
        health: rx,
        busy: Arc::new(AtomicUsize::new(0)),
    };
    let probes = tokio::spawn(probe_loop(
        started.endpoint.clone(),
        started.epoch,
        instance.busy.clone(),
        timing,
        kill.child_token(),
    ));
    tokio::spawn(monitor(
        started.child,
        Identity {
            epoch: started.epoch,
            api_key: started.endpoint.api_key.clone(),
            log: started.log,
        },
        probes,
        kill.clone(),
        reason.clone(),
        tx,
    ));
    Running {
        spec,
        instance,
        kill,
        reason,
        #[cfg(windows)]
        _job: started.job,
    }
}

/// Owns the server process: waits for it to end (by itself, or killed by
/// the app), then publishes how it ended. Never takes the `SERVER` lock.
/// Which instance a monitor watches.
struct Identity {
    epoch: u64,
    api_key: String,
    log: Arc<Mutex<VecDeque<String>>>,
}

async fn monitor(
    mut child: tokio::process::Child,
    id: Identity,
    mut probes: tokio::task::JoinHandle<Option<(u64, HangKind)>>,
    kill: CancellationToken,
    reason: Arc<Mutex<ExitReason>>,
    health: tokio::sync::watch::Sender<ServerHealth>,
) {
    let Identity {
        epoch,
        api_key,
        log,
    } = id;
    let pid = child.id();
    let status = tokio::select! {
        s = child.wait() => s,
        _ = kill.cancelled() => {
            let _ = child.start_kill();
            child.wait().await
        }
        Ok(Some((silent_secs, what))) = &mut probes => {
            crate::applog::event(
                "hängt",
                &format!(
                    "KI-Laufzeit #{epoch} antwortet seit {silent_secs} s nicht ({}); sie wird beendet",
                    match what {
                        HangKind::Http => "/health",
                        HangKind::Inference => "/slots",
                    }
                ),
            );
            if let Ok(mut r) = reason.lock() {
                if *r == ExitReason::Natural {
                    *r = ExitReason::Hung { silent_secs, what };
                }
            }
            let _ = health.send(ServerHealth::Hung { silent_secs, what });
            let _ = child.start_kill();
            child.wait().await
        }
    };
    kill.cancel();
    let reason = reason.lock().map(|r| *r).unwrap_or(ExitReason::Natural);
    if reason == ExitReason::Natural {
        // Give the log reader a moment to collect the last lines.
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    let mut info = match &status {
        Ok(s) => ExitInfo::from_status(s, reason),
        Err(_) => ExitInfo {
            code: None,
            signal: None,
            reason,
            log_tail: Vec::new(),
        },
    };
    let lines: Vec<String> = log
        .lock()
        .map(|l| l.iter().cloned().collect())
        .unwrap_or_default();
    info.log_tail = tail_lines(&lines);
    if let Some(pid) = pid {
        remove_pid_file_for(pid);
    }
    let text = match reason {
        ExitReason::Natural => format!(
            "KI-Laufzeit #{epoch} beendet: {}",
            classify(Some(&info), None, None)
        ),
        ExitReason::Hung { silent_secs, what } => format!(
            "KI-Laufzeit #{epoch} nach {silent_secs} s ohne Antwort ({}) beendet",
            match what {
                HangKind::Http => "/health",
                HangKind::Inference => "/slots",
            }
        ),
        ExitReason::Stopped => format!("KI-Laufzeit #{epoch} von der App beendet"),
        ExitReason::Restarted => {
            format!("KI-Laufzeit #{epoch} für einen Neustart beendet")
        }
    };
    crate::applog::event("ende", &text.replace('\n', " | "));
    crate::applog::remove_secret(&api_key);
    let _ = health.send(ServerHealth::Exited(info));
}

enum StartFailure {
    /// Retry without the quantized KV cache.
    KvQuant,
    Error(AiError),
}

impl From<AiError> for StartFailure {
    fn from(e: AiError) -> Self {
        Self::Error(e)
    }
}

/// Command line for the log file: the model as file name only, never the
/// key (which is not an argument anyway).
fn args_for_log(args: &[String]) -> String {
    let mut out = Vec::with_capacity(args.len());
    let mut model_next = false;
    for a in args {
        if model_next {
            let name = Path::new(a)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            out.push(name);
        } else {
            out.push(a.clone());
        }
        model_next = a == "-m";
    }
    out.join(" ")
}

/// Reads lines until the end of the stream; bytes that are not UTF-8
/// (model metadata, a foreign code page) are replaced, never a reason to
/// stop reading (the pipe must stay drained).
async fn drain_lines(stream: impl tokio::io::AsyncRead + Unpin, mut on_line: impl FnMut(String)) {
    let mut reader = BufReader::new(stream);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf).await {
            Ok(0) | Err(_) => return,
            Ok(_) => {
                let line = String::from_utf8_lossy(&buf);
                on_line(line.trim_end_matches(['\n', '\r']).to_string());
            }
        }
    }
}

/// Spawns llama-server, waits for `/health` and checks that the answering
/// server is ours (alias via authenticated `/v1/models`).
async fn start_server(
    binary: &Path,
    config: &ServerConfig,
    cancel: &CancellationToken,
    on_status: &mut impl FnMut(String),
) -> Result<Started, StartFailure> {
    let epoch = NEXT_EPOCH.fetch_add(1, AtomicOrdering::SeqCst);
    crate::applog::add_secret(&config.api_key);
    let args = server_args(config);
    let mut cmd = tokio::process::Command::new(binary);
    cmd.args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let (remove, set) = server_env(config, std::env::vars().map(|(k, _)| k));
    for k in remove {
        cmd.env_remove(k);
    }
    cmd.envs(set);
    // Shared libraries (ggml-*.dll / .dylib) live next to the binary.
    if let Some(dir) = binary.parent() {
        cmd.current_dir(dir);
    }
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
                                     // Own process group: a stale server is killed as a group
                                     // (`kill_stale`), and a terminal's Ctrl+C reaches only the app, which
                                     // then ends the server itself.
    #[cfg(unix)]
    cmd.process_group(0);
    let mut child = cmd.spawn().map_err(|e| {
        crate::applog::event(
            "start",
            &format!("KI-Laufzeit #{epoch} ließ sich nicht starten: {e}"),
        );
        AiError::Start(format!("{}: {e}", binary.display()))
    })?;
    // Windows: the job kills the server when the app ends in any way. If
    // it cannot be created, the server still runs (and is ended on exit).
    #[cfg(windows)]
    let job = child.raw_handle().and_then(|handle| {
        let job = crate::proc_guard::KillJob::new(None).ok()?;
        job.assign(handle).ok()?;
        Some(job)
    });
    #[cfg(windows)]
    let job_note = if job.is_some() {
        ", Job-Objekt: ja"
    } else {
        ", Job-Objekt: nein"
    };
    #[cfg(not(windows))]
    let job_note = "";
    let pid = child.id();
    if let Some(pid) = pid {
        write_pid_file(pid, binary);
    }
    crate::applog::event(
        "start",
        &format!(
            "KI-Laufzeit #{epoch} (llama.cpp {LLAMA_CPP_VERSION}) gestartet, pid {}{job_note}, \
             Argumente: {}",
            pid.map_or("?".to_string(), |p| p.to_string()),
            args_for_log(&args)
        ),
    );

    let log = Arc::new(Mutex::new(VecDeque::<String>::new()));
    if let Some(stderr) = child.stderr.take() {
        let log = log.clone();
        // Must keep draining stderr, or the server blocks on a full pipe.
        tokio::spawn(drain_lines(stderr, move |line| {
            crate::applog::server_line(epoch, &line);
            if let Ok(mut l) = log.lock() {
                if l.len() >= STDERR_LINES {
                    l.pop_front();
                }
                l.push_back(line);
            }
        }));
    }
    let log_tail = || {
        log.lock()
            .map(|l| l.iter().cloned().collect::<Vec<_>>().join("\n"))
            .unwrap_or_default()
    };
    let abandon = |why: &str| {
        crate::applog::event("start", &format!("KI-Laufzeit #{epoch}: {why}"));
        if let Some(pid) = pid {
            remove_pid_file_for(pid);
        }
    };

    let endpoint = Endpoint {
        base_url: format!("http://127.0.0.1:{}", config.port),
        api_key: config.api_key.clone(),
    };
    let http = probe_http(Duration::from_secs(2))?;
    let started = Instant::now();
    // Last "loading" answer (503) of `/health`.
    let mut answered = started;
    loop {
        if cancel.is_cancelled() {
            let _ = child.kill().await;
            abandon("Start abgebrochen");
            return Err(AiError::Cancelled.into());
        }
        if let Ok(Some(status)) = child.try_wait() {
            // Give the log reader a moment to collect the last lines.
            tokio::time::sleep(Duration::from_millis(100)).await;
            let tail = log_tail();
            let explanation = explain_exit(status.code(), &tail);
            abandon(&format!(
                "beim Laden beendet: {}",
                explanation.replace('\n', " | ")
            ));
            if config.kv_quant && kv_quant_unsupported(&tail) {
                return Err(StartFailure::KvQuant);
            }
            return Err(AiError::Start(explanation).into());
        }
        if let Ok(resp) = http
            .get(format!("{}/health", endpoint.base_url))
            .send()
            .await
        {
            if resp.status() == reqwest::StatusCode::SERVICE_UNAVAILABLE {
                answered = Instant::now();
            }
            if resp.status().is_success() {
                if let Err(e) = verify_identity(&http, &endpoint, &config.alias, &mut child).await {
                    let _ = child.kill().await;
                    abandon("fremdes Programm auf dem Port");
                    return Err(e.into());
                }
                crate::applog::event(
                    "start",
                    &format!(
                        "KI-Laufzeit #{epoch} bereit nach {:.1} s",
                        started.elapsed().as_secs_f64()
                    ),
                );
                return Ok(Started {
                    child,
                    endpoint,
                    epoch,
                    log,
                    #[cfg(windows)]
                    job,
                });
            }
        }
        let waited = started.elapsed();
        if load_gives_up(waited, answered.elapsed()) {
            let _ = child.kill().await;
            abandon(&format!(
                "nach {} s nicht geladen (letzte Antwort vor {} s)",
                waited.as_secs(),
                answered.elapsed().as_secs()
            ));
            return Err(AiError::Start(format!(
                "Das Modell wurde nach {} s noch nicht geladen.\n{}",
                waited.as_secs(),
                log_tail()
            ))
            .into());
        }
        on_status(format!("KI-Modell wird geladen … ({} s)", waited.as_secs()));
        tokio::time::sleep(HEALTH_INTERVAL).await;
    }
}

/// After `/health`: the server on the port must know our API key and
/// report our random alias, and our child must still be running (a foreign
/// program that took the port would get the key, but could not know the
/// alias; then llama-server itself fails to bind and exits).
async fn verify_identity(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    alias: &str,
    child: &mut tokio::process::Child,
) -> Result<(), AiError> {
    let foreign = || {
        AiError::Start(
            "Auf dem Port der KI-Laufzeit antwortet ein anderes Programm. Bitte erneut \
             versuchen; tritt das wiederholt auf, den Rechner neu starten."
                .into(),
        )
    };
    let resp = http
        .get(format!("{}/v1/models", endpoint.base_url))
        .bearer_auth(&endpoint.api_key)
        .send()
        .await
        .map_err(|_| foreign())?;
    if !resp.status().is_success() {
        return Err(foreign());
    }
    let body: Value = resp.json().await.map_err(|_| foreign())?;
    if !is_our_server(&body, alias) || !matches!(child.try_wait(), Ok(None)) {
        return Err(foreign());
    }
    Ok(())
}

/// After a runtime fault seen on instance `seen`: returns a running
/// server for `spec`. If another request already restarted it (newer
/// epoch, alive), that one is used. If the app stopped `seen` on purpose
/// (model deleted or imported, app exit), nothing is started
/// ([`RuntimeFault::Stopped`]). If `seen` still runs and `/health` answers
/// (a broken connection, not a broken server), it is kept. Else the old
/// one is ended (if still there) and a new one started; `on_status` gets
/// [`RESTART_NOTICE`] and the loading progress. Serialised by the `SERVER`
/// lock, so requests that saw the same fault share one restart.
pub async fn recover(
    spec: &ServerSpec,
    seen: &Instance,
    fault: &RuntimeFault,
    cancel: &CancellationToken,
    mut on_status: impl FnMut(String),
) -> Result<Instance, AiError> {
    let seen_epoch = seen.epoch;
    let mut guard = SERVER.lock().await;
    if let Some(r) = guard.as_ref() {
        if r.instance.epoch > seen_epoch && r.instance.alive() && r.spec == *spec {
            return Ok(r.instance.clone());
        }
    }
    let in_slot = guard
        .as_ref()
        .is_some_and(|r| r.instance.epoch == seen_epoch);
    if !in_slot && seen.alive() {
        // Taken out by `shutdown` or another start: it is being ended.
        let mut health = seen.health.clone();
        let _ = wait_exit(&mut health, STOP_WAIT).await;
    }
    if let ServerHealth::Exited(e) = seen.health() {
        if e.reason == ExitReason::Stopped {
            crate::applog::event(
                "neustart",
                &format!("KI-Laufzeit #{seen_epoch} wurde von der App beendet – kein Neustart"),
            );
            return Err(AiError::Runtime(RuntimeFailure {
                fault: RuntimeFault::Stopped,
                retried: false,
            }));
        }
    }
    if let Some(r) = guard.as_ref() {
        if in_slot && r.spec == *spec && r.instance.alive() {
            let http = probe_http(REUSE_HEALTH_TIMEOUT)?;
            match probe_health(&http, &r.instance.endpoint).await {
                Ok(()) => {
                    crate::applog::event(
                        "neustart",
                        &format!(
                            "KI-Laufzeit #{seen_epoch}: {} – sie läuft und antwortet, kein Neustart",
                            fault.kind()
                        ),
                    );
                    return Ok(r.instance.clone());
                }
                Err(why) => crate::applog::event(
                    "neustart",
                    &format!("KI-Laufzeit #{seen_epoch}: /health fehlgeschlagen ({why})"),
                ),
            }
        }
    }
    on_status(RESTART_NOTICE.to_string());
    crate::applog::event(
        "neustart",
        &format!(
            "KI-Laufzeit #{seen_epoch}: {} – Neustart",
            fault.to_string().replace('\n', " | ")
        ),
    );
    if let Some(old) = guard.take() {
        stop(old, ExitReason::Restarted).await;
    }
    let mut progress = |m: String| on_status(format!("Neustart der KI-Laufzeit: {m}"));
    let r = start_locked(&mut guard, spec, cancel, &mut progress).await;
    match &r {
        Ok(i) => crate::applog::event(
            "neustart",
            &format!("KI-Laufzeit #{} ersetzt #{seen_epoch}", i.epoch),
        ),
        Err(e) => crate::applog::event(
            "neustart",
            &format!(
                "Neustart fehlgeschlagen: {}",
                e.to_string().replace('\n', " | ")
            ),
        ),
    }
    r
}

/// Starts llama-server for the selected model in the background, so the
/// first request does not wait for the model to load (task confirmed,
/// model selected). Returns `false` if nothing is to be done (no model,
/// no runtime, already running).
pub async fn warm_up(cancel: &CancellationToken) -> Result<bool, AiError> {
    let model = super::models::selected_model()?;
    server_path()?;
    {
        let guard = SERVER.lock().await;
        if let Some(r) = guard.as_ref() {
            if r.instance.alive()
                && r.spec.model == model.path
                && r.spec.parallel == model.server_slots().max(1)
                && r.spec.template == model.chat_template()
            {
                return Ok(false);
            }
        }
    }
    ensure_running(
        &model.path,
        model.server_slots(),
        model.chat_template(),
        cancel,
        |_| {},
    )
    .await?;
    Ok(true)
}

/// How long [`stop`] waits for the process to end (Windows releases the
/// model file only then: delete, import).
const STOP_WAIT: Duration = Duration::from_secs(5);

/// Ends a server and waits (up to [`STOP_WAIT`]) until it is gone.
async fn stop(r: Running, reason: ExitReason) {
    if r.instance.alive() {
        if let Ok(mut rs) = r.reason.lock() {
            *rs = reason;
        }
    }
    r.kill.cancel();
    let mut health = r.instance.health.clone();
    if wait_exit(&mut health, STOP_WAIT).await.is_none() {
        crate::applog::event(
            "ende",
            &format!(
                "KI-Laufzeit #{} nach {} s noch nicht beendet",
                r.instance.epoch,
                STOP_WAIT.as_secs()
            ),
        );
    }
}

/// Stops the server, if any (cancel, model change, app exit).
pub async fn shutdown() {
    if let Some(r) = SERVER.lock().await.take() {
        stop(r, ExitReason::Stopped).await;
    }
}

// ---------------------------------------------------------------------------
// Hang detection

/// Timing of the health probes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timing {
    /// Pause between two probes.
    pub interval: Duration,
    /// Limit of one probe request.
    pub probe_timeout: Duration,
    /// `/health` silent this long (and [`Timing::min_fails`] failed probes
    /// in a row): hung.
    pub hang_after: Duration,
    /// Requests running, but `/slots` silent or without progress this
    /// long: hung.
    pub stall_after: Duration,
    pub min_fails: u32,
}

/// `/health` is answered by its own HTTP threads even under full load
/// (tools/server/server-http.cpp); `/slots` goes through the task queue
/// and waits for a running batch, hence the long limit for inference.
pub const REAL_TIMING: Timing = Timing {
    interval: Duration::from_secs(30),
    probe_timeout: Duration::from_secs(5),
    hang_after: Duration::from_secs(120),
    stall_after: Duration::from_secs(600),
    min_fails: 4,
};

/// Limits of the check before a running server is used again.
const REUSE_HEALTH_TIMEOUT: Duration = Duration::from_secs(2);
const REUSE_SLOTS_TIMEOUT: Duration = Duration::from_secs(5);

/// Result of one probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Healthy,
    /// A probe failed, but not long enough for a verdict.
    Suspect,
    Hung {
        silent_secs: u64,
        what: HangKind,
    },
}

/// Progress counters of one slot in `/slots` (b11700 `server_slot::to_json`
/// with `only_metrics`: no prompt or answer text). Any change counts as
/// progress; the counters restart with every task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotProgress {
    pub id: i64,
    pub id_task: i64,
    pub is_processing: bool,
    pub n_prompt_tokens_processed: i64,
    pub n_decoded: i64,
}

/// Parses the progress counters from a `/slots` answer. Pure.
pub fn parse_slots(v: &Value) -> Option<Vec<SlotProgress>> {
    let int = |v: &Value, k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(-1);
    v.as_array().map(|slots| {
        slots
            .iter()
            .map(|s| SlotProgress {
                id: int(s, "id"),
                id_task: int(s, "id_task"),
                is_processing: s
                    .get("is_processing")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                n_prompt_tokens_processed: int(s, "n_prompt_tokens_processed"),
                n_decoded: s
                    .get("next_token")
                    .and_then(|n| n.get(0))
                    .map_or(-1, |n| int(n, "n_decoded")),
            })
            .collect()
    })
}

/// Decides from probe results whether the server hangs. Pure (time is
/// passed in), unit-tested.
#[derive(Debug, Clone)]
pub struct HealthTracker {
    timing: Timing,
    last_probe: Instant,
    health_ok_at: Instant,
    fails: u32,
    busy: bool,
    slots_ok_at: Instant,
    progress_at: Instant,
    last_slots: Option<Vec<SlotProgress>>,
}

impl HealthTracker {
    pub fn new(timing: Timing, now: Instant) -> Self {
        Self {
            timing,
            last_probe: now,
            health_ok_at: now,
            fails: 0,
            busy: false,
            slots_ok_at: now,
            progress_at: now,
            last_slots: None,
        }
    }

    /// A gap far longer than the probe interval (computer in standby, app
    /// paused): the time in between says nothing about the server.
    fn skip_gap(&mut self, now: Instant) {
        let gap = now.saturating_duration_since(self.last_probe);
        let expected = self.timing.interval + 2 * self.timing.probe_timeout;
        if gap > 3 * expected {
            self.health_ok_at = now;
            self.slots_ok_at = now;
            self.progress_at = now;
            self.fails = 0;
        }
        self.last_probe = now;
    }

    /// Result of a `/health` probe.
    pub fn health(&mut self, now: Instant, ok: bool) -> Verdict {
        self.skip_gap(now);
        if ok {
            self.health_ok_at = now;
            self.fails = 0;
            return Verdict::Healthy;
        }
        self.fails += 1;
        let silent = now.saturating_duration_since(self.health_ok_at);
        if silent >= self.timing.hang_after && self.fails >= self.timing.min_fails {
            Verdict::Hung {
                silent_secs: silent.as_secs(),
                what: HangKind::Http,
            }
        } else {
            Verdict::Suspect
        }
    }

    /// Result of a `/slots` probe (`None`: no answer). Only judged while
    /// requests run (`busy`); idle time never counts.
    pub fn slots(
        &mut self,
        now: Instant,
        busy: bool,
        answer: Option<Vec<SlotProgress>>,
    ) -> Verdict {
        if !busy || !self.busy {
            self.slots_ok_at = now;
            self.progress_at = now;
            self.busy = busy;
            self.last_slots = if busy { answer } else { None };
            return Verdict::Healthy;
        }
        let answered = answer.is_some();
        if let Some(a) = answer {
            self.slots_ok_at = now;
            if self.last_slots.as_ref() != Some(&a) {
                self.progress_at = now;
                self.last_slots = Some(a);
            }
        }
        let silent = now.saturating_duration_since(self.slots_ok_at);
        let stalled = now.saturating_duration_since(self.progress_at);
        let worst = silent.max(stalled);
        if worst >= self.timing.stall_after {
            Verdict::Hung {
                silent_secs: worst.as_secs(),
                what: HangKind::Inference,
            }
        } else if answered && stalled.is_zero() {
            Verdict::Healthy
        } else {
            Verdict::Suspect
        }
    }
}

async fn probe_health(http: &reqwest::Client, endpoint: &Endpoint) -> Result<(), String> {
    match http
        .get(format!("{}/health", endpoint.base_url))
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => Ok(()),
        Ok(r) => Err(format!("HTTP {}", r.status().as_u16())),
        Err(e) if e.is_timeout() => Err("keine Antwort".into()),
        Err(e) => Err(match transport_kind(&e) {
            TransportKind::Refused => "Verbindung abgelehnt".into(),
            TransportKind::Lost(m) => m,
        }),
    }
}

/// `/slots` with the key (the server never puts prompts into it: they are
/// only shown with `LLAMA_SERVER_SLOTS_DEBUG`, which `server_env` removes).
/// The body is only parsed, never logged.
async fn probe_slots(
    http: &reqwest::Client,
    endpoint: &Endpoint,
) -> Result<Vec<SlotProgress>, String> {
    let r = http
        .get(format!("{}/slots", endpoint.base_url))
        .bearer_auth(&endpoint.api_key)
        .send()
        .await
        .map_err(|e| {
            if e.is_timeout() {
                "keine Antwort".to_string()
            } else {
                "Verbindungsfehler".to_string()
            }
        })?;
    if !r.status().is_success() {
        return Err(format!("HTTP {}", r.status().as_u16()));
    }
    let v: Value = r
        .json()
        .await
        .map_err(|_| "unerwartete Antwort".to_string())?;
    parse_slots(&v).ok_or_else(|| "unerwartete Antwort".to_string())
}

/// Probes the server every [`Timing::interval`] until `stop`; returns the
/// hang verdict (the monitor then kills it).
async fn probe_loop(
    endpoint: Endpoint,
    epoch: u64,
    busy: Arc<AtomicUsize>,
    timing: Timing,
    stop: CancellationToken,
) -> Option<(u64, HangKind)> {
    let http = probe_http(timing.probe_timeout).ok()?;
    let mut tracker = HealthTracker::new(timing, Instant::now());
    loop {
        tokio::select! {
            _ = stop.cancelled() => return None,
            _ = tokio::time::sleep(timing.interval) => {}
        }
        let health = probe_health(&http, &endpoint).await;
        let verdict = tracker.health(Instant::now(), health.is_ok());
        if let Err(why) = &health {
            crate::applog::event(
                "probe",
                &format!("KI-Laufzeit #{epoch}: /health fehlgeschlagen ({why})"),
            );
        }
        if let Verdict::Hung { silent_secs, what } = verdict {
            return Some((silent_secs, what));
        }
        let is_busy = busy.load(AtomicOrdering::SeqCst) > 0;
        let slots = if is_busy {
            match probe_slots(&http, &endpoint).await {
                Ok(s) => Some(s),
                Err(why) => {
                    crate::applog::event(
                        "probe",
                        &format!("KI-Laufzeit #{epoch}: /slots fehlgeschlagen ({why})"),
                    );
                    None
                }
            }
        } else {
            None
        };
        let verdict = tracker.slots(Instant::now(), is_busy, slots);
        if let Verdict::Hung { silent_secs, what } = verdict {
            return Some((silent_secs, what));
        }
    }
}

/// Before a running server is used again: `/health` (2 s) and `/slots`
/// (5 s) must answer. While requests run, neither is judged with a short
/// limit (a busy server may answer slowly; `/slots` waits for a batch of
/// another operation): the process must be alive (checked by the caller),
/// the monitor judges hangs.
async fn reuse_check(instance: &Instance) -> Result<(), String> {
    if instance.busy.load(AtomicOrdering::SeqCst) > 0 {
        return Ok(());
    }
    let http = probe_http(REUSE_HEALTH_TIMEOUT).map_err(|e| e.to_string())?;
    probe_health(&http, &instance.endpoint)
        .await
        .map_err(|why| format!("/health: {why}"))?;
    let http = probe_http(REUSE_SLOTS_TIMEOUT).map_err(|e| e.to_string())?;
    probe_slots(&http, &instance.endpoint)
        .await
        .map_err(|why| format!("/slots: {why}"))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Chat client

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
}

impl ChatMessage {
    pub fn system(s: impl Into<String>) -> Self {
        Self {
            role: Role::System,
            content: s.into(),
        }
    }
    pub fn user(s: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: s.into(),
        }
    }
    pub fn assistant(s: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            content: s.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
    pub temperature: f32,
    pub max_tokens: u32,
    /// JSON schema the answer must follow (grammar-constrained by llama-server).
    pub json_schema: Option<Value>,
    pub seed: Option<u64>,
    /// Start of the answer, written into the prompt after the chat template
    /// (e.g. the opening code fence): the model continues from there and the
    /// response content starts with it.
    pub prefill: Option<String>,
    /// Generation stops at the first of these strings (e.g. the closing
    /// code fence: no explanation after the code).
    pub stop: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChatResponse {
    pub content: String,
    pub completion_tokens: Option<u64>,
    pub tokens_per_second: Option<f64>,
    /// "stop" or "length" (answer cut off at `max_tokens`).
    pub finish_reason: Option<String>,
    /// The stop string that ended the answer (not part of `content`).
    pub stopping_word: Option<String>,
    /// Prompt tokens processed for this answer (without the part taken from
    /// the prompt cache) and the time that took.
    pub prompt_tokens: Option<u64>,
    pub prompt_ms: Option<f64>,
    /// Prompt tokens taken from the prompt cache (not processed again);
    /// `timings.cache_n` of llama-server (statistics; the structure step
    /// adds it to the prompt size it calibrates the estimate with).
    pub cached_tokens: Option<u64>,
}

/// A chat model. Implemented by [`LlamaClient`]; mocked in tests.
pub trait Llm {
    fn chat(&self, req: &ChatRequest)
        -> impl Future<Output = Result<ChatResponse, AiError>> + Send;

    /// `n` answers to the same request. llama-server processes the prompt
    /// once and copies it into `n` slots (`/completion` with `"n"`); each
    /// answer has its own seed. All answers arrive together. The default
    /// sends `n` separate requests at the same time (mocks).
    fn chat_n(
        &self,
        req: &ChatRequest,
        n: usize,
    ) -> impl Future<Output = Result<Vec<ChatResponse>, AiError>> + Send
    where
        Self: Sync,
    {
        async move {
            futures_util::future::join_all((0..n).map(|_| self.chat(req)))
                .await
                .into_iter()
                .collect()
        }
    }
}

// The client uses llama-server's native endpoints: `/apply-template`
// renders the messages with the model's chat template, `/completion`
// generates with an optional `json_schema`, from which the server builds a
// grammar that constrains sampling. (The OpenAI-compatible chat endpoint
// of the pinned build wraps that grammar into its chat-format parser,
// which failed with a ChatML test model; the native path does not.)

/// Body for `/apply-template`.
pub fn template_body(req: &ChatRequest) -> Value {
    json!({ "messages": req.messages })
}

/// Body for `/completion` with the rendered prompt.
pub fn completion_body(prompt: &str, req: &ChatRequest) -> Value {
    let mut body = json!({
        "prompt": prompt,
        "temperature": req.temperature,
        "n_predict": req.max_tokens,
        "stream": false,
        "cache_prompt": true,
    });
    if let Some(schema) = &req.json_schema {
        body["json_schema"] = schema.clone();
    }
    if let Some(seed) = req.seed {
        body["seed"] = json!(seed);
    }
    if !req.stop.is_empty() {
        body["stop"] = json!(req.stop);
    }
    body
}

/// Body for `/completion` with `n` answers (`n_cmpl`, alias `n`; at most
/// the number of slots, `--parallel`).
pub fn completion_body_n(prompt: &str, req: &ChatRequest, n: usize) -> Value {
    let mut body = completion_body(prompt, req);
    if n > 1 {
        body["n"] = json!(n);
    }
    body
}

/// Prompt for `/completion`: the rendered template plus the prefill.
pub fn full_prompt(template: &str, req: &ChatRequest) -> String {
    format!("{template}{}", req.prefill.as_deref().unwrap_or(""))
}

/// The complete answer: prefill, generated text and the stop string that
/// ended it (so a code block keeps its closing fence, e.g. for the repair
/// conversation).
pub fn assemble_answer(req: &ChatRequest, mut r: ChatResponse) -> ChatResponse {
    let prefill = req.prefill.as_deref().unwrap_or("");
    let stop = r.stopping_word.as_deref().unwrap_or("");
    r.content = format!("{prefill}{}{stop}", r.content);
    r
}

#[derive(Deserialize)]
struct RawTemplate {
    prompt: String,
}

#[derive(Deserialize)]
struct RawCompletion {
    #[serde(default)]
    content: String,
    tokens_predicted: Option<u64>,
    stop_type: Option<String>,
    #[serde(default)]
    stopping_word: String,
    timings: Option<RawTimings>,
}
#[derive(Deserialize)]
struct RawTimings {
    predicted_per_second: Option<f64>,
    prompt_n: Option<u64>,
    prompt_ms: Option<f64>,
    cache_n: Option<u64>,
}

pub fn parse_template(raw: &str) -> Result<String, AiError> {
    serde_json::from_str::<RawTemplate>(raw)
        .map(|t| t.prompt)
        .map_err(|e| AiError::Http(format!("Unerwartete Antwort ({e})")))
}

/// Parses a `/completion` answer (incl. `timings` for tokens/s).
pub fn parse_completion(raw: &str) -> Result<ChatResponse, AiError> {
    let r: RawCompletion = serde_json::from_str(raw)
        .map_err(|e| AiError::Http(format!("Unerwartete Antwort ({e})")))?;
    let timings = r.timings.as_ref();
    Ok(ChatResponse {
        content: r.content,
        completion_tokens: r.tokens_predicted,
        tokens_per_second: timings
            .and_then(|t| t.predicted_per_second)
            .filter(|v| v.is_finite() && *v > 0.0),
        prompt_tokens: timings.and_then(|t| t.prompt_n),
        prompt_ms: timings
            .and_then(|t| t.prompt_ms)
            .filter(|v| v.is_finite() && *v >= 0.0),
        cached_tokens: timings.and_then(|t| t.cache_n),
        stopping_word: (r.stop_type.as_deref() == Some("word") && !r.stopping_word.is_empty())
            .then_some(r.stopping_word),
        // "limit": cut off at n_predict.
        finish_reason: r.stop_type.map(|t| {
            if t == "limit" {
                "length".to_string()
            } else {
                "stop".to_string()
            }
        }),
    })
}

/// Parses a `/completion` answer with `n` results: an array (a single
/// result is a plain object). Each child slot reports the parent's prompt
/// timings (the prompt was processed once and copied).
pub fn parse_completions(raw: &str, n: usize) -> Result<Vec<ChatResponse>, AiError> {
    let v: Value = serde_json::from_str(raw)
        .map_err(|e| AiError::Http(format!("Unerwartete Antwort ({e})")))?;
    let items = match v {
        Value::Array(items) => items,
        other => vec![other],
    };
    if items.len() != n {
        return Err(AiError::Http(format!(
            "Unerwartete Antwort ({} statt {n} Ergebnisse)",
            items.len()
        )));
    }
    items
        .iter()
        .map(|item| parse_completion(&item.to_string()))
        .collect()
}

/// Shown while the runtime is restarted after a fault.
pub const RESTART_NOTICE: &str =
    "Die KI-Laufzeit wurde neu gestartet; der letzte Schritt wird einmal wiederholt …";

/// Steps that saw a fault wait here for the (shared) restart; holds the
/// last failed restart (epoch of the instance it replaced, its error), so
/// the waiting steps take that result instead of trying again.
pub type RecoveryGate = tokio::sync::Mutex<Option<(u64, AiError)>>;

/// Runs one step (`attempt`) on the current instance. After a runtime
/// fault the step is repeated once on the instance `recover` returns (a
/// restarted one, or the same one if it still works); a second runtime
/// fault in the same step is final (`retried: true`). Steps that see the
/// same fault share one restart: under `gate`, a step whose instance is
/// already outdated (newer epoch in `current`) only takes the new one, and
/// a failed restart for its instance is its result, too. A cancel wins at
/// any point.
pub async fn with_recovery<I, T, A, AF, R, RF>(
    current: &Mutex<I>,
    gate: &RecoveryGate,
    epoch_of: impl Fn(&I) -> u64,
    cancel: &CancellationToken,
    attempt: A,
    recover: R,
) -> Result<T, AiError>
where
    I: Clone,
    A: Fn(I) -> AF,
    AF: Future<Output = Result<T, AiError>>,
    R: FnOnce(I, RuntimeFault) -> RF,
    RF: Future<Output = Result<I, AiError>>,
{
    let snapshot = || current.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let first = snapshot();
    let seen = epoch_of(&first);
    let fault = match attempt(first.clone()).await {
        Err(AiError::Runtime(f)) if f.fault.retriable() && !cancel.is_cancelled() => f.fault,
        Err(AiError::Runtime(_)) if cancel.is_cancelled() => return Err(AiError::Cancelled),
        other => return other,
    };
    let next = {
        let mut failed = tokio::select! {
            biased;
            _ = cancel.cancelled() => return Err(AiError::Cancelled),
            g = gate.lock() => g,
        };
        let now = snapshot();
        if epoch_of(&now) > seen {
            now
        } else if let Some((_, e)) = failed.as_ref().filter(|(epoch, _)| *epoch == seen) {
            return Err(e.clone());
        } else {
            let fresh = tokio::select! {
                biased;
                _ = cancel.cancelled() => return Err(AiError::Cancelled),
                r = recover(first, fault) => match r {
                    Ok(i) => i,
                    Err(AiError::Cancelled) => return Err(AiError::Cancelled),
                    Err(e) => {
                        *failed = Some((seen, e.clone()));
                        return Err(e);
                    }
                },
            };
            *current.lock().unwrap_or_else(|e| e.into_inner()) = fresh.clone();
            fresh
        }
    };
    match attempt(next).await {
        Err(AiError::Runtime(_)) if cancel.is_cancelled() => Err(AiError::Cancelled),
        Err(AiError::Runtime(f)) => Err(AiError::Runtime(RuntimeFailure {
            retried: f.fault.retriable(),
            fault: f.fault,
        })),
        other => other,
    }
}

type RecoverFn = Arc<
    dyn Fn(
            Instance,
            RuntimeFault,
        ) -> futures_util::future::BoxFuture<'static, Result<Instance, AiError>>
        + Send
        + Sync,
>;

/// HTTP client for the running llama-server.
pub struct LlamaClient {
    http: reqwest::Client,
    /// The instance requests go to (replaced after a restart).
    current: Mutex<Instance>,
    /// Steps that saw a fault wait here for the (shared) restart.
    gate: RecoveryGate,
    /// Restarts the runtime (supervised clients only).
    recover: Option<RecoverFn>,
    cancel: CancellationToken,
    /// `/apply-template` results by exact message list. The template output
    /// depends on every message, so only identical requests (the N
    /// solution requests of one run, JSON retries) share an entry; a cache
    /// "per prompt type" with placeholders would be wrong for templates
    /// that escape or transform the content. The lock is held during the
    /// request, so concurrent identical requests cost one call. Still
    /// valid after a restart (same model and template).
    templates: tokio::sync::Mutex<HashMap<String, String>>,
    template_calls: AtomicUsize,
    restarts: Arc<AtomicUsize>,
}

impl LlamaClient {
    /// A client without restarts (tests): runtime faults are final.
    pub fn new(endpoint: Endpoint, cancel: CancellationToken) -> Result<Self, AiError> {
        Self::build(Instance::detached(endpoint), None, cancel)
    }

    /// A client for a monitored server: after a crash, hang or lost
    /// connection the runtime is restarted (`spec`) and the step repeated
    /// once; `notice` gets the German status line for that.
    pub fn supervised(
        instance: Instance,
        spec: ServerSpec,
        cancel: CancellationToken,
        notice: impl Fn(String) + Send + Sync + 'static,
    ) -> Result<Self, AiError> {
        let notice = Arc::new(notice);
        let restarts = Arc::new(AtomicUsize::new(0));
        let counter = restarts.clone();
        let token = cancel.clone();
        let recover: RecoverFn = Arc::new(move |seen, fault| {
            let spec = spec.clone();
            let token = token.clone();
            let notice = notice.clone();
            let counter = counter.clone();
            Box::pin(async move {
                let seen_epoch = seen.epoch;
                let r = recover(&spec, &seen, &fault, &token, |m| notice(m)).await;
                // The same instance back: it still worked, no restart.
                if r.as_ref().is_ok_and(|i| i.epoch != seen_epoch) {
                    counter.fetch_add(1, AtomicOrdering::SeqCst);
                }
                r
            })
        });
        let mut client = Self::build(instance, Some(recover), cancel)?;
        client.restarts = restarts;
        Ok(client)
    }

    fn build(
        instance: Instance,
        recover: Option<RecoverFn>,
        cancel: CancellationToken,
    ) -> Result<Self, AiError> {
        Ok(Self {
            http: local_http()?,
            current: Mutex::new(instance),
            gate: tokio::sync::Mutex::new(None),
            recover,
            cancel,
            templates: tokio::sync::Mutex::new(HashMap::new()),
            template_calls: AtomicUsize::new(0),
            restarts: Arc::new(AtomicUsize::new(0)),
        })
    }

    /// Number of `/apply-template` requests sent (cache misses).
    pub fn template_calls(&self) -> usize {
        self.template_calls.load(AtomicOrdering::Relaxed)
    }

    /// How often the runtime was restarted for this client (measured
    /// speeds of such a run are not stored).
    pub fn restarts(&self) -> usize {
        self.restarts.load(AtomicOrdering::SeqCst)
    }

    /// One step with the restart rule of [`with_recovery`].
    async fn step<T, A, AF>(&self, attempt: A) -> Result<T, AiError>
    where
        A: Fn(Instance) -> AF,
        AF: Future<Output = Result<T, AiError>>,
    {
        let run = with_recovery(
            &self.current,
            &self.gate,
            |i: &Instance| i.epoch,
            &self.cancel,
            &attempt,
            |seen, fault| {
                let recover = self.recover.clone();
                async move {
                    match recover {
                        Some(r) => r(seen, fault).await,
                        // No restart possible: the fault is final.
                        None => Err(AiError::Runtime(RuntimeFailure {
                            fault,
                            retried: false,
                        })),
                    }
                }
            },
        );
        tokio::select! {
            biased;
            _ = self.cancel.cancelled() => Err(AiError::Cancelled),
            r = run => r,
        }
    }

    async fn template(&self, inst: &Instance, req: &ChatRequest) -> Result<String, AiError> {
        let key = serde_json::to_string(&req.messages).map_err(|e| AiError::Http(e.to_string()))?;
        let mut cache = self.templates.lock().await;
        if let Some(p) = cache.get(&key) {
            return Ok(p.clone());
        }
        self.template_calls.fetch_add(1, AtomicOrdering::Relaxed);
        let prompt = parse_template(
            &self
                .post(inst, "/apply-template", &template_body(req))
                .await?,
        )?;
        cache.insert(key, prompt.clone());
        Ok(prompt)
    }

    /// One request; while it runs, the monitor's verdict (exit, hang) ends
    /// it with a runtime fault, as does a failed transport.
    async fn post(&self, inst: &Instance, path: &str, body: &Value) -> Result<String, AiError> {
        let _busy = BusyGuard::new(&inst.busy);
        let mut health = inst.health.clone();
        let send = async {
            let resp = self
                .http
                .post(format!("{}{path}", inst.endpoint.base_url))
                .bearer_auth(&inst.endpoint.api_key)
                .json(body)
                .send()
                .await?;
            let status = resp.status();
            let text = resp.text().await?;
            Ok::<_, reqwest::Error>((status, text))
        };
        let (status, text) = tokio::select! {
            biased;
            _ = self.cancel.cancelled() => return Err(AiError::Cancelled),
            seen = wait_fault(&mut health) => {
                let fault = fault_of(seen, &mut health, None).await;
                return Err(self.runtime_error(inst, path, fault));
            }
            r = send => match r {
                Ok(ok) => ok,
                Err(e) if e.is_builder() => return Err(AiError::Http(e.to_string())),
                Err(e) => {
                    let seen = inst.health();
                    let fault = fault_of(seen, &mut health, Some(transport_kind(&e))).await;
                    return Err(self.runtime_error(inst, path, fault));
                }
            },
        };
        if !status.is_success() {
            let snippet: String = text.chars().take(300).collect();
            if context_exceeded(&text) {
                return Err(AiError::Other(format!(
                    "Die Anfrage passt nicht in den Kontext der KI (Kontextgröße überschritten). \
                     Bitte die Aufgabe kürzen oder erneut versuchen. (HTTP {status}: {snippet})"
                )));
            }
            return Err(AiError::Http(format!("HTTP {status}: {snippet}")));
        }
        Ok(text)
    }

    fn runtime_error(&self, inst: &Instance, path: &str, fault: RuntimeFault) -> AiError {
        if !self.cancel.is_cancelled() {
            crate::applog::event(
                "anfrage",
                &format!(
                    "KI-Laufzeit #{}: {path} fehlgeschlagen – {}",
                    inst.epoch,
                    fault.kind()
                ),
            );
        }
        AiError::Runtime(RuntimeFailure {
            fault,
            retried: false,
        })
    }

    async fn chat_once(&self, inst: Instance, req: &ChatRequest) -> Result<ChatResponse, AiError> {
        let prompt = full_prompt(&self.template(&inst, req).await?, req);
        let raw = self
            .post(&inst, "/completion", &completion_body(&prompt, req))
            .await?;
        Ok(assemble_answer(req, parse_completion(&raw)?))
    }

    async fn chat_n_once(
        &self,
        inst: Instance,
        req: &ChatRequest,
        n: usize,
    ) -> Result<Vec<ChatResponse>, AiError> {
        let prompt = full_prompt(&self.template(&inst, req).await?, req);
        let raw = self
            .post(&inst, "/completion", &completion_body_n(&prompt, req, n))
            .await?;
        Ok(parse_completions(&raw, n)?
            .into_iter()
            .map(|r| assemble_answer(req, r))
            .collect())
    }
}

impl Llm for LlamaClient {
    async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, AiError> {
        self.step(|inst| self.chat_once(inst, req)).await
    }

    async fn chat_n(&self, req: &ChatRequest, n: usize) -> Result<Vec<ChatResponse>, AiError> {
        if n <= 1 {
            return Ok(vec![self.chat(req).await?]);
        }
        // Dropping the request on cancel closes the connection; the server
        // then stops all child slots.
        self.step(|inst| self.chat_n_once(inst, req, n)).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_version_matches_fetch_script() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let script =
            std::fs::read_to_string(root.join("../scripts/fetch-llama-server.sh")).unwrap();
        assert!(
            script.contains(&format!("version=\"{LLAMA_CPP_VERSION}\"")),
            "fetch-llama-server.sh pins another llama.cpp version"
        );
        let notices = std::fs::read_to_string(root.join("../THIRD_PARTY_NOTICES.txt")).unwrap();
        assert!(notices.contains(&format!("Release {LLAMA_CPP_VERSION}")));
    }

    #[test]
    fn locate_server_prefers_allowed_override() {
        let dir = std::env::temp_dir().join(format!("cp-llama-{}", std::process::id()));
        let bin_dir = dir.join(RUNTIME_SUBDIR);
        std::fs::create_dir_all(&bin_dir).unwrap();
        // Missing binary: clear German message with the searched path.
        let e = locate_server(Some(&dir), None, true)
            .unwrap_err()
            .to_string();
        assert!(e.starts_with("KI-Laufzeit nicht gefunden"), "{e}");
        assert!(e.contains(server_binary_name()), "{e}");
        std::fs::write(bin_dir.join(server_binary_name()), b"x").unwrap();
        assert_eq!(
            locate_server(Some(&dir), None, true).unwrap(),
            bin_dir.join(server_binary_name())
        );
        // Override only when allowed (debug builds).
        let other = dir.join("other-server");
        std::fs::write(&other, b"x").unwrap();
        let ov = Some(other.display().to_string());
        assert_eq!(locate_server(Some(&dir), ov.clone(), true).unwrap(), other);
        assert_eq!(
            locate_server(Some(&dir), ov, false).unwrap(),
            bin_dir.join(server_binary_name())
        );
        let e = locate_server(Some(&dir), Some("/nicht/da".into()), true).unwrap_err();
        assert!(e.to_string().contains(SERVER_ENV));
        assert!(locate_server(None, None, true).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn config(template: ChatTemplate) -> ServerConfig {
        ServerConfig {
            model: "/m/model.gguf".into(),
            port: 4242,
            api_key: "k".repeat(64),
            alias: "code-pruefer-abc".into(),
            template,
            threads: 6,
            threads_batch: 6,
            parallel: 3,
            kv_quant: false,
        }
    }

    #[test]
    fn server_args_bind_localhost_with_key() {
        let args = server_args(&config(ChatTemplate::FromModel));
        let pair = |flag: &str| {
            let i = args.iter().position(|a| a == flag).expect(flag);
            args[i + 1].clone()
        };
        assert_eq!(pair("-m"), "/m/model.gguf");
        assert_eq!(pair("--host"), "127.0.0.1");
        assert_eq!(pair("--port"), "4242");
        assert_eq!(pair("--alias"), "code-pruefer-abc");
        // The key is never on the command line.
        assert!(!args
            .iter()
            .any(|a| a == "--api-key" || a.contains(&"k".repeat(64))));
        assert!(!args.iter().any(|a| a == "--chat-template"));
        // 3 slots × 6 144 tokens (a parallel repair round of 3 solutions).
        assert_eq!(pair("--ctx-size"), "18432");
        assert_eq!(pair("--cache-ram"), "1024");
        assert_eq!(pair("--threads"), "6");
        assert_eq!(pair("--threads-batch"), "6");
        assert_eq!(pair("--parallel"), "3");
        assert_eq!(pair("--flash-attn"), "on");
        for flag in [
            "--no-webui",
            "--offline",
            "--jinja",
            "--kv-unified",
            "--log-timestamps",
            "--log-prefix",
        ] {
            assert!(args.iter().any(|a| a == flag), "{flag}");
        }
        // Never debug level (request bodies) or verbose logging.
        assert_eq!(pair("--log-verbosity"), "3");
        assert_eq!(pair("--log-colors"), "off");
        assert!(!args.iter().any(|a| a == "-v" || a == "--verbose"));
        // The log names the model file, not its path.
        let logged = args_for_log(&args);
        assert!(logged.contains("-m model.gguf "), "{logged}");
        assert!(!logged.contains("/m/"), "{logged}");
        // Default: f16 KV cache (no flag); q8_0 only when memory is short.
        assert!(!args.iter().any(|a| a.starts_with("--cache-type")));
        let quant = server_args(&ServerConfig {
            kv_quant: true,
            ..config(ChatTemplate::FromModel)
        });
        let pair = |flag: &str| {
            let i = quant.iter().position(|a| a == flag).expect(flag);
            quant[i + 1].clone()
        };
        assert_eq!(pair("--cache-type-k"), "q8_0");
        assert_eq!(pair("--cache-type-v"), "q8_0");
    }

    #[test]
    fn kv_cache_is_quantized_only_when_memory_is_short() {
        const GB: u64 = 1024 * 1024 * 1024;
        let model = 5 * GB;
        assert!(!kv_quant_needed(16 * GB, model));
        assert!(!kv_quant_needed(7 * GB, model), "exactly enough");
        assert!(kv_quant_needed(7 * GB - 1, model));
        assert!(kv_quant_needed(4 * GB, model));
        // Unknown memory: the fast default.
        assert!(!kv_quant_needed(0, model));
        assert!(!kv_quant_needed(3 * GB, 0));
        assert!(kv_quant_needed(GB, 0));
    }

    #[test]
    fn batch_threads_are_the_physical_cores() {
        assert_eq!(batch_thread_count(), thread_count());
    }

    #[test]
    fn unverified_models_get_the_builtin_template() {
        let args = server_args(&config(ChatTemplate::BuiltinChatml));
        let i = args.iter().position(|a| a == "--chat-template").unwrap();
        assert_eq!(args[i + 1], "chatml");
        assert!(!args.iter().any(|a| a == "--chat-template-file"));
    }

    #[test]
    fn api_key_in_environment_and_foreign_llama_variables_removed() {
        let (remove, set) = server_env(
            &config(ChatTemplate::FromModel),
            [
                "PATH",
                "LLAMA_ARG_HOST",
                "llama_arg_port",
                "LLAMA_API_KEY",
                "HOME",
            ]
            .map(String::from),
        );
        assert_eq!(
            remove,
            ["LLAMA_ARG_HOST", "llama_arg_port", "LLAMA_API_KEY"]
        );
        assert_eq!(set, [(API_KEY_ENV.to_string(), "k".repeat(64))]);
    }

    #[test]
    fn identity_check_needs_our_alias() {
        // b11700 answers with both lists (tools/server: get_res_models).
        let ours = json!({
            "models": [{"name": "code-pruefer-abc", "model": "code-pruefer-abc"}],
            "object": "list",
            "data": [{"id": "code-pruefer-abc", "aliases": ["code-pruefer-abc"]}]
        });
        assert!(is_our_server(&ours, "code-pruefer-abc"));
        assert!(is_our_server(
            &json!({"data": [{"id": "x", "aliases": ["code-pruefer-abc"]}]}),
            "code-pruefer-abc"
        ));
        assert!(!is_our_server(&ours, "code-pruefer-other"));
        assert!(!is_our_server(&json!({"data": []}), "code-pruefer-abc"));
        assert!(!is_our_server(
            &json!("code-pruefer-abc"),
            "code-pruefer-abc"
        ));
        let a = random_alias().unwrap();
        assert!(a.starts_with("code-pruefer-") && a.len() == 13 + 32, "{a}");
        assert_ne!(a, random_alias().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn stale_server_is_killed_only_if_it_is_ours() {
        let dir = std::env::temp_dir().join(format!("code-pruefer-pid-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pid_file = dir.join(PID_FILE);
        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        let exe = {
            let mut system = sysinfo::System::new().unwrap();
            let p = sysinfo::Pid::from_u32(pid);
            system.refresh_processes_specifics(
                sysinfo::ProcessesToUpdate::Some(&[p]),
                true,
                sysinfo::ProcessRefreshKind::nothing().with_exe(sysinfo::UpdateKind::Always),
            );
            system
                .process(p)
                .and_then(|p| p.exe())
                .unwrap()
                .to_path_buf()
        };
        let write = |exe: &Path| {
            let raw = serde_json::to_vec(&PidRecord {
                pid,
                exe: exe.to_path_buf(),
            })
            .unwrap();
            std::fs::write(&pid_file, raw).unwrap();
        };
        // Recorded for another binary: the process is left alone.
        write(Path::new("/anderes/llama-server"));
        assert_eq!(kill_stale(&pid_file, &exe), None);
        assert!(!pid_file.exists());
        assert!(matches!(child.try_wait(), Ok(None)));
        // Recorded binary is not what the pid runs now (pid reused).
        write(&exe);
        assert_eq!(
            kill_stale(&pid_file, Path::new("/anderes/llama-server")),
            None
        );
        assert!(matches!(child.try_wait(), Ok(None)));
        // Ours: killed.
        write(&exe);
        assert_eq!(kill_stale(&pid_file, &exe), Some(pid));
        let deadline = Instant::now() + Duration::from_secs(5);
        while child.try_wait().unwrap().is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(child.try_wait().unwrap().is_some());
        // No pid file, garbage: nothing happens.
        assert_eq!(kill_stale(&pid_file, &exe), None);
        std::fs::write(&pid_file, "kaputt").unwrap();
        assert_eq!(kill_stale(&pid_file, &exe), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn context_grows_with_slots() {
        assert_eq!(ctx_size(0), CTX_SIZE);
        assert_eq!(ctx_size(1), CTX_SIZE);
        assert_eq!(ctx_size(2), 2 * CTX_PER_SLOT);
        assert_eq!(ctx_size(3), 3 * CTX_PER_SLOT);
        // Never more than three requests at once, never fewer than one.
        assert_eq!(server_slots(0), 1);
        assert_eq!(server_slots(3), 3);
        assert_eq!(server_slots(5), MAX_PARALLEL_REQUESTS);
        assert_eq!(MAX_PARALLEL_REQUESTS, 3);
        // A parallel repair round of three multi-file solutions fits:
        // prompt ~2 500 + old and new answer (SOLUTION_MAX_TOKENS_FILES).
        let per_solution = 2500 + 2 * crate::ai::pipeline::SOLUTION_MAX_TOKENS_FILES;
        assert!(per_solution <= CTX_PER_SLOT, "{per_solution}");
        // llama-server's context errors get a German message.
        assert!(context_exceeded(
            r#"{"error":{"code":500,"message":"Context size has been exceeded."}}"#
        ));
        assert!(context_exceeded(
            "the request exceeds the available context size, try increasing it"
        ));
        assert!(!context_exceeded("model not found"));
        assert!(batch_thread_count() >= 1);
        // The b11700 message for head sizes q8_0 cannot hold.
        assert!(kv_quant_unsupported(
            "E llama_init_from_model: K cache type q8_0 with block size 32 does not divide n_embd_head_k=16"
        ));
        assert!(!kv_quant_unsupported("error loading model"));
    }

    #[test]
    fn prefill_and_stop_make_a_complete_code_block() {
        let req = ChatRequest {
            messages: vec![ChatMessage::user("u")],
            temperature: 0.7,
            max_tokens: 10,
            json_schema: None,
            seed: None,
            prefill: Some("```python\n".into()),
            stop: vec!["\n```".into()],
        };
        assert_eq!(full_prompt("<t>", &req), "<t>```python\n");
        let b = completion_body("p", &req);
        assert_eq!(b["stop"], json!(["\n```"]));
        // Stopped at the closing fence: the fence is put back.
        let raw = r#"{"content":"print(1)","stop_type":"word","stopping_word":"\n```"}"#;
        let r = assemble_answer(&req, parse_completion(raw).unwrap());
        assert_eq!(r.content, "```python\nprint(1)\n```");
        assert_eq!(
            crate::ai::prompts::extract_code(&r.content, "python").as_deref(),
            Some("print(1)\n")
        );
        // Cut off at the token limit: no fence appended.
        let raw = r#"{"content":"print(","stop_type":"limit","stopping_word":""}"#;
        let r = assemble_answer(&req, parse_completion(raw).unwrap());
        assert_eq!(r.content, "```python\nprint(");
        assert_eq!(r.finish_reason.as_deref(), Some("length"));
    }

    /// Minimal llama-server stand-in: counts requests per path.
    async fn fake_server(counts: Arc<Mutex<HashMap<String, usize>>>) -> std::net::SocketAddr {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    return;
                };
                let counts = counts.clone();
                tokio::spawn(async move {
                    let mut buf = Vec::new();
                    let mut chunk = [0u8; 4096];
                    loop {
                        let n = sock.read(&mut chunk).await.unwrap_or(0);
                        if n == 0 {
                            return;
                        }
                        buf.extend_from_slice(&chunk[..n]);
                        let text = String::from_utf8_lossy(&buf).to_string();
                        let Some(end) = text.find("\r\n\r\n") else {
                            continue;
                        };
                        let len: usize = text[..end]
                            .lines()
                            .find_map(|l| {
                                l.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .map(|v| v.trim().parse().unwrap_or(0))
                            })
                            .unwrap_or(0);
                        if buf.len() < end + 4 + len {
                            continue;
                        }
                        let path = text.split_whitespace().nth(1).unwrap_or("").to_string();
                        *counts.lock().unwrap().entry(path.clone()).or_default() += 1;
                        let request: Value = serde_json::from_slice(&buf[end + 4..end + 4 + len])
                            .unwrap_or_default();
                        let one = r#"{"content":"x","tokens_predicted":1,"stop_type":"eos","timings":{"prompt_n":40,"prompt_ms":400.0,"predicted_per_second":10.0}}"#;
                        let body = if path == "/apply-template" {
                            r#"{"prompt":"<p>"}"#.to_string()
                        } else if let Some(n) = request["n"].as_u64() {
                            // Like llama-server: an array, the prompt
                            // timings copied into every child.
                            format!("[{}]", vec![one; n as usize].join(","))
                        } else {
                            one.to_string()
                        };
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                            body.len()
                        );
                        let _ = sock.write_all(resp.as_bytes()).await;
                        return;
                    }
                });
            }
        });
        addr
    }

    #[tokio::test]
    async fn template_is_fetched_once_per_message_list() {
        let counts = Arc::new(Mutex::new(HashMap::new()));
        let addr = fake_server(counts.clone()).await;
        let client = LlamaClient::new(
            Endpoint {
                base_url: format!("http://{addr}"),
                api_key: "k".into(),
            },
            CancellationToken::new(),
        )
        .unwrap();
        let req = |u: &str| ChatRequest {
            messages: vec![ChatMessage::system("s"), ChatMessage::user(u)],
            temperature: 0.7,
            max_tokens: 5,
            json_schema: None,
            seed: None,
            prefill: None,
            stop: Vec::new(),
        };
        // Three identical solution requests at the same time, then another prompt.
        let same = req("task");
        let rs = futures_util::future::join_all((0..3).map(|_| client.chat(&same))).await;
        assert!(rs.iter().all(|r| r.as_ref().unwrap().content == "x"));
        client.chat(&req("other")).await.unwrap();
        let c = counts.lock().unwrap().clone();
        assert_eq!(c.get("/apply-template"), Some(&2), "{c:?}");
        assert_eq!(c.get("/completion"), Some(&4), "{c:?}");
        assert_eq!(client.template_calls(), 2);
        // n answers: one template call (cached), one completion request.
        let rs = client.chat_n(&same, 3).await.unwrap();
        assert_eq!(rs.len(), 3);
        assert!(rs.iter().all(|r| r.content == "x"));
        let c = counts.lock().unwrap().clone();
        assert_eq!(c.get("/completion"), Some(&5), "{c:?}");
        assert_eq!(client.template_calls(), 2);
        assert_eq!(client.chat_n(&same, 1).await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn cancel_stops_a_request_with_n_answers() {
        // A server that accepts but never answers.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let mut keep = Vec::new();
            while let Ok((sock, _)) = listener.accept().await {
                keep.push(sock);
            }
        });
        let cancel = CancellationToken::new();
        let client = LlamaClient::new(
            Endpoint {
                base_url: format!("http://{addr}"),
                api_key: "k".into(),
            },
            cancel.clone(),
        )
        .unwrap();
        let req = ChatRequest {
            messages: vec![ChatMessage::user("u")],
            temperature: 0.7,
            max_tokens: 5,
            json_schema: None,
            seed: None,
            prefill: None,
            stop: Vec::new(),
        };
        let c = cancel.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            c.cancel();
        });
        let r = tokio::time::timeout(Duration::from_secs(5), client.chat_n(&req, 3))
            .await
            .expect("cancel ends the request");
        assert!(matches!(r, Err(AiError::Cancelled)));
    }

    #[test]
    fn api_keys_are_random_hex() {
        let a = random_api_key().unwrap();
        let b = random_api_key().unwrap();
        assert_eq!(a.len(), 64);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn free_port_is_nonzero() {
        assert!(free_port().unwrap() > 0);
    }

    #[test]
    fn exit_explanations() {
        let m = explain_exit(Some(-1073741515), "");
        assert!(m.contains("Visual C++"), "{m}");
        let m = explain_exit(Some(1), "a\nllama_model_load: error loading model: x\n");
        assert!(m.contains("beschädigt"), "{m}");
        assert!(m.contains("Exit-Code 1"), "{m}");
        let m = explain_exit(None, "");
        assert!(m.contains("unbekannt"), "{m}");
    }

    fn exit(code: Option<i32>, signal: Option<i32>, reason: ExitReason) -> ExitInfo {
        ExitInfo {
            code,
            signal,
            reason,
            log_tail: vec!["letzte Zeile".into()],
        }
    }

    #[test]
    fn exit_status_beats_hang_verdict_beats_transport_error() {
        let crashed = exit(None, Some(9), ExitReason::Natural);
        let f = classify(
            Some(&crashed),
            Some((130, HangKind::Http)),
            Some(TransportKind::Refused),
        );
        match &f {
            RuntimeFault::Crashed {
                signal,
                explanation,
                log_tail,
                ..
            } => {
                assert_eq!(*signal, Some(9));
                assert!(explanation.contains("Speichermangel"), "{explanation}");
                assert_eq!(log_tail, &["letzte Zeile"]);
            }
            other => panic!("{other:?}"),
        }
        assert!(f
            .to_string()
            .starts_with("Die KI-Laufzeit ist abgestürzt (Signal 9)."));
        let hung = ExitReason::Hung {
            silent_secs: 600,
            what: HangKind::Inference,
        };
        assert_eq!(
            classify(Some(&exit(None, Some(9), hung)), None, None),
            RuntimeFault::Hung {
                silent_secs: 600,
                what: HangKind::Inference
            }
        );
        assert_eq!(
            classify(
                None,
                Some((121, HangKind::Http)),
                Some(TransportKind::Refused)
            ),
            RuntimeFault::Hung {
                silent_secs: 121,
                what: HangKind::Http
            }
        );
        assert_eq!(
            classify(None, None, Some(TransportKind::Refused)),
            RuntimeFault::Unreachable
        );
        assert!(matches!(
            classify(None, None, Some(TransportKind::Lost("x".into()))),
            RuntimeFault::ConnectionLost(_)
        ));
        // Stopped on purpose: no restart; killed for a restart: repeatable.
        let stopped = classify(Some(&exit(Some(1), None, ExitReason::Stopped)), None, None);
        assert_eq!(stopped, RuntimeFault::Stopped);
        assert!(!stopped.retriable());
        let restarted = classify(
            Some(&exit(Some(1), None, ExitReason::Restarted)),
            None,
            None,
        );
        assert!(restarted.retriable());
    }

    #[test]
    fn crash_explanations() {
        let w = |c: u32| explain_crash(Some(c as i32), None, "");
        assert!(w(0xC000_0005).contains("Speicherzugriffsfehler"));
        assert!(w(0xC000_0409).contains("internen Fehlers"));
        assert!(w(0xC000_00FD).contains("Stapelüberlauf"));
        assert!(w(0xC000_001D).contains("AVX2"));
        assert!(w(0xC000_0135).contains("Visual C++"));
        assert!(explain_crash(None, Some(9), "").contains("Speichermangel"));
        assert!(explain_crash(None, Some(11), "").contains("Speicherzugriffsfehler"));
        assert!(explain_crash(None, Some(4), "").contains("AVX2"));
        assert!(
            explain_crash(Some(1), None, "ggml: failed to allocate buffer")
                .contains("Arbeitsspeicher")
        );
        assert_eq!(explain_crash(Some(1), None, "irgendwas"), "");
        // Windows codes are shown in hex.
        let f = classify(
            Some(&exit(
                Some(0xC000_0005_u32 as i32),
                None,
                ExitReason::Natural,
            )),
            None,
            None,
        );
        assert!(f.to_string().contains("Exit-Code 0xC0000005"), "{f}");
    }

    #[test]
    fn log_tail_is_short_and_redacted() {
        let log: Vec<String> = (0..10)
            .map(|i| format!("zeile {i}"))
            .chain(["x".repeat(500), String::new()])
            .collect();
        let t = tail_lines(&log);
        assert_eq!(t.len(), 5);
        assert_eq!(t[0], "zeile 6");
        assert_eq!(t[4].chars().count(), 200);
    }

    fn plain_request() -> ChatRequest {
        ChatRequest {
            messages: vec![ChatMessage::user("u")],
            temperature: 0.7,
            max_tokens: 5,
            json_schema: None,
            seed: None,
            prefill: None,
            stop: Vec::new(),
        }
    }

    #[tokio::test]
    async fn refused_connection_is_unreachable() {
        // A port that was free a moment ago: nothing listens.
        let port = free_port().unwrap();
        let http = local_http().unwrap();
        let e = http
            .post(format!("http://127.0.0.1:{port}/completion"))
            .send()
            .await
            .unwrap_err();
        assert_eq!(transport_kind(&e), TransportKind::Refused);
        assert_eq!(
            classify(None, None, Some(transport_kind(&e))),
            RuntimeFault::Unreachable
        );
    }

    #[tokio::test]
    async fn reset_connection_is_lost() {
        use tokio::io::AsyncReadExt;
        // Reads the request, then resets the connection (linger 0).
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let _ = sock.read(&mut buf).await;
                #[allow(deprecated)] // blocking is fine here: linger 0
                let _ = sock.set_linger(Some(Duration::ZERO));
                drop(sock);
            }
        });
        let http = local_http().unwrap();
        let e = http
            .post(format!("http://{addr}/completion"))
            .json(&completion_body("p", &plain_request()))
            .send()
            .await
            .unwrap_err();
        assert!(
            matches!(transport_kind(&e), TransportKind::Lost(_)),
            "{e:?}"
        );
    }

    /// A stand-in process under the monitor (`sleep`).
    #[cfg(unix)]
    fn supervised_sleep(timing: Timing) -> (Running, u32) {
        let mut cmd = tokio::process::Command::new("sleep");
        cmd.arg("30").kill_on_drop(true);
        let child = cmd.spawn().unwrap();
        let pid = child.id().unwrap();
        let log = Arc::new(Mutex::new(VecDeque::from(vec![
            "srv  load_model: geladen".to_string()
        ])));
        let started = Started {
            child,
            endpoint: Endpoint {
                base_url: format!("http://127.0.0.1:{}", free_port().unwrap()),
                api_key: "k".into(),
            },
            epoch: NEXT_EPOCH.fetch_add(1, AtomicOrdering::SeqCst),
            log,
        };
        let spec = ServerSpec {
            model: "/m/x.gguf".into(),
            parallel: 1,
            template: ChatTemplate::FromModel,
        };
        (supervise(started, spec, timing), pid)
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn monitor_reports_a_killed_server_as_crash() {
        let (running, pid) = supervised_sleep(REAL_TIMING);
        assert!(running.instance.alive());
        // Killed from outside (like the out-of-memory killer).
        // SAFETY: plain syscall on our own child process.
        unsafe {
            libc::kill(pid as libc::pid_t, libc::SIGKILL);
        }
        let mut health = running.instance.health.clone();
        let seen = tokio::time::timeout(Duration::from_secs(5), wait_fault(&mut health))
            .await
            .unwrap();
        let ServerHealth::Exited(info) = seen else {
            panic!("{seen:?}")
        };
        assert_eq!(info.reason, ExitReason::Natural);
        assert_eq!(info.signal, Some(9));
        assert_eq!(info.log_tail, ["srv  load_model: geladen"]);
        let fault = classify(Some(&info), None, None);
        assert!(fault.retriable());
        assert!(fault.to_string().contains("Signal 9"), "{fault}");
        assert!(!running.instance.alive());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn stop_waits_for_the_end_and_marks_it_intentional() {
        let (running, _) = supervised_sleep(REAL_TIMING);
        let instance = running.instance.clone();
        let started = Instant::now();
        stop(running, ExitReason::Stopped).await;
        assert!(started.elapsed() < STOP_WAIT);
        let ServerHealth::Exited(info) = instance.health() else {
            panic!("still running")
        };
        assert_eq!(info.reason, ExitReason::Stopped);
        assert_eq!(classify(Some(&info), None, None), RuntimeFault::Stopped);
        // Stopped for a restart: the requests on it may be repeated.
        let (running, _) = supervised_sleep(REAL_TIMING);
        let instance = running.instance.clone();
        stop(running, ExitReason::Restarted).await;
        let ServerHealth::Exited(info) = instance.health() else {
            panic!("still running")
        };
        assert!(classify(Some(&info), None, None).retriable());
    }

    #[cfg(unix)]
    const FAST: Timing = Timing {
        interval: Duration::from_millis(40),
        probe_timeout: Duration::from_millis(40),
        hang_after: Duration::from_millis(250),
        stall_after: Duration::from_millis(400),
        min_fails: 3,
    };

    fn at(base: Instant, secs: u64) -> Instant {
        base + Duration::from_secs(secs)
    }

    #[test]
    fn http_hang_needs_120_s_and_4_failed_probes() {
        let t0 = Instant::now();
        let mut h = HealthTracker::new(REAL_TIMING, t0);
        assert_eq!(h.health(at(t0, 30), true), Verdict::Healthy);
        // Silent from 30 s on: probes at 60, 90, 120, 149 s.
        assert_eq!(h.health(at(t0, 60), false), Verdict::Suspect);
        assert_eq!(h.health(at(t0, 90), false), Verdict::Suspect);
        assert_eq!(h.health(at(t0, 120), false), Verdict::Suspect);
        // 119 s silent, 4 failures: not yet.
        assert_eq!(h.health(at(t0, 149), false), Verdict::Suspect);
        assert_eq!(
            h.health(at(t0, 150), false),
            Verdict::Hung {
                silent_secs: 120,
                what: HangKind::Http
            }
        );
        // An answer resets everything.
        let mut h = HealthTracker::new(REAL_TIMING, t0);
        for s in [30, 60, 90] {
            assert_eq!(h.health(at(t0, s), false), Verdict::Suspect);
        }
        assert_eq!(h.health(at(t0, 120), true), Verdict::Healthy);
        for s in [150, 180] {
            assert_eq!(h.health(at(t0, s), false), Verdict::Suspect);
        }
        // 120 s silent, but only 3 failures in a row (one probe missed).
        assert_eq!(h.health(at(t0, 240), false), Verdict::Suspect);
        assert!(matches!(h.health(at(t0, 270), false), Verdict::Hung { .. }));
    }

    #[test]
    fn standby_gap_is_no_hang() {
        let t0 = Instant::now();
        let mut h = HealthTracker::new(REAL_TIMING, t0);
        assert_eq!(h.health(at(t0, 30), false), Verdict::Suspect);
        // The computer slept for an hour: the first probe after it fails.
        for s in [3630, 3660, 3690] {
            assert_eq!(h.health(at(t0, s), false), Verdict::Suspect);
        }
        assert_eq!(h.health(at(t0, 3700), true), Verdict::Healthy);
        // Busy across standby: no inference verdict either.
        let mut h = HealthTracker::new(REAL_TIMING, t0);
        h.slots(at(t0, 30), true, None);
        h.health(at(t0, 3630), true);
        assert_eq!(h.slots(at(t0, 3630), true, None), Verdict::Suspect);
    }

    fn slot(task: i64, decoded: i64) -> Vec<SlotProgress> {
        vec![SlotProgress {
            id: 0,
            id_task: task,
            is_processing: true,
            n_prompt_tokens_processed: 100,
            n_decoded: decoded,
        }]
    }

    #[test]
    fn inference_hang_only_while_busy() {
        let t0 = Instant::now();
        let mut h = HealthTracker::new(REAL_TIMING, t0);
        // Idle for an hour: never a verdict.
        for m in 1..60 {
            assert_eq!(h.slots(at(t0, m * 60), false, None), Verdict::Healthy);
        }
        // Busy from 3600 s on, progress until 3700 s.
        assert_eq!(
            h.slots(at(t0, 3600), true, Some(slot(1, 0))),
            Verdict::Healthy
        );
        assert_eq!(
            h.slots(at(t0, 3700), true, Some(slot(1, 50))),
            Verdict::Healthy
        );
        // Same counters: no progress, but < 10 min.
        assert_eq!(
            h.slots(at(t0, 4000), true, Some(slot(1, 50))),
            Verdict::Suspect
        );
        assert_eq!(
            h.slots(at(t0, 4299), true, Some(slot(1, 50))),
            Verdict::Suspect
        );
        assert_eq!(
            h.slots(at(t0, 4300), true, Some(slot(1, 50))),
            Verdict::Hung {
                silent_secs: 600,
                what: HangKind::Inference
            }
        );
        // A new task restarts the counters: that is progress.
        let mut h = HealthTracker::new(REAL_TIMING, t0);
        h.slots(at(t0, 0), true, Some(slot(1, 900)));
        assert_eq!(
            h.slots(at(t0, 590), true, Some(slot(2, 0))),
            Verdict::Healthy
        );
        assert_eq!(
            h.slots(at(t0, 1180), true, Some(slot(2, 0))),
            Verdict::Suspect
        );
        // /slots silent (a long batch) for 10 min while busy: hung.
        let mut h = HealthTracker::new(REAL_TIMING, t0);
        h.slots(at(t0, 0), true, Some(slot(1, 0)));
        assert_eq!(h.slots(at(t0, 300), true, None), Verdict::Suspect);
        assert!(matches!(
            h.slots(at(t0, 600), true, None),
            Verdict::Hung {
                what: HangKind::Inference,
                ..
            }
        ));
        // Idle in between resets the clock.
        let mut h = HealthTracker::new(REAL_TIMING, t0);
        h.slots(at(t0, 0), true, Some(slot(1, 0)));
        h.slots(at(t0, 500), false, None);
        assert_eq!(
            h.slots(at(t0, 900), true, Some(slot(1, 0))),
            Verdict::Healthy
        );
        assert_eq!(
            h.slots(at(t0, 1000), true, Some(slot(1, 0))),
            Verdict::Suspect
        );
    }

    #[test]
    fn slots_progress_is_parsed_without_texts() {
        // b11700 `server_slot::to_json(only_metrics = true)`.
        let v = json!([
            {"id": 0, "n_ctx": 6144, "speculative": false, "is_processing": true,
             "id_task": 17, "n_prompt_tokens": 900, "n_prompt_tokens_processed": 512,
             "n_prompt_tokens_cache": 0, "params": {},
             "next_token": [{"has_next_token": true, "has_new_line": false,
                             "n_remain": 100, "n_decoded": 33}]},
            {"id": 1, "n_ctx": 6144, "speculative": false, "is_processing": false}
        ]);
        let p = parse_slots(&v).unwrap();
        assert_eq!(
            p[0],
            SlotProgress {
                id: 0,
                id_task: 17,
                is_processing: true,
                n_prompt_tokens_processed: 512,
                n_decoded: 33
            }
        );
        assert_eq!(p[1].id_task, -1);
        assert!(!p[1].is_processing);
        assert!(parse_slots(&json!({"error": "x"})).is_none());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn monitor_kills_a_server_whose_health_does_not_answer() {
        // Nothing listens on the endpoint: every /health probe fails.
        let (running, _) = supervised_sleep(FAST);
        let mut health = running.instance.health.clone();
        let seen = tokio::time::timeout(Duration::from_secs(10), wait_fault(&mut health))
            .await
            .unwrap();
        let fault = fault_of(seen, &mut health, None).await;
        assert!(
            matches!(
                fault,
                RuntimeFault::Hung {
                    what: HangKind::Http,
                    ..
                }
            ),
            "{fault:?}"
        );
        let ServerHealth::Exited(info) = running.instance.health() else {
            panic!("not killed")
        };
        assert!(matches!(info.reason, ExitReason::Hung { .. }));
    }

    fn crash() -> AiError {
        AiError::Runtime(RuntimeFailure {
            fault: RuntimeFault::ConnectionLost("weg".into()),
            retried: false,
        })
    }

    /// `with_recovery` on plain epochs: `faults` says how many attempts on
    /// which epoch fail; counts attempts and restarts.
    struct Scripted {
        current: Mutex<u64>,
        gate: RecoveryGate,
        attempts: AtomicUsize,
        recovers: AtomicUsize,
        cancel: CancellationToken,
    }

    impl Scripted {
        fn new() -> Self {
            Self {
                current: Mutex::new(1),
                gate: tokio::sync::Mutex::new(None),
                attempts: AtomicUsize::new(0),
                recovers: AtomicUsize::new(0),
                cancel: CancellationToken::new(),
            }
        }

        /// One step; attempts on an epoch in `bad` fail.
        async fn step(&self, bad: &[u64]) -> Result<u64, AiError> {
            with_recovery(
                &self.current,
                &self.gate,
                |e: &u64| *e,
                &self.cancel,
                |epoch| async move {
                    self.attempts.fetch_add(1, AtomicOrdering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    if bad.contains(&epoch) {
                        Err(crash())
                    } else {
                        Ok(epoch)
                    }
                },
                |seen, _fault| async move {
                    self.recovers.fetch_add(1, AtomicOrdering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    Ok(seen + 1)
                },
            )
            .await
        }
    }

    #[tokio::test]
    async fn one_fault_one_restart_two_attempts() {
        let s = Scripted::new();
        assert_eq!(s.step(&[1]).await.unwrap(), 2);
        assert_eq!(s.attempts.load(AtomicOrdering::SeqCst), 2);
        assert_eq!(s.recovers.load(AtomicOrdering::SeqCst), 1);
    }

    #[tokio::test]
    async fn second_fault_in_the_same_step_is_final() {
        let s = Scripted::new();
        let e = s.step(&[1, 2]).await.unwrap_err();
        match &e {
            AiError::Runtime(f) => assert!(f.retried),
            other => panic!("{other:?}"),
        }
        assert!(e.ends_run());
        assert!(e.to_string().contains("ohne Erfolg"), "{e}");
        // Exactly one repetition, no loop.
        assert_eq!(s.attempts.load(AtomicOrdering::SeqCst), 2);
        assert_eq!(s.recovers.load(AtomicOrdering::SeqCst), 1);
    }

    #[tokio::test]
    async fn concurrent_steps_share_one_restart() {
        let s = Scripted::new();
        let rs = futures_util::future::join_all((0..3).map(|_| s.step(&[1]))).await;
        assert!(rs.iter().all(|r| r.as_ref().unwrap() == &2), "{rs:?}");
        assert_eq!(s.recovers.load(AtomicOrdering::SeqCst), 1);
        assert_eq!(s.attempts.load(AtomicOrdering::SeqCst), 6);
    }

    #[tokio::test]
    async fn restart_budget_is_per_step() {
        let s = Scripted::new();
        assert_eq!(s.step(&[1]).await.unwrap(), 2);
        // A later step: the new instance breaks, too – again one restart.
        assert_eq!(s.step(&[1, 2]).await.unwrap(), 3);
        assert_eq!(s.recovers.load(AtomicOrdering::SeqCst), 2);
    }

    #[tokio::test]
    async fn stopped_runtime_is_not_restarted_and_cancel_wins() {
        let s = Scripted::new();
        let r: Result<(), AiError> = with_recovery(
            &s.current,
            &s.gate,
            |e: &u64| *e,
            &s.cancel,
            |_| async {
                Err(AiError::Runtime(RuntimeFailure {
                    fault: RuntimeFault::Stopped,
                    retried: false,
                }))
            },
            |_, _| async { panic!("no restart") },
        )
        .await;
        assert!(matches!(r, Err(AiError::Runtime(f)) if !f.retried));
        // Cancelled while the restart runs.
        let s = Scripted::new();
        let c = s.cancel.clone();
        let r: Result<u64, AiError> = with_recovery(
            &s.current,
            &s.gate,
            |e: &u64| *e,
            &s.cancel,
            |_| async { Err(crash()) },
            |_, _| async move {
                c.cancel();
                std::future::pending::<Result<u64, AiError>>().await
            },
        )
        .await;
        assert!(matches!(r, Err(AiError::Cancelled)));
        // A fault after a cancel is reported as cancel.
        let s = Scripted::new();
        s.cancel.cancel();
        let r: Result<u64, AiError> = with_recovery(
            &s.current,
            &s.gate,
            |e: &u64| *e,
            &s.cancel,
            |_| async { Err(crash()) },
            |_, _| async { panic!("no restart") },
        )
        .await;
        assert!(matches!(r, Err(AiError::Cancelled)));
    }

    /// A llama-server stand-in that resets every connection.
    async fn resetting_server() -> std::net::SocketAddr {
        use tokio::io::AsyncReadExt;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let _ = sock.read(&mut buf).await;
                #[allow(deprecated)] // blocking is fine here: linger 0
                let _ = sock.set_linger(Some(Duration::ZERO));
                drop(sock);
            }
        });
        addr
    }

    fn endpoint(addr: std::net::SocketAddr) -> Endpoint {
        Endpoint {
            base_url: format!("http://{addr}"),
            api_key: "k".into(),
        }
    }

    #[tokio::test]
    async fn client_restarts_once_and_repeats_the_step() {
        let broken = resetting_server().await;
        let counts = Arc::new(Mutex::new(HashMap::new()));
        let good = fake_server(counts.clone()).await;
        let recovers = Arc::new(AtomicUsize::new(0));
        let n = recovers.clone();
        let recover: RecoverFn = Arc::new(move |seen, fault| {
            n.fetch_add(1, AtomicOrdering::SeqCst);
            assert!(
                matches!(fault, RuntimeFault::ConnectionLost(_)),
                "{fault:?}"
            );
            Box::pin(async move {
                let mut i = Instance::detached(endpoint(good));
                i.epoch = seen.epoch + 1;
                Ok(i)
            })
        });
        let client = LlamaClient::build(
            Instance::detached(endpoint(broken)),
            Some(recover),
            CancellationToken::new(),
        )
        .unwrap();
        let rs = client.chat_n(&plain_request(), 3).await.unwrap();
        assert_eq!(rs.len(), 3);
        assert_eq!(recovers.load(AtomicOrdering::SeqCst), 1);
        // The next step goes to the new instance directly.
        client.chat(&plain_request()).await.unwrap();
        assert_eq!(recovers.load(AtomicOrdering::SeqCst), 1);
        let c = counts.lock().unwrap().clone();
        assert_eq!(c.get("/completion"), Some(&2), "{c:?}");
    }

    #[tokio::test]
    async fn client_without_restart_reports_the_fault() {
        let broken = resetting_server().await;
        let client = LlamaClient::new(endpoint(broken), CancellationToken::new()).unwrap();
        let e = client.chat(&plain_request()).await.unwrap_err();
        assert!(
            matches!(&e, AiError::Runtime(f) if matches!(f.fault, RuntimeFault::ConnectionLost(_))),
            "{e:?}"
        );
        // Nothing listens: unreachable.
        let port = free_port().unwrap();
        let client = LlamaClient::new(
            Endpoint {
                base_url: format!("http://127.0.0.1:{port}"),
                api_key: "k".into(),
            },
            CancellationToken::new(),
        )
        .unwrap();
        let e = client.chat(&plain_request()).await.unwrap_err();
        assert!(
            matches!(&e, AiError::Runtime(f) if f.fault == RuntimeFault::Unreachable),
            "{e:?}"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn request_ends_when_the_monitored_server_dies() {
        // The server accepts but never answers; its process is killed.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let mut keep = Vec::new();
            while let Ok((sock, _)) = listener.accept().await {
                keep.push(sock);
            }
        });
        let (running, pid) = supervised_sleep(REAL_TIMING);
        let mut instance = running.instance.clone();
        instance.endpoint = endpoint(addr);
        let client = LlamaClient::build(instance.clone(), None, CancellationToken::new()).unwrap();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            // SAFETY: plain syscall on our own child process.
            unsafe {
                libc::kill(pid as libc::pid_t, libc::SIGKILL);
            }
        });
        let e = tokio::time::timeout(Duration::from_secs(5), client.chat(&plain_request()))
            .await
            .expect("the monitor ends the request")
            .unwrap_err();
        assert!(
            matches!(&e, AiError::Runtime(f) if matches!(f.fault, RuntimeFault::Crashed { signal: Some(9), .. })),
            "{e:?}"
        );
        // The busy counter is back at 0.
        assert_eq!(instance.busy.load(AtomicOrdering::SeqCst), 0);
        drop(running);
    }

    #[test]
    fn request_bodies() {
        let req = ChatRequest {
            messages: vec![ChatMessage::system("s"), ChatMessage::user("u")],
            temperature: 0.7,
            max_tokens: 100,
            json_schema: Some(json!({"type": "object"})),
            seed: Some(7),
            prefill: None,
            stop: Vec::new(),
        };
        let t = template_body(&req);
        assert_eq!(t["messages"][0]["role"], "system");
        assert_eq!(t["messages"][1]["content"], "u");
        let b = completion_body("<p>", &req);
        assert_eq!(b["prompt"], "<p>");
        assert_eq!(b["n_predict"], 100);
        assert_eq!(b["stream"], false);
        assert_eq!(b["seed"], 7);
        assert_eq!(b["json_schema"]["type"], "object");
        let plain = completion_body(
            "x",
            &ChatRequest {
                json_schema: None,
                seed: None,
                ..req.clone()
            },
        );
        assert!(plain.get("json_schema").is_none());
        assert!(plain.get("seed").is_none());
        // n answers in one request; prefill, stop and schema stay the same.
        let many = completion_body_n("<p>", &req, 3);
        assert_eq!(many["n"], 3);
        assert_eq!(many["json_schema"]["type"], "object");
        assert_eq!(many["n_predict"], 100);
        assert!(completion_body_n("<p>", &req, 1).get("n").is_none());
    }

    #[test]
    fn parse_answers() {
        assert_eq!(
            parse_template(r#"{"prompt":"<|im_start|>user"}"#).unwrap(),
            "<|im_start|>user"
        );
        assert!(parse_template("{}").is_err());
        let raw = r#"{"index":0,"content":"hallo","tokens_predicted":12,"stop":true,
            "stop_type":"eos","timings":{"predicted_per_second":21.5,"prompt_n":3,"prompt_ms":150.5}}"#;
        let r = parse_completion(raw).unwrap();
        assert_eq!(r.content, "hallo");
        assert_eq!(r.completion_tokens, Some(12));
        assert_eq!(r.tokens_per_second, Some(21.5));
        assert_eq!(r.prompt_tokens, Some(3));
        assert_eq!(r.prompt_ms, Some(150.5));
        assert_eq!(r.finish_reason.as_deref(), Some("stop"));
        let r = parse_completion(r#"{"content":"x","stop_type":"limit"}"#).unwrap();
        assert_eq!(r.finish_reason.as_deref(), Some("length"));
        assert_eq!(r.tokens_per_second, None);
        assert_eq!((r.prompt_tokens, r.prompt_ms), (None, None));
        assert_eq!(r.cached_tokens, None);
        assert!(parse_completion("kaputt").is_err());
        // n results: an array; a single result is an object.
        let arr = format!("[{raw},{raw},{raw}]");
        let rs = parse_completions(&arr, 3).unwrap();
        assert_eq!(rs.len(), 3);
        assert!(rs.iter().all(|r| r.content == "hallo"));
        assert_eq!(parse_completions(raw, 1).unwrap()[0].content, "hallo");
        assert!(parse_completions(&arr, 2).is_err(), "count must match");
        assert!(parse_completions(raw, 3).is_err());
        assert!(parse_completions("kaputt", 3).is_err());
    }

    #[test]
    fn parse_cached_prompt_tokens() {
        // Without the field (older servers, no timings): unknown.
        let r = parse_completion(r#"{"content":"x","stop_type":"eos","timings":{"prompt_n":3}}"#)
            .unwrap();
        assert_eq!(r.cached_tokens, None);
        assert_eq!(r.prompt_tokens, Some(3));
        // With the field (llama-server b11700: `timings.cache_n`).
        let raw = r#"{"content":"x","tokens_predicted":5,"stop_type":"limit",
            "timings":{"cache_n":812,"prompt_n":7,"prompt_ms":20.0,"predicted_per_second":9.0}}"#;
        let r = parse_completion(raw).unwrap();
        assert_eq!(r.cached_tokens, Some(812));
        assert_eq!(r.prompt_tokens, Some(7));
        assert_eq!(r.finish_reason.as_deref(), Some("length"));
        // Every answer of a request with `n` carries the shared prompt's value.
        let rs = parse_completions(&format!("[{raw},{raw}]"), 2).unwrap();
        assert!(rs.iter().all(|r| r.cached_tokens == Some(812)));
        // A cold cache reports 0, not "unknown".
        let r = parse_completion(r#"{"content":"x","timings":{"cache_n":0}}"#).unwrap();
        assert_eq!(r.cached_tokens, Some(0));
    }

    /// A server that keeps connections open (HTTP/1.1 keep-alive) and
    /// counts accepted connections.
    async fn keep_alive_server(accepts: Arc<AtomicUsize>) -> std::net::SocketAddr {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut sock, _)) = listener.accept().await {
                accepts.fetch_add(1, AtomicOrdering::SeqCst);
                tokio::spawn(async move {
                    let mut buf = Vec::new();
                    let mut chunk = [0u8; 1024];
                    loop {
                        let n = sock.read(&mut chunk).await.unwrap_or(0);
                        if n == 0 {
                            return;
                        }
                        buf.extend_from_slice(&chunk[..n]);
                        while let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            buf.drain(..end + 4);
                            let resp = "HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok";
                            if sock.write_all(resp.as_bytes()).await.is_err() {
                                return;
                            }
                        }
                    }
                });
            }
        });
        addr
    }

    #[tokio::test]
    async fn requests_to_the_runtime_never_reuse_idle_connections() {
        // llama-server (cpp-httplib) closes idle keep-alive connections
        // after about 5 s; a reused one then breaks mid-request.
        let accepts = Arc::new(AtomicUsize::new(0));
        let addr = keep_alive_server(accepts.clone()).await;
        let http = local_http().unwrap();
        for _ in 0..2 {
            let r = http.get(format!("http://{addr}/x")).send().await.unwrap();
            assert_eq!(r.text().await.unwrap(), "ok");
        }
        assert_eq!(accepts.load(AtomicOrdering::SeqCst), 2);
    }

    #[tokio::test]
    async fn reuse_check_while_busy_relies_on_the_process_state() {
        // Nothing listens: /health fails. While requests run, a short
        // /health timeout says nothing (the monitor judges the server).
        let port = free_port().unwrap();
        let instance = Instance::detached(Endpoint {
            base_url: format!("http://127.0.0.1:{port}"),
            api_key: "k".into(),
        });
        assert!(reuse_check(&instance).await.is_err());
        let _busy = BusyGuard::new(&instance.busy);
        assert_eq!(reuse_check(&instance).await, Ok(()));
    }

    #[tokio::test]
    async fn concurrent_steps_share_a_failed_restart() {
        let s = Scripted::new();
        let rs = futures_util::future::join_all((0..3).map(|_| {
            with_recovery(
                &s.current,
                &s.gate,
                |e: &u64| *e,
                &s.cancel,
                |_| async {
                    s.attempts.fetch_add(1, AtomicOrdering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    Err::<u64, _>(crash())
                },
                |_, _| async {
                    s.recovers.fetch_add(1, AtomicOrdering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    Err(AiError::Start("Modell fehlt".into()))
                },
            )
        }))
        .await;
        assert!(
            rs.iter()
                .all(|r| matches!(r, Err(AiError::Start(m)) if m == "Modell fehlt")),
            "{rs:?}"
        );
        // One restart attempt for all; the waiting steps take its result.
        assert_eq!(s.recovers.load(AtomicOrdering::SeqCst), 1);
        assert_eq!(s.attempts.load(AtomicOrdering::SeqCst), 3);
    }

    #[test]
    fn loading_is_awaited_while_the_server_answers() {
        let s = Duration::from_secs;
        assert!(!load_gives_up(s(30), s(30)));
        // Never any answer: broken.
        assert!(load_gives_up(s(120), s(120)));
        // Answers "loading" all the time: wait, up to the upper limit.
        assert!(!load_gives_up(s(300), s(1)));
        assert!(!load_gives_up(s(599), s(0)));
        assert!(load_gives_up(s(600), s(0)));
        // Answered once, then silent too long.
        assert!(load_gives_up(s(400), s(120)));
    }

    #[tokio::test]
    async fn server_log_lines_survive_invalid_utf8() {
        let bytes: &[u8] = b"a\n\xff\xfe b\r\nc";
        let mut lines = Vec::new();
        drain_lines(bytes, |l| lines.push(l)).await;
        assert_eq!(lines, vec!["a", "\u{FFFD}\u{FFFD} b", "c"]);
    }

    /// `recover` on the global server slot (the only unit test using it).
    #[cfg(unix)]
    #[tokio::test]
    async fn recover_keeps_a_healthy_runtime_and_never_restarts_a_stopped_one() {
        let counts = Arc::new(Mutex::new(HashMap::new()));
        let good = fake_server(counts.clone()).await;
        let (mut running, _) = supervised_sleep(REAL_TIMING);
        running.instance.endpoint = endpoint(good);
        let spec = running.spec.clone();
        let seen = running.instance.clone();
        *SERVER.lock().await = Some(running);
        let cancel = CancellationToken::new();
        let fault = RuntimeFault::ConnectionLost("IncompleteMessage".into());
        // A broken connection to a running, answering server: kept.
        let mut notes = Vec::new();
        let i = recover(&spec, &seen, &fault, &cancel, |m| notes.push(m))
            .await
            .unwrap();
        assert_eq!(i.epoch, seen.epoch);
        assert!(i.alive() && seen.alive());
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(counts.lock().unwrap().get("/health"), Some(&1));
        // Stopped by the app (model deleted) while the step waited: no
        // restart, whatever the fault said.
        shutdown().await;
        let e = recover(&spec, &seen, &fault, &cancel, |m| notes.push(m))
            .await
            .unwrap_err();
        assert!(
            matches!(&e, AiError::Runtime(f) if f.fault == RuntimeFault::Stopped),
            "{e:?}"
        );
        assert!(notes.is_empty(), "{notes:?}");
        assert!(SERVER.lock().await.is_none());
    }
}
