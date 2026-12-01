//! Source files of a submission: one or more files with relative paths
//! (Java packages, Python modules). Every path is checked here, centrally
//! and before any engine access, so nothing outside `/work` (or the
//! reserved `/work/.code-pruefer`) can ever be written. Pure, unit-tested.

use serde::{Deserialize, Serialize};

use super::compare::normalize_newlines;
use super::languages::LanguageConfig;
use super::{RunnerError, MAX_INPUT_BYTES};

/// One source file of a submission; `path` is relative, `/`-separated
/// (e.g. `bank/BankAccount.java`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceFile {
    pub path: String,
    pub content: String,
}

impl SourceFile {
    pub fn new(path: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            content: content.into(),
        }
    }
}

/// At most this many files per submission.
pub const MAX_FILES: usize = 50;
/// At most this many bytes of source code per submission (all files).
pub const MAX_TOTAL_BYTES: usize = MAX_INPUT_BYTES;
/// At most this many path segments (folders plus file name).
pub const MAX_DEPTH: usize = 8;
/// At most this many characters per path.
pub const MAX_PATH_CHARS: usize = 200;

/// Checks a relative path of a source file and returns it unchanged or a
/// German explanation. Allowed: `/` as separator, segments of
/// `[A-Za-z0-9_.-]` that do not start with `.` or `-`, an extension of
/// the language. Rejected: empty, absolute, drive letters, backslashes,
/// `.`/`..`/empty segments, hidden names (reserved for the app), too long
/// or too deep paths.
pub fn validate_path(path: &str, lang: &LanguageConfig) -> Result<String, String> {
    let shown = || format!("„{path}“");
    if path.trim().is_empty() {
        return Err("Ein Dateiname fehlt.".into());
    }
    if path.chars().count() > MAX_PATH_CHARS {
        return Err(format!(
            "Der Pfad {} ist zu lang (höchstens {MAX_PATH_CHARS} Zeichen).",
            shown()
        ));
    }
    if path.contains('\\') {
        return Err(format!(
            "Der Pfad {} enthält einen Backslash. Bitte „/“ als Trenner verwenden.",
            shown()
        ));
    }
    if path.starts_with('/') {
        return Err(format!(
            "Der Pfad {} ist absolut. Erlaubt sind nur relative Pfade wie „bank/Konto.java“.",
            shown()
        ));
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return Err(format!(
            "Der Pfad {} enthält einen Laufwerksbuchstaben. Erlaubt sind nur relative Pfade.",
            shown()
        ));
    }
    let segments: Vec<&str> = path.split('/').collect();
    if segments.len() > MAX_DEPTH {
        return Err(format!(
            "Der Pfad {} ist zu tief verschachtelt (höchstens {MAX_DEPTH} Ebenen).",
            shown()
        ));
    }
    for seg in &segments {
        match *seg {
            "" => {
                return Err(format!(
                    "Der Pfad {} enthält einen leeren Abschnitt („//“ oder „/“ am Ende).",
                    shown()
                ))
            }
            "." | ".." => {
                return Err(format!(
                    "Der Pfad {} enthält „{seg}“. Erlaubt sind nur Pfade innerhalb der Abgabe.",
                    shown()
                ))
            }
            _ => {}
        }
        if seg.starts_with('.') {
            return Err(format!(
                "Der Pfad {} enthält einen versteckten Namen („{seg}“, beginnt mit einem Punkt).",
                shown()
            ));
        }
        if seg.starts_with('-') {
            return Err(format!(
                "Der Pfad {} enthält einen Namen, der mit „-“ beginnt („{seg}“).",
                shown()
            ));
        }
        if let Some(c) = seg
            .chars()
            .find(|c| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')))
        {
            let what = if c == ' ' {
                "ein Leerzeichen".to_string()
            } else {
                format!("das Zeichen „{c}“")
            };
            return Err(format!(
                "Der Pfad {} enthält {what}. Erlaubt sind nur Buchstaben ohne Umlaute, Ziffern, \
                 „_“, „-“ und „.“.",
                shown()
            ));
        }
    }
    let file = segments.last().copied().unwrap_or_default();
    let ext_ok = file
        .rsplit_once('.')
        .is_some_and(|(stem, ext)| !stem.is_empty() && lang.extensions.contains(&ext));
    if !ext_ok {
        let exts = lang
            .extensions
            .iter()
            .map(|e| format!(".{e}"))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!(
            "Die Datei {} hat nicht die Endung {exts}. Für {} sind nur Quelltextdateien mit \
             dieser Endung erlaubt.",
            shown(),
            lang.name
        ));
    }
    Ok(path.to_string())
}

/// Removes a UTF-8 byte order mark (javac rejects it: „illegal character
/// '\ufeff'“) and turns CRLF/CR into LF.
fn clean_content(content: &str) -> String {
    normalize_newlines(content.strip_prefix('\u{feff}').unwrap_or(content))
}

/// The checked source files of a request. `files` empty: old single-file
/// call, `code` becomes one file named as before (Python `main.py`, Java
/// `<public class>.java`) with unchanged content handling. Otherwise every
/// path is checked ([`validate_path`]), BOMs are removed, line breaks
/// normalized, and duplicates (also differing only in case, as on Windows
/// and macOS), files clashing with folders, too many and too large files
/// are rejected. `code` is ignored when `files` is given.
pub fn normalize(
    lang: &LanguageConfig,
    code: &str,
    files: &[SourceFile],
) -> Result<Vec<SourceFile>, RunnerError> {
    if files.is_empty() {
        if code.len() > MAX_INPUT_BYTES {
            return Err(too_large());
        }
        let (entry, _) = lang.entry(code);
        return Ok(vec![SourceFile::new(
            lang.source_file_for(&entry),
            normalize_newlines(code),
        )]);
    }
    if files.len() > MAX_FILES {
        return Err(RunnerError::Other(format!(
            "Zu viele Dateien ({}) – höchstens {MAX_FILES} pro Abgabe.",
            files.len()
        )));
    }
    let total: usize = files.iter().map(|f| f.content.len()).sum();
    if total > MAX_TOTAL_BYTES {
        return Err(too_large());
    }
    let mut out: Vec<SourceFile> = Vec::with_capacity(files.len());
    for f in files {
        let path = validate_path(&f.path, lang).map_err(RunnerError::Other)?;
        let lower = path.to_lowercase();
        for other in &out {
            let other_lower = other.path.to_lowercase();
            if other_lower == lower {
                return Err(RunnerError::Other(format!(
                    "Die Dateien „{}“ und „{path}“ unterscheiden sich nur in der Groß-/\
                     Kleinschreibung. Bitte eine davon umbenennen.",
                    other.path
                )));
            }
            let (short, long) = if other_lower.len() < lower.len() {
                (&other_lower, &lower)
            } else {
                (&lower, &other_lower)
            };
            if long.starts_with(&format!("{short}/")) {
                return Err(RunnerError::Other(format!(
                    "„{}“ und „{path}“ passen nicht zusammen: ein Name ist zugleich Datei und \
                     Ordner.",
                    other.path
                )));
            }
        }
        out.push(SourceFile::new(path, clean_content(&f.content)));
    }
    Ok(out)
}

fn too_large() -> RunnerError {
    RunnerError::Other(format!(
        "Der Code ist zu groß (höchstens {} MB pro Abgabe, alle Dateien zusammen).",
        MAX_TOTAL_BYTES / (1024 * 1024)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::languages;

    fn py() -> &'static LanguageConfig {
        languages::get("python").unwrap()
    }
    fn java() -> &'static LanguageConfig {
        languages::get("java").unwrap()
    }

    #[test]
    fn valid_paths_pass() {
        for p in [
            "main.py",
            "geometrie/punkt.py",
            "geometrie/__init__.py",
            "a/b/c/d/e/f/g/h.py",
            "my-tool.py",
            "v1.2/x.py",
        ] {
            assert_eq!(validate_path(p, py()), Ok(p.to_string()), "{p}");
        }
        assert!(validate_path("bank/BankAccount.java", java()).is_ok());
        assert!(validate_path("de/uni/Main.java", java()).is_ok());
    }

    #[test]
    fn dangerous_or_odd_paths_are_rejected() {
        let cases = [
            ("../x.py", ".."),
            ("a/../../x.py", ".."),
            ("./x.py", "„.“"),
            ("/etc/passwd.py", "absolut"),
            ("/x.py", "absolut"),
            ("C:/x.py", "Laufwerksbuchstaben"),
            ("c:x.py", "Laufwerksbuchstaben"),
            ("a//b.py", "leeren Abschnitt"),
            ("a/", "leeren Abschnitt"),
            (".hidden/x.py", "versteckten"),
            (".code-pruefer/loader.py", "versteckten"),
            ("a\\b.py", "Backslash"),
            ("ä.py", "„ä“"),
            ("mein modul.py", "Leerzeichen"),
            ("-rf.py", "„-“"),
            ("a/-J-Xmx1g.py", "„-“"),
            ("a/b/c/d/e/f/g/h/i.py", "zu tief"),
            ("", "fehlt"),
            ("   ", "fehlt"),
            ("x.txt", "Endung .py"),
            ("daten.txt", "Endung .py"),
            ("x", "Endung .py"),
            (".py", "versteckten"),
            ("x.java", "Endung .py"),
        ];
        for (p, needle) in cases {
            let e = validate_path(p, py()).unwrap_err();
            assert!(e.contains(needle), "{p}: {e}");
        }
        let long = format!("{}.py", "a".repeat(MAX_PATH_CHARS));
        assert!(validate_path(&long, py()).unwrap_err().contains("zu lang"));
        assert!(validate_path("Main.py", java())
            .unwrap_err()
            .contains(".java"));
    }

    fn files(list: &[(&str, &str)]) -> Vec<SourceFile> {
        list.iter().map(|(p, c)| SourceFile::new(*p, *c)).collect()
    }

    fn err(r: Result<Vec<SourceFile>, RunnerError>) -> String {
        r.unwrap_err().to_string()
    }

    #[test]
    fn old_single_file_call_keeps_names_and_content() {
        let out = normalize(py(), "print(1)\r\n", &[]).unwrap();
        assert_eq!(out, files(&[("main.py", "print(1)\n")]));
        let code = "package de.uni;\npublic class Time { public static void main(String[] a) {} }";
        let out = normalize(java(), code, &[]).unwrap();
        assert_eq!(out, files(&[("Time.java", code)]));
        // Empty editor: the default name.
        assert_eq!(normalize(java(), "", &[]).unwrap()[0].path, "Main.java");
        let big = "x".repeat(MAX_INPUT_BYTES + 1);
        assert!(err(normalize(py(), &big, &[])).contains("zu groß"));
    }

    #[test]
    fn files_are_cleaned() {
        let out = normalize(
            java(),
            "ignored",
            &files(&[
                ("A.java", "\u{feff}class A {}\r\n"),
                ("b/B.java", "class B {}\r"),
            ]),
        )
        .unwrap();
        assert_eq!(
            out,
            files(&[("A.java", "class A {}\n"), ("b/B.java", "class B {}\n")])
        );
    }

    #[test]
    fn limits_and_duplicates() {
        let many: Vec<SourceFile> = (0..=MAX_FILES)
            .map(|i| SourceFile::new(format!("m{i}.py"), "x = 1\n"))
            .collect();
        let e = err(normalize(py(), "", &many));
        assert!(
            e.contains("Zu viele Dateien (51)") && e.contains("50"),
            "{e}"
        );
        assert!(normalize(py(), "", &many[..MAX_FILES]).is_ok());

        let half = "x".repeat(MAX_TOTAL_BYTES / 2);
        let e = err(normalize(
            py(),
            "",
            &[
                SourceFile::new("a.py", half.clone()),
                SourceFile::new("b.py", format!("{half}x")),
            ],
        ));
        assert!(e.contains("zu groß") && e.contains("1 MB"), "{e}");
        assert!(normalize(
            py(),
            "",
            &[
                SourceFile::new("a.py", half.clone()),
                SourceFile::new("b.py", half),
            ],
        )
        .is_ok());

        let e = err(normalize(
            java(),
            "",
            &files(&[("A.java", "class A {}"), ("a.java", "class a {}")]),
        ));
        assert!(e.contains("Groß-/Kleinschreibung"), "{e}");
        let e = err(normalize(
            java(),
            "",
            &files(&[
                ("Bank/A.java", ""),
                ("bank/B.java", ""),
                ("bank/a.java", ""),
            ]),
        ));
        assert!(e.contains("Groß-/Kleinschreibung"), "{e}");
        // A name used as file and folder.
        let e = err(normalize(
            py(),
            "",
            &files(&[("x.py", ""), ("x.py/y.py", "")]),
        ));
        assert!(e.contains("zugleich Datei und Ordner"), "{e}");
        // Folders differing in case only are fine as long as files differ.
        assert!(normalize(py(), "", &files(&[("pkg/a.py", ""), ("pkg/b.py", "")]),).is_ok());
        // The first invalid path is named.
        let e = err(normalize(
            py(),
            "",
            &files(&[("ok.py", ""), ("../x.py", "")]),
        ));
        assert!(e.contains("../x.py"), "{e}");
    }

    #[test]
    fn source_file_json() {
        let f: SourceFile = serde_json::from_str(r#"{"path":"a.py","content":"x"}"#).unwrap();
        assert_eq!(f, SourceFile::new("a.py", "x"));
    }
}
