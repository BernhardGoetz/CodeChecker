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
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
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
