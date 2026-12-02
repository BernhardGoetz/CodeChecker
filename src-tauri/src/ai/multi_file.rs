//! Solutions made of several files (Java classes in files of their own,
//! packages; Python modules and packages), version 1.2.0.
//!
//! [`expected_files`] decides deterministically, without the model, from
//! the task text whether a task asks for several files: file names
//! (`bank/Konto.java`, `geometrie/punkt.py`), packages („Paket `bank`“),
//! Python modules („Modul `geometrie`“) and classes that go „in eine eigene
//! Datei“. Everything else stays a single-file task with the prompts and
//! results of 1.1.2.
//!
//! [`extract_files`] reads a model answer with one code block per file
//! (first line `// File: bank/Konto.java` or `# File: geometrie/punkt.py`)
//! and checks every path like a submission (`runner::sources`) and the
//! files like a run (`runner::project`) – before any engine access, so an
//! invalid answer leads to a repair, never to a sandbox error. Pure,
//! unit-tested.

use crate::runner::languages::LanguageConfig;
use crate::runner::sources::{self, SourceFile};
use crate::runner::{java, project, python};

use super::prompts::{plausible_class, GERMAN_NOUNS, QUOTES};

/// What a multi-file task names, in order of appearance.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileLayout {
    /// File paths named by the task (`bank/Konto.java`).
    pub files: Vec<String>,
    /// Java packages or Python packages named by the task (`bank`, `a.b`).
    pub packages: Vec<String>,
    /// Java: classes that go into files of their own (only with a phrase
    /// like „in einer eigenen Datei“). Python: modules named by the task
    /// (standard library modules left out).
    pub units: Vec<String>,
    /// The task asks for files of their own („jeweils in einer eigenen
    /// Datei“, „in separaten Dateien“).
    pub own_files: bool,
    /// Python: the file the task calls the main program or start file
    /// („Hauptprogramm programm.py“).
    pub start_file: Option<String>,
}

impl FileLayout {
    /// How many files a solution needs at least (also the estimate for the
    /// token limit): the named files and units, at least one more than the
    /// named packages, at least 2 with a (not negated) phrase like „eigene
    /// Datei“. One file in a folder (`src/Main.java`) or a quoted `package`
    /// line count for nothing.
    pub fn file_count(&self) -> usize {
        let mut known: Vec<String> = self.files.iter().map(|f| f.to_lowercase()).collect();
        for u in &self.units {
            let file = if u.contains('/') || u.ends_with(".java") || u.ends_with(".py") {
                u.to_lowercase()
            } else if u.starts_with(|c: char| c.is_ascii_uppercase()) {
                format!("{}.java", u.to_lowercase())
            } else {
                format!("{}.py", u.replace('.', "/").to_lowercase())
            };
            if !known
                .iter()
                .any(|k| *k == file || k.ends_with(&format!("/{file}")))
            {
                known.push(file);
            }
        }
        let mut n = known.len();
        if !self.packages.is_empty() {
            // A class in the package and one using it.
            n = n.max(self.packages.len() + 1).max(2);
        }
        if self.own_files {
            // „jede Klasse in einer eigenen Datei“ without recognisable names.
            n = n.max(2);
        }
        n
    }

    /// Python: the start file of a multi-file program – `main.py`, unless
    /// the task calls another file in the top folder its main program or
    /// start file (`programm.py`).
    pub fn python_start(&self) -> String {
        self.start_file
            .clone()
            .filter(|f| !f.contains('/'))
            .unwrap_or_else(|| python::DEFAULT_START.to_string())
    }

    /// The task asks for a solution in several files.
    pub fn is_multi(&self) -> bool {
        self.file_count() >= 2
    }
}

/// Phrases that ask for files of their own (lower case).
const OWN_FILE_PHRASES: &[&str] = &[
    "eigene datei",
    "eigenen datei",
    "eigener datei",
    "eigenen dateien",
    "separate datei",
    "separaten datei",
    "separaten dateien",
    "getrennte datei",
    "getrennten datei",
    "getrennten dateien",
    "mehrere dateien",
    "mehreren dateien",
    "own file",
    "separate file",
    "separate files",
    "several files",
    "multiple files",
];

/// Words before a file name that make it the start file.
const START_WORDS: &[&str] = &[
    "hauptprogramm",
    "hauptprogramms",
    "startdatei",
    "hauptdatei",
    "main program",
    "start file",
    "main file",
];

/// Words that negate a phrase like „eigene Datei“.
const NEGATIONS: &[&str] = &[
    "kein", "keine", "keinen", "keiner", "nicht", "ohne", "not", "no", "without",
];

/// Words after which Java packages or Python packages are named.
const PACKAGE_WORDS: &[&str] = &["paket", "pakete", "paketen", "package", "packages"];
/// Words after which Python modules are named.
const MODULE_WORDS: &[&str] = &["modul", "module", "moduls", "modulen", "modules"];
/// Words that continue a list of names („Punkt, Rechteck und Kreis“).
const LIST_WORDS: &[&str] = &["und", "sowie", "and", "&"];

/// Lower-case words that are no package or module name.
const STOPWORDS: &[&str] = &[
    "mit",
    "und",
    "oder",
    "der",
    "die",
    "das",
    "den",
    "dem",
    "des",
    "ein",
    "eine",
    "einen",
    "einem",
    "einer",
    "für",
    "von",
    "vom",
    "zu",
    "zum",
    "zur",
    "an",
    "am",
    "auf",
    "im",
    "in",
    "ist",
    "sind",
    "wird",
    "werden",
    "soll",
    "sollen",
    "enthält",
    "enthalten",
    "liegt",
    "liegen",
    "with",
    "and",
    "or",
    "the",
    "a",
    "an",
    "of",
    "for",
    "to",
    "in",
    "is",
    "are",
    "named",
    "namens",
    "called",
    "heißt",
    "mit",
    "aus",
    "als",
    "bei",
    "nach",
    "über",
    "unter",
];

/// Python standard library modules task sheets mention („Verwenden Sie das
/// Modul math“) – never a module to write.
const PYTHON_STDLIB: &[&str] = &[
    "math",
    "random",
    "sys",
    "os",
    "re",
    "time",
    "datetime",
    "string",
    "itertools",
    "functools",
    "collections",
    "statistics",
    "decimal",
    "fractions",
    "json",
    "csv",
    "turtle",
    "typing",
    "copy",
    "operator",
    "unittest",
    "doctest",
    "pathlib",
    "dataclasses",
    "enum",
    "abc",
    "heapq",
    "bisect",
    "textwrap",
    "calendar",
    "secrets",
    "array",
    "io",
];

/// A word without surrounding quotes and punctuation; `true` if it was
/// quoted.
fn bare_word(w: &str) -> (&str, bool) {
    let quoted = w.trim_start_matches(['(', '[']).starts_with(QUOTES);
    let b = w.trim_matches(|c: char| QUOTES.contains(&c) || "()[],;:!?{}<>".contains(c));
    let b = b.strip_suffix('.').unwrap_or(b);
    // „(Datei Notenliste.java).“: the bracket before the full stop.
    let b = b.trim_matches(|c: char| QUOTES.contains(&c) || "()[],;:!?{}<>".contains(c));
    (b, quoted)
}

/// A relative path of identifier-like segments ending in `ext`.
fn file_name(word: &str, ext: &str) -> Option<String> {
    let stem = word.strip_suffix(ext)?;
    let ok = !stem.is_empty()
        && stem.split('/').all(|seg| {
            !seg.is_empty()
                && seg.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && !seg.starts_with(|c: char| c.is_ascii_digit())
        });
    ok.then(|| word.to_string())
}

/// `bank`, `a.b`: lower-case identifiers joined by dots.
fn package_name(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= 64
        && word.split('.').all(|seg| {
            seg.starts_with(|c: char| c.is_ascii_lowercase())
                && seg
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
}

fn push_unique(list: &mut Vec<String>, name: String) {
    if !list.contains(&name) {
        list.push(name);
    }
}

/// Names after `words[i]` (a keyword), as a list („Punkt, Rechteck und
/// Kreis“): `accept(name, quoted)` decides per name; the list ends at the
/// first other word.
fn names_after(words: &[&str], i: usize, accept: impl Fn(&str, bool) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut j = i + 1;
    while let Some(w) = words.get(j) {
        let (name, quoted) = bare_word(w);
        if LIST_WORDS.contains(&name.to_lowercase().as_str()) && !out.is_empty() {
            j += 1;
            continue;
        }
        if !accept(name, quoted) {
            break;
        }
        out.push(name.to_string());
        // „Punkt,“ continues the list; „Punkt.“ or „Punkt:“ ends it.
        let continues = w.ends_with(',')
            || words
                .get(j + 1)
                .is_some_and(|n| LIST_WORDS.contains(&bare_word(n).0.to_lowercase().as_str()));
        if !continues {
            break;
        }
        j += 1;
    }
    out
}

/// The files a task asks for (see the module documentation); empty for a
/// single-file task. Conservative: Java classes only count with a phrase
/// like „in einer eigenen Datei“, unquoted package names only in a text
/// about imports or folders, Python standard modules never. Pure.
pub fn expected_files(text: &str, language: &str) -> FileLayout {
    let java = language == "java";
    let ext = if java { ".java" } else { ".py" };
    let lower = text.to_lowercase();
    // „keine eigene Datei“, „nicht in mehreren Dateien“ do not count: a
    // negation among the two words before the phrase.
    let own_files = OWN_FILE_PHRASES.iter().any(|p| {
        lower.match_indices(p).any(|(at, _)| {
            let before: Vec<&str> = lower[..at]
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .collect();
            !before.iter().rev().take(2).any(|w| NEGATIONS.contains(w))
        })
    });
    // An unquoted name only counts if the text uses it as a name in code
    // too (`import bank.Konto`, `bank/Konto.java`) – not „ein Paket wiegt“.
    let corroborated = |name: &str| {
        let n = name.to_lowercase();
        [
            format!("import {n}"),
            format!("from {n}"),
            format!("package {n}"),
            format!("{n}/"),
            format!("{n}.py"),
        ]
        .iter()
        .any(|p| lower.contains(p.as_str()))
    };
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut layout = FileLayout {
        own_files,
        ..FileLayout::default()
    };
    let accept_package = |name: &str, quoted: bool| {
        package_name(name)
            && !STOPWORDS.contains(&name)
            && (quoted || (java && name.contains('.')) || corroborated(name))
            && !(!java && PYTHON_STDLIB.contains(&name))
    };
    for (i, w) in words.iter().enumerate() {
        let (bare, _) = bare_word(w);
        if let Some(f) = file_name(bare, ext) {
            // „Hauptprogramm programm.py“, „das Hauptprogramm in der Datei
            // programm.py“: up to five words before.
            let before = words[i.saturating_sub(5)..i].join(" ").to_lowercase();
            if !java
                && layout.start_file.is_none()
                && START_WORDS.iter().any(|s| before.contains(s))
            {
                layout.start_file = Some(f.clone());
            }
            push_unique(&mut layout.files, f);
            continue;
        }
        let lw = bare.to_lowercase();
        // `` `package bank;` `` or a line „package bank;“: a code line, which
        // a single file may have too.
        if *w == "package" || *w == "`package" {
            if let Some(next) = words.get(i + 1).filter(|n| n.contains(';')) {
                let line = format!("package {}", next.trim_end_matches(['`', '.', ',']));
                let at_line_start = text
                    .lines()
                    .any(|l| l.trim_start().starts_with(line.as_str()));
                if w.starts_with('`') || at_line_start {
                    continue;
                }
            }
        }
        if PACKAGE_WORDS.contains(&lw.as_str()) || lw.ends_with("-paket") {
            for p in names_after(&words, i, accept_package) {
                push_unique(&mut layout.packages, p);
            }
            continue;
        }
        if !java && MODULE_WORDS.contains(&lw.as_str()) {
            let accept = |name: &str, quoted: bool| {
                let name = name.strip_suffix(".py").unwrap_or(name);
                package_name(name)
                    && !STOPWORDS.contains(&name)
                    && !PYTHON_STDLIB.contains(&name)
                    && (quoted || corroborated(name))
            };
            for m in names_after(&words, i, accept) {
                let m = m.strip_suffix(".py").unwrap_or(&m).to_string();
                push_unique(&mut layout.units, m);
            }
            continue;
        }
        if java
            && own_files
            && (lw.ends_with("klasse")
                || lw.ends_with("klassen")
                || lw == "class"
                || lw == "classes")
        {
            let accept = |name: &str, quoted: bool| {
                plausible_class(name) && (quoted || !GERMAN_NOUNS.contains(&name))
            };
            for c in names_after(&words, i, accept) {
                push_unique(&mut layout.units, c);
            }
        }
    }
    layout
}

/// The checked files of a multi-file answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedFiles {
    /// In the order of the answer, paths checked (`sources::normalize`).
    pub files: Vec<SourceFile>,
    /// Index of the start file (Java: the file with the main class, Python:
    /// the start file), `None` if the files have no single start.
    pub start: Option<usize>,
    /// The files have no single start (no or several main classes, Python
    /// without `main.py`): German hint of the run (see `project::plan`).
    pub start_hint: Option<String>,
}

impl ExtractedFiles {
    /// The start file's content, else the first file's (the single-file
    /// field `GenerateResult::reference_solution`).
    pub fn main_content(&self) -> String {
        self.start
            .or(if self.files.is_empty() { None } else { Some(0) })
            .map(|i| self.files[i].content.clone())
            .unwrap_or_default()
    }
}

/// Repair message (English, for the model) when the answer has several code
/// blocks without file paths.
pub const MISSING_PATHS: &str = "Several code blocks have no file path. Start every code block \
with a comment line naming its file.";

/// Repair message (English) when the answer has no code block.
pub const NO_FILES: &str = "No code block found in the answer.";

/// Repair message (English) for a program without a single start.
/// The files the task names (`layout.files`) that a solution lacks: a
/// file counts as present with the same path or in a folder of its own
/// (`Main.java` as `app/Main.java`), ignoring case. Only file names written
/// in the task count – class and module names may be guesses – and no
/// `__init__.py`. Pure.
pub fn missing_files(layout: &FileLayout, files: &[SourceFile]) -> Vec<String> {
    layout
        .files
        .iter()
        // An empty `__init__.py` is optional (namespace package).
        .filter(|want| !want.ends_with("__init__.py"))
        .filter(|want| {
            let want = want.to_lowercase();
            !files.iter().any(|f| {
                let p = f.path.to_lowercase();
                p == want || p.ends_with(&format!("/{want}")) || want.ends_with(&format!("/{p}"))
            })
        })
        .cloned()
        .collect()
}

/// English repair reason for [`missing_files`].
pub fn missing_files_reason(missing: &[String]) -> String {
    format!(
        "The task asks for these files, but the answer does not contain them: {}. Write every \
         requested file, one code block per file.",
        missing.join(", ")
    )
}

pub const NO_SINGLE_START: &str = "The files do not form one program with a single start.";

/// Path in a header line: `// File: bank/Konto.java`, `# file: a/b.py`,
/// `// bank/Konto.java`, `**app/Main.java**`, `` `main.py`: ``, also
/// „Datei:“.
fn header_path(line: &str, ext: &str) -> Option<String> {
    let mut t = line.trim();
    for p in ["//", "/*", "#", "<!--", "--"] {
        if let Some(rest) = t.strip_prefix(p) {
            t = rest.trim();
            break;
        }
    }
    for s in ["*/", "-->"] {
        t = t.strip_suffix(s).unwrap_or(t).trim();
    }
    t = t.trim_matches(|c: char| c == '*' || c == '`' || c == '"' || c == '\'');
    let lower = t.to_lowercase();
    // After a label the rest is the path, also with a space (then
    // rejected as invalid path instead of read as code).
    let mut labelled = false;
    for label in [
        "file:",
        "datei:",
        "filename:",
        "path:",
        "pfad:",
        "file ",
        "datei ",
    ] {
        if lower.starts_with(label) {
            t = t[label.len()..].trim();
            labelled = label.ends_with(':');
            break;
        }
    }
    let t = t
        .trim_matches(|c: char| c == '*' || c == '`' || c == '"' || c == '\'' || c == ':')
        .trim();
    let t = t.strip_prefix("./").unwrap_or(t);
    (t.ends_with(ext) && (labelled || !t.contains(char::is_whitespace)) && t.len() > ext.len())
        .then(|| t.to_string())
}

/// One fenced block with the last non-empty line before it.
struct FileBlock {
    info: String,
    lines: Vec<String>,
    before: Option<String>,
}

fn file_blocks(answer: &str) -> Vec<FileBlock> {
    let mut blocks = Vec::new();
    let mut current: Option<FileBlock> = None;
    let mut last_text: Option<String> = None;
    for line in answer.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("```") {
            let info = rest.trim();
            match current.take() {
                // „```java“ inside an open block: the closing fence is
                // missing, a new block starts.
                Some(b) if !info.is_empty() => {
                    blocks.push(b);
                    current = Some(FileBlock {
                        info: info.to_ascii_lowercase(),
                        lines: Vec::new(),
                        before: None,
                    });
                }
                Some(b) => {
                    blocks.push(b);
                    last_text = None;
                }
                None => {
                    current = Some(FileBlock {
                        info: rest.trim().to_ascii_lowercase(),
                        lines: Vec::new(),
                        before: last_text.take(),
                    })
                }
            }
        } else if let Some(b) = current.as_mut() {
            b.lines.push(line.to_string());
        } else if !t.trim().is_empty() {
            last_text = Some(t.trim().to_string());
        }
    }
    // An unclosed last block (no closing fence) still counts; an answer
    // cut off at the token limit is never parsed (see the pipeline).
    blocks.extend(current);
    blocks
}

/// Every code block of the answer is closed and there is at least one
/// (read like [`extract_files`]: „```java“ inside an open block opens the
/// next one): an answer cut off after them, in prose, still holds complete
/// blocks. Pure.
pub fn blocks_closed(answer: &str) -> bool {
    let mut open = false;
    let mut blocks = 0;
    for line in answer.lines() {
        let Some(rest) = line.trim_start().strip_prefix("```") else {
            continue;
        };
        if !open {
            open = true;
            blocks += 1;
        } else if rest.trim().is_empty() {
            open = false;
        } else {
            blocks += 1;
        }
    }
    blocks > 0 && !open
}

/// Clearer signs of code than [`looks_like`] (an untagged block next to
/// the files).
fn strong_code(code: &str, java: bool) -> bool {
    if java {
        looks_like(code, java)
    } else {
        ["def ", "class ", "import ", "print(", "input("]
            .iter()
            .any(|k| code.contains(k))
    }
}

fn looks_like(code: &str, java: bool) -> bool {
    if java {
        code.contains("class ") || code.contains("interface ") || code.contains("enum ")
    } else {
        ["def ", "class ", "print(", "import ", "input(", "="]
            .iter()
            .any(|k| code.contains(k))
    }
}

/// Java path from the code: package folders and the public (else main,
/// else first) type.
fn java_path(code: &str) -> String {
    let p = java::analyze(code);
    let stem = p.file_stem();
    match &p.package {
        Some(pkg) => format!("{}/{stem}.java", pkg.replace('.', "/")),
        None => format!("{stem}.java"),
    }
}

/// Reads the files of a multi-file answer (see the module documentation)
/// and checks them like a submission. `Err`: English repair message for the
/// model (missing code block or paths, invalid path, duplicate file, files
/// that do not fit together). A single code block without a path becomes
/// one file named as in a single-file run. Pure.
pub fn extract_files(answer: &str, lang: &LanguageConfig) -> Result<ExtractedFiles, String> {
    let java = lang.id == "java";
    let ext = if java { ".java" } else { ".py" };
    let tags: &[&str] = if java {
        &["java"]
    } else {
        &["python", "py", "python3"]
    };
    let mut raw: Vec<(Option<String>, String, bool)> = Vec::new();
    for b in file_blocks(answer) {
        let first = b.lines.iter().position(|l| !l.trim().is_empty());
        let header = first.and_then(|k| header_path(&b.lines[k], ext));
        let tagged = tags.contains(&b.info.as_str());
        let (path, body) = match header {
            Some(p) => (Some(p), b.lines[first.unwrap_or(0) + 1..].join("\n")),
            None => (
                b.before.as_deref().and_then(|l| header_path(l, ext)),
                b.lines.join("\n"),
            ),
        };
        let body = body.trim_matches('\n');
        if body.trim().is_empty() {
            continue;
        }
        if !(tagged || path.is_some() || (b.info.is_empty() && looks_like(body, java))) {
            continue;
        }
        raw.push((path, format!("{body}\n"), tagged));
    }
    // Untagged blocks without a path that do not clearly hold code are
    // examples or output („Summe = 7“), not files.
    raw.retain(|r| r.2 || r.0.is_some() || strong_code(&r.1, java));
    let raw: Vec<(Option<String>, String)> = raw.into_iter().map(|(p, c, _)| (p, c)).collect();
    if raw.is_empty() {
        return Err(NO_FILES.into());
    }
    let several = raw.len() > 1;
    let mut files: Vec<SourceFile> = Vec::with_capacity(raw.len());
    for (path, content) in raw {
        let path = match path {
            Some(p) => p,
            None if java => java_path(&content),
            None if !several => python::DEFAULT_START.to_string(),
            None => return Err(MISSING_PATHS.into()),
        };
        if let Err(e) = sources::validate_path(&path, lang) {
            return Err(format!(
                "Invalid file path `{path}` ({e}). Use relative paths with `/` between \
                 folders and only letters, digits, `_`, `-` and `.`."
            ));
        }
        match files
            .iter()
            .position(|f| f.path.to_lowercase() == path.to_lowercase())
        {
            Some(k) if files[k].content == content => continue,
            Some(_) => {
                return Err(format!(
                    "The file `{path}` appears twice with different code. Write every file \
                     exactly once."
                ))
            }
            None => files.push(SourceFile::new(path, content)),
        }
    }
    let files = sources::normalize(lang, "", &files)
        .map_err(|e| format!("The files cannot be used: {e}"))?;
    let plan = project::plan(lang, &files, None)
        .map_err(|e| format!("The files do not fit together: {e}"))?;
    let start = plan.entry.as_deref().and_then(|entry| {
        if java {
            files.iter().position(|f| {
                let p = java::analyze(&f.content);
                p.main_types.iter().any(|m| p.qualified(m) == entry)
            })
        } else {
            files.iter().position(|f| f.path == entry)
        }
    });
    Ok(ExtractedFiles {
        files,
        start,
        start_hint: plan.hint,
    })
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

    /// Every task text of the KI-Benchmark and the fixtures of 1.1.2 stays
    /// a single-file task.
    #[test]
    fn single_file_tasks_stay_single() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/ki-bench/tasks");
        let mut seen = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|x| x != "json") {
                continue;
            }
            let task: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            if task["multi_file"].as_bool() == Some(true) {
                continue;
            }
            let text = task["text"].as_str().unwrap();
            for lang in ["java", "python"] {
                let l = expected_files(text, lang);
                assert!(!l.is_multi(), "{} ({lang}): {l:?}", task["name"]);
            }
            seen += 1;
        }
        assert!(seen >= 11, "{seen}");
        for text in [
            super::super::prompts::TIME_SHEET,
            super::super::no_input::tests::BANK_ACCOUNT,
            "Verwenden Sie die Module math und random, um eine Zufallszahl zu runden.",
            "Ein Paket wiegt 5 kg. Lies das Gewicht weiterer Pakete ein und gib die Summe aus.",
            "Schreiben Sie die Klasse Auto mit der inneren Klasse Motor. Laden Sie Auto.java hoch.",
            "Importieren Sie das Modul math und berechnen Sie die Wurzel.",
            "Speichern Sie Ihr Programm in der Datei main.py.",
            "Laden Sie nicht mehrere Dateien hoch, sondern nur Main.java.",
            "Die Klassen Auto und Motor brauchen keine eigene Datei.",
            "Die Hilfsklasse braucht keine eigene Datei.",
            "Legen Sie src/Main.java an.",
        ] {
            for lang in ["java", "python"] {
                let l = expected_files(text, lang);
                assert!(!l.is_multi(), "{text} ({lang}): {l:?}");
            }
        }
    }

    /// The multi-file tasks of the KI-Benchmark (1.2.0-e2) are recognised
    /// in their language, with at least the files of the reference.
    #[test]
    fn multi_file_benchmark_tasks_are_recognised() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/ki-bench/tasks");
        let mut seen = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|x| x != "json") {
                continue;
            }
            let task: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            if task["multi_file"].as_bool() != Some(true) {
                continue;
            }
            let lang = task["language"].as_str().unwrap();
            let l = expected_files(task["text"].as_str().unwrap(), lang);
            assert!(l.is_multi(), "{}: {l:?}", task["name"]);
            if let Some(files) = task["reference_files"].as_object() {
                assert!(l.file_count() >= files.len(), "{}: {l:?}", task["name"]);
            }
            seen += 1;
        }
        assert!(seen >= 5, "{seen}");
    }

    /// Regression 1.2.0-e2: „(Datei Notenliste.java).“ was not read, and
    /// answers without some of the named files were accepted.
    #[test]
    fn named_files_must_all_be_there() {
        let l = expected_files(
            "Jede Klasse in einer eigenen Datei (Student.java, Kurs.java, Notenliste.java).",
            "java",
        );
        assert_eq!(l.files, ["Student.java", "Kurs.java", "Notenliste.java"]);
        let f = |p: &str| SourceFile::new(p, "");
        assert_eq!(
            missing_files(&l, &[f("Student.java"), f("kurs.java")]),
            ["Notenliste.java"]
        );
        assert!(missing_files(
            &l,
            &[f("Student.java"), f("Kurs.java"), f("Notenliste.java")]
        )
        .is_empty());
        // A folder of its own counts, and so does a shorter path.
        let l = expected_files(
            "Die Klasse Main (Datei app/Main.java) und Konto.java.",
            "java",
        );
        assert!(missing_files(&l, &[f("app/Main.java"), f("bank/Konto.java")]).is_empty());
        assert_eq!(missing_files(&l, &[f("Main.java")]), ["Konto.java"]);
        // `__init__.py` is optional (namespace package).
        let l = expected_files(
            "Das Package geometrie (geometrie/__init__.py, geometrie/punkt.py) und main.py.",
            "python",
        );
        assert!(missing_files(&l, &[f("geometrie/punkt.py"), f("main.py")]).is_empty());
        assert!(missing_files_reason(&["Kurs.java".into()]).contains("Kurs.java"));
    }

    #[test]
    fn negations_are_whole_words() {
        // „Bewohner“ contains „ohne“, but negates nothing.
        let l = expected_files(
            "Die Klasse Bewohner in einer eigenen Datei, die Klasse Haus ebenso.",
            "java",
        );
        assert!(l.own_files && l.is_multi(), "{l:?}");
        // Without recognisable names the phrase still asks for files.
        let l = expected_files(
            "Implementieren Sie die Tiere Hund, Katze und Vogel; jede Klasse in einer \
             eigenen Datei.",
            "java",
        );
        assert!(l.is_multi());
        assert!(
            !expected_files("Die Klassen A und B brauchen keine eigene Datei.", "java").is_multi()
        );
    }

    #[test]
    fn java_classes_in_files_of_their_own() {
        let l = expected_files(
            "Erstellen Sie die Klassen Punkt, Rechteck und Kreis jeweils in einer eigenen \
             Datei. Die Klasse Main liest die Koordinaten ein.",
            "java",
        );
        assert_eq!(l.units, ["Punkt", "Rechteck", "Kreis", "Main"]);
        assert!(l.own_files);
        assert_eq!(l.file_count(), 4);
        assert!(l.is_multi());
        // Python ignores Java classes.
        assert!(
            expected_files("Klassen Punkt und Rechteck in eigenen Dateien", "python")
                .units
                .is_empty()
        );
    }

    #[test]
    fn java_packages_and_file_names() {
        let l = expected_files(
            "Legen Sie die Klasse Konto im Paket `bank` an (Datei bank/Konto.java) und die \
             Klasse Main im Paket „app“, die Konto importiert.",
            "java",
        );
        assert_eq!(l.files, ["bank/Konto.java"]);
        assert_eq!(l.packages, ["bank", "app"]);
        assert!(l.is_multi());
        let l = expected_files("Schreiben Sie die Dateien Bank.java und Main.java.", "java");
        assert_eq!(l.files, ["Bank.java", "Main.java"]);
        assert!(l.is_multi());
        // A `package` line or one file in a folder is a single file.
        let l = expected_files("Die erste Zeile lautet `package de.uni.bank;` …", "java");
        assert!(l.packages.is_empty() && !l.is_multi());
        let l = expected_files("Ihr Code beginnt mit:\npackage de.uni.bank;\n", "java");
        assert!(!l.is_multi(), "{l:?}");
        // In prose „package bank;“ names a package.
        let l = expected_files(
            "Put the class Konto in the package bank; Main uses it.",
            "java",
        );
        assert_eq!(l.packages, ["bank"]);
        assert!(!expected_files("Legen Sie src/Main.java an.", "java").is_multi());
        // Unquoted only in a text about imports or folders.
        assert!(expected_files("Das Paket bank enthält Konten.", "java")
            .packages
            .is_empty());
        assert_eq!(
            expected_files(
                "Das Paket bank enthält Konto; Main nutzt import bank.Konto;",
                "java"
            )
            .packages,
            ["bank"]
        );
    }

    #[test]
    fn python_modules_and_packages() {
        let l = expected_files(
            "Schreiben Sie das Modul `geometrie` mit der Funktion flaeche und ein \
             Hauptprogramm main.py, das das Modul importiert. Verwenden Sie das Modul math.",
            "python",
        );
        assert_eq!(l.files, ["main.py"]);
        assert_eq!(l.units, ["geometrie"]);
        assert_eq!(l.file_count(), 2);
        assert!(l.is_multi());
        let l = expected_files(
            "Legen Sie das Package `geometrie` mit dem Modul punkt (geometrie/punkt.py) an.",
            "python",
        );
        assert_eq!(l.packages, ["geometrie"]);
        assert_eq!(l.files, ["geometrie/punkt.py"]);
        assert!(l.is_multi());
        // A single module: one file (the loader finds its names anyway).
        assert!(!expected_files(
            "Schreiben Sie das Modul `bank` mit der Klasse Konto.",
            "python"
        )
        .is_multi());
    }

    const TWO_JAVA: &str = "Hier:\n```java\n// File: bank/Konto.java\npackage bank;\n\npublic class Konto {\n    public int stand() { return 1; }\n}\n```\n\n```java\n// File: app/Main.java\npackage app;\n\nimport bank.Konto;\n\npublic class Main {\n    public static void main(String[] args) {\n        System.out.println(new Konto().stand());\n    }\n}\n```\nFertig.";

    #[test]
    fn reads_files_with_headers() {
        let r = extract_files(TWO_JAVA, java()).unwrap();
        let paths: Vec<&str> = r.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["bank/Konto.java", "app/Main.java"]);
        assert!(r.files[0].content.starts_with("package bank;\n"));
        assert!(!r.files[0].content.contains("File:"));
        assert_eq!(r.start, Some(1));
        assert_eq!(r.start_hint, None);
        assert!(r.main_content().contains("public static void main"));
        // Python, header variants and the prefill form.
        let a = "```python\n# File: geometrie/punkt.py\ndef f():\n    return 1\n```\n**main.py**\n```python\nfrom geometrie.punkt import f\nprint(f())\n```";
        let r = extract_files(a, py()).unwrap();
        let paths: Vec<&str> = r.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["geometrie/punkt.py", "main.py"]);
        assert_eq!(r.start, Some(1));
        for h in [
            "// File: A.java",
            "//file: A.java",
            "// A.java",
            "/* File: A.java */",
            "// Datei: A.java",
            "// `A.java`",
        ] {
            assert_eq!(header_path(h, ".java").as_deref(), Some("A.java"), "{h}");
        }
        assert_eq!(header_path("// compute the sum", ".java"), None);
        // Names starting like a label keep their first letters.
        assert_eq!(
            header_path("// FileUtils.java", ".java").as_deref(),
            Some("FileUtils.java")
        );
        assert_eq!(
            header_path("# file_io.py", ".py").as_deref(),
            Some("file_io.py")
        );
        assert_eq!(
            header_path("# datei_lesen.py", ".py").as_deref(),
            Some("datei_lesen.py")
        );
        assert_eq!(header_path("# x = 1.py", ".py"), None);
    }

    #[test]
    fn java_paths_come_from_the_code_without_headers() {
        let a = "```java\npackage bank;\npublic class Konto {}\n```\n```java\npublic class Main { public static void main(String[] a) { } }\n```";
        let r = extract_files(a, java()).unwrap();
        let paths: Vec<&str> = r.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["bank/Konto.java", "Main.java"]);
    }

    #[test]
    fn single_block_without_path_is_one_file() {
        let r = extract_files("```python\nprint(input())\n```", py()).unwrap();
        assert_eq!(r.files, [SourceFile::new("main.py", "print(input())\n")]);
        assert_eq!(r.start, Some(0));
    }

    #[test]
    fn rejects_broken_answers() {
        assert_eq!(extract_files("Keine Ahnung.", py()), Err(NO_FILES.into()));
        let two = "```python\nimport x\nprint(x.f())\n```\n```python\ndef f():\n    return 1\n```";
        assert_eq!(extract_files(two, py()), Err(MISSING_PATHS.into()));
        for bad in [
            "../evil.py",
            "/etc/x.py",
            "geo metrie/x.py",
            "ä.py",
            ".hidden/x.py",
        ] {
            let a = format!("```python\n# File: {bad}\nprint(1)\n```\n```python\n# File: main.py\nprint(2)\n```");
            let e = extract_files(&a, py()).unwrap_err();
            assert!(e.starts_with("Invalid file path"), "{bad}: {e}");
        }
        let dup = "```python\n# File: a.py\nx = 1\n```\n```python\n# File: A.py\nx = 2\n```";
        assert!(extract_files(dup, py())
            .unwrap_err()
            .contains("appears twice"));
        // The same file twice with the same code is kept once.
        let same =
            "```python\n# File: main.py\nprint(1)\n```\n```python\n# File: main.py\nprint(1)\n```";
        assert_eq!(extract_files(same, py()).unwrap().files.len(), 1);
        // Two public classes stored under the same name.
        let clash = "```java\n// File: a/X.java\npackage a;\npublic class X {}\n```\n```java\n// File: a/Y.java\npackage a;\npublic class X {}\n```";
        assert!(extract_files(clash, java())
            .unwrap_err()
            .starts_with("The files do not fit together"));
        // Too many files.
        let many: String = (0..51)
            .map(|i| format!("```python\n# File: m{i}.py\nx = {i}\n```\n"))
            .collect();
        assert!(extract_files(&many, py())
            .unwrap_err()
            .starts_with("The files cannot be used"));
    }

    #[test]
    fn programs_without_a_single_start_get_a_hint() {
        let a = "```java\n// File: A.java\npublic class A { public static void main(String[] x) {} }\n```\n```java\n// File: B.java\npublic class B { public static void main(String[] x) {} }\n```";
        let r = extract_files(a, java()).unwrap();
        assert_eq!(r.start, None);
        assert!(r.start_hint.is_some());
        let a = "```python\n# File: a.py\nx = 1\n```\n```python\n# File: b.py\ny = 2\n```";
        assert!(extract_files(a, py()).unwrap().start_hint.is_some());
        // Classes only (class task): no start, first file as content.
        let a = "```java\n// File: A.java\npublic class A {}\n```\n```java\n// File: B.java\npublic class B {}\n```";
        let r = extract_files(a, java()).unwrap();
        assert_eq!(r.main_content(), "public class A {}\n");
    }

    #[test]
    fn python_start_file() {
        let l = expected_files(
            "Das Hauptprogramm programm.py importiert das Modul `geometrie` (geometrie.py).",
            "python",
        );
        assert!(l.is_multi());
        assert_eq!(l.python_start(), "programm.py");
        let l = expected_files(
            "Das Modul `geometrie` und das Hauptprogramm main.py.",
            "python",
        );
        assert_eq!(l.python_start(), "main.py");
        let l = expected_files("Die Module `a` und `b`.", "python");
        assert_eq!(l.python_start(), "main.py");
        // A helper file is no start file.
        let l = expected_files(
            "Schreiben Sie hilfe.py und ein Hauptprogramm, das das Paket `geo` importiert.",
            "python",
        );
        assert!(l.is_multi());
        assert_eq!(l.python_start(), "main.py");
        let l = expected_files(
            "Das Hauptprogramm steht in der Datei start.py und nutzt das Modul `geo`.",
            "python",
        );
        assert_eq!(l.python_start(), "start.py");
    }

    #[test]
    fn missing_closing_fence_and_sample_blocks() {
        // „```java“ inside an open block starts the next file.
        let a = "```java\n// File: A.java\npublic class A {}\n```java\n// File: Main.java\npublic class Main { public static void main(String[] x) {} }\n```";
        let r = extract_files(a, java()).unwrap();
        let paths: Vec<&str> = r.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["A.java", "Main.java"]);
        // An untagged block with code still counts (Java: path from the
        // class).
        let a = "```java\n// File: Main.java\npublic class Main { public static void main(String[] x) {} }\n```\n```\npublic class Konto {}\n```";
        let r = extract_files(a, java()).unwrap();
        assert_eq!(r.files[1].path, "Konto.java");
        // An untagged output block next to tagged files is no file.
        let a = "```python\n# File: rechnen.py\ndef f():\n    return 7\n```\n```python\n# File: main.py\nfrom rechnen import f\nprint(f())\n```\nAusgabe:\n```\nSumme = 7\n```";
        assert_eq!(extract_files(a, py()).unwrap().files.len(), 2);
    }

    #[test]
    fn closed_blocks() {
        assert!(blocks_closed("```java\nclass A {}\n```\nErklärung: …"));
        assert!(!blocks_closed(
            "```java\nclass A {}\n```\n```java\nclass B {"
        ));
        assert!(!blocks_closed("Nur Text"));
        // „```java“ inside an open block opens the next one, which is open.
        assert!(!blocks_closed(
            "```java\nclass A {}\n```java\nclass Main { CUT"
        ));
        assert!(blocks_closed(
            "```java\nclass A {}\n```java\nclass Main {}\n```\n"
        ));
    }
}
