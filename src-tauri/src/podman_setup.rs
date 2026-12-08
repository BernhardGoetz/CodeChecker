//! Windows: the bundled Podman installer and the WSL2 check before
//! `podman machine init`.
//!
//! The installer is the official MSI of the Podman release pinned here (and
//! in `scripts/fetch-podman-installer.sh`, checked by a test). It lies in the
//! resource folder `podman/` of Windows release builds. Podman 6.2 or newer
//! on purpose: only machines created by Podman >= 6.2 get cgroup controllers
//! (memory, pids, cpu) on WSL >= 2.9/3.x (native systemd in the WSL machine,
//! release notes 6.2.0; Podman issues #29966/#29749). Podman 6 needs Windows 11
//! (6.0 removed Windows 10 support) and WSL >= 2.5.1.
//!
//! Silent installation as documented by Podman (`build_windows.md` at tag
//! v6.2.1, section „Test the Windows installer“):
//! `msiexec /package <msi> /l*v <log> /quiet MSIINSTALLPERUSER=1 MACHINE_PROVIDER=wsl`
//! – a per-user installation (`%LOCALAPPDATA%\Programs\Podman`) that needs
//! no administrator rights.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
#[cfg(windows)]
use std::time::Duration;

/// Podman release of the bundled installer.
pub const PODMAN_VERSION: &str = "6.2.1";
/// Oldest Podman whose new WSL machines get the cgroup controllers on WSL
/// >= 2.9/3.x (see module docs); older ones are upgraded by the repair.
pub const MIN_PODMAN: (u32, u32, u32) = (6, 2, 0);

/// Version from `podman --version` („podman version 5.8.6“, also
/// „podman.exe version 6.2.1-dev“). Pure, unit-tested.
pub fn parse_podman_version(output: &str) -> Option<(u32, u32, u32)> {
    let v = output.split_whitespace().last()?;
    let mut parts = v.split(['.', '-', '+']).map(|p| p.parse::<u32>().ok());
    Some((
        parts.next()??,
        parts.next()??,
        parts.next().flatten().unwrap_or(0),
    ))
}

/// File name in the resource folder [`RESOURCE_DIR`].
pub const MSI_FILE: &str = "podman-installer-windows-amd64.msi";
/// SHA-256 of [`MSI_FILE`] (from the release's `shasums`).
pub const MSI_SHA256: &str = "f53a29fccb6ff1ae999c293c20f340bdc13f7dfb1e6359fe7e67e7d2da5fa23c";
/// Resource folder of the installer.
pub const RESOURCE_DIR: &str = "podman";

/// German hint when WSL2 is missing (never installed automatically).
pub const WSL_HINT: &str = "Podman benötigt unter Windows WSL2. Bitte PowerShell als \
     Administrator öffnen, „wsl --install“ ausführen, den Computer neu starten und danach \
     „Erneut prüfen“ klicken.";

/// The MSI can take a while (and waits for other installations).
#[cfg(windows)]
const INSTALL_TIMEOUT: Duration = Duration::from_secs(20 * 60);
#[cfg(windows)]
const WSL_TIMEOUT: Duration = Duration::from_secs(30);

static RESOURCES: OnceLock<PathBuf> = OnceLock::new();
static INSTALLING: AtomicBool = AtomicBool::new(false);

/// Sets the app's resource folder (called once at app start).
pub fn init(resource_dir: PathBuf) {
    let _ = RESOURCES.set(resource_dir);
}

/// Whether `podman` lies in the per-user installation folder
/// `%LOCALAPPDATA%\Programs\Podman` (where the bundled MSI installs to).
pub fn is_per_user_install(podman: &Path) -> bool {
    std::env::var_os("LOCALAPPDATA").is_some_and(|local| {
        let dir = PathBuf::from(local).join("Programs").join("Podman");
        podman.parent().is_some_and(|p| same_dir(p, &dir))
    })
}

fn same_dir(a: &Path, b: &Path) -> bool {
    a.to_string_lossy()
        .to_lowercase()
        .trim_end_matches(['\\', '/'])
        == b.to_string_lossy()
            .to_lowercase()
            .trim_end_matches(['\\', '/'])
}

/// The bundled installer, if this build has one (Windows release builds).
pub fn bundled_installer() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let p = RESOURCES.get()?.join(RESOURCE_DIR).join(MSI_FILE);
    p.is_file().then_some(p)
}

/// Arguments for `msiexec.exe` exactly as documented by Podman (see module
/// docs). Pure, unit-tested.
pub fn msiexec_args(msi: &Path, log: &Path) -> Vec<OsString> {
    vec![
        "/package".into(),
        msi.as_os_str().to_owned(),
        "/l*v".into(),
        log.as_os_str().to_owned(),
        "/quiet".into(),
        "MSIINSTALLPERUSER=1".into(),
        "MACHINE_PROVIDER=wsl".into(),
    ]
}

/// Arguments for `msiexec.exe` for an installation for all users, as
/// documented by Podman (`build_windows.md` at tag v6.2.1, „Machine scope
/// installation (requires administrator terminal)“): `ALLUSERS=1` instead of
/// `MSIINSTALLPERUSER=1`. The MSI (`Scope="perUserOrMachine"`, the same
/// `UpgradeCode` a6a9dd9c-… since the MSI exists) then replaces an older
/// per-machine Podman MSI by its `MajorUpgrade`. Pure, unit-tested.
pub fn msiexec_machine_args(msi: &Path, log: &Path) -> Vec<OsString> {
    vec![
        "/package".into(),
        msi.as_os_str().to_owned(),
        "/l*v".into(),
        log.as_os_str().to_owned(),
        "/quiet".into(),
        "ALLUSERS=1".into(),
        "MACHINE_PROVIDER=wsl".into(),
    ]
}

/// Where the installed Podman lies; decides how it is updated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum InstallScope {
    /// `%LOCALAPPDATA%\Programs\Podman` (the MSI with `MSIINSTALLPERUSER=1`):
    /// updated for the current user, no administrator rights.
    PerUser,
    /// For all users (MSI with `ALLUSERS=1`, `%ProgramFiles%\Podman`):
    /// updated for all users by the MSI's major upgrade (one UAC prompt).
    PerMachine,
    /// The older setup.exe (WiX bundle, e.g. from winget up to 5.8:
    /// `%ProgramFiles%\RedHat\Podman`, registry key
    /// `HKLM\SOFTWARE\Red Hat\Podman`). The MSI refuses to install while it
    /// exists (launch condition `LEGACY_PODMAN_REGISTRY_KEY_FOUND` in
    /// `contrib/win-installer/wix/podman-main.wxs`, v6.2.1; Podman's own test
    /// `From-Previous-Legacy` expects the MSI to fail), so it is uninstalled
    /// first (`setup.exe /uninstall /quiet`, as in Podman's `test.ps1`),
    /// then the MSI is installed for all users – in the same elevated step.
    Legacy,
}

/// Scope of the Podman at `podman` (Windows paths). `local_app_data`:
/// `%LOCALAPPDATA%`; `legacy_key`: `HKLM\SOFTWARE\Red Hat\Podman` exists.
/// Pure, unit-tested.
pub fn install_scope(
    podman: &Path,
    local_app_data: Option<&Path>,
    legacy_key: bool,
) -> InstallScope {
    // Folder of the file, split at `\` and `/` (Windows paths, also when
    // the unit tests run elsewhere).
    let text = podman.to_string_lossy().replace('/', "\\");
    let dir = text.rsplit_once('\\').map_or("", |(d, _)| d);
    let per_user = local_app_data.is_some_and(|l| {
        same_dir(
            Path::new(dir),
            Path::new(&format!(
                "{}\\Programs\\Podman",
                l.to_string_lossy()
                    .replace('/', "\\")
                    .trim_end_matches('\\')
            )),
        )
    });
    if per_user {
        return InstallScope::PerUser;
    }
    let lower = dir.to_lowercase();
    if legacy_key || lower.trim_end_matches('\\').ends_with("\\redhat\\podman") {
        InstallScope::Legacy
    } else {
        InstallScope::PerMachine
    }
}

/// An installed Podman older than [`MIN_PODMAN`] (Windows only, see
/// [`outdated`]).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outdated {
    /// Installed version, e.g. "5.8.11".
    pub found: String,
    /// Version of the bundled installer ([`PODMAN_VERSION`]).
    pub target: String,
    pub scope: InstallScope,
    /// This build bundles the installer, so the update button works.
    pub upgrade_available: bool,
}

/// Formats a version triple.
pub fn version_text(v: (u32, u32, u32)) -> String {
    format!("{}.{}.{}", v.0, v.1, v.2)
}

/// `Some` if `version` is known and older than [`MIN_PODMAN`]. Pure,
/// unit-tested.
pub fn outdated_info(
    version: Option<(u32, u32, u32)>,
    scope: InstallScope,
    installer: bool,
) -> Option<Outdated> {
    let v = version.filter(|v| *v < MIN_PODMAN)?;
    Some(Outdated {
        found: version_text(v),
        target: PODMAN_VERSION.to_string(),
        scope,
        upgrade_available: installer,
    })
}

/// Windows: whether the installed Podman CLI ([`crate::engine::podman_path`])
/// is older than [`MIN_PODMAN`]. Elsewhere `None`: the minimum is about WSL
/// machines (see module docs), and Podman on Linux/macOS is not updated by
/// the app.
pub async fn outdated() -> Option<Outdated> {
    if !cfg!(windows) {
        return None;
    }
    let podman = crate::engine::podman_path()?;
    let version = crate::engine::podman_version().await;
    outdated_info(version, scope_of(&podman), bundled_installer().is_some())
}

/// [`install_scope`] of the Podman at `podman` on this computer.
pub fn scope_of(podman: &Path) -> InstallScope {
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    install_scope(podman, local.as_deref(), legacy_key_exists())
}

/// Whether `HKLM\SOFTWARE\Red Hat\Podman` (the older setup.exe) exists.
fn legacy_key_exists() -> bool {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY};
        winreg::RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey_with_flags(r"SOFTWARE\Red Hat\Podman", KEY_READ | KEY_WOW64_64KEY)
            .is_ok()
    }
    #[cfg(not(windows))]
    false
}

/// Upgrade code of the older Podman setup.exe (WiX bundle) as registered in
/// Windows (`BundleUpgradeCode`; winget manifests `RedHat.Podman` 5.8.x,
/// `AppsAndFeaturesEntries`).
pub const LEGACY_BUNDLE_UPGRADE_CODE: &str = "{F3E1F40A-A791-49B7-9BC6-050975293353}";

/// Exit codes of the elevated update script besides msiexec's own.
pub const EXIT_UAC_DECLINED: i32 = 1223;
pub const EXIT_BAD_HASH: i32 = 9101;
pub const EXIT_NO_LEGACY_UNINSTALLER: i32 = 9102;
pub const EXIT_LEGACY_UNINSTALL_FAILED: i32 = 9103;
pub const EXIT_SCRIPT_FAILED: i32 = 9104;

/// Single-quoted PowerShell string literal. Pure, unit-tested.
pub fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// PowerShell script that runs elevated (one UAC prompt): creates the new
/// folder `work` (in `%SystemRoot%\Temp`, administrators only; fails if it
/// already exists), copies the bundled MSI there and checks its SHA-256
/// (so the checked file is the one that runs, users cannot swap it), with
/// `remove_legacy` uninstalls the older setup.exe quietly, then installs the
/// MSI for all users ([`msiexec_machine_args`]). Its exit code is msiexec's
/// or one of `EXIT_*`. Logs stay in `work`. Pure, unit-tested.
pub fn elevated_script(msi: &Path, work: &Path, remove_legacy: bool) -> String {
    let mut s = String::new();
    s.push_str("$ErrorActionPreference = 'Stop'\ntry {\n");
    s.push_str(&format!("  $dir = {}\n", ps_quote(&work.to_string_lossy())));
    s.push_str("  New-Item -ItemType Directory -Path $dir | Out-Null\n");
    s.push_str("  $msi = Join-Path $dir 'podman.msi'\n");
    s.push_str(&format!(
        "  Copy-Item -LiteralPath {} -Destination $msi\n",
        ps_quote(&msi.to_string_lossy())
    ));
    s.push_str(&format!(
        "  if ((Get-FileHash -Algorithm SHA256 -LiteralPath $msi).Hash.ToLower() -ne {}) {{ exit {EXIT_BAD_HASH} }}\n",
        ps_quote(MSI_SHA256)
    ));
    if remove_legacy {
        s.push_str(&format!(
            "  if (Test-Path 'HKLM:\\SOFTWARE\\Red Hat\\Podman') {{\n\
             \x20   $keys = Get-ChildItem 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall','HKLM:\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall' -ErrorAction SilentlyContinue | ForEach-Object {{ Get-ItemProperty -LiteralPath $_.PSPath }}\n\
             \x20   $b = $keys | Where-Object {{ $_.BundleCachePath -and (@($_.BundleUpgradeCode) | Where-Object {{ \"$_\".ToUpper() -eq {code} }}) }} | Select-Object -First 1\n\
             \x20   if (-not $b) {{ $b = $keys | Where-Object {{ $_.BundleCachePath -and \"$($_.DisplayName)\" -like 'Podman*' }} | Select-Object -First 1 }}\n\
             \x20   if (-not $b) {{ exit {EXIT_NO_LEGACY_UNINSTALLER} }}\n\
             \x20   $u = Start-Process -FilePath $b.BundleCachePath -ArgumentList '/uninstall','/quiet','/norestart','/log',('\"' + (Join-Path $dir 'podman-alt-deinstallation.log') + '\"') -Wait -PassThru\n\
             \x20   if ($u.ExitCode -ne 0 -and $u.ExitCode -ne 3010) {{ exit {EXIT_LEGACY_UNINSTALL_FAILED} }}\n\
             \x20 }}\n",
            code = ps_quote(LEGACY_BUNDLE_UPGRADE_CODE)
        ));
    }
    s.push_str(
        "  $log = Join-Path $dir 'podman-install.log'\n\
         \x20 $p = Start-Process -FilePath (Join-Path $env:SystemRoot 'System32\\msiexec.exe') -ArgumentList '/package',('\"' + $msi + '\"'),'/l*v',('\"' + $log + '\"'),'/quiet','ALLUSERS=1','MACHINE_PROVIDER=wsl' -Wait -PassThru\n\
         \x20 exit $p.ExitCode\n",
    );
    s.push_str(&format!("}} catch {{ exit {EXIT_SCRIPT_FAILED} }}\n"));
    s
}

/// `-EncodedCommand` argument: base64 of the UTF-16LE script. Pure.
pub fn encode_ps(script: &str) -> String {
    use base64::Engine as _;
    let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The (non-elevated) PowerShell script that starts `inner` elevated
/// (`Start-Process -Verb RunAs`, i.e. the UAC prompt) and returns its exit
/// code; a declined prompt gives [`EXIT_UAC_DECLINED`]. Pure, unit-tested.
pub fn runas_script(inner: &str) -> String {
    format!(
        "try {{ $p = Start-Process -FilePath (Join-Path $env:SystemRoot 'System32\\WindowsPowerShell\\v1.0\\powershell.exe') -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ArgumentList '-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-EncodedCommand','{}'; exit $p.ExitCode }} catch {{ exit {EXIT_UAC_DECLINED} }}",
        encode_ps(inner)
    )
}

/// Meaning of the exit code of the update for all users. Pure,
/// unit-tested.
pub fn interpret_machine_exit(code: Option<i32>, work: &Path) -> Result<Installed, String> {
    let log = work.join("podman-install.log");
    match code {
        Some(EXIT_UAC_DECLINED) => Err(
            "Die Administrator-Abfrage wurde abgelehnt; Podman wurde nicht aktualisiert."
                .to_string(),
        ),
        Some(EXIT_BAD_HASH) => Err(
            "Der mitgelieferte Podman-Installer ist beschädigt (Prüfsumme stimmt nicht). Bitte \
             den Code-Prüfer neu installieren."
                .to_string(),
        ),
        Some(EXIT_NO_LEGACY_UNINSTALLER) => Err(
            "Das ältere Podman (Setup für alle Benutzer) ließ sich nicht automatisch entfernen: \
             sein Deinstallationsprogramm wurde nicht gefunden. Bitte Podman unter \
             „Einstellungen → Apps“ deinstallieren (Container, Images und Maschinen bleiben \
             erhalten) und danach erneut aktualisieren."
                .to_string(),
        ),
        Some(EXIT_LEGACY_UNINSTALL_FAILED) => Err(format!(
            "Das ältere Podman (Setup für alle Benutzer) ließ sich nicht entfernen. Bitte Podman \
             unter „Einstellungen → Apps“ deinstallieren und danach erneut aktualisieren. \
             Protokoll: {}",
            work.join("podman-alt-deinstallation.log").display()
        )),
        Some(EXIT_SCRIPT_FAILED) => Err(format!(
            "Die Aktualisierung von Podman für alle Benutzer ist fehlgeschlagen (Ordner {}).",
            work.display()
        )),
        other => interpret_exit(other, &log),
    }
}

/// Result of a successful installation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Installed {
    Done,
    /// Windows wants a restart (msiexec 3010/1641).
    RestartRequired,
}

/// Meaning of an msiexec exit code (Windows Installer error codes). Pure,
/// unit-tested.
pub fn interpret_exit(code: Option<i32>, log: &Path) -> Result<Installed, String> {
    match code {
        Some(0) => Ok(Installed::Done),
        Some(3010) | Some(1641) => Ok(Installed::RestartRequired),
        Some(1602) => Err("Die Podman-Installation wurde abgebrochen.".to_string()),
        Some(1618) => Err(
            "Gerade läuft eine andere Installation. Bitte warten, bis sie fertig ist, und es \
             dann erneut versuchen."
                .to_string(),
        ),
        Some(c) => Err(format!(
            "Die Podman-Installation ist fehlgeschlagen (msiexec-Code {c}). Protokoll: {}",
            log.display()
        )),
        None => Err("Die Podman-Installation wurde unerwartet beendet.".to_string()),
    }
}

/// `msiexec.exe` by absolute path (never via PATH or the working directory).
#[cfg(windows)]
fn system32(program: &str) -> PathBuf {
    let root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    root.join("System32").join(program)
}

/// Installs Podman from the bundled MSI (Windows): copies it into the app
/// config folder `work_dir`, checks its SHA-256 there (so the file that runs
/// is the checked one) and runs msiexec quietly for the current user. The
/// MSI log stays in `work_dir` (`podman-install.log`).
pub async fn install(work_dir: &Path) -> Result<Installed, String> {
    install_inner(work_dir, false).await
}

/// Like [`install`], but also over an older Podman (upgrade by the MSI),
/// used by the repair when the installed Podman is older than
/// [`MIN_PODMAN`].
pub async fn upgrade(work_dir: &Path) -> Result<Installed, String> {
    install_inner(work_dir, true).await
}

async fn install_inner(work_dir: &Path, upgrade: bool) -> Result<Installed, String> {
    let msi = bundled_installer().ok_or_else(|| {
        "Diese Version des Code-Prüfers enthält keinen Podman-Installer. Bitte Podman von \
         https://podman.io/ installieren."
            .to_string()
    })?;
    if !upgrade && crate::engine::podman_path().is_some() {
        return Ok(Installed::Done);
    }
    if INSTALLING.swap(true, Ordering::SeqCst) {
        return Err("Podman wird bereits installiert.".to_string());
    }
    let r = install_from(&msi, work_dir).await;
    INSTALLING.store(false, Ordering::SeqCst);
    r
}

async fn install_from(msi: &Path, work_dir: &Path) -> Result<Installed, String> {
    tokio::fs::create_dir_all(work_dir)
        .await
        .map_err(|e| format!("Ordner {} nicht anlegbar: {e}", work_dir.display()))?;
    let copy = work_dir.join(format!("podman-{PODMAN_VERSION}.msi"));
    let log = work_dir.join("podman-install.log");
    tokio::fs::copy(msi, &copy)
        .await
        .map_err(|e| format!("Podman-Installer konnte nicht kopiert werden: {e}"))?;
    let result = run_checked(&copy, &log).await;
    let _ = tokio::fs::remove_file(&copy).await;
    result
}

async fn run_checked(msi: &Path, log: &Path) -> Result<Installed, String> {
    let hash = crate::runner::docker::sha256_file(msi)
        .await
        .map_err(|e| format!("Podman-Installer nicht lesbar: {e}"))?;
    if hash != MSI_SHA256 {
        return Err(
            "Der mitgelieferte Podman-Installer ist beschädigt (Prüfsumme stimmt nicht). Bitte \
             den Code-Prüfer neu installieren."
                .to_string(),
        );
    }
    run_msiexec(msi, log).await
}

#[cfg(windows)]
async fn run_msiexec(msi: &Path, log: &Path) -> Result<Installed, String> {
    let mut cmd = tokio::process::Command::new(system32("msiexec.exe"));
    cmd.args(msiexec_args(msi, log))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(false);
    let status = match tokio::time::timeout(INSTALL_TIMEOUT, cmd.status()).await {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => return Err(format!("msiexec konnte nicht gestartet werden: {e}")),
        Err(_) => {
            return Err(format!(
                "Die Podman-Installation dauert ungewöhnlich lange. Protokoll: {}",
                log.display()
            ))
        }
    };
    interpret_exit(status.code(), log)
}

#[cfg(not(windows))]
async fn run_msiexec(_msi: &Path, _log: &Path) -> Result<Installed, String> {
    Err("Die Podman-Installation aus der App gibt es nur unter Windows.".to_string())
}

/// Updates the installed Podman (older than [`MIN_PODMAN`]) where it is
/// installed: per user without administrator rights ([`upgrade`]), for all
/// users with one UAC prompt ([`upgrade_for_all_users`]; an older
/// setup.exe is removed first). Never installs a second Podman next to it.
pub async fn upgrade_installed(work_dir: &Path) -> Result<Installed, String> {
    let podman =
        crate::engine::podman_path().ok_or_else(|| "Podman ist nicht installiert.".to_string())?;
    match scope_of(&podman) {
        InstallScope::PerUser => upgrade(work_dir).await,
        scope => upgrade_for_all_users(scope).await,
    }
}

/// Updates a Podman installed for all users from the bundled MSI (see
/// [`elevated_script`]); the work folder lies in `%SystemRoot%\Temp`.
pub async fn upgrade_for_all_users(scope: InstallScope) -> Result<Installed, String> {
    let msi = bundled_installer().ok_or_else(|| {
        "Diese Version des Code-Prüfers enthält keinen Podman-Installer. Bitte Podman von \
         https://podman.io/ installieren."
            .to_string()
    })?;
    if INSTALLING.swap(true, Ordering::SeqCst) {
        return Err("Podman wird bereits installiert.".to_string());
    }
    let r = run_elevated(&msi, scope == InstallScope::Legacy).await;
    INSTALLING.store(false, Ordering::SeqCst);
    r
}

#[cfg(windows)]
async fn run_elevated(msi: &Path, remove_legacy: bool) -> Result<Installed, String> {
    let mut buf = [0u8; 8];
    getrandom::fill(&mut buf).map_err(|e| format!("Zufallszahlen nicht verfügbar: {e}"))?;
    let name: String = buf.iter().map(|b| format!("{b:02x}")).collect();
    // %SystemRoot%\Temp: users cannot change files an administrator
    // created there; the folder must not exist yet (New-Item fails).
    let work = system32("msiexec.exe")
        .parent()
        .and_then(Path::parent)
        .map(|w| w.join("Temp").join(format!("code-pruefer-podman-{name}")))
        .ok_or_else(|| "Windows-Ordner nicht gefunden.".to_string())?;
    let outer = runas_script(&elevated_script(msi, &work, remove_legacy));
    let mut cmd = tokio::process::Command::new(
        system32("WindowsPowerShell")
            .join("v1.0")
            .join("powershell.exe"),
    );
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-EncodedCommand",
        &encode_ps(&outer),
    ])
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null())
    .kill_on_drop(false);
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let status = match tokio::time::timeout(INSTALL_TIMEOUT, cmd.status()).await {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => return Err(format!("PowerShell konnte nicht gestartet werden: {e}")),
        Err(_) => {
            return Err(format!(
                "Die Podman-Aktualisierung dauert ungewöhnlich lange (Ordner {}).",
                work.display()
            ))
        }
    };
    interpret_machine_exit(status.code(), &work)
}

#[cfg(not(windows))]
async fn run_elevated(_msi: &Path, _remove_legacy: bool) -> Result<Installed, String> {
    Err("Die Podman-Aktualisierung aus der App gibt es nur unter Windows.".to_string())
}

/// Command-line switch for the NSIS installer: `<app>.exe
/// --podman-aktualisieren` updates an outdated Podman like the app's button
/// (per user, or for all users with one UAC prompt) and exits.
pub const UPGRADE_ARG: &str = "--podman-aktualisieren";

/// Exit code of [`UPGRADE_ARG`] for a result. 0: updated (or nothing to do),
/// 3010: updated, restart needed, 1: error (German text on stdout). Pure,
/// unit-tested.
pub fn cli_exit_code(r: &Result<Installed, String>) -> i32 {
    match r {
        Ok(Installed::Done) => 0,
        Ok(Installed::RestartRequired) => 3010,
        Err(_) => 1,
    }
}

/// Runs [`UPGRADE_ARG`] if it is the first argument (before Tauri starts);
/// the bundled MSI lies next to the executable (Windows resource folder).
pub fn upgrade_cli_if_requested() -> Option<i32> {
    if std::env::args_os().nth(1).as_deref() != Some(std::ffi::OsStr::new(UPGRADE_ARG)) {
        return None;
    }
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|e| Some(e.parent()?.to_path_buf()))
    {
        init(dir);
    }
    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            println!("Interner Fehler: {e}");
            return Some(1);
        }
    };
    let work = std::env::temp_dir().join("code-pruefer-podman");
    let r = rt.block_on(async {
        match outdated().await {
            Some(_) => upgrade_installed(&work).await,
            None => Ok(Installed::Done),
        }
    });
    if let Err(e) = &r {
        println!("{e}");
    }
    Some(cli_exit_code(&r))
}

/// Lines of `wsl --status` that mean WSL2 cannot run machines (the same
/// texts Podman checks in `pkg/machine/wsl/wutil`, unchanged in v6.2.1).
const WSL_NOT_READY: &[&str] = &[
    "kernel file is not found",
    "The Windows Subsystem for Linux is not installed",
    "enable the Virtual Machine Platform Windows feature",
    "Enable \"Virtual Machine Platform\"",
    "enable the \"Windows Subsystem for Linux\" optional component",
];

/// Whether `wsl --status` says WSL2 is ready: exit code 0 and none of
/// [`WSL_NOT_READY`]. Pure, unit-tested.
pub fn wsl_ready(success: bool, output: &str) -> bool {
    success && !WSL_NOT_READY.iter().any(|m| output.contains(m))
}

/// `wsl.exe` writes UTF-16LE unless `WSL_UTF8=1` is honoured (older
/// versions); decodes both. Pure, unit-tested.
pub fn decode_wsl_output(bytes: &[u8]) -> String {
    if bytes.len() >= 2
        && bytes.iter().skip(1).step_by(2).filter(|b| **b == 0).count() * 2 >= bytes.len() / 2
    {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        return String::from_utf16_lossy(&units)
            .trim_start_matches('\u{feff}')
            .to_string();
    }
    String::from_utf8_lossy(bytes).into_owned()
}

/// Windows: `Some(hint)` if WSL2 is missing or not ready (then no
/// `podman machine init`). Elsewhere `None`.
pub async fn wsl_missing() -> Option<String> {
    #[cfg(windows)]
    {
        let mut cmd = tokio::process::Command::new(system32("wsl.exe"));
        cmd.arg("--status")
            .env("WSL_UTF8", "1")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .kill_on_drop(true);
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let ready = match tokio::time::timeout(WSL_TIMEOUT, cmd.output()).await {
            Ok(Ok(out)) => {
                let mut text = decode_wsl_output(&out.stdout);
                text.push('\n');
                text.push_str(&decode_wsl_output(&out.stderr));
                wsl_ready(out.status.success(), &text)
            }
            _ => false,
        };
        if !ready {
            return Some(format!("WSL2 ist nicht eingerichtet. {WSL_HINT}"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_user_folder_is_compared_without_case_and_trailing_slash() {
        assert!(same_dir(
            Path::new(r"C:\Users\Nutzer\AppData\Local\Programs\Podman\"),
            Path::new(r"c:\users\nutzer\appdata\local\programs\podman"),
        ));
        assert!(!same_dir(
            Path::new(r"C:\Program Files\RedHat\Podman"),
            Path::new(r"C:\Users\Nutzer\AppData\Local\Programs\Podman"),
        ));
    }

    #[test]
    fn podman_versions_are_parsed() {
        assert_eq!(
            parse_podman_version("podman version 5.8.6\n"),
            Some((5, 8, 6))
        );
        assert_eq!(
            parse_podman_version("podman.exe version 6.2.1-dev"),
            Some((6, 2, 1))
        );
        assert_eq!(parse_podman_version("podman version 6.2"), Some((6, 2, 0)));
        assert_eq!(parse_podman_version("kaputt"), None);
        assert!(parse_podman_version("podman version 5.8.6").unwrap() < MIN_PODMAN);
        assert!(parse_podman_version("podman version 6.2.1").unwrap() >= MIN_PODMAN);
        // The bundled Podman itself is new enough.
        assert!(parse_podman_version(PODMAN_VERSION).unwrap() >= MIN_PODMAN);
    }

    #[test]
    fn msiexec_arguments_are_the_documented_ones() {
        let args = msiexec_args(Path::new("C:/x/p.msi"), Path::new("C:/x/p.log"));
        let args: Vec<String> = args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            [
                "/package",
                "C:/x/p.msi",
                "/l*v",
                "C:/x/p.log",
                "/quiet",
                "MSIINSTALLPERUSER=1",
                "MACHINE_PROVIDER=wsl"
            ]
        );
    }

    #[test]
    fn machine_msiexec_arguments_are_the_documented_ones() {
        let args: Vec<String> =
            msiexec_machine_args(Path::new("C:/x/p.msi"), Path::new("C:/x/p.log"))
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
        assert_eq!(
            args,
            [
                "/package",
                "C:/x/p.msi",
                "/l*v",
                "C:/x/p.log",
                "/quiet",
                "ALLUSERS=1",
                "MACHINE_PROVIDER=wsl"
            ]
        );
    }

    #[test]
    fn install_scope_decides_per_user_machine_or_legacy() {
        let local = Path::new(r"C:\Users\Nutzer\AppData\Local");
        let scope = |p: &str, legacy: bool| install_scope(Path::new(p), Some(local), legacy);
        assert_eq!(
            scope(
                r"C:\Users\Nutzer\AppData\Local\Programs\Podman\podman.exe",
                false
            ),
            InstallScope::PerUser
        );
        // A per-user Podman stays per user even if a legacy key exists.
        assert_eq!(
            scope(
                r"c:\users\nutzer\appdata\local\programs\podman\podman.exe",
                true
            ),
            InstallScope::PerUser
        );
        assert_eq!(
            scope(r"C:\Program Files\Podman\podman.exe", false),
            InstallScope::PerMachine
        );
        assert_eq!(
            scope(r"C:\Program Files\RedHat\Podman\podman.exe", false),
            InstallScope::Legacy
        );
        assert_eq!(
            scope(r"C:\Program Files\Podman\podman.exe", true),
            InstallScope::Legacy
        );
        assert_eq!(
            install_scope(Path::new(r"C:\Tools\podman.exe"), None, false),
            InstallScope::PerMachine
        );
    }

    #[test]
    fn only_podman_older_than_6_2_is_outdated() {
        assert_eq!(
            outdated_info(Some((6, 2, 1)), InstallScope::PerUser, true),
            None
        );
        assert_eq!(
            outdated_info(Some((6, 3, 0)), InstallScope::PerMachine, true),
            None
        );
        assert_eq!(outdated_info(None, InstallScope::PerMachine, true), None);
        let o = outdated_info(Some((5, 8, 11)), InstallScope::PerMachine, false).unwrap();
        assert_eq!(o.found, "5.8.11");
        assert_eq!(o.target, PODMAN_VERSION);
        assert_eq!(o.scope, InstallScope::PerMachine);
        assert!(!o.upgrade_available);
        assert!(outdated_info(Some((6, 1, 9)), InstallScope::Legacy, true).is_some());
    }

    #[test]
    fn powershell_strings_are_quoted() {
        assert_eq!(ps_quote(r"C:\a b\x.msi"), r"'C:\a b\x.msi'");
        assert_eq!(ps_quote("O'Brien"), "'O''Brien'");
    }

    #[test]
    fn elevated_script_checks_the_copy_and_installs_for_all_users() {
        let msi = Path::new(r"C:\Users\O'Brien\AppData\Local\Code-Pruefer\podman\p.msi");
        let work = Path::new(r"C:\Windows\Temp\code-pruefer-podman-ab12");
        let s = elevated_script(msi, work, false);
        // Fresh folder, copy, hash of the copy, then msiexec on the copy.
        let order = [
            "New-Item -ItemType Directory",
            r"Copy-Item -LiteralPath 'C:\Users\O''Brien\AppData",
            "Get-FileHash -Algorithm SHA256 -LiteralPath $msi",
            MSI_SHA256,
            "'ALLUSERS=1','MACHINE_PROVIDER=wsl'",
            "exit $p.ExitCode",
        ];
        let mut at = 0;
        for part in order {
            let i = s[at..]
                .find(part)
                .unwrap_or_else(|| panic!("{part} fehlt nach {at}:\n{s}"));
            at += i + part.len();
        }
        assert!(!s.contains("MSIINSTALLPERUSER"), "{s}");
        assert!(!s.contains("/uninstall"), "{s}");
        assert!(s.contains(&format!("exit {EXIT_BAD_HASH}")));
        assert!(s.contains(&format!("catch {{ exit {EXIT_SCRIPT_FAILED} }}")));
        // The legacy setup.exe is removed before the MSI runs.
        let l = elevated_script(msi, work, true);
        let un = l.find("'/uninstall','/quiet'").expect("Deinstallation");
        assert!(un < l.find("msiexec.exe").unwrap());
        assert!(l.contains(LEGACY_BUNDLE_UPGRADE_CODE));
        assert!(l.contains(r"Test-Path 'HKLM:\SOFTWARE\Red Hat\Podman'"));
        assert!(l.contains(&format!("exit {EXIT_NO_LEGACY_UNINSTALLER}")));
    }

    #[test]
    fn runas_script_starts_the_encoded_script_elevated() {
        let outer = runas_script("exit 7");
        assert!(outer.contains("-Verb RunAs"));
        assert!(outer.contains(&encode_ps("exit 7")));
        assert!(outer.contains(&format!("catch {{ exit {EXIT_UAC_DECLINED} }}")));
        // UTF-16LE base64 as PowerShell expects for -EncodedCommand.
        assert_eq!(encode_ps("ab"), "YQBiAA==");
    }

    #[test]
    fn cli_exit_codes() {
        assert_eq!(cli_exit_code(&Ok(Installed::Done)), 0);
        assert_eq!(cli_exit_code(&Ok(Installed::RestartRequired)), 3010);
        assert_eq!(cli_exit_code(&Err("x".into())), 1);
    }

    #[test]
    fn machine_exit_codes() {
        let w = Path::new(r"C:\Windows\Temp\cp");
        assert_eq!(interpret_machine_exit(Some(0), w), Ok(Installed::Done));
        assert_eq!(
            interpret_machine_exit(Some(3010), w),
            Ok(Installed::RestartRequired)
        );
        assert!(interpret_machine_exit(Some(EXIT_UAC_DECLINED), w)
            .unwrap_err()
            .contains("Administrator-Abfrage"));
        assert!(interpret_machine_exit(Some(EXIT_BAD_HASH), w)
            .unwrap_err()
            .contains("Prüfsumme"));
        assert!(interpret_machine_exit(Some(EXIT_NO_LEGACY_UNINSTALLER), w)
            .unwrap_err()
            .contains("Einstellungen → Apps"));
        let e = interpret_machine_exit(Some(1603), w).unwrap_err();
        assert!(
            e.contains("1603") && e.contains("podman-install.log"),
            "{e}"
        );
    }

    #[test]
    fn msiexec_exit_codes() {
        let log = Path::new("p.log");
        assert_eq!(interpret_exit(Some(0), log), Ok(Installed::Done));
        assert_eq!(
            interpret_exit(Some(3010), log),
            Ok(Installed::RestartRequired)
        );
        assert_eq!(
            interpret_exit(Some(1641), log),
            Ok(Installed::RestartRequired)
        );
        assert!(interpret_exit(Some(1602), log)
            .unwrap_err()
            .contains("abgebrochen"));
        assert!(interpret_exit(Some(1618), log)
            .unwrap_err()
            .contains("andere Installation"));
        let e = interpret_exit(Some(1603), log).unwrap_err();
        assert!(e.contains("1603") && e.contains("p.log"), "{e}");
        assert!(interpret_exit(None, log).is_err());
    }

    #[test]
    fn wsl_status_is_parsed_like_podman() {
        assert!(wsl_ready(true, "Default Version: 2\n"));
        assert!(!wsl_ready(false, "Default Version: 2\n"));
        assert!(!wsl_ready(
            true,
            "The Windows Subsystem for Linux is not installed. You can install by running 'wsl.exe --install'."
        ));
        assert!(!wsl_ready(
            true,
            "Please enable the Virtual Machine Platform Windows feature and ensure virtualization is enabled in the BIOS."
        ));
    }

    #[test]
    fn wsl_output_in_utf16_and_utf8() {
        let utf16: Vec<u8> = "\u{feff}Standardversion: 2"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        assert_eq!(decode_wsl_output(&utf16), "Standardversion: 2");
        assert_eq!(decode_wsl_output("Version: 2".as_bytes()), "Version: 2");
        assert_eq!(decode_wsl_output(b""), "");
    }

    #[test]
    fn pin_matches_the_fetch_script() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let script =
            std::fs::read_to_string(root.join("scripts/fetch-podman-installer.sh")).unwrap();
        assert!(
            script.contains(&format!("version=\"{PODMAN_VERSION}\"")),
            "version in script"
        );
        assert!(script.contains(MSI_SHA256), "SHA-256 in script");
        assert!(script.contains(MSI_FILE), "file name in script");
        assert!(MSI_SHA256.len() == 64 && MSI_SHA256.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn no_installer_outside_windows() {
        if !cfg!(windows) {
            assert_eq!(bundled_installer(), None);
        }
    }
}
