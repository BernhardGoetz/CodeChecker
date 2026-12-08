//! Import of a submission from files, a folder or a ZIP file (chosen in
//! the backend dialog or dropped onto the window, see `picker.rs`).
//!
//! Safety rules: symbolic links (and Windows junctions) are never followed,
//! a ZIP is only read in memory (nothing is extracted to disk) and is
//! rejected as a whole if an entry has an absolute path, a drive letter or
//! `..`; sizes and counts are checked before anything is decompressed and
//! no entry is ever read beyond the limit (zip bombs). Hidden files,
//! `__MACOSX` and build folders are ignored; files that are not source
//! files are listed as skipped. The resulting paths go through the same
//! checks as a run (`runner::sources::normalize`). Pure apart from file
//! reads, unit-tested.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::Path;

use serde::Serialize;

use crate::picker::PickKind;
use crate::runner::compare::normalize_newlines;
use crate::runner::java;
use crate::runner::languages::{self, LanguageConfig, LANGUAGES};
use crate::runner::sources::{self, SourceFile, MAX_DEPTH, MAX_FILES, MAX_TOTAL_BYTES};

/// At most this many directory or ZIP entries are examined.
pub const MAX_ENTRIES: usize = 2000;
/// Largest accepted ZIP file.
pub const MAX_ZIP_BYTES: u64 = 10 * 1024 * 1024;
/// Folder levels below the chosen folder that are searched (one more than
/// allowed in a submission, so a wrapping folder can still be removed).
const MAX_WALK_DEPTH: usize = MAX_DEPTH + 1;
/// At most this many skipped entries are listed (the rest is counted).
pub const MAX_SKIPPED_LISTED: usize = 100;

/// Folders that never contain the submission's sources (build output,
/// virtual environments with installed packages); skipped with one note
/// per folder.
const BUILD_DIRS: &[&str] = &[
    "out",
    "bin",
    "build",
    "target",
    "node_modules",
    "venv",
    "env",
    "site-packages",
    "__pypackages__",
];

/// A file or folder that was not imported, with the German reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Skipped {
    pub path: String,
    pub reason: String,
}

/// Result of `import_sources`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedSources {
    /// Language of the imported files (the frontend switches to it).
    pub language: String,
    /// Checked source files (valid paths, LF line breaks, no BOM).
    pub files: Vec<SourceFile>,
    /// Files and folders that were left out, with reasons.
    pub skipped: Vec<Skipped>,
    /// Further German notes (encoding, removed folder, renamed file).
    pub notes: Vec<String>,
}

/// A source file before decoding; `path` is relative with `/` and may
/// still contain characters a submission does not allow.
#[derive(Debug)]
struct Raw {
    path: String,
    bytes: Vec<u8>,
}

#[derive(Default)]
struct Collector {
    raws: Vec<Raw>,
    skipped: Vec<Skipped>,
    /// Folders already reported as skipped (one note per folder).
    reported: BTreeSet<String>,
    /// Source files whose extension was written in capitals (old → new).
    renamed: Vec<(String, String)>,
    examined: usize,
    total: usize,
}

impl Collector {
    fn skip(&mut self, path: impl Into<String>, reason: impl Into<String>) {
        self.skipped.push(Skipped {
            path: path.into(),
            reason: reason.into(),
        });
    }

    fn examine(&mut self) -> Result<(), String> {
        self.examined += 1;
        if self.examined > MAX_ENTRIES {
            return Err(format!(
                "Die Auswahl enthält zu viele Dateien (über {MAX_ENTRIES}). Bitte nur den \
                 Projektordner der Abgabe wählen."
            ));
        }
        Ok(())
    }

    /// Counts a source file of `len` bytes against the limits.
    fn reserve(&mut self, len: u64) -> Result<(), String> {
        if self.raws.len() >= MAX_FILES {
            return Err(too_many_files());
        }
        let len = usize::try_from(len).unwrap_or(usize::MAX);
        if self.total.saturating_add(len) > MAX_TOTAL_BYTES {
            return Err(too_large());
        }
        Ok(())
    }

    fn add(&mut self, path: String, bytes: Vec<u8>) -> Result<(), String> {
        self.total += bytes.len();
        if self.total > MAX_TOTAL_BYTES {
            return Err(too_large());
        }
        self.raws.push(Raw { path, bytes });
        Ok(())
    }
}

fn too_many_files() -> String {
    format!("Zu viele Quelltextdateien – höchstens {MAX_FILES} pro Abgabe.")
}

fn too_large() -> String {
    format!(
        "Die Quelltextdateien sind zusammen zu groß (höchstens {} MB pro Abgabe).",
        MAX_TOTAL_BYTES / (1024 * 1024)
    )
}

/// What to do with an entry, decided by its path alone.
#[derive(Debug)]
enum Class {
    /// Hidden or system entry (`.git`, `.DS_Store`, `__MACOSX`,
    /// `__pycache__`): ignored without a note.
    Ignore,
    /// Inside a build folder: one note for the folder (its path).
    BuildDir(String),
    /// Not a source file: listed with the reason.
    Skip(String),
    /// Source file of a language.
    Source(&'static LanguageConfig),
}

fn is_system_name(name: &str) -> bool {
    name.starts_with('.') || name == "__MACOSX" || name == "__pycache__"
}

/// Classifies a file by its relative path (`/`-separated).
fn classify(path: &str) -> Class {
    let segments: Vec<&str> = path.split('/').collect();
    let (file, dirs) = segments.split_last().expect("split never empty");
    for (i, dir) in dirs.iter().enumerate() {
        if is_system_name(dir) {
            return Class::Ignore;
        }
        if BUILD_DIRS.contains(dir) {
            return Class::BuildDir(format!("{}/", segments[..=i].join("/")));
        }
    }
    if is_system_name(file) || file.eq_ignore_ascii_case("Thumbs.db") {
        return Class::Ignore;
    }
    let ext = file.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    if let Some(lang) = LANGUAGES
        .iter()
        .find(|l| l.extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)))
    {
        return Class::Source(lang);
    }
    Class::Skip(match ext.to_ascii_lowercase().as_str() {
        "class" | "pyc" | "pyo" | "jar" => "übersetzte Datei – nur Quelltext wird geprüft".into(),
        "zip" => "ZIP-Datei – bitte einzeln über „Öffnen → ZIP-Datei …“ laden".into(),
        _ => "keine Quelltextdatei (nur .java und .py werden übernommen)".into(),
    })
}

/// `path` with its extension in lower case (`HALLO.JAVA` → `HALLO.java`).
fn lower_extension(path: &str) -> String {
    match path.rsplit_once('.') {
        Some((stem, ext)) if !stem.ends_with('/') => format!("{stem}.{}", ext.to_ascii_lowercase()),
        _ => path.to_string(),
    }
}

/// Handles one file entry: ignores, skips or reads it via `read` (called
/// with the remaining byte budget plus one; a read error skips the file).
/// Errors are limits that stop the whole import.
fn take_file(
    col: &mut Collector,
    path: &str,
    declared: u64,
    read: impl FnOnce(u64) -> std::io::Result<Vec<u8>>,
) -> Result<(), String> {
    match classify(path) {
        Class::Ignore => Ok(()),
        Class::BuildDir(dir) => {
            if col.reported.insert(dir.clone()) {
                col.skip(dir, "Build- oder Systemordner – ignoriert");
            }
            Ok(())
        }
        Class::Skip(reason) => {
            col.skip(path, reason);
            Ok(())
        }
        Class::Source(_) => {
            col.reserve(declared)?;
            let budget = (MAX_TOTAL_BYTES - col.total) as u64 + 1;
            let bytes = match read(budget) {
                Ok(b) => b,
                Err(e) => {
                    col.skip(path, format!("nicht lesbar ({e})"));
                    return Ok(());
                }
            };
            let fixed = lower_extension(path);
            if fixed != path {
                col.renamed.push((path.to_string(), fixed.clone()));
            }
            col.add(fixed, bytes)
        }
    }
}

/// Reads at most `limit` bytes of a file.
fn read_limited(path: &Path, limit: u64) -> std::io::Result<Vec<u8>> {
    let mut data = Vec::new();
    File::open(path)?.take(limit).read_to_end(&mut data)?;
    Ok(data)
}

/// Like [`read_limited`] for a file found while walking a folder: the
/// entry may have been replaced since it was checked, so a link is not
/// followed (Unix: `O_NOFOLLOW`) and only a regular file is read (a FIFO
/// would block, a device never end).
fn read_walked_file(path: &Path, limit: u64) -> std::io::Result<Vec<u8>> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::other("keine normale Datei"));
    }
    let mut data = Vec::new();
    file.take(limit).read_to_end(&mut data)?;
    Ok(data)
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

/// A symbolic link; never followed. On Windows `is_symlink` is true for
/// all name-surrogate reparse points, i.e. symbolic links and junctions,
/// but not for OneDrive placeholders (whose files must stay readable).
fn is_link(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

/// Reads `dir` recursively; paths get `prefix` (empty or ending in `/`).
fn walk(col: &mut Collector, dir: &Path, prefix: &str, depth: usize) -> Result<(), String> {
    // Never more entries than the remaining budget plus one (a huge folder
    // is not listed completely before the limit applies).
    let budget = MAX_ENTRIES.saturating_sub(col.examined) + 1;
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| {
            format!(
                "Der Ordner „{}“ konnte nicht gelesen werden: {e}",
                display_name(dir)
            )
        })?
        .take(budget)
        .filter_map(|e| match e {
            Ok(e) => Some(e),
            Err(e) => {
                col.skip(format!("{prefix}…"), format!("Eintrag nicht lesbar ({e})"));
                None
            }
        })
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        col.examine()?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = format!("{prefix}{name}");
        let Ok(meta) = fs::symlink_metadata(entry.path()) else {
            col.skip(rel, "nicht lesbar");
            continue;
        };
        if is_link(&meta) {
            if !is_system_name(&name) {
                col.skip(rel, "Verknüpfung (symbolischer Link) – ignoriert");
            }
            continue;
        }
        if meta.is_dir() {
            if is_system_name(&name) {
                continue;
            }
            if BUILD_DIRS.contains(&name.as_str()) {
                col.skip(format!("{rel}/"), "Build- oder Systemordner – ignoriert");
                continue;
            }
            // Files inside would have depth + 2 path segments.
            if depth + 2 > MAX_WALK_DEPTH {
                col.skip(format!("{rel}/"), "zu tief verschachtelt – ignoriert");
                continue;
            }
            walk(col, &entry.path(), &format!("{rel}/"), depth + 1)?;
        } else if meta.is_file() {
            let path = entry.path();
            take_file(col, &rel, meta.len(), |limit| {
                read_walked_file(&path, limit)
            })?;
        } else if !is_system_name(&name) {
            col.skip(rel, "keine normale Datei – ignoriert");
        }
    }
    Ok(())
}

/// Path of a ZIP entry with `/` as separator, or an error if it could
/// escape (absolute, drive letter, `..`, NUL).
fn zip_entry_path(raw: &str, enclosed: bool) -> Result<String, String> {
    let name = raw.replace('\\', "/");
    let bytes = name.as_bytes();
    let unsafe_path = !enclosed
        || name.starts_with('/')
        || name.contains('\0')
        || (bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic())
        || name.split('/').any(|s| s == "..");
    if unsafe_path {
        return Err(format!(
            "Die ZIP-Datei enthält einen unsicheren Pfad („{raw}“) und wird nicht geöffnet."
        ));
    }
    Ok(name)
}

/// Reads the source files of a ZIP file (in memory only).
fn read_zip(col: &mut Collector, path: &Path) -> Result<(), String> {
    let name = display_name(path);
    let size = fs::metadata(path)
        .map_err(|e| format!("„{name}“ konnte nicht gelesen werden: {e}"))?
        .len();
    if size > MAX_ZIP_BYTES {
        return Err(format!(
            "Die ZIP-Datei ist zu groß (höchstens {} MB).",
            MAX_ZIP_BYTES / (1024 * 1024)
        ));
    }
    let bytes = read_limited(path, MAX_ZIP_BYTES + 1)
        .map_err(|e| format!("„{name}“ konnte nicht gelesen werden: {e}"))?;
    if bytes.len() as u64 > MAX_ZIP_BYTES {
        return Err("Die ZIP-Datei ist zu groß.".into());
    }
    read_zip_bytes(col, &bytes)
}

fn read_zip_bytes(col: &mut Collector, bytes: &[u8]) -> Result<(), String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| format!("Die Datei ist keine gültige ZIP-Datei ({e})."))?;
    if archive.len() > MAX_ENTRIES {
        return Err(format!(
            "Die ZIP-Datei enthält zu viele Einträge (über {MAX_ENTRIES})."
        ));
    }
    // Pass 1: names, types and declared sizes only (nothing decompressed).
    let mut wanted: Vec<(usize, String)> = Vec::new();
    let mut declared_total: u64 = 0;
    for i in 0..archive.len() {
        col.examine()?;
        let entry = archive
            .by_index_raw(i)
            .map_err(|e| format!("Die ZIP-Datei ist beschädigt ({e})."))?;
        let raw = entry
            .name()
            .map_err(|e| format!("Die ZIP-Datei enthält einen ungültigen Namen ({e})."))?
            .into_owned();
        let path = zip_entry_path(&raw, entry.enclosed_name().is_some())?;
        if entry.is_dir() || path.ends_with('/') {
            continue;
        }
        if path.split('/').count() > MAX_WALK_DEPTH {
            col.skip(path, "zu tief verschachtelt – ignoriert");
            continue;
        }
        let class = classify(&path);
        if entry.is_symlink() {
            if !matches!(class, Class::Ignore) {
                col.skip(path, "Verknüpfung (symbolischer Link) – ignoriert");
            }
            continue;
        }
        if matches!(class, Class::Source(_)) {
            if entry.encrypted() {
                col.skip(path, "verschlüsselt – kann nicht gelesen werden");
                continue;
            }
            if wanted.len() >= MAX_FILES {
                return Err(too_many_files());
            }
            declared_total = declared_total.saturating_add(entry.size());
            if declared_total > MAX_TOTAL_BYTES as u64 {
                return Err(too_large());
            }
            wanted.push((i, path));
        } else {
            // Skipped/ignored entries are never read.
            take_file(col, &path, 0, |_| Ok(Vec::new()))?;
        }
    }
    // Pass 2: decompress the source files, never beyond the budget (the
    // declared sizes may lie).
    for (i, path) in wanted {
        let entry = match archive.by_index(i) {
            Ok(e) => e,
            Err(e) => {
                col.skip(path, format!("nicht lesbar ({e})"));
                continue;
            }
        };
        take_file(col, &path, 0, |limit| {
            let mut data = Vec::new();
            entry.take(limit).read_to_end(&mut data)?;
            Ok(data)
        })?;
    }
    Ok(())
}

/// Text of a file: UTF-8 (or UTF-16 with BOM); otherwise Windows-1252 with
/// a note. `None` for binary files (NUL characters).
fn decode(bytes: &[u8]) -> Option<(String, bool)> {
    let (text, fallback) = if let Some((enc, bom)) = encoding_rs::Encoding::for_bom(bytes) {
        let (text, _) = enc.decode_without_bom_handling(&bytes[bom..]);
        (text.into_owned(), false)
    } else {
        match std::str::from_utf8(bytes) {
            Ok(s) => (s.to_string(), false),
            Err(_) => {
                let (text, _) = encoding_rs::WINDOWS_1252.decode_without_bom_handling(bytes);
                (text.into_owned(), true)
            }
        }
    };
    if text.contains('\0') {
        return None;
    }
    Some((normalize_newlines(&text), fallback))
}

/// Language of the import: the only one with files, otherwise the current
/// one if it has files, otherwise the one with the most files.
fn choose_language(current: &str, files: &[(String, String)]) -> Option<&'static LanguageConfig> {
    let count = |l: &LanguageConfig| {
        files
            .iter()
            .filter(|(p, _)| matches!(classify(p), Class::Source(x) if x.id == l.id))
            .count()
    };
    let with_files: Vec<_> = LANGUAGES.iter().filter(|l| count(l) > 0).collect();
    match with_files.as_slice() {
        [] => None,
        [one] => Some(one),
        many => many
            .iter()
            .find(|l| l.id == current)
            .or_else(|| many.iter().max_by_key(|l| count(l)))
            .copied(),
    }
}

/// Folder of a path (`a/b/C.java` → `a/b`, `C.java` → ``).
fn parent(path: &str) -> &str {
    path.rsplit_once('/').map(|(d, _)| d).unwrap_or("")
}

fn segments(path: &str) -> Vec<&str> {
    if path.is_empty() {
        Vec::new()
    } else {
        path.split('/').collect()
    }
}

/// Common leading folders of all `dirs`.
fn common_prefix(dirs: &[&str]) -> Vec<String> {
    let mut iter = dirs.iter().map(|d| segments(d));
    let Some(first) = iter.next() else {
        return Vec::new();
    };
    let mut common: Vec<&str> = first;
    for segs in iter {
        let n = common.iter().zip(&segs).take_while(|(a, b)| a == b).count();
        common.truncate(n);
    }
    common.into_iter().map(String::from).collect()
}

/// Folder prefix shared by all files that is not part of the program
/// (e.g. `Übung 1/` or `Abgabe/src/`), or `None`.
///
/// Java: the source root of a file is its folder minus the package folders
/// (`Abgabe/src/bank/Konto.java` with `package bank;` → `Abgabe/src`); the
/// common prefix of all source roots is removed, package folders stay.
/// Python: a common first folder is removed as long as it is no package
/// (no `__init__.py` directly inside) and no file imports it.
fn removable_root(lang: &LanguageConfig, files: &[(String, String)]) -> Option<String> {
    let prefix = if lang.id == "java" {
        let roots: Vec<String> = files
            .iter()
            .map(|(path, code)| {
                let dir = parent(path);
                match java::analyze(code).package {
                    Some(pkg) => {
                        let pkg_dir = pkg.replace('.', "/");
                        if dir == pkg_dir {
                            String::new()
                        } else if let Some(root) = dir.strip_suffix(&format!("/{pkg_dir}")) {
                            root.to_string()
                        } else {
                            dir.to_string()
                        }
                    }
                    None => dir.to_string(),
                }
            })
            .collect();
        let refs: Vec<&str> = roots.iter().map(String::as_str).collect();
        common_prefix(&refs)
    } else {
        let mut prefix: Vec<String> = Vec::new();
        loop {
            let rest: Vec<&str> = files
                .iter()
                .map(|(p, _)| {
                    let skip: usize = prefix.iter().map(|s| s.len() + 1).sum();
                    &p[skip..]
                })
                .collect();
            let dirs: Vec<&str> = rest.iter().map(|p| parent(p)).collect();
            let Some(first) = common_prefix(&dirs).into_iter().next() else {
                break;
            };
            let is_package = rest.iter().any(|p| *p == format!("{first}/__init__.py"));
            let imported = files.iter().any(|(_, code)| python_imports(code, &first));
            if is_package || imported {
                break;
            }
            prefix.push(first);
        }
        prefix
    };
    (!prefix.is_empty()).then(|| format!("{}/", prefix.join("/")))
}

/// Whether a Python source imports the top-level module `name`
/// (`import name`, `import name.x`, `from name import …`, `from name.x …`).
fn python_imports(code: &str, name: &str) -> bool {
    code.lines().any(|line| {
        let line = line.trim_start();
        let rest = line
            .strip_prefix("import ")
            .or_else(|| line.strip_prefix("from "));
        rest.is_some_and(|rest| {
            rest.split(',').any(|part| {
                let module = part.trim_start();
                module
                    .strip_prefix(name)
                    .is_some_and(|after| after.is_empty() || after.starts_with(['.', ' ', '\t']))
            })
        })
    })
}

/// Turns the collected files into the result for `current` (the language
/// selected in the app).
fn finish(col: Collector, current: &str) -> Result<ImportedSources, String> {
    let Collector {
        raws,
        mut skipped,
        renamed,
        ..
    } = col;
    let mut notes = Vec::new();
    if !renamed.is_empty() {
        let list: Vec<String> = renamed.iter().map(|(a, b)| format!("{a} → {b}")).collect();
        notes.push(format!("Endung kleingeschrieben: {}.", list.join(", ")));
    }
    let mut decoded: Vec<(String, String)> = Vec::new();
    let mut cp1252: Vec<String> = Vec::new();
    for raw in raws {
        match decode(&raw.bytes) {
            Some((text, fallback)) => {
                if fallback {
                    cp1252.push(raw.path.clone());
                }
                decoded.push((raw.path, text));
            }
            None => skipped.push(Skipped {
                path: raw.path,
                reason: "keine Textdatei (enthält Binärdaten)".into(),
            }),
        }
    }
    let Some(lang) = choose_language(current, &decoded) else {
        let mut msg = "Keine Quelltextdateien gefunden (übernommen werden nur .java- und \
                       .py-Dateien)."
            .to_string();
        if !skipped.is_empty() {
            let names: Vec<&str> = skipped.iter().take(5).map(|s| s.path.as_str()).collect();
            let more = if skipped.len() > 5 { ", …" } else { "" };
            msg.push_str(&format!(" Übersprungen: {}{more}.", names.join(", ")));
        }
        return Err(msg);
    };
    let (mut files, other): (Vec<_>, Vec<_>) = decoded
        .into_iter()
        .partition(|(p, _)| matches!(classify(p), Class::Source(l) if l.id == lang.id));
    for (path, _) in other {
        let other_name = match classify(&path) {
            Class::Source(l) => l.name,
            _ => "eine andere Sprache",
        };
        skipped.push(Skipped {
            path,
            reason: format!("Datei für {other_name} – übernommen wird {}", lang.name),
        });
    }
    if let Some(root) = removable_root(lang, &files) {
        for (path, _) in &mut files {
            *path = path[root.len()..].to_string();
        }
        notes.push(format!(
            "Der gemeinsame Ordner „{}“ wurde entfernt; die Pfade beginnen darunter.",
            root.trim_end_matches('/')
        ));
        for p in &mut cp1252 {
            if let Some(rest) = p.strip_prefix(&root) {
                *p = rest.to_string();
            }
        }
    }
    // One file: its name does not matter (a run uses the single-file path),
    // so an unusable name is replaced instead of rejecting the file.
    if let [(path, code)] = files.as_mut_slice() {
        if let Err(reason) = sources::validate_path(path, lang) {
            let (entry, _) = lang.entry(code);
            let new = lang.source_file_for(&entry);
            notes.push(format!(
                "„{path}“ heißt im Editor „{new}“ ({}).",
                reason.trim_end_matches('.')
            ));
            *path = new;
        }
    }
    if !cp1252.is_empty() {
        notes.push(format!(
            "Nicht als UTF-8 gespeichert, daher als Windows-1252 gelesen: {}. Bitte Umlaute und \
             Sonderzeichen prüfen.",
            cp1252.join(", ")
        ));
    }
    let list: Vec<SourceFile> = files
        .into_iter()
        .map(|(p, c)| SourceFile::new(p, c))
        .collect();
    let files = sources::normalize(lang, "", &list).map_err(|e| {
        format!("Import nicht möglich: {e} Bitte die Datei bzw. den Ordner umbenennen und erneut öffnen.")
    })?;
    if skipped.len() > MAX_SKIPPED_LISTED {
        let rest = skipped.len() - MAX_SKIPPED_LISTED;
        skipped.truncate(MAX_SKIPPED_LISTED);
        skipped.push(Skipped {
            path: "…".into(),
            reason: format!("{rest} weitere Einträge übersprungen"),
        });
    }
    Ok(ImportedSources {
        language: lang.id.to_string(),
        files,
        skipped,
        notes,
    })
}

fn is_zip(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
}

/// Imports the selection `paths` of `kind` for the language `current`
/// (only a preference: the language of the files wins).
pub fn import(
    kind: PickKind,
    paths: &[std::path::PathBuf],
    current: &str,
) -> Result<ImportedSources, String> {
    if languages::get(current).is_none() {
        return Err(format!("Unbekannte Sprache: {current}"));
    }
    let mut col = Collector::default();
    match (kind, paths) {
        (_, []) => return Err("Keine Datei ausgewählt.".into()),
        (PickKind::SourceZip, [zip]) => read_zip(&mut col, zip)?,
        (PickKind::SourceFolder, [dir]) => walk(&mut col, dir, "", 0)?,
        (PickKind::SourceFiles | PickKind::Dropped, [one]) if one.is_dir() => {
            walk(&mut col, one, "", 0)?
        }
        (PickKind::SourceFiles | PickKind::Dropped, [one]) if is_zip(one) => {
            read_zip(&mut col, one)?
        }
        (PickKind::SourceFiles | PickKind::Dropped, many) => {
            for path in many {
                col.examine()?;
                let name = display_name(path);
                // Chosen or dropped by the user: links are followed here.
                let meta = fs::metadata(path)
                    .map_err(|e| format!("„{name}“ konnte nicht gelesen werden: {e}"))?;
                if meta.is_dir() {
                    walk(&mut col, path, &format!("{name}/"), 1)?;
                } else {
                    take_file(&mut col, &name, meta.len(), |limit| {
                        read_limited(path, limit)
                    })?;
                }
            }
        }
        _ => return Err("Die Auswahl passt nicht zu dieser Aktion.".into()),
    }
    finish(col, current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;

    use zip::write::SimpleFileOptions;

    fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            let opts =
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            for (name, data) in entries {
                if name.ends_with('/') {
                    z.add_directory(*name, opts).unwrap();
                } else {
                    z.start_file(*name, opts).unwrap();
                    z.write_all(data).unwrap();
                }
            }
            z.finish().unwrap();
        }
        buf.into_inner()
    }

    fn from_zip(bytes: &[u8], current: &str) -> Result<ImportedSources, String> {
        let mut col = Collector::default();
        read_zip_bytes(&mut col, bytes)?;
        finish(col, current)
    }

    fn paths(r: &ImportedSources) -> Vec<&str> {
        r.files.iter().map(|f| f.path.as_str()).collect()
    }

    const MAIN_JAVA: &[u8] = b"package app;\nimport bank.Konto;\npublic class Main { public static void main(String[] a) {} }\n";
    const KONTO_JAVA: &[u8] = b"package bank;\npublic class Konto {}\n";

    #[test]
    fn zip_with_wrapping_folder_with_umlaut_and_space() {
        let bytes = zip_of(&[
            ("Übung 1/", b""),
            ("Übung 1/app/Main.java", MAIN_JAVA),
            ("Übung 1/bank/Konto.java", KONTO_JAVA),
            ("Übung 1/notizen.txt", b"x"),
            ("__MACOSX/Übung 1/._Main.java", b"junk"),
            ("Übung 1/.DS_Store", b"junk"),
            ("Übung 1/out/production/Main.class", b"\xca\xfe"),
        ]);
        let r = from_zip(&bytes, "python").unwrap();
        assert_eq!(r.language, "java");
        assert_eq!(paths(&r), ["app/Main.java", "bank/Konto.java"]);
        assert_eq!(
            r.skipped,
            vec![
                Skipped {
                    path: "Übung 1/notizen.txt".into(),
                    reason: "keine Quelltextdatei (nur .java und .py werden übernommen)".into()
                },
                Skipped {
                    path: "Übung 1/out/".into(),
                    reason: "Build- oder Systemordner – ignoriert".into()
                },
            ]
        );
        assert!(
            r.notes[0].contains("„Übung 1“ wurde entfernt"),
            "{:?}",
            r.notes
        );
    }

    #[test]
    fn java_package_folders_are_kept_and_src_folders_removed() {
        // Only package folders: nothing is removed.
        let r = from_zip(
            &zip_of(&[
                ("bank/Konto.java", KONTO_JAVA),
                ("bank/Main.java", b"package bank;\nclass Main {}\n"),
            ]),
            "java",
        )
        .unwrap();
        assert_eq!(paths(&r), ["bank/Konto.java", "bank/Main.java"]);
        assert!(r.notes.is_empty());
        // Abgabe/src/ around the package folders is removed.
        let r = from_zip(
            &zip_of(&[
                ("Abgabe/src/app/Main.java", MAIN_JAVA),
                ("Abgabe/src/bank/Konto.java", KONTO_JAVA),
            ]),
            "java",
        )
        .unwrap();
        assert_eq!(paths(&r), ["app/Main.java", "bank/Konto.java"]);
    }

    #[test]
    fn python_wrapping_folder_is_removed_but_not_packages() {
        let r = from_zip(
            &zip_of(&[
                ("Abgabe Max/main.py", b"from geometrie import punkt\n"),
                ("Abgabe Max/geometrie/__init__.py", b""),
                ("Abgabe Max/geometrie/punkt.py", b"X = 1\n"),
            ]),
            "python",
        )
        .unwrap();
        assert_eq!(
            paths(&r),
            ["main.py", "geometrie/__init__.py", "geometrie/punkt.py"]
        );
        // A package (with __init__.py) is never removed.
        let r = from_zip(
            &zip_of(&[
                ("geometrie/__init__.py", b""),
                ("geometrie/punkt.py", b"X = 1\n"),
            ]),
            "python",
        )
        .unwrap();
        assert_eq!(paths(&r), ["geometrie/__init__.py", "geometrie/punkt.py"]);
        // A namespace package that is imported is kept as well.
        let r = from_zip(
            &zip_of(&[
                ("app/main.py", b"from app import util\n"),
                ("app/util.py", b"X = 1\n"),
            ]),
            "python",
        )
        .unwrap();
        assert_eq!(paths(&r), ["app/main.py", "app/util.py"]);
    }

    #[test]
    fn python_imports_detection() {
        assert!(python_imports("import app\n", "app"));
        assert!(python_imports("  from app.x import y\n", "app"));
        assert!(python_imports("import os, app\n", "app"));
        assert!(!python_imports("import apple\n", "app"));
        assert!(!python_imports("# import app\n", "app"));
    }

    #[test]
    fn zip_slip_and_absolute_paths_reject_the_archive() {
        for evil in [
            "../evil.py",
            "a/../../evil.py",
            "/abs.py",
            "C:\\x.py",
            "C:/x.py",
            "a\\..\\..\\x.py",
        ] {
            let e = from_zip(
                &zip_of(&[("ok.py", b"x = 1\n"), (evil, b"x = 1\n")]),
                "python",
            )
            .unwrap_err();
            assert!(e.contains("unsicheren Pfad"), "{evil}: {e}");
        }
    }

    #[test]
    fn windows_backslashes_become_slashes() {
        let r = from_zip(
            &zip_of(&[
                ("pkg\\__init__.py", b""),
                ("pkg\\mod.py", b"X = 1\n"),
                ("main.py", b"import pkg.mod\n"),
            ]),
            "python",
        )
        .unwrap();
        assert_eq!(paths(&r), ["pkg/__init__.py", "pkg/mod.py", "main.py"]);
    }

    #[test]
    fn symlink_entries_are_skipped() {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default();
            z.add_symlink("link.py", "/etc/passwd", opts).unwrap();
            z.start_file("main.py", opts).unwrap();
            z.write_all(b"print(1)\n").unwrap();
            z.finish().unwrap();
        }
        let r = from_zip(&buf.into_inner(), "python").unwrap();
        assert_eq!(paths(&r), ["main.py"]);
        assert_eq!(r.skipped[0].path, "link.py");
        assert!(r.skipped[0].reason.contains("symbolischer Link"));
    }

    #[test]
    fn zip_bomb_by_size_is_rejected_before_and_while_reading() {
        // Highly compressible: 2 MB of spaces → declared size too large.
        let big = vec![b' '; 2 * 1024 * 1024];
        let e = from_zip(&zip_of(&[("main.py", &big)]), "python").unwrap_err();
        assert!(e.contains("zu groß"), "{e}");
        // Several files, together over 1 MB.
        let part = vec![b'#'; 400 * 1024];
        let e = from_zip(
            &zip_of(&[("a.py", &part), ("b.py", &part), ("c.py", &part)]),
            "python",
        )
        .unwrap_err();
        assert!(e.contains("zu groß"), "{e}");
    }

    #[test]
    fn lying_declared_size_is_caught_while_reading() {
        // Patch the declared uncompressed size (central directory) to 1 byte.
        let big = vec![b'#'; 1024 * 1024 + 10];
        let mut bytes = zip_of(&[("main.py", &big)]);
        let cd = bytes
            .windows(4)
            .rposition(|w| w == [0x50, 0x4b, 0x01, 0x02])
            .unwrap();
        bytes[cd + 24..cd + 28].copy_from_slice(&1u32.to_le_bytes());
        // Either the limit stops the import, or the entry is unreadable
        // (skipped); never more than 1 MB is taken.
        match from_zip(&bytes, "python") {
            Err(e) => assert!(
                e.contains("zu groß") || e.contains("Keine Quelltextdateien"),
                "{e}"
            ),
            Ok(r) => panic!(
                "imported {:?}",
                r.files.iter().map(|f| f.content.len()).collect::<Vec<_>>()
            ),
        }
    }

    #[test]
    fn too_deep_zip_entries_are_skipped() {
        let deep = "a/b/c/d/e/f/g/h/i/x.py";
        let r = from_zip(&zip_of(&[("main.py", b"\n"), (deep, b"\n")]), "python").unwrap();
        assert_eq!(paths(&r), ["main.py"]);
        assert_eq!(r.skipped[0].path, deep);
        assert!(r.skipped[0].reason.contains("zu tief"));
        // Nine segments are fine when a wrapping folder is removed.
        let r = from_zip(
            &zip_of(&[("w/a/b/c/d/e/f/g/x.py", b"\n"), ("w/main.py", b"\n")]),
            "python",
        )
        .unwrap();
        assert_eq!(paths(&r), ["a/b/c/d/e/f/g/x.py", "main.py"]);
    }

    #[test]
    fn upper_case_extensions_are_accepted() {
        let r = from_zip(
            &zip_of(&[(
                "HALLO.JAVA",
                b"public class HALLO { public static void main(String[] a) {} }\n",
            )]),
            "python",
        )
        .unwrap();
        assert_eq!(r.language, "java");
        assert_eq!(paths(&r), ["HALLO.java"]);
        assert!(
            r.notes[0].contains("HALLO.JAVA → HALLO.java"),
            "{:?}",
            r.notes
        );
    }

    #[test]
    fn virtual_environments_are_skipped() {
        let mut entries: Vec<(String, &[u8])> = vec![("projekt/main.py".into(), b"print(1)\n")];
        for i in 0..60 {
            entries.push((format!("projekt/venv/Lib/site-packages/pip/m{i}.py"), b"\n"));
        }
        let refs: Vec<(&str, &[u8])> = entries.iter().map(|(n, d)| (n.as_str(), *d)).collect();
        let r = from_zip(&zip_of(&refs), "python").unwrap();
        assert_eq!(paths(&r), ["main.py"]);
        assert_eq!(r.skipped.len(), 1);
        assert_eq!(r.skipped[0].path, "projekt/venv/");
    }

    #[test]
    fn too_many_entries_or_files() {
        let names: Vec<String> = (0..MAX_ENTRIES + 1)
            .map(|i| format!("d/f{i}.txt"))
            .collect();
        let entries: Vec<(&str, &[u8])> = names.iter().map(|n| (n.as_str(), &b""[..])).collect();
        let e = from_zip(&zip_of(&entries), "python").unwrap_err();
        assert!(e.contains("zu viele Einträge"), "{e}");
        let names: Vec<String> = (0..MAX_FILES + 1).map(|i| format!("m{i}.py")).collect();
        let entries: Vec<(&str, &[u8])> = names
            .iter()
            .map(|n| (n.as_str(), &b"x = 1\n"[..]))
            .collect();
        let e = from_zip(&zip_of(&entries), "python").unwrap_err();
        assert!(e.contains("höchstens 50"), "{e}");
    }

    #[test]
    fn encrypted_entries_are_skipped() {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            use zip::unstable::write::FileOptionsExt;
            let enc = SimpleFileOptions::default()
                .with_deprecated_encryption(b"geheim")
                .unwrap();
            z.start_file("secret.py", enc).unwrap();
            z.write_all(b"print(1)\n").unwrap();
            z.start_file("main.py", SimpleFileOptions::default())
                .unwrap();
            z.write_all(b"print(2)\n").unwrap();
            z.finish().unwrap();
        }
        let r = from_zip(&buf.into_inner(), "python").unwrap();
        assert_eq!(paths(&r), ["main.py"]);
        assert!(r.skipped[0].reason.contains("verschlüsselt"));
    }

    #[test]
    fn not_a_zip_and_no_sources() {
        let e = from_zip(b"kein zip", "python").unwrap_err();
        assert!(e.contains("keine gültige ZIP-Datei"), "{e}");
        let e = from_zip(&zip_of(&[("a.txt", b"x"), ("b.pdf", b"x")]), "python").unwrap_err();
        assert!(e.contains("Keine Quelltextdateien"), "{e}");
        assert!(e.contains("a.txt, b.pdf"), "{e}");
    }

    #[test]
    fn remaining_invalid_paths_are_rejected_with_reason() {
        let e = from_zip(
            &zip_of(&[("main.py", b"import x\n"), ("mein modul.py", b"X = 1\n")]),
            "python",
        )
        .unwrap_err();
        assert!(e.starts_with("Import nicht möglich"), "{e}");
        assert!(e.contains("Leerzeichen"), "{e}");
        let e = from_zip(
            &zip_of(&[("main.py", b"\n"), ("größe.py", b"X = 1\n")]),
            "python",
        )
        .unwrap_err();
        assert!(e.contains("„ö“"), "{e}");
        // Same name in different case (Windows, macOS).
        let e = from_zip(&zip_of(&[("A.py", b"\n"), ("a.py", b"\n")]), "python").unwrap_err();
        assert!(e.contains("Groß-/Kleinschreibung"), "{e}");
    }

    #[test]
    fn single_file_with_unusable_name_is_renamed() {
        let r = from_zip(&zip_of(&[("Übung 1.py", b"print(1)\n")]), "python").unwrap();
        assert_eq!(paths(&r), ["main.py"]);
        assert!(
            r.notes[0].contains("heißt im Editor „main.py“"),
            "{:?}",
            r.notes
        );
        let r = from_zip(
            &zip_of(&[(
                "Lösung.java",
                b"public class Rechner { public static void main(String[] a) {} }\n",
            )]),
            "java",
        )
        .unwrap();
        assert_eq!(paths(&r), ["Rechner.java"]);
    }

    #[test]
    fn encodings() {
        // Windows-1252 „ä“ = 0xE4.
        let r = from_zip(&zip_of(&[("main.py", b"print('K\xe4se')\r\n")]), "python").unwrap();
        assert_eq!(r.files[0].content, "print('Käse')\n");
        assert!(r
            .notes
            .iter()
            .any(|n| n.contains("Windows-1252") && n.contains("main.py")));
        // UTF-8 with BOM: BOM removed, no note.
        let r = from_zip(
            &zip_of(&[("main.py", "\u{feff}print('Käse')\n".as_bytes())]),
            "python",
        )
        .unwrap();
        assert_eq!(r.files[0].content, "print('Käse')\n");
        assert!(r.notes.is_empty());
        // UTF-16 LE with BOM.
        let mut utf16 = vec![0xff, 0xfe];
        for u in "x = 'ä'\n".encode_utf16() {
            utf16.extend_from_slice(&u.to_le_bytes());
        }
        let r = from_zip(&zip_of(&[("main.py", &utf16)]), "python").unwrap();
        assert_eq!(r.files[0].content, "x = 'ä'\n");
        // Binary content is skipped.
        let r = from_zip(
            &zip_of(&[("main.py", b"\n"), ("x.py", b"\0\x01\x02")]),
            "python",
        )
        .unwrap();
        assert_eq!(paths(&r), ["main.py"]);
        assert!(r.skipped[0].reason.contains("Binärdaten"));
    }

    #[test]
    fn mixed_languages_prefer_the_current_one() {
        let bytes = zip_of(&[("Main.java", b"public class Main {}\n"), ("main.py", b"\n")]);
        let r = from_zip(&bytes, "python").unwrap();
        assert_eq!(r.language, "python");
        assert_eq!(paths(&r), ["main.py"]);
        assert!(r.skipped[0].reason.contains("Java"));
        let r = from_zip(&bytes, "java").unwrap();
        assert_eq!(r.language, "java");
    }

    #[test]
    fn skipped_list_is_bounded() {
        let names: Vec<String> = (0..MAX_SKIPPED_LISTED + 7)
            .map(|i| format!("n{i}.txt"))
            .collect();
        let mut entries: Vec<(&str, &[u8])> =
            names.iter().map(|n| (n.as_str(), &b""[..])).collect();
        entries.push(("main.py", b"\n"));
        let r = from_zip(&zip_of(&entries), "python").unwrap();
        assert_eq!(r.skipped.len(), MAX_SKIPPED_LISTED + 1);
        assert_eq!(
            r.skipped.last().unwrap().reason,
            "7 weitere Einträge übersprungen"
        );
    }

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("cp-import-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
        fn file(&self, rel: &str, content: &[u8]) -> PathBuf {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, content).unwrap();
            p
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn folder_import() {
        let t = TempDir::new("folder");
        t.file("Übung 1/app/Main.java", MAIN_JAVA);
        t.file("Übung 1/bank/Konto.java", KONTO_JAVA);
        t.file("Übung 1/readme.txt", b"x");
        t.file("Übung 1/.idea/workspace.xml", b"x");
        t.file("Übung 1/bin/app/Main.class", b"x");
        let r = import(PickKind::SourceFolder, std::slice::from_ref(&t.0), "python").unwrap();
        assert_eq!(r.language, "java");
        assert_eq!(paths(&r), ["app/Main.java", "bank/Konto.java"]);
        let skipped: Vec<&str> = r.skipped.iter().map(|s| s.path.as_str()).collect();
        assert_eq!(skipped, ["Übung 1/bin/", "Übung 1/readme.txt"]);
        // Choosing the folder "Übung 1" itself gives the same files.
        let r = import(PickKind::SourceFolder, &[t.0.join("Übung 1")], "java").unwrap();
        assert_eq!(paths(&r), ["app/Main.java", "bank/Konto.java"]);
        assert!(r.notes.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn folder_symlinks_are_not_followed() {
        let t = TempDir::new("links");
        let outside = TempDir::new("links-outside");
        outside.file("geheim.py", b"SECRET = 1\n");
        t.file("main.py", b"print(1)\n");
        std::os::unix::fs::symlink(outside.0.join("geheim.py"), t.0.join("geheim.py")).unwrap();
        std::os::unix::fs::symlink(&outside.0, t.0.join("draussen")).unwrap();
        let r = import(PickKind::SourceFolder, std::slice::from_ref(&t.0), "python").unwrap();
        assert_eq!(paths(&r), ["main.py"]);
        let skipped: Vec<&str> = r.skipped.iter().map(|s| s.path.as_str()).collect();
        assert_eq!(skipped, ["draussen", "geheim.py"]);
    }

    #[cfg(unix)]
    #[test]
    fn walked_files_must_still_be_regular_files() {
        let t = TempDir::new("fifo");
        let target = t.file("echt.py", b"X = 1\n");
        std::os::unix::fs::symlink(&target, t.0.join("link.py")).unwrap();
        // A link (e.g. swapped in after the check) is not followed.
        assert!(read_walked_file(&t.0.join("link.py"), 100).is_err());
        assert_eq!(read_walked_file(&target, 100).unwrap(), b"X = 1\n");
        // A FIFO neither blocks nor is read.
        let fifo = t.0.join("pipe.py");
        let c = std::ffi::CString::new(fifo.to_str().unwrap()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
        assert!(read_walked_file(&fifo, 100).is_err());
        let r = import(PickKind::SourceFolder, std::slice::from_ref(&t.0), "python").unwrap();
        assert_eq!(paths(&r), ["echt.py"]);
    }

    #[test]
    fn folder_depth_limit_skips_only_the_deep_folder() {
        let t = TempDir::new("deep");
        t.file("Abgabe/main.py", b"print(1)\n");
        t.file("Abgabe/a/b/c/d/e/f/g/ok.py", b"\n");
        t.file("Abgabe/a/b/c/d/e/f/g/h/zu_tief.py", b"\n");
        let r = import(PickKind::SourceFolder, std::slice::from_ref(&t.0), "python").unwrap();
        assert_eq!(paths(&r), ["a/b/c/d/e/f/g/ok.py", "main.py"]);
        assert_eq!(r.skipped[0].path, "Abgabe/a/b/c/d/e/f/g/h/");
    }

    #[test]
    fn folder_limits() {
        let t = TempDir::new("many");
        for i in 0..MAX_ENTRIES + 1 {
            t.file(&format!("d/n{i}.txt"), b"");
        }
        let e = import(PickKind::SourceFolder, std::slice::from_ref(&t.0), "python").unwrap_err();
        assert!(e.contains("zu viele Dateien"), "{e}");
        let t = TempDir::new("big");
        t.file("main.py", &vec![b'#'; MAX_TOTAL_BYTES + 1]);
        let e = import(PickKind::SourceFolder, std::slice::from_ref(&t.0), "python").unwrap_err();
        assert!(e.contains("zu groß"), "{e}");
    }

    #[test]
    fn several_files_and_dropped_mix() {
        let t = TempDir::new("files");
        let a = t.file("Konto.java", KONTO_JAVA);
        let b = t.file(
            "Main.java",
            b"public class Main { public static void main(String[] a) {} }\n",
        );
        let c = t.file("notizen.txt", b"x");
        let r = import(PickKind::SourceFiles, &[a.clone(), b.clone(), c], "python").unwrap();
        assert_eq!(r.language, "java");
        assert_eq!(paths(&r), ["Konto.java", "Main.java"]);
        assert_eq!(r.skipped[0].path, "notizen.txt");
        // Only a .txt: rejected with the reason.
        let e = import(PickKind::SourceFiles, &[t.0.join("notizen.txt")], "java").unwrap_err();
        assert!(
            e.contains("Keine Quelltextdateien") && e.contains("notizen.txt"),
            "{e}"
        );
        // Dropped: a folder plus a file; the folder name becomes a prefix.
        let d = TempDir::new("drop");
        d.file("bank/Konto.java", KONTO_JAVA);
        let main = d.file(
            "Main.java",
            b"import bank.Konto;\npublic class Main { public static void main(String[] a) {} }\n",
        );
        let r = import(PickKind::Dropped, &[d.0.join("bank"), main], "java").unwrap();
        assert_eq!(paths(&r), ["bank/Konto.java", "Main.java"]);
        // Dropped single ZIP file.
        let z = d.file("abgabe.zip", &zip_of(&[("x/main.py", b"print(1)\n")]));
        let r = import(PickKind::Dropped, std::slice::from_ref(&z), "java").unwrap();
        assert_eq!(r.language, "python");
        assert_eq!(paths(&r), ["main.py"]);
        // Wrong kind for the selection.
        assert!(import(PickKind::TaskDocument, &[z], "java").is_err());
        assert!(import(PickKind::SourceFiles, &[a, b], "cobol").is_err());
    }
}
