//! Log file of the AI runtime (`ki-laufzeit.log` in the app's log folder,
//! on Windows `%LOCALAPPDATA%\de.bernhardgoetz.codepruefer\logs`).
//!
//! It records what the app does with llama-server (start, reuse, health
//! probes, hangs, exits with an explanation, restarts, kinds of errors)
//! and the server's own log lines at info level. It never contains task
//! texts, code, prompts or answers: the app logs none, and llama-server
//! writes request bodies only at debug level, which the app never enables
//! (`--log-verbosity 3`). Every line is redacted before it is written:
//! registered secrets (the API key) become `***`, the home directory `~`,
//! control characters are removed and lines are cut to
//! [`MAX_LINE_CHARS`]. The file is rotated at [`MAX_BYTES`] (one old
//! generation `ki-laufzeit.log.1`). Logging never panics and never fails
//! the caller; without [`init`] nothing is written.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// File name of the log in [`log_dir`].
pub const FILE_NAME: &str = "ki-laufzeit.log";
/// Size at which the file is rotated.
pub const MAX_BYTES: u64 = 5 * 1024 * 1024;
/// Longest line (characters, after redaction).
pub const MAX_LINE_CHARS: usize = 400;

static DIR: OnceLock<PathBuf> = OnceLock::new();
static FILE: Mutex<Option<RotatingFile>> = Mutex::new(None);
static SECRETS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Sets the log folder (called once at app start). The folder is created
/// on the first write.
pub fn init(dir: PathBuf) {
    if DIR.set(dir.clone()).is_ok() {
        if let Ok(mut f) = FILE.lock() {
            *f = Some(RotatingFile::new(dir.join(FILE_NAME), MAX_BYTES));
        }
    }
}

/// The log folder, if known.
pub fn log_dir() -> Option<PathBuf> {
    DIR.get().cloned()
}

/// Registers a value that must never appear in the file (API key).
pub fn add_secret(secret: &str) {
    if secret.is_empty() {
        return;
    }
    if let Ok(mut s) = SECRETS.lock() {
        if !s.iter().any(|x| x == secret) {
            s.push(secret.to_string());
        }
    }
}

/// Forgets a secret (server stopped; its key is never used again).
pub fn remove_secret(secret: &str) {
    if let Ok(mut s) = SECRETS.lock() {
        s.retain(|x| x != secret);
    }
}

/// An event of the app (`topic`: start, probe, exit, …).
pub fn event(topic: &str, msg: &str) {
    write(&format!("[{topic}] {msg}"));
}

/// A line llama-server wrote to stderr, tagged with its instance.
pub fn server_line(epoch: u64, line: &str) {
    write(&format!("[server#{epoch}] {line}"));
}

fn home_dir() -> Option<String> {
    static HOME: OnceLock<Option<String>> = OnceLock::new();
    HOME.get_or_init(|| {
        let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
        std::env::var(var)
            .ok()
            .map(|h| h.trim_end_matches(['/', '\\']).to_string())
            .filter(|h| h.len() > 1)
    })
    .clone()
}

/// Redacts one line with the registered secrets and the home directory.
pub fn redact(line: &str) -> String {
    let secrets = SECRETS.lock().map(|s| s.clone()).unwrap_or_default();
    redact_with(line, &secrets, home_dir().as_deref())
}

/// Pure redaction: secrets → `***`, `home` → `~`, control characters
/// removed (tabs become spaces), at most [`MAX_LINE_CHARS`] characters.
pub fn redact_with(line: &str, secrets: &[String], home: Option<&str>) -> String {
    let mut s = line.to_string();
    for secret in secrets.iter().filter(|x| !x.is_empty()) {
        s = s.replace(secret.as_str(), "***");
    }
    if let Some(h) = home.filter(|h| h.len() > 1) {
        s = s.replace(h, "~");
        // Windows paths also appear with forward slashes.
        if h.contains('\\') {
            s = s.replace(&h.replace('\\', "/"), "~");
        }
    }
    let cleaned: String = s
        .chars()
        .map(|c| if c == '\t' { ' ' } else { c })
        .filter(|c| !c.is_control())
        .collect();
    let trimmed = cleaned.trim_end();
    if trimmed.chars().count() > MAX_LINE_CHARS {
        let mut cut: String = trimmed.chars().take(MAX_LINE_CHARS - 1).collect();
        cut.push('…');
        cut
    } else {
        trimmed.to_string()
    }
}

fn timestamp() -> String {
    time::OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .ok()
        .and_then(|t| {
            t.format(&time::format_description::well_known::Rfc3339)
                .ok()
        })
        .unwrap_or_else(|| "?".into())
}

fn write(text: &str) {
    if DIR.get().is_none() {
        return;
    }
    let line = format!("{} {}\n", timestamp(), redact(text));
    if let Ok(mut f) = FILE.lock() {
        if let Some(f) = f.as_mut() {
            f.write_line(&line);
        }
    }
}

/// Append-only file with one old generation (`<name>.1`).
pub struct RotatingFile {
    path: PathBuf,
    max_bytes: u64,
    file: Option<File>,
    size: u64,
}

impl RotatingFile {
    pub fn new(path: PathBuf, max_bytes: u64) -> Self {
        Self {
            path,
            max_bytes,
            file: None,
            size: 0,
        }
    }

    fn old_path(&self) -> PathBuf {
        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(".1");
        self.path.with_file_name(name)
    }

    fn open(&mut self) -> Option<&mut File> {
        if self.file.is_none() {
            if let Some(dir) = self.path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let f = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
                .ok()?;
            self.size = f.metadata().map(|m| m.len()).unwrap_or(0);
            self.file = Some(f);
        }
        self.file.as_mut()
    }

    /// Moves the file to `<name>.1`; if that fails (Windows: file opened
    /// by another program), the file is emptied instead.
    fn rotate(&mut self) {
        self.file = None;
        let old = self.old_path();
        let _ = std::fs::remove_file(&old);
        if std::fs::rename(&self.path, &old).is_err() {
            if let Ok(f) = OpenOptions::new().write(true).open(&self.path) {
                let _ = f.set_len(0);
            }
        }
        self.size = 0;
    }

    /// Writes one line; errors are ignored (logging must never fail the
    /// app).
    pub fn write_line(&mut self, line: &str) {
        if self.open().is_none() {
            return;
        }
        if self.size > 0 && self.size + line.len() as u64 > self.max_bytes {
            self.rotate();
        }
        if let Some(f) = self.open() {
            if f.write_all(line.as_bytes()).is_ok() {
                self.size += line.len() as u64;
            } else {
                self.file = None;
            }
        }
    }
}

/// Path of the current log file (tests, README).
pub fn log_file(dir: &Path) -> PathBuf {
    dir.join(FILE_NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cp-applog-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn redaction_hides_secrets_home_and_control_characters() {
        let key = "a".repeat(64);
        let line = format!(
            "Authorization: Bearer {key}\tloading model '/home/anna/.local/share/x/m.gguf'\x1b[0m\r"
        );
        let r = redact_with(&line, std::slice::from_ref(&key), Some("/home/anna"));
        assert!(!r.contains(&key), "{r}");
        assert!(r.contains("Bearer ***"), "{r}");
        assert!(r.contains("'~/.local/share/x/m.gguf'"), "{r}");
        assert!(
            !r.contains('\x1b') && !r.contains('\r') && !r.contains('\t'),
            "{r}"
        );
        // Windows home, also with forward slashes.
        let r = redact_with(
            r"C:\Users\Anna\AppData\x and C:/Users/Anna/y",
            &[],
            Some(r"C:\Users\Anna"),
        );
        assert_eq!(r, r"~\AppData\x and ~/y");
        // Long lines are cut.
        let r = redact_with(&"x".repeat(1000), &[], None);
        assert_eq!(r.chars().count(), MAX_LINE_CHARS);
        assert!(r.ends_with('…'));
        // Empty secrets and a root "home" change nothing.
        assert_eq!(redact_with("a/b", &[String::new()], Some("/")), "a/b");
    }

    #[test]
    fn file_rotates_and_keeps_one_old_generation() {
        let dir = temp_dir("rotate");
        let path = log_file(&dir);
        let mut f = RotatingFile::new(path.clone(), 100);
        for i in 0..10 {
            f.write_line(&format!("zeile {i:02} {}\n", "x".repeat(20)));
        }
        let cur = std::fs::read_to_string(&path).unwrap();
        let old = std::fs::read_to_string(dir.join(format!("{FILE_NAME}.1"))).unwrap();
        assert!(cur.len() <= 100, "{cur}");
        assert!(old.len() <= 100, "{old}");
        assert!(cur.contains("zeile 09"), "{cur}");
        assert!(!cur.contains("zeile 00") && !old.contains("zeile 00"));
        // Only the two files.
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        // A file that already exists is appended to and its size counted.
        let mut g = RotatingFile::new(path.clone(), 10_000);
        g.write_line("neu\n");
        assert!(std::fs::read_to_string(&path).unwrap().ends_with("neu\n"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn unwritable_location_is_ignored() {
        let dir = temp_dir("blocked");
        std::fs::create_dir_all(&dir).unwrap();
        // The "folder" is a file: nothing can be created below it.
        let blocker = dir.join("datei");
        std::fs::write(&blocker, "x").unwrap();
        let mut f = RotatingFile::new(blocker.join("sub").join(FILE_NAME), 100);
        f.write_line("geht nicht\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn events_are_written_redacted_with_timestamp() {
        let dir = temp_dir("events");
        init(dir.clone());
        // Another test may have initialised it first: use the real folder.
        let dir = log_dir().unwrap();
        let key = format!("geheim{}", "b".repeat(58));
        add_secret(&key);
        event("start", &format!("Schlüssel {key} gesetzt"));
        server_line(7, &format!("srv  params_from_: key={key}"));
        remove_secret(&key);
        let text = std::fs::read_to_string(log_file(&dir)).unwrap();
        assert!(!text.contains(&key), "{text}");
        let line = text
            .lines()
            .find(|l| l.contains("[start] Schlüssel *** gesetzt"))
            .unwrap();
        // 2026-12-13T10:00:00Z [start] …
        assert!(
            line.as_bytes()[4] == b'-' && line.contains("Z [start]"),
            "{line}"
        );
        assert!(
            text.contains("[server#7] srv  params_from_: key=***"),
            "{text}"
        );
    }
}
