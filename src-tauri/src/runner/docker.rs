//! Thin layer over the Docker Engine API (bollard): engine discovery,
//! image pulls/loads and a hardened, short-lived sandbox container.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use bollard::container::LogOutput;
use bollard::exec::StartExecResults;
use bollard::models::{ContainerCreateBody, ExecConfig, HostConfig, ResourcesUlimits};
use bollard::query_parameters::{
    CreateContainerOptionsBuilder, CreateImageOptionsBuilder, ImportImageOptionsBuilder,
    ListContainersOptionsBuilder, RemoveContainerOptionsBuilder, TagImageOptionsBuilder,
};
use bollard::Docker;
use bytes::Bytes;
use futures_util::StreamExt;
use serde::Serialize;

use super::compare::{CappedBuffer, OUTPUT_LIMIT};
use super::RunnerError;
use crate::engine;

/// User the code runs as inside the container (non-root).
pub const SANDBOX_USER: &str = "1000:1000";
pub const WORK_DIR: &str = "/work";
/// File that receives the stdin of the current test case.
pub const STDIN_FILE: &str = "/tmp/.stdin";
pub const MEMORY_BYTES: i64 = 512 * 1024 * 1024;
pub const NANO_CPUS: i64 = 1_000_000_000;
pub const PIDS_LIMIT: i64 = 64;
/// Maximum size of a single file written by the program (RLIMIT_FSIZE).
pub const FSIZE_LIMIT: i64 = 16 * 1024 * 1024;
pub const LABEL: &str = "de.code-pruefer.sandbox";
/// Label with the app instance that created the sandbox ([`instance_id`]).
pub const INSTANCE_LABEL: &str = "de.code-pruefer.instance";
/// Sandboxes of other app instances count as orphaned only after this age
/// (longer than any run: 50 tests × 8 s plus compiling), so a second app
/// instance never removes the container of a running check.
pub const ORPHAN_AGE: Duration = Duration::from_secs(15 * 60);
const ENV: &[&str] = &["LANG=C.UTF-8", "LC_ALL=C.UTF-8", "HOME=/tmp"];
/// Raw bytes per `write_file` exec; base64 inflates by 4/3 and must stay
/// below the kernel's 128 KiB limit for a single argument.
const WRITE_CHUNK: usize = 48 * 1024;
/// Raw bytes of small files written together in one `exec` (base64 about
/// 256 KB of arguments, well below the usual 2 MB limit).
const WRITE_BATCH: usize = 192 * 1024;

/// `CONTAINER_HOST` (Podman's variable) or else `DOCKER_HOST`, if set. It
/// stays supported in release builds because some Podman setups need it; it
/// is only used if Podman answers there (see [`try_host`]).
pub fn docker_host() -> Option<String> {
    ["CONTAINER_HOST", "DOCKER_HOST"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|h| !h.trim().is_empty())
}

/// German warning for a `DOCKER_HOST` that talks plain HTTP over the
/// network (`tcp://`, `http://`; the app has no TLS support). Pure,
/// unit-tested.
pub fn insecure_host_warning(host: Option<&str>) -> Option<String> {
    let host = host?.trim();
    let lower = host.to_ascii_lowercase();
    (lower.starts_with("tcp://") || lower.starts_with("http://")).then(|| {
        format!(
            "Achtung: CONTAINER_HOST/DOCKER_HOST={host} verbindet unverschlüsselt und ohne Anmeldung über das \
             Netzwerk. Wer diesen Port erreicht, kann Container starten und den Rechner \
             übernehmen. Bitte nur auf dem eigenen Rechner verwenden oder auf den Socket bzw. \
             die Named Pipe der Engine umstellen."
        )
    })
}

/// Engine endpoints to try, in order. `CONTAINER_HOST`/`DOCKER_HOST` (if
/// set) wins exclusively; otherwise Podman's own endpoints come first. Every
/// endpoint must turn out to be Podman ([`try_host`]).
pub fn candidate_hosts() -> Vec<String> {
    if let Some(h) = docker_host() {
        return vec![h];
    }
    // Podman's pipe (Windows) or machine socket (macOS) as reported by
    // `podman machine inspect`.
    let mut hosts: Vec<String> = engine::discovered_podman_host().into_iter().collect();
    #[cfg(unix)]
    {
        let mut paths = vec!["/var/run/docker.sock".to_string()];
        if let Some(home) = std::env::var_os("HOME") {
            let home = home.to_string_lossy();
            paths.push(format!("{home}/.docker/run/docker.sock")); // Docker Desktop (macOS)
            paths.push(format!("{home}/.docker/desktop/docker.sock")); // Docker Desktop (Linux)
            paths.push(format!(
                "{home}/.local/share/containers/podman/machine/podman.sock"
            )); // Podman machine (macOS)
        }
        if let Ok(xdg) = std::env::var("XDG_RUNTIME_DIR") {
            paths.push(format!("{xdg}/podman/podman.sock"));
        }
        paths.push("/run/podman/podman.sock".to_string());
        hosts.extend(
            paths
                .into_iter()
                .filter(|p| std::path::Path::new(p).exists())
                .map(|p| format!("unix://{p}")),
        );
    }
    #[cfg(windows)]
    {
        hosts.push("npipe:////./pipe/docker_engine".to_string());
        hosts.push("npipe:////./pipe/podman-machine-default".to_string());
    }
    engine::prefer_podman(hosts)
}

/// How often and how patiently [`connect`] pings the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Rounds over all candidate hosts.
    pub attempts: u32,
    /// Timeout of one ping. Docker Desktop under memory pressure or waking
    /// up from "Resource Saver" can take several seconds to answer.
    pub ping_timeout: Duration,
    /// Pause after the first failed round; doubled after each further one.
    pub backoff: Duration,
}

/// Runs and test generation: 3 rounds, 10 s per ping, 1 s and 2 s pause.
pub const CONNECT_POLICY: RetryPolicy = RetryPolicy {
    attempts: 3,
    ping_timeout: Duration::from_secs(10),
    backoff: Duration::from_secs(1),
};

/// Status checks and polling while the engine starts: one round.
pub const QUICK_POLICY: RetryPolicy = RetryPolicy {
    attempts: 1,
    ping_timeout: Duration::from_secs(10),
    backoff: Duration::ZERO,
};

/// Why a single connection attempt failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttemptError {
    /// The endpoint exists but did not answer within the ping timeout.
    Timeout(Duration),
    /// No connection or an error answer; German text from
    /// [`describe_error`] („Endpunkt nicht vorhanden …“, „HTTP 500: …“).
    Unreachable(String),
}

impl std::fmt::Display for AttemptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Timeout(t) => write!(
                f,
                "Zeitüberschreitung (keine Antwort innerhalb von {} s)",
                t.as_secs()
            ),
            Self::Unreachable(why) => f.write_str(why),
        }
    }
}

/// Longest engine message kept in an error text (HTTP error bodies).
const MESSAGE_LIMIT: usize = 300;

fn shorten(text: &str) -> String {
    let text = text.trim();
    if text.chars().count() > MESSAGE_LIMIT {
        let cut: String = text.chars().take(MESSAGE_LIMIT).collect();
        format!("{cut} …")
    } else {
        text.to_string()
    }
}

/// German description of a bollard error with the underlying cause, so a
/// report from a user's machine says what actually failed: the HTTP status
/// and body of an error answer („HTTP 500: …“), a missing pipe or socket,
/// denied access, a refused connection, a timeout. Other errors keep their
/// text plus the chain of causes. Pure, unit-tested.
pub fn describe_error(e: &bollard::errors::Error) -> String {
    use bollard::errors::Error as E;
    match e {
        E::DockerResponseServerError {
            status_code,
            message,
        } => {
            let message = shorten(message);
            if message.is_empty() {
                format!("HTTP {status_code} (ohne Text)")
            } else {
                format!("HTTP {status_code}: {message}")
            }
        }
        E::RequestTimeoutError => "Zeitüberschreitung der Anfrage".to_string(),
        // Unix: bollard checks the socket file before connecting.
        E::SocketNotFoundError(path) => {
            format!("Endpunkt nicht vorhanden – die Engine läuft nicht (Socket {path} fehlt)")
        }
        _ => {
            let chain = error_chain(e);
            match io_error_kind(e) {
                Some(std::io::ErrorKind::NotFound) => {
                    format!("Endpunkt nicht vorhanden – die Engine läuft nicht ({chain})")
                }
                Some(std::io::ErrorKind::PermissionDenied) => format!(
                    "Zugriff verweigert – gehört der Endpunkt einem anderen Benutzer oder \
                     einer anderen Engine? Podman bitte unter dem eigenen Benutzerkonto \
                     einrichten ({chain})"
                ),
                Some(std::io::ErrorKind::ConnectionRefused) => {
                    format!("Verbindung abgelehnt ({chain})")
                }
                Some(std::io::ErrorKind::TimedOut) => format!("Zeitüberschreitung ({chain})"),
                _ => chain,
            }
        }
    }
}

/// The error's text followed by its causes (`a: b: c`), without repeats
/// (transparent wrappers print the same text as their source).
pub fn error_chain(e: &(dyn std::error::Error + 'static)) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut current: Option<&(dyn std::error::Error + 'static)> = Some(e);
    while let Some(err) = current {
        let text = err.to_string();
        let text = text.trim();
        if !text.is_empty() && !parts.iter().any(|p| p.contains(text)) {
            parts.push(text.to_string());
        }
        current = err.source();
    }
    shorten(&parts.join(": "))
}

/// Kind of the first `std::io::Error` in the error or its causes.
fn io_error_kind(e: &bollard::errors::Error) -> Option<std::io::ErrorKind> {
    if let bollard::errors::Error::IOError { err } = e {
        return Some(err.kind());
    }
    let mut current: Option<&(dyn std::error::Error + 'static)> = Some(e);
    while let Some(err) = current {
        if let Some(io) = err.downcast_ref::<std::io::Error>() {
            return Some(io.kind());
        }
        current = err.source();
    }
    None
}

/// German reason for [`RunnerError::NoEngine`]: the last failure of every
/// endpoint that was tried, in order („<host>: <grund>; …“), so a report
/// shows what each candidate answered. Pure, unit-tested.
pub fn failure_reason(errors: &[(String, AttemptError)]) -> String {
    let mut last: Vec<(&str, &AttemptError)> = Vec::new();
    for (host, e) in errors {
        match last.iter_mut().find(|(h, _)| *h == host.as_str()) {
            Some(entry) => entry.1 = e,
            None => last.push((host.as_str(), e)),
        }
    }
    if last.is_empty() {
        return "kein Endpunkt gefunden".to_string();
    }
    last.iter()
        .map(|(host, e)| format!("{host}: {e}"))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Tries every host per round and pauses with exponential backoff between
/// rounds; returns the first success or the German reason of the failure.
/// Generic over the attempt, so the retry logic is unit-tested.
pub async fn connect_with<T, F, Fut>(
    hosts: &[String],
    policy: RetryPolicy,
    mut attempt: F,
) -> Result<T, String>
where
    F: FnMut(String, Duration) -> Fut,
    Fut: std::future::Future<Output = Result<T, AttemptError>>,
{
    let mut errors: Vec<(String, AttemptError)> = Vec::new();
    let mut pause = policy.backoff;
    for round in 0..policy.attempts.max(1) {
        if round > 0 {
            tokio::time::sleep(pause).await;
            pause = pause.saturating_mul(2);
        }
        for host in hosts {
            match attempt(host.clone(), policy.ping_timeout).await {
                Ok(v) => return Ok(v),
                Err(e) => errors.push((host.clone(), e)),
            }
        }
    }
    Err(failure_reason(&errors))
}

/// Whether `/version` comes from Podman: its first component is „Podman
/// Engine“ (Docker Desktop and Docker Engine name theirs „Engine“). Pure,
/// unit-tested.
pub fn is_podman(v: &bollard::models::SystemVersion) -> bool {
    let named_podman = |n: &str| n.to_ascii_lowercase().contains("podman");
    v.components
        .as_ref()
        .is_some_and(|c| c.iter().any(|c| named_podman(&c.name)))
        || v.platform.as_ref().is_some_and(|p| named_podman(&p.name))
}

/// Product name for messages („Docker Desktop 4.40.0 (Engine 28.1)“).
pub fn product_name(v: &bollard::models::SystemVersion) -> String {
    let platform = v
        .platform
        .as_ref()
        .map(|p| p.name.trim())
        .filter(|n| !n.is_empty());
    let version = v.version.as_deref().unwrap_or("unbekannt");
    match platform {
        Some(p) => format!("{p} (Engine {version})"),
        None => format!("Engine {version}"),
    }
}

/// German reason for an engine that answers but is not Podman.
pub fn not_podman(v: &bollard::models::SystemVersion) -> String {
    format!(
        "antwortet, ist aber nicht Podman ({}) – der Code-Prüfer nutzt ab 1.2.0 nur Podman",
        product_name(v)
    )
}

/// One connection attempt: client for `host`, a ping within `timeout` and
/// the product check (`/version` must say Podman: the generic endpoints
/// `docker.sock` and the `docker_engine` pipe may belong to Docker Desktop).
async fn try_host(host: String, timeout: Duration) -> Result<Docker, AttemptError> {
    let docker = Docker::connect_with_host(&host)
        .map_err(|e| AttemptError::Unreachable(describe_error(&e)))?;
    match tokio::time::timeout(timeout, docker.ping()).await {
        Ok(Ok(_)) => {}
        Ok(Err(e)) => return Err(AttemptError::Unreachable(describe_error(&e))),
        Err(_) => return Err(AttemptError::Timeout(timeout)),
    }
    match tokio::time::timeout(timeout, docker.version()).await {
        Ok(Ok(v)) if is_podman(&v) => Ok(docker),
        Ok(Ok(v)) => Err(AttemptError::Unreachable(not_podman(&v))),
        Ok(Err(e)) => Err(AttemptError::Unreachable(describe_error(&e))),
        Err(_) => Err(AttemptError::Timeout(timeout)),
    }
}

/// Connects to the first engine that answers a ping, with retries
/// ([`CONNECT_POLICY`]).
pub async fn connect() -> Result<Docker, RunnerError> {
    connect_policy(CONNECT_POLICY).await
}

/// Like [`connect`], one round only ([`QUICK_POLICY`]): status checks.
pub async fn connect_quick() -> Result<Docker, RunnerError> {
    connect_policy(QUICK_POLICY).await
}

pub async fn connect_policy(policy: RetryPolicy) -> Result<Docker, RunnerError> {
    engine::ensure_podman_pipe().await;
    let hosts = candidate_hosts();
    connect_with(&hosts, policy, try_host)
        .await
        .map_err(RunnerError::NoEngine)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PullProgress {
    pub image: String,
    pub status: String,
    /// 0–100 if known.
    pub percent: Option<u8>,
}

/// ID and registry digests of an image in the store. The ID is the config
/// digest (classic Docker store, Podman) or the manifest digest (Docker
/// with the containerd image store).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImageIdentity {
    pub id: String,
    /// `<repo>@sha256:…` references the image was pulled by.
    pub repo_digests: Vec<String>,
}

/// Identity of `image`, `None` if it is not in the local image store.
pub async fn inspect_identity(
    docker: &Docker,
    image: &str,
) -> Result<Option<ImageIdentity>, RunnerError> {
    match docker.inspect_image(image).await {
        Ok(info) => Ok(Some(ImageIdentity {
            id: info.id.unwrap_or_default(),
            repo_digests: info.repo_digests.unwrap_or_default(),
        })),
        Err(bollard::errors::Error::DockerResponseServerError {
            status_code: 404, ..
        }) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Whether `image` is available in the local image store.
pub async fn image_exists(docker: &Docker, image: &str) -> Result<bool, RunnerError> {
    Ok(inspect_identity(docker, image).await?.is_some())
}

/// Removes the reference `image` (the image itself goes once no other
/// reference is left); errors are ignored (best effort).
pub async fn remove_image(docker: &Docker, image: &str) {
    let _ = docker
        .remove_image(
            image,
            None::<bollard::query_parameters::RemoveImageOptions>,
            None,
        )
        .await;
}

/// SHA-256 of a file as lowercase hex (read on a blocking thread).
pub async fn sha256_file(path: &Path) -> std::io::Result<String> {
    use sha2::{Digest, Sha256};
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let mut file = std::io::BufReader::new(std::fs::File::open(path)?);
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 1024 * 1024];
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        Ok(hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect())
    })
    .await
    .map_err(std::io::Error::other)?
}

/// Pulls `image` from its registry, reporting progress.
pub async fn pull_image(
    docker: &Docker,
    image: &str,
    mut on_progress: impl FnMut(PullProgress),
) -> Result<(), RunnerError> {
    let opts = CreateImageOptionsBuilder::default()
        .from_image(image)
        .build();
    let mut stream = docker.create_image(Some(opts), None, None);
    let mut layers: HashMap<String, (i64, i64)> = HashMap::new();
    while let Some(item) = stream.next().await {
        let info = item.map_err(|e| RunnerError::ImagePull(image.to_string(), e.to_string()))?;
        if let Some(err) = info.error_detail.and_then(|d| d.message) {
            return Err(RunnerError::ImagePull(image.to_string(), err));
        }
        if let (Some(id), Some(detail)) = (info.id, info.progress_detail) {
            if let (Some(cur), Some(total)) = (detail.current, detail.total) {
                layers.insert(id, (cur, total));
            }
        }
        let (cur, total) = layers
            .values()
            .fold((0i64, 0i64), |(c, t), (lc, lt)| (c + lc, t + lt));
        let percent = (total > 0).then(|| ((cur * 100) / total).clamp(0, 100) as u8);
        on_progress(PullProgress {
            image: image.to_string(),
            status: info.status.unwrap_or_default(),
            percent,
        });
    }
    Ok(())
}

/// Architecture of the engine (its Linux VM on Windows/macOS) as reported
/// by `/version`, e.g. `amd64` or `arm64`.
pub async fn engine_arch(docker: &Docker) -> Option<String> {
    docker
        .version()
        .await
        .ok()
        .and_then(|v| v.arch)
        .filter(|a| !a.is_empty())
}

/// Counts the compressed bytes read from the archive (for progress).
struct CountingReader<R> {
    inner: R,
    count: Arc<AtomicU64>,
}

impl<R: Read> Read for CountingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.count.fetch_add(n as u64, Ordering::Relaxed);
        Ok(n)
    }
}

/// Image name or ID from a `/images/load` status line
/// (`Loaded image: <ref>` / `Loaded image ID: sha256:…`; Podman may list
/// several names separated by commas).
pub fn parse_loaded(line: &str) -> Vec<String> {
    let line = line.trim();
    let rest = line
        .strip_prefix("Loaded image ID:")
        .or_else(|| line.strip_prefix("Loaded image:"))
        .or_else(|| line.strip_prefix("Loaded image(s):"));
    rest.map(|r| {
        r.split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    })
    .unwrap_or_default()
}

/// Loads a gzip-compressed `docker save` archive into the engine's image
/// store (`POST /images/load`, also offered by Podman's compat API). The
/// archive is decompressed here and streamed as plain tar, so it works the
/// same for Docker and Podman. Returns the names/IDs the engine reported.
pub async fn load_image_archive(
    docker: &Docker,
    archive: &Path,
    image: &str,
    mut on_progress: impl FnMut(Option<u8>),
) -> Result<Vec<String>, RunnerError> {
    let shown = archive.display().to_string();
    let err = |detail: String| RunnerError::ImageLoad(shown.clone(), detail);
    let file = std::fs::File::open(archive).map_err(|e| err(e.to_string()))?;
    let total = file.metadata().map(|m| m.len()).unwrap_or(0);
    let read = Arc::new(AtomicU64::new(0));

    let (tx, rx) = tokio::sync::mpsc::channel::<std::io::Result<Bytes>>(4);
    let counter = read.clone();
    let reader = tokio::task::spawn_blocking(move || {
        let mut gz = flate2::read::GzDecoder::new(CountingReader {
            inner: std::io::BufReader::new(file),
            count: counter,
        });
        let mut buf = vec![0u8; 1024 * 1024];
        loop {
            let item = match gz.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => Ok(Bytes::copy_from_slice(&buf[..n])),
                Err(e) => Err(e),
            };
            let failed = item.is_err();
            if tx.blocking_send(item).is_err() || failed {
                break;
            }
        }
    });
    let body = futures_util::stream::unfold(rx, |mut rx| async move {
        rx.recv().await.map(|item| (item, rx))
    });
    let opts = ImportImageOptionsBuilder::default().quiet(true).build();
    let mut stream = docker.import_image_stream(opts, body, None);

    let mut loaded = Vec::new();
    let mut ticker = tokio::time::interval(Duration::from_millis(500));
    let result = loop {
        tokio::select! {
            item = stream.next() => match item {
                None => break Ok(()),
                Some(Err(e)) => break Err(err(e.to_string())),
                Some(Ok(info)) => {
                    if let Some(msg) = info.error_detail.and_then(|d| d.message) {
                        break Err(err(msg));
                    }
                    for text in [info.stream, info.status].into_iter().flatten() {
                        loaded.extend(parse_loaded(&text));
                    }
                }
            },
            _ = ticker.tick() => {
                let done = read.load(Ordering::Relaxed);
                on_progress((total > 0).then(|| ((done * 100) / total).min(100) as u8));
            }
        }
    };
    drop(stream);
    let _ = reader.await;
    result?;
    on_progress(Some(100));
    if loaded.is_empty() && !image_exists(docker, image).await? {
        return Err(err("Die Engine hat kein geladenes Image gemeldet.".into()));
    }
    Ok(loaded)
}

/// Splits `registry/repo:tag` into repository and tag (default `latest`).
pub fn split_ref(image: &str) -> (&str, &str) {
    match image.rfind(':') {
        Some(i) if !image[i + 1..].contains('/') => (&image[..i], &image[i + 1..]),
        _ => (image, "latest"),
    }
}

/// Tags `source` (name or ID) as `target`.
pub async fn tag_image(docker: &Docker, source: &str, target: &str) -> Result<(), RunnerError> {
    let (repo, tag) = split_ref(target);
    let opts = TagImageOptionsBuilder::default()
        .repo(repo)
        .tag(tag)
        .build();
    docker.tag_image(source, Some(opts)).await?;
    Ok(())
}

/// ID of this app process, stored in [`INSTANCE_LABEL`].
pub fn instance_id() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        format!("{}-{nanos}", std::process::id())
    })
}

/// Names of the sandboxes this process is using right now.
/// At most this many sandbox containers run at the same time, over all
/// paths (Prüfen, variation test, test generation, probe). The AI pipeline
/// keeps one container per candidate solution, so it needs as many permits
/// as solutions (at most [`crate::ai::llama::MAX_PARALLEL_REQUESTS`]).
pub const MAX_SANDBOXES: usize = 3;

/// Permits for running sandbox containers ([`MAX_SANDBOXES`]).
pub fn sandbox_slots() -> &'static Arc<tokio::sync::Semaphore> {
    static SLOTS: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    SLOTS.get_or_init(|| Arc::new(tokio::sync::Semaphore::new(MAX_SANDBOXES)))
}

/// Flows that keep several containers at once (test generation, variation
/// test) take this lock for their whole run, so two such flows never wait
/// for each other's permits (no deadlock): every other holder of a permit
/// keeps only one container and never waits while holding it.
pub fn multi_sandbox_lock() -> &'static Arc<tokio::sync::Mutex<()>> {
    static LOCK: OnceLock<Arc<tokio::sync::Mutex<()>>> = OnceLock::new();
    LOCK.get_or_init(|| Arc::new(tokio::sync::Mutex::new(())))
}

/// The engine cannot apply the sandbox's resource limits: the cgroup
/// controllers (memory, pids, cpu) are not available to it, e.g. crun's
/// „open `memory.max` for writing“ in a rootless WSL machine created by
/// Podman <= 6.1 on WSL >= 2.9 (Podman #29966, #29749). Restarting the
/// engine does not help, so this is not an engine error to recover from.
/// Pure, unit-tested.
pub fn is_limits_error(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    ["memory.max", "pids.max", "cpu.max", "memory.swap.max"]
        .iter()
        .any(|f| t.contains(f))
        || (t.contains("controller") && t.contains("not available"))
        || t.contains("cgroup controller")
}

/// German message for [`is_limits_error`]; `detail` is the engine's text,
/// `diagnosis` optional output of `podman info`.
pub fn limits_message(detail: &str, diagnosis: Option<&str>) -> String {
    let diag = diagnosis
        .map(|d| format!(" Podman meldet: {d}."))
        .unwrap_or_default();
    format!(
        "Podman kann für die Prüf-Container keine Speicher-, Prozess- und CPU-Grenzen setzen \
         (in der Podman-Umgebung fehlen die cgroup-Controller). Ohne diese Grenzen startet der \
         Code-Prüfer keine Programme. Bitte unter Einstellungen → Container-Engine „Podman-\
         Umgebung reparieren“ klicken (die Podman-Maschine wird dabei neu angelegt).{diag} \
         (Technisch: {})",
        shorten(detail)
    )
}

/// Converts an engine error of container creation/start: limit errors
/// become [`RunnerError::Limits`], everything else stays an engine error.
async fn sandbox_error(e: bollard::errors::Error) -> RunnerError {
    let text = describe_error(&e);
    if is_limits_error(&text) {
        let diagnosis = engine::podman_info_summary().await;
        RunnerError::Limits(limits_message(&text, diagnosis.as_deref()))
    } else {
        e.into()
    }
}

fn active() -> std::sync::MutexGuard<'static, HashSet<String>> {
    static ACTIVE: OnceLock<std::sync::Mutex<HashSet<String>>> = OnceLock::new();
    ACTIVE
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Whether a sandbox container is left over: not in use by this process
/// and either created by this process (its removal failed) or older than
/// `min_age` (another or a crashed instance). Pure, unit-tested.
pub fn is_orphan(instance: Option<&str>, in_use: bool, age: Duration, min_age: Duration) -> bool {
    !in_use && (instance == Some(instance_id()) || age >= min_age)
}

/// Force-removes the sandbox containers (label [`LABEL`]) for which `pred`
/// (instance label, in use by this process, age) holds; returns how many.
async fn remove_sandboxes(
    docker: &Docker,
    pred: impl Fn(Option<&str>, bool, Duration) -> bool,
) -> Result<usize, RunnerError> {
    let filters = HashMap::from([("label", vec![LABEL])]);
    let opts = ListContainersOptionsBuilder::default()
        .all(true)
        .filters(&filters)
        .build();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default();
    let mut removed = 0;
    for c in docker.list_containers(Some(opts)).await? {
        let Some(id) = c.id else { continue };
        let in_use = {
            let active = active();
            c.names
                .iter()
                .flatten()
                .any(|n| active.contains(n.trim_start_matches('/')))
        };
        let age = Duration::from_secs(now.saturating_sub(c.created.unwrap_or(now)).max(0) as u64);
        let instance = c.labels.as_ref().and_then(|l| l.get(INSTANCE_LABEL));
        if pred(instance.map(String::as_str), in_use, age) {
            let opts = RemoveContainerOptionsBuilder::default().force(true).build();
            if docker.remove_container(&id, Some(opts)).await.is_ok() {
                removed += 1;
            }
        }
    }
    Ok(removed)
}

/// Removes left-over sandboxes (see [`is_orphan`]), e.g. after a crash.
/// Called when the engine is up and before every run.
pub async fn remove_orphans(docker: &Docker, min_age: Duration) -> Result<usize, RunnerError> {
    remove_sandboxes(docker, |instance, in_use, age| {
        is_orphan(instance, in_use, age, min_age)
    })
    .await
}

/// Removes every sandbox of this process (app exit).
pub async fn remove_own_sandboxes(docker: &Docker) -> Result<usize, RunnerError> {
    remove_sandboxes(docker, |instance, _, _| instance == Some(instance_id())).await
}

/// Hardened container definition. The container itself only idles
/// (`sleep infinity`); all work happens via `exec`.
pub fn sandbox_config(image: &str) -> ContainerCreateBody {
    let tmpfs = HashMap::from([
        (
            WORK_DIR.to_string(),
            "rw,nosuid,nodev,size=64m,mode=1777".to_string(),
        ),
        (
            "/tmp".to_string(),
            "rw,nosuid,nodev,size=64m,mode=1777".to_string(),
        ),
    ]);
    let ulimit = |name: &str, v: i64| ResourcesUlimits {
        name: Some(name.to_string()),
        soft: Some(v),
        hard: Some(v),
    };
    ContainerCreateBody {
        image: Some(image.to_string()),
        cmd: Some(vec!["sleep".into(), "infinity".into()]),
        // `sleep` as PID 1 ignores SIGTERM: Podman's forced removal would
        // wait its 10 s stop timeout before SIGKILL (measured: 10.3 s per
        // container instead of 0.2 s), with a sandbox slot held meanwhile.
        stop_signal: Some("SIGKILL".to_string()),
        user: Some(SANDBOX_USER.to_string()),
        working_dir: Some(WORK_DIR.to_string()),
        env: Some(ENV.iter().map(|s| s.to_string()).collect()),
        network_disabled: Some(true),
        labels: Some(HashMap::from([
            (LABEL.to_string(), "1".to_string()),
            (INSTANCE_LABEL.to_string(), instance_id().to_string()),
        ])),
        host_config: Some(HostConfig {
            network_mode: Some("none".to_string()),
            memory: Some(MEMORY_BYTES),
            memory_swap: Some(MEMORY_BYTES),
            nano_cpus: Some(NANO_CPUS),
            pids_limit: Some(PIDS_LIMIT),
            readonly_rootfs: Some(true),
            tmpfs: Some(tmpfs),
            cap_drop: Some(vec!["ALL".to_string()]),
            security_opt: Some(vec!["no-new-privileges".to_string()]),
            ulimits: Some(vec![ulimit("fsize", FSIZE_LIMIT), ulimit("nofile", 256)]),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[derive(Debug, Clone, Default)]
pub struct ExecOutput {
    pub stdout: String,
    pub stderr: String,
    pub stdout_truncated: bool,
    pub stderr_truncated: bool,
    /// `None` if the process was killed after a timeout (also when it
    /// closed its output but kept running).
    pub exit_code: Option<i64>,
    pub timed_out: bool,
    pub duration_ms: u64,
}

/// A running sandbox container. Call [`Sandbox::remove`] when done.
pub struct Sandbox {
    docker: Docker,
    id: String,
    name: String,
    /// One of [`MAX_SANDBOXES`]; released when the sandbox is dropped.
    _slot: tokio::sync::OwnedSemaphorePermit,
}

impl Sandbox {
    pub async fn create(docker: &Docker, image: &str) -> Result<Self, RunnerError> {
        let slot = sandbox_slots()
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| RunnerError::Other("Prüf-Container nicht verfügbar.".into()))?;
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        // The counter keeps names unique when sessions start concurrently.
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let name = format!("code-pruefer-{}-{nanos}-{seq}", std::process::id());
        // Registered before creation, so a concurrent orphan cleanup never
        // takes it for a left-over.
        active().insert(name.clone());
        let opts = CreateContainerOptionsBuilder::default().name(&name).build();
        let id = match docker
            .create_container(Some(opts), sandbox_config(image))
            .await
        {
            Ok(created) => created.id,
            Err(e) => {
                active().remove(&name);
                return Err(sandbox_error(e).await);
            }
        };
        let sandbox = Sandbox {
            docker: docker.clone(),
            id,
            name,
            _slot: slot,
        };
        if let Err(e) = sandbox.docker.start_container(&sandbox.id, None).await {
            sandbox.remove().await;
            return Err(sandbox_error(e).await);
        }
        Ok(sandbox)
    }

    /// Force-removes the container; errors are ignored (best effort, a
    /// left-over is removed by [`remove_orphans`] later).
    pub async fn remove(self) {
        let opts = RemoveContainerOptionsBuilder::default().force(true).build();
        let _ = self.docker.remove_container(&self.id, Some(opts)).await;
        active().remove(&self.name);
    }

    /// Writes `content` to `path` inside the container. The data travels as
    /// base64 command arguments, which avoids relying on stdin half-close
    /// (not available on Windows named pipes) and on `put_archive` (does not
    /// work reliably for tmpfs mounts).
    pub async fn write_file(&self, path: &str, content: &[u8]) -> Result<(), RunnerError> {
        let b64 = base64::engine::general_purpose::STANDARD;
        let mut chunks: Vec<&[u8]> = content.chunks(WRITE_CHUNK).collect();
        if chunks.is_empty() {
            chunks.push(&[]);
        }
        for (i, chunk) in chunks.iter().enumerate() {
            // The first chunk creates missing folders (packages, modules).
            let script = if i == 0 {
                "mkdir -p \"$(dirname \"$2\")\" && printf %s \"$1\" | base64 -d > \"$2\""
            } else {
                "printf %s \"$1\" | base64 -d >> \"$2\""
            };
            let cmd = ["sh", "-c", script, "sh", &b64.encode(chunk), path];
            let out = self.exec(&cmd, Duration::from_secs(10)).await?;
            if out.exit_code != Some(0) {
                return Err(RunnerError::Other(format!(
                    "Datei {path} konnte nicht in den Container geschrieben werden: {}",
                    out.stderr.trim()
                )));
            }
        }
        Ok(())
    }

    /// Writes several files (absolute paths below [`WORK_DIR`], folders
    /// are created). Small files share one `exec` (a submission may have
    /// up to 50 files); larger ones go through [`Sandbox::write_file`].
    pub async fn write_files(&self, files: &[(String, &[u8])]) -> Result<(), RunnerError> {
        let b64 = base64::engine::general_purpose::STANDARD;
        const SCRIPT: &str = "while [ $# -gt 0 ]; do mkdir -p \"$(dirname \"$1\")\" && \
                              printf %s \"$2\" | base64 -d > \"$1\" || exit 1; shift 2; done";
        let mut batch: Vec<String> = Vec::new();
        let mut batch_bytes = 0usize;
        let flush = |batch: Vec<String>| async move {
            if batch.is_empty() {
                return Ok(());
            }
            let mut cmd = vec!["sh", "-c", SCRIPT, "sh"];
            cmd.extend(batch.iter().map(String::as_str));
            let out = self.exec(&cmd, Duration::from_secs(10)).await?;
            if out.exit_code != Some(0) {
                return Err(RunnerError::Other(format!(
                    "Dateien konnten nicht in den Container geschrieben werden: {}",
                    out.stderr.trim()
                )));
            }
            Ok(())
        };
        for (path, content) in files {
            if content.len() > WRITE_CHUNK {
                self.write_file(path, content).await?;
                continue;
            }
            if batch_bytes + content.len() > WRITE_BATCH {
                flush(std::mem::take(&mut batch)).await?;
                batch_bytes = 0;
            }
            batch_bytes += content.len();
            batch.push(path.clone());
            batch.push(b64.encode(content));
        }
        flush(batch).await
    }

    /// Deletes everything in [`WORK_DIR`] (left-overs of an earlier
    /// program, e.g. class files of another solution in the same session).
    pub async fn clear_work_dir(&self) -> Result<(), RunnerError> {
        let script =
            format!("chmod -R u+rwX {WORK_DIR} 2>/dev/null; find {WORK_DIR} -mindepth 1 -delete");
        let out = self
            .exec(&["sh", "-c", &script], Duration::from_secs(10))
            .await?;
        if out.exit_code != Some(0) {
            return Err(RunnerError::Other(format!(
                "Der Arbeitsordner im Container konnte nicht geleert werden: {}",
                out.stderr.trim()
            )));
        }
        Ok(())
    }

    /// Runs user code (`cmd`, compile step or test) with stdin redirected
    /// from `stdin_file` (if given). Afterwards every remaining process of
    /// the sandbox user is killed, so nothing the program left running in
    /// the background survives into the next test; if that fails, the
    /// result is [`RunnerError::Isolation`].
    pub async fn exec_with_stdin_file(
        &self,
        cmd: &[&str],
        stdin_file: Option<&str>,
        timeout: Duration,
    ) -> Result<ExecOutput, RunnerError> {
        let script = format!("exec \"$@\" < {}", stdin_file.unwrap_or("/dev/null"));
        let mut full = vec!["sh", "-c", &script, "sh"];
        full.extend_from_slice(cmd);
        match self.exec(&full, timeout).await {
            // `exec` already killed everything after a timeout.
            Ok(out) if out.timed_out => Ok(out),
            Ok(out) => self.kill_user_processes().await.map(|()| out),
            Err(e) => {
                // Best effort; the engine error is what counts.
                let _ = self.kill_user_processes().await;
                Err(e)
            }
        }
    }

    /// Runs a command, collecting capped stdout/stderr. If it does not end
    /// within `timeout` – also when it closed its output but keeps running –
    /// it counts as timed out and all sandbox user processes (except PID 1)
    /// are killed.
    pub async fn exec(&self, cmd: &[&str], timeout: Duration) -> Result<ExecOutput, RunnerError> {
        let out = self.exec_raw(cmd, timeout).await?;
        if out.timed_out {
            self.kill_user_processes().await?;
        }
        Ok(out)
    }

    /// [`Sandbox::exec`] without killing anything after a timeout.
    async fn exec_raw(&self, cmd: &[&str], timeout: Duration) -> Result<ExecOutput, RunnerError> {
        let config = ExecConfig {
            attach_stdin: Some(false),
            attach_stdout: Some(true),
            attach_stderr: Some(true),
            cmd: Some(cmd.iter().map(|s| s.to_string()).collect()),
            user: Some(SANDBOX_USER.to_string()),
            working_dir: Some(WORK_DIR.to_string()),
            env: Some(ENV.iter().map(|s| s.to_string()).collect()),
            ..Default::default()
        };
        let exec_id = self.docker.create_exec(&self.id, config).await?.id;
        let started = Instant::now();
        let StartExecResults::Attached { mut output, .. } =
            self.docker.start_exec(&exec_id, None).await?
        else {
            return Err(RunnerError::Other(
                "Exec wurde unerwartet detached gestartet".into(),
            ));
        };

        let mut stdout = CappedBuffer::new(OUTPUT_LIMIT);
        let mut stderr = CappedBuffer::new(OUTPUT_LIMIT);
        let read_all = async {
            while let Some(msg) = output.next().await {
                match msg? {
                    LogOutput::StdOut { message } | LogOutput::Console { message } => {
                        stdout.push(&message)
                    }
                    LogOutput::StdErr { message } => stderr.push(&message),
                    LogOutput::StdIn { .. } => {}
                }
            }
            Ok::<_, bollard::errors::Error>(())
        };
        let mut timed_out = match tokio::time::timeout(timeout, read_all).await {
            Ok(res) => {
                res?;
                false
            }
            Err(_) => true,
        };
        drop(output);

        let exit_code = if timed_out {
            None
        } else {
            self.wait_exit_code(&exec_id, started + timeout).await?
        };
        if exit_code.is_none() {
            timed_out = true;
        }
        let duration_ms = started.elapsed().as_millis() as u64;
        Ok(ExecOutput {
            stdout_truncated: stdout.truncated(),
            stderr_truncated: stderr.truncated(),
            stdout: stdout.into_string(),
            stderr: stderr.into_string(),
            exit_code,
            timed_out,
            duration_ms,
        })
    }

    /// Exit code once the exec has ended; `None` if it still runs at
    /// `deadline` (with a short grace period for the engine to notice the
    /// exit after the output closed).
    async fn wait_exit_code(
        &self,
        exec_id: &str,
        deadline: Instant,
    ) -> Result<Option<i64>, RunnerError> {
        let deadline = deadline.max(Instant::now() + Duration::from_millis(500));
        loop {
            let info = self.docker.inspect_exec(exec_id).await?;
            if info.running != Some(true) {
                return Ok(info.exit_code);
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// `kill -9 -1` signals every process of the sandbox user except PID 1
    /// (the idle `sleep`), so the container stays usable for the next test.
    /// Afterwards [`KILL_SCRIPT`] checks that no such process is left alive
    /// (zombies of PID 1 do not count); otherwise the sandbox is no longer
    /// isolated between test cases and this fails instead of going on.
    async fn kill_user_processes(&self) -> Result<(), RunnerError> {
        let out = self
            .exec_raw(&["sh", "-c", KILL_SCRIPT], KILL_TIMEOUT)
            .await
            .map_err(|e| RunnerError::Isolation(e.to_string()))?;
        kill_outcome(&out).map_err(RunnerError::Isolation)
    }
}

/// Upper bound for [`KILL_SCRIPT`] (it gives up after about one second).
const KILL_TIMEOUT: Duration = Duration::from_secs(10);

/// Kills every process of the sandbox user except PID 1 and itself, then
/// lists the processes still alive (from `/proc`, zombies excluded). A
/// process still in its exit (e.g. a JVM releasing its memory) gets up to
/// ten rounds of 0.1 s. Only shell builtins run between kill and check
/// (no subshells, which `kill -1` would hit), so the shell itself is the
/// only process besides PID 1. Exit 0: nothing left; exit 3: the survivors
/// as „PID (Name) Zustand“ lines on stdout.
const KILL_SCRIPT: &str = r#"i=0
while :; do
  kill -9 -1
  left=
  for d in /proc/[0-9]*; do
    p=${d#/proc/}
    [ "$p" = 1 ] && continue
    [ "$p" = "$$" ] && continue
    read -r s 2>/dev/null < "$d/stat" || continue
    t=${s##*) }
    t=${t%% *}
    [ "$t" = Z ] && continue
    c=${s#*(}
    left="$left$p (${c%)*}) $t
"
  done
  [ -z "$left" ] && exit 0
  i=$((i + 1))
  if [ "$i" -ge 10 ]; then
    printf '%s' "$left"
    exit 3
  fi
  sleep 0.1
done
"#;

/// Evaluates the run of [`KILL_SCRIPT`]: `Err` with a German detail if
/// processes survived or the check itself did not finish.
pub fn kill_outcome(out: &ExecOutput) -> Result<(), String> {
    if out.exit_code == Some(0) {
        return Ok(());
    }
    let first = |text: &str| text.lines().next().unwrap_or("").trim().to_string();
    let survivors: Vec<&str> = out
        .stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let mut detail = match out.exit_code {
        Some(3) if !survivors.is_empty() => {
            format!("noch aktiv: {}", survivors.join(", "))
        }
        None => "die Prüfung lief nicht zu Ende".to_string(),
        Some(code) => format!("Prüfung endete mit Code {code}"),
    };
    let err = first(&out.stderr);
    if !err.is_empty() {
        detail.push_str(&format!("; Meldung: {err}"));
    }
    Err(detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kill_run(stdout: &str, stderr: &str, exit_code: Option<i64>) -> ExecOutput {
        ExecOutput {
            stdout: stdout.into(),
            stderr: stderr.into(),
            exit_code,
            timed_out: exit_code.is_none(),
            ..Default::default()
        }
    }

    #[test]
    fn kill_outcome_accepts_only_a_clean_sandbox() {
        assert_eq!(kill_outcome(&kill_run("", "", Some(0))), Ok(()));

        let survivors = kill_outcome(&kill_run(
            "23 (sleep) S\n31 (python3) R\n",
            "sh: 3: kill: Operation not permitted\nmehr\n",
            Some(3),
        ))
        .unwrap_err();
        assert_eq!(
            survivors,
            "noch aktiv: 23 (sleep) S, 31 (python3) R; Meldung: sh: 3: kill: Operation not permitted"
        );

        let hung = kill_outcome(&kill_run("", "", None)).unwrap_err();
        assert_eq!(hung, "die Prüfung lief nicht zu Ende");
        let broken = kill_outcome(&kill_run("", "sh: not found", Some(127))).unwrap_err();
        assert_eq!(
            broken,
            "Prüfung endete mit Code 127; Meldung: sh: not found"
        );
    }

    #[test]
    fn isolation_error_says_what_happened() {
        let e = RunnerError::Isolation("noch aktiv: 23 (sleep) S".into()).to_string();
        assert!(e.starts_with("Prozesse eines Testfalls ließen sich im Prüf-Container nicht beenden (noch aktiv: 23 (sleep) S)."));
        assert!(e.contains("weiteren Tests wurden nicht ausgeführt"));
    }

    #[test]
    fn kill_script_spawns_no_subshell_before_the_check() {
        // `kill -1` would hit a subshell's parent, and a running subshell
        // would count as a survivor.
        // `$((…))` is arithmetic, not a command substitution.
        assert!(!KILL_SCRIPT.replace("$((", "").contains("$("));
        assert!(!KILL_SCRIPT.contains('`'));
        assert!(!KILL_SCRIPT.replace("||", "").contains('|'));
    }

    #[test]
    fn sandbox_config_is_hardened() {
        let cfg = sandbox_config("img:1");
        assert_eq!(cfg.stop_signal.as_deref(), Some("SIGKILL"));
        assert_eq!(cfg.image.as_deref(), Some("img:1"));
        assert_eq!(cfg.user.as_deref(), Some("1000:1000"));
        assert_eq!(cfg.network_disabled, Some(true));
        let env = cfg.env.unwrap();
        assert!(env.contains(&"LANG=C.UTF-8".to_string()));

        let hc = cfg.host_config.expect("host config");
        assert_eq!(hc.network_mode.as_deref(), Some("none"));
        assert_eq!(hc.memory, Some(512 * 1024 * 1024));
        assert_eq!(hc.memory_swap, hc.memory, "no swap: memory_swap == memory");
        assert_eq!(hc.nano_cpus, Some(1_000_000_000));
        assert_eq!(hc.pids_limit, Some(64));
        assert_eq!(hc.readonly_rootfs, Some(true));
        assert_eq!(hc.cap_drop, Some(vec!["ALL".to_string()]));
        assert_eq!(hc.security_opt, Some(vec!["no-new-privileges".to_string()]));

        let tmpfs = hc.tmpfs.expect("tmpfs");
        for mount in ["/work", "/tmp"] {
            let opts = tmpfs
                .get(mount)
                .unwrap_or_else(|| panic!("{mount} missing"));
            assert!(opts.contains("size="), "{mount} needs a size limit");
        }

        let ulimits = hc.ulimits.expect("ulimits");
        let fsize = ulimits
            .iter()
            .find(|u| u.name.as_deref() == Some("fsize"))
            .expect("fsize ulimit");
        assert_eq!(fsize.soft, Some(FSIZE_LIMIT));
        assert_eq!(fsize.hard, Some(FSIZE_LIMIT));
    }

    #[test]
    fn sandboxes_carry_instance_label() {
        let labels = sandbox_config("img:1").labels.unwrap();
        assert_eq!(labels.get(LABEL).map(String::as_str), Some("1"));
        assert_eq!(
            labels.get(INSTANCE_LABEL).map(String::as_str),
            Some(instance_id())
        );
    }

    #[test]
    fn orphan_rules() {
        let own = Some(instance_id());
        let young = Duration::from_secs(60);
        let old = ORPHAN_AGE + Duration::from_secs(1);
        // In use by this process: never.
        assert!(!is_orphan(own, true, old, ORPHAN_AGE));
        assert!(!is_orphan(Some("x"), true, old, ORPHAN_AGE));
        // Own, not in use (removal failed): at once.
        assert!(is_orphan(own, false, young, ORPHAN_AGE));
        // Other or crashed instance, or no label (older versions): when old.
        assert!(!is_orphan(Some("x"), false, young, ORPHAN_AGE));
        assert!(is_orphan(Some("x"), false, old, ORPHAN_AGE));
        assert!(is_orphan(None, false, old, ORPHAN_AGE));
        assert!(is_orphan(None, false, young, Duration::ZERO));
    }

    #[test]
    fn loaded_lines_are_parsed() {
        assert_eq!(
            parse_loaded("Loaded image: ghcr.io/x/code-pruefer-python:1.0\n"),
            vec!["ghcr.io/x/code-pruefer-python:1.0"]
        );
        assert_eq!(
            parse_loaded("Loaded image ID: sha256:abc"),
            vec!["sha256:abc"]
        );
        assert_eq!(parse_loaded("Loaded image: a:1, b:2"), vec!["a:1", "b:2"]);
        assert!(parse_loaded("Loading layer 12 MB").is_empty());
    }

    #[tokio::test]
    async fn file_hash_is_sha256_hex() {
        let path = std::env::temp_dir().join(format!("code-pruefer-hash-{}", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        assert_eq!(
            sha256_file(&path).await.unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn refs_split_into_repo_and_tag() {
        assert_eq!(
            split_ref("ghcr.io/x/code-pruefer-java:0.2.0"),
            ("ghcr.io/x/code-pruefer-java", "0.2.0")
        );
        assert_eq!(
            split_ref("localhost:5000/img"),
            ("localhost:5000/img", "latest")
        );
        assert_eq!(split_ref("img"), ("img", "latest"));
    }

    #[test]
    fn plain_tcp_docker_host_is_warned_about() {
        let w = insecure_host_warning(Some("tcp://192.168.1.5:2375")).unwrap();
        assert!(w.contains("unverschlüsselt"), "{w}");
        assert!(w.contains("tcp://192.168.1.5:2375"), "{w}");
        assert!(insecure_host_warning(Some("HTTP://localhost:2375")).is_some());
        assert_eq!(
            insecure_host_warning(Some("unix:///run/podman/podman.sock")),
            None
        );
        assert_eq!(
            insecure_host_warning(Some("npipe:////./pipe/podman-machine-default")),
            None
        );
        assert_eq!(insecure_host_warning(None), None);
    }

    fn hosts(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    const FAST: RetryPolicy = RetryPolicy {
        attempts: 3,
        ping_timeout: Duration::from_millis(50),
        backoff: Duration::from_millis(10),
    };

    #[tokio::test]
    async fn connect_retries_with_backoff_until_engine_answers() {
        let calls = std::sync::Mutex::new(Vec::new());
        let started = Instant::now();
        // The engine answers from the third round on (e.g. after a restart).
        let r = connect_with(&hosts(&["a", "b"]), FAST, |host, timeout| {
            let mut c = calls.lock().unwrap();
            c.push(host.clone());
            let round = (c.len() - 1) / 2;
            async move {
                assert_eq!(timeout, Duration::from_millis(50));
                if round >= 2 && host == "b" {
                    Ok(host)
                } else {
                    Err(AttemptError::Unreachable("refused".into()))
                }
            }
        })
        .await;
        assert_eq!(r.unwrap(), "b");
        assert_eq!(
            *calls.lock().unwrap(),
            hosts(&["a", "b", "a", "b", "a", "b"])
        );
        // Pauses of 10 ms and 20 ms between the rounds.
        assert!(started.elapsed() >= Duration::from_millis(30));
    }

    #[tokio::test]
    async fn connect_gives_up_with_reason() {
        let mut n = 0;
        let r: Result<(), String> =
            connect_with(&hosts(&["npipe:////./pipe/docker_engine"]), FAST, |_, t| {
                n += 1;
                async move { Err(AttemptError::Timeout(t)) }
            })
            .await;
        assert_eq!(n, 3);
        let msg = r.unwrap_err();
        assert_eq!(
            msg,
            "npipe:////./pipe/docker_engine: Zeitüberschreitung (keine Antwort innerhalb von 0 s)"
        );
        // Only one round for status checks.
        let mut n = 0;
        let r: Result<(), String> = connect_with(&hosts(&["x"]), QUICK_POLICY, |_, _| {
            n += 1;
            async { Err(AttemptError::Unreachable("Verbindung abgelehnt".into())) }
        })
        .await;
        assert_eq!(n, 1);
        assert_eq!(r.unwrap_err(), "x: Verbindung abgelehnt");
        let r: Result<(), String> =
            connect_with(&[], FAST, |_, _| async { Ok::<(), AttemptError>(()) }).await;
        assert_eq!(r.unwrap_err(), "kein Endpunkt gefunden");
    }

    /// Every endpoint with its own (last) reason, in the order tried.
    #[test]
    fn reason_names_every_endpoint() {
        let reason = failure_reason(&[
            (
                "npipe:////./pipe/docker_engine".into(),
                AttemptError::Unreachable("HTTP 500: erste Runde".into()),
            ),
            (
                "npipe:////./pipe/podman-machine-default".into(),
                AttemptError::Unreachable("Endpunkt nicht vorhanden".into()),
            ),
            (
                "npipe:////./pipe/docker_engine".into(),
                AttemptError::Timeout(Duration::from_secs(10)),
            ),
        ]);
        assert_eq!(
            reason,
            "npipe:////./pipe/docker_engine: Zeitüberschreitung (keine Antwort innerhalb von \
             10 s); npipe:////./pipe/podman-machine-default: Endpunkt nicht vorhanden"
        );
        let msg = RunnerError::NoEngine(reason).to_string();
        assert!(msg.starts_with("Keine laufende Container-Engine gefunden (npipe:"));
        assert!(msg.ends_with("Bitte Podman starten."), "{msg}");
        assert_eq!(CONNECT_POLICY.ping_timeout, Duration::from_secs(10));
        const { assert!(CONNECT_POLICY.attempts >= 2) };
    }

    #[test]
    fn engine_errors_are_described_in_german_with_cause() {
        use bollard::errors::Error as E;
        // Error answer of the engine (e.g. Docker Desktop whose VM is down).
        let e = E::DockerResponseServerError {
            status_code: 500,
            message: " Internal Server Error \n".into(),
        };
        assert_eq!(describe_error(&e), "HTTP 500: Internal Server Error");
        assert_eq!(
            RunnerError::Docker(e).to_string(),
            "Fehler der Container-Engine: HTTP 500: Internal Server Error"
        );
        let long = E::DockerResponseServerError {
            status_code: 502,
            message: "x".repeat(1000),
        };
        let d = describe_error(&long);
        assert!(d.starts_with("HTTP 502: xxx") && d.ends_with(" …"), "{d}");
        assert!(d.chars().count() < 320, "{d}");
        // Missing pipe/socket, denied access, refused.
        let io = |kind, text: &str| E::IOError {
            err: std::io::Error::new(kind, text.to_string()),
        };
        let d = describe_error(&io(std::io::ErrorKind::NotFound, "os error 2"));
        assert!(
            d.starts_with("Endpunkt nicht vorhanden") && d.contains("os error 2"),
            "{d}"
        );
        let d = describe_error(&io(std::io::ErrorKind::PermissionDenied, "os error 5"));
        assert!(
            d.starts_with("Zugriff verweigert") && d.contains("os error 5"),
            "{d}"
        );
        let d = describe_error(&io(std::io::ErrorKind::ConnectionRefused, "refused"));
        assert_eq!(d, "Verbindung abgelehnt (refused)");
        assert_eq!(
            describe_error(&E::RequestTimeoutError),
            "Zeitüberschreitung der Anfrage"
        );
    }

    /// A wrapped connection error keeps its cause, without repeats.
    #[test]
    fn error_chain_lists_causes_once() {
        #[derive(Debug)]
        struct Outer(std::io::Error);
        impl std::fmt::Display for Outer {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("client error (Connect)")
            }
        }
        impl std::error::Error for Outer {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                Some(&self.0)
            }
        }
        let e = Outer(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Das System kann die angegebene Datei nicht finden. (os error 2)",
        ));
        assert_eq!(
            error_chain(&e),
            "client error (Connect): Das System kann die angegebene Datei nicht finden. (os \
             error 2)"
        );
    }

    /// Real bollard error for a socket that does not exist (Unix); on
    /// Windows the missing named pipe takes the same path (io NotFound).
    #[cfg(unix)]
    #[tokio::test]
    async fn real_connection_errors_name_the_cause() {
        let host = format!(
            "unix:///tmp/code-pruefer-kein-socket-{}.sock",
            std::process::id()
        );
        let err = try_host(host, Duration::from_secs(5)).await.unwrap_err();
        let AttemptError::Unreachable(why) = err else {
            panic!("{err:?}");
        };
        assert!(why.starts_with("Endpunkt nicht vorhanden"), "{why}");
        // A socket file nobody listens on: the cause comes through hyper.
        let path =
            std::env::temp_dir().join(format!("code-pruefer-tot-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        drop(std::os::unix::net::UnixListener::bind(&path).unwrap());
        let err = try_host(format!("unix://{}", path.display()), Duration::from_secs(5))
            .await
            .unwrap_err();
        std::fs::remove_file(&path).unwrap();
        let AttemptError::Unreachable(why) = err else {
            panic!("{err:?}");
        };
        assert!(why.starts_with("Verbindung abgelehnt ("), "{why}");
        assert!(
            why.contains("refused") || why.contains("os error 111"),
            "{why}"
        );
    }

    #[test]
    fn docker_host_env_overrides_candidates() {
        // Only this test touches CONTAINER_HOST and DOCKER_HOST.
        let old: Vec<(&str, Option<String>)> = ["CONTAINER_HOST", "DOCKER_HOST"]
            .into_iter()
            .map(|v| (v, std::env::var(v).ok()))
            .collect();
        std::env::remove_var("CONTAINER_HOST");
        std::env::set_var("DOCKER_HOST", "tcp://127.0.0.1:2375");
        assert_eq!(candidate_hosts(), vec!["tcp://127.0.0.1:2375".to_string()]);
        // Podman's own variable wins.
        std::env::set_var("CONTAINER_HOST", "unix:///run/podman/podman.sock");
        assert_eq!(
            candidate_hosts(),
            vec!["unix:///run/podman/podman.sock".to_string()]
        );
        for (v, value) in old {
            match value {
                Some(x) => std::env::set_var(v, x),
                None => std::env::remove_var(v),
            }
        }
    }

    fn version(components: &[&str], platform: Option<&str>) -> bollard::models::SystemVersion {
        bollard::models::SystemVersion {
            version: Some("5.8.6".into()),
            platform: platform
                .map(|name| bollard::models::SystemVersionPlatform { name: name.into() }),
            components: Some(
                components
                    .iter()
                    .map(|n| bollard::models::SystemVersionComponents {
                        name: n.to_string(),
                        version: "1".into(),
                        details: None,
                    })
                    .collect(),
            ),
            ..Default::default()
        }
    }

    #[test]
    fn missing_cgroup_controllers_are_recognised() {
        // crun on a rootless WSL machine of Podman <= 6.1 on WSL >= 2.9.
        let crun = "HTTP 500: crun: open `/sys/fs/cgroup/user.slice/libpod-x.scope/container/memory.max` for writing: No such file or directory: OCI runtime attempted to invoke a command that was not found";
        assert!(is_limits_error(crun));
        assert!(is_limits_error(
            "crun: opening file `pids.max` for writing: Permission denied"
        ));
        assert!(is_limits_error(
            "HTTP 500: crun: open `cpu.max`: No such file"
        ));
        assert!(is_limits_error(
            "the requested cgroup controller `memory` is not available: OCI runtime error"
        ));
        assert!(!is_limits_error("HTTP 500: no such image"));
        assert!(!is_limits_error(
            "Endpunkt nicht vorhanden – die Engine läuft nicht"
        ));
        let m = limits_message(crun, Some("cgroup=v2 controllers=[] rootless=true"));
        assert!(m.contains("Podman-Umgebung reparieren"), "{m}");
        assert!(m.contains("controllers=[]"), "{m}");
        assert!(m.contains("memory.max"), "{m}");
        // Not an engine error: no restart/reconnect attempts.
        assert!(!RunnerError::Limits(m).is_engine_error());
    }

    #[test]
    fn at_most_three_sandboxes_at_once() {
        assert_eq!(MAX_SANDBOXES, 3);
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let slots = sandbox_slots();
            let held: Vec<_> = (0..MAX_SANDBOXES)
                .map(|_| slots.clone().try_acquire_owned().expect("frei"))
                .collect();
            // A fourth container waits.
            assert!(slots.clone().try_acquire_owned().is_err());
            let waiting =
                tokio::time::timeout(Duration::from_millis(20), slots.clone().acquire_owned())
                    .await;
            assert!(waiting.is_err(), "vierter Container darf nicht starten");
            drop(held);
            assert_eq!(slots.available_permits(), MAX_SANDBOXES);
            // Multi-container runs are serialised.
            let a = multi_sandbox_lock().clone().try_lock_owned().unwrap();
            assert!(multi_sandbox_lock().clone().try_lock_owned().is_err());
            drop(a);
        });
    }

    #[test]
    fn only_podman_is_accepted() {
        // Podman 4.9 (Linux) and 5.x (machine): platform is the OS.
        assert!(is_podman(&version(
            &["Podman Engine", "Conmon", "OCI Runtime (runc)"],
            Some("linux/amd64/ubuntu-24.04")
        )));
        // Docker Desktop / Docker Engine.
        let docker = version(
            &["Engine", "containerd", "runc"],
            Some("Docker Desktop 4.40.0 (187762)"),
        );
        assert!(!is_podman(&docker));
        let why = not_podman(&docker);
        assert!(
            why.contains("nicht Podman") && why.contains("Docker Desktop 4.40.0"),
            "{why}"
        );
        assert!(!is_podman(&version(
            &["Engine"],
            Some("Docker Engine - Community")
        )));
        assert!(!is_podman(&bollard::models::SystemVersion::default()));
    }
}
