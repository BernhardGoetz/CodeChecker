//! Build plan of a submission: which files go where in the container,
//! the compile command over all files and the start command. Pure,
//! unit-tested; the sandbox only executes the plan.

use serde::Serialize;

use super::java::{self, JavaFile};
use super::languages::{LanguageConfig, FILES_PLACEHOLDER, START_PLACEHOLDER};
use super::python;
use super::sources::SourceFile;
use super::RunnerError;

/// Language-specific part of the plan (see `LanguageConfig::entry_point_files`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectEntry {
    /// Path in `/work` per source file, same order as the files.
    pub targets: Vec<String>,
    /// Possible start classes (Java, fully qualified) or start files (Python).
    pub candidates: Vec<String>,
    /// The chosen start, if any.
    pub entry: Option<String>,
    /// Replaces [`START_PLACEHOLDER`] in the run command.
    pub start: Vec<String>,
    /// German hint if the program cannot be started (compiled anyway, so
    /// compiler messages are shown).
    pub hint: Option<String>,
    /// German warnings that do not stop the run.
    pub warnings: Vec<String>,
}

/// Everything needed to compile and run a submission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildPlan {
    /// (path below `/work`, content).
    pub files: Vec<(String, String)>,
    pub compile: Option<Vec<String>>,
    pub run: Vec<String>,
    pub entry: Option<String>,
    pub candidates: Vec<String>,
    pub hint: Option<String>,
    pub warnings: Vec<String>,
}

impl BuildPlan {
    /// The paths below `/work`, for display.
    pub fn targets(&self) -> Vec<String> {
        self.files.iter().map(|(p, _)| p.clone()).collect()
    }
}

/// Fills a command: [`FILES_PLACEHOLDER`] and [`START_PLACEHOLDER`] are
/// only replaced as whole arguments and expand to several arguments (no
/// shell, no globbing).
pub fn expand(cmd: &[&str], files: &[String], start: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(cmd.len() + files.len() + start.len());
    for part in cmd {
        match *part {
            FILES_PLACEHOLDER => out.extend(files.iter().cloned()),
            START_PLACEHOLDER => out.extend(start.iter().cloned()),
            other => out.push(other.to_string()),
        }
    }
    out
}

/// Plans `files` (already checked by `sources::normalize`) with the start
/// `entry` (Java: qualified class, Python: file path; `None` = automatic).
/// An `entry` that does not exist, or two files that would end up under
/// the same name, are errors (German); a missing or ambiguous start is a
/// `hint`.
pub fn plan(
    lang: &LanguageConfig,
    files: &[SourceFile],
    entry: Option<&str>,
) -> Result<BuildPlan, RunnerError> {
    let entry = entry.map(str::trim).filter(|e| !e.is_empty());
    let p = (lang.entry_point_files)(files, entry).map_err(RunnerError::Other)?;
    let compile = lang
        .compile_cmd
        .map(|cmd| expand(cmd, &p.targets, &p.start));
    let run = expand(lang.run_cmd, &p.targets, &p.start);
    Ok(BuildPlan {
        files: p
            .targets
            .into_iter()
            .zip(files.iter().map(|f| f.content.clone()))
            .collect(),
        compile,
        run,
        entry: p.entry,
        candidates: p.candidates,
        hint: p.hint,
        warnings: p.warnings,
    })
}

/// Java: every file analysed, stored under its public type, compiled
/// together; started by the fully qualified main class.
pub fn java_project(files: &[SourceFile], entry: Option<&str>) -> Result<ProjectEntry, String> {
    let analysed: Vec<JavaFile> = files
        .iter()
        .map(|f| JavaFile {
            path: f.path.clone(),
            program: java::analyze(&f.content),
        })
        .collect();
    let mut targets: Vec<String> = Vec::with_capacity(files.len());
    let mut warnings = Vec::new();
    for f in &analysed {
        let target = java::target_path(&f.path, &f.program);
        let lower = target.to_lowercase();
        for (k, t) in targets.iter().enumerate() {
            let t = t.to_lowercase();
            if t == lower {
                return Err(format!(
                    "„{}“ und „{}“ würden beide als „{target}“ übersetzt (der Dateiname folgt \
                     der public-Klasse). Bitte eine Klasse umbenennen.",
                    analysed[k].path, f.path
                ));
            }
            if t.starts_with(&format!("{lower}/")) || lower.starts_with(&format!("{t}/")) {
                return Err(format!(
                    "„{}“ und „{}“ passen nicht zusammen: „{target}“ wäre zugleich Datei und \
                     Ordner.",
                    analysed[k].path, f.path
                ));
            }
        }
        if files.len() > 1 {
            if !f.program.public_types.is_empty() && target != f.path {
                warnings.push(format!(
                    "„{}“ enthält `public class {}` und wird als „{target}“ übersetzt.",
                    f.path,
                    f.program.file_stem()
                ));
            }
            warnings.extend(java::package_warning(f));
        }
        targets.push(target);
    }
    let candidates = java::main_candidates(&analysed);
    let (chosen, hint) = match (&analysed[..], entry) {
        // Single file without a choice: exactly as in 1.1.2 (messages too).
        ([only], None) => match java::main_class(&only.program) {
            Ok(m) => (Ok(only.program.qualified(m)), None),
            Err(hint) => (Err(()), Some(hint)),
        },
        _ => match java::choose_main(&candidates, entry)? {
            Ok(m) => (Ok(m), None),
            Err(hint) => (Err(()), Some(hint)),
        },
    };
    let (entry, start) = match chosen {
        Ok(m) => (Some(m.clone()), vec![m]),
        // Nothing to start; the fallback keeps the command well-formed.
        Err(()) => {
            let first = analysed
                .first()
                .map(|f| f.program.clone())
                .unwrap_or_default();
            (None, vec![first.qualified(first.file_stem())])
        }
    };
    Ok(ProjectEntry {
        targets,
        candidates,
        entry,
        start,
        hint,
        warnings,
    })
}

/// Python: paths stay as they are (modules and packages); started as
/// script in the root folder or as module (`-m`) in a sub folder.
pub fn python_project(files: &[SourceFile], entry: Option<&str>) -> Result<ProjectEntry, String> {
    let pairs: Vec<(&str, &str)> = files
        .iter()
        .map(|f| (f.path.as_str(), f.content.as_str()))
        .collect();
    let targets: Vec<String> = files.iter().map(|f| f.path.clone()).collect();
    let candidates = python::start_candidates(&pairs);
    let warnings = python::warnings(&pairs);
    let chosen = match entry {
        Some(e) if targets.iter().any(|t| t == e) => Some(e.to_string()),
        Some(e) => {
            return Err(format!(
                "Die Startdatei „{e}“ gibt es nicht. Möglich: {}.",
                candidates.join(", ")
            ))
        }
        None => python::auto_start(&pairs),
    };
    let fallback = || vec![targets.first().cloned().unwrap_or_default()];
    let (entry, start, hint) = match chosen {
        Some(path) => match python::start_args(&path) {
            Ok(args) => (Some(path), args, None),
            Err(hint) => (None, fallback(), Some(hint)),
        },
        None => (
            None,
            fallback(),
            Some(format!(
                "Mehrere mögliche Startdateien ({}). Bitte bei „Startdatei“ eine auswählen.",
                candidates.join(", ")
            )),
        ),
    };
    Ok(ProjectEntry {
        targets,
        candidates,
        entry,
        start,
        hint,
        warnings,
    })
}

/// Result of `inspect_sources` for the editor (no engine needed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourcesInfo {
    /// Possible start classes/files.
    pub entries: Vec<String>,
    /// The start that would be used.
    pub entry: Option<String>,
    /// Why the program cannot be started, or why the files were rejected.
    pub hint: Option<String>,
    pub warnings: Vec<String>,
    /// Paths in the container, same order as the files.
    pub targets: Vec<String>,
}

/// Checks and plans `files` like a run would, without the engine.
pub fn inspect(language: &str, files: &[SourceFile], entry: Option<&str>) -> SourcesInfo {
    let planned = super::language(language)
        .and_then(|lang| super::sources::normalize(lang, "", files).map(|f| (lang, f)))
        .and_then(|(lang, f)| plan(lang, &f, entry));
    match planned {
        Ok(p) => SourcesInfo {
            entries: p.candidates.clone(),
            entry: p.entry.clone(),
            hint: p.hint.clone(),
            warnings: p.warnings.clone(),
            targets: p.targets(),
        },
        Err(e) => SourcesInfo {
            entries: Vec::new(),
            entry: None,
            hint: Some(e.to_string()),
            warnings: Vec::new(),
            targets: Vec::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::languages;
    use crate::runner::sources::normalize;

    fn py() -> &'static LanguageConfig {
        languages::get("python").unwrap()
    }
    fn java() -> &'static LanguageConfig {
        languages::get("java").unwrap()
    }
    fn files(list: &[(&str, &str)]) -> Vec<SourceFile> {
        list.iter().map(|(p, c)| SourceFile::new(*p, *c)).collect()
    }
    fn plan_of(lang: &LanguageConfig, list: &[(&str, &str)], entry: Option<&str>) -> BuildPlan {
        plan(lang, &files(list), entry).unwrap()
    }

    const JAVAC: [&str; 9] = [
        "javac",
        "-J-Xmx256m",
        "-J-XX:+UseSerialGC",
        "-J-XX:TieredStopAtLevel=1",
        "-J-XX:-UsePerfData",
        "-encoding",
        "UTF-8",
        "-d",
        ".",
    ];
    const JAVA: [&str; 8] = [
        "java",
        "-Xmx256m",
        "-Xss8m",
        "-XX:+UseSerialGC",
        "-XX:TieredStopAtLevel=1",
        "-XX:-UsePerfData",
        "-Dfile.encoding=UTF-8",
        "-Dstdout.encoding=UTF-8",
    ];

    fn javac(files: &[&str]) -> Vec<String> {
        JAVAC.iter().chain(files).map(|s| s.to_string()).collect()
    }
    fn java_run(main: &str) -> Vec<String> {
        JAVA.iter().chain([&main]).map(|s| s.to_string()).collect()
    }

    /// Snapshot of the 1.1.2 commands: the old single-file call must
    /// produce exactly the same file name and arguments.
    #[test]
    fn old_single_file_commands_are_unchanged() {
        let code = "public class Time { public static void main(String... args) { } }";
        let p = plan(java(), &normalize(java(), code, &[]).unwrap(), None).unwrap();
        assert_eq!(p.files, vec![("Time.java".to_string(), code.to_string())]);
        assert_eq!(p.compile, Some(javac(&["Time.java"])));
        assert_eq!(p.run, java_run("Time"));
        assert_eq!(p.hint, None);
        assert!(p.warnings.is_empty());

        let code = "package de.uni;\npublic class Time { public static void main(String[] a) {} }";
        let p = plan(java(), &normalize(java(), code, &[]).unwrap(), None).unwrap();
        assert_eq!(p.compile, Some(javac(&["Time.java"])));
        assert_eq!(p.run, java_run("de.uni.Time"));
        assert_eq!(p.entry.as_deref(), Some("de.uni.Time"));

        // Old hints, word for word.
        let two = "class A { public static void main(String[] a) {} }\n\
                   class B { public static void main(String[] a) {} }";
        let p = plan(java(), &normalize(java(), two, &[]).unwrap(), None).unwrap();
        assert_eq!(p.hint, languages::precheck(java(), two));
        let p = plan(
            java(),
            &normalize(java(), "public class Aufgabe1 { }", &[]).unwrap(),
            None,
        )
        .unwrap();
        assert_eq!(
            p.hint,
            languages::precheck(java(), "public class Aufgabe1 { }")
        );
        assert_eq!(p.files[0].0, "Aufgabe1.java");

        let p = plan(py(), &normalize(py(), "print(1)\r\n", &[]).unwrap(), None).unwrap();
        assert_eq!(
            p.files,
            vec![("main.py".to_string(), "print(1)\n".to_string())]
        );
        assert_eq!(
            p.compile,
            Some(vec![
                "python".into(),
                "-m".into(),
                "py_compile".into(),
                "main.py".into()
            ])
        );
        assert_eq!(p.run, vec!["python", "-u", "main.py"]);
        assert_eq!(p.hint, None);
    }

    #[test]
    fn java_packages_over_several_files() {
        let konto = "package bank;\npublic class Konto { public int stand = 0; }";
        let main = "package app;\nimport bank.Konto;\npublic class Main { \
                    public static void main(String[] a) { System.out.println(new Konto().stand); } }";
        let p = plan_of(
            java(),
            &[("bank/Konto.java", konto), ("app/Main.java", main)],
            None,
        );
        assert_eq!(p.targets(), vec!["bank/Konto.java", "app/Main.java"]);
        assert_eq!(
            p.compile,
            Some(javac(&["bank/Konto.java", "app/Main.java"]))
        );
        assert_eq!(p.run, java_run("app.Main"));
        assert_eq!(p.candidates, vec!["app.Main"]);
        assert_eq!(p.hint, None);
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    }

    #[test]
    fn java_several_mains_need_a_choice() {
        let m = |pkg: &str, cls: &str| {
            format!(
                "package {pkg};\npublic class {cls} {{ public static void main(String[] a) {{}} }}"
            )
        };
        let (a, b) = (m("app", "Main"), m("test", "Demo"));
        let list = [
            ("test/Demo.java", b.as_str()),
            ("app/Main.java", a.as_str()),
        ];
        let p = plan_of(java(), &list, None);
        assert_eq!(p.candidates, vec!["app.Main", "test.Demo"]);
        let hint = p.hint.unwrap();
        assert!(
            hint.contains("(app.Main, test.Demo)") && hint.contains("Startklasse"),
            "{hint}"
        );
        assert_eq!(p.entry, None);

        let p = plan_of(java(), &list, Some("test.Demo"));
        assert_eq!(p.hint, None);
        assert_eq!(p.run, java_run("test.Demo"));
        let e = plan(java(), &files(&list), Some("Demo"))
            .unwrap_err()
            .to_string();
        assert!(
            e.contains("„Demo“") && e.contains("app.Main, test.Demo"),
            "{e}"
        );
        // Same class name in two packages.
        let (x, y) = (m("a", "Util"), m("b", "Util"));
        let p = plan_of(
            java(),
            &[("a/Util.java", &x), ("b/Util.java", &y)],
            Some("b.Util"),
        );
        assert_eq!(p.candidates, vec!["a.Util", "b.Util"]);
        assert_eq!(p.run, java_run("b.Util"));
        // A single file with two mains can be chosen, too.
        let two = "class A { public static void main(String[] a) {} }\n\
                   class B { public static void main(String[] a) {} }";
        let p = plan_of(java(), &[("Main.java", two)], Some("B"));
        assert_eq!(p.run, java_run("B"));
    }

    #[test]
    fn java_file_names_and_warnings() {
        let list = [
            ("Klasse1.java", "public class Klasse1 {}"),
            ("x/Falsch.java", "package y;\npublic class Richtig {}"),
            ("util/Helper.java", "class Helper {}"),
            ("Klasse2.java", "class Klasse2 {}"),
            (
                "Main.java",
                "public class Main { public static void main(String[] a) {} }",
            ),
        ];
        let p = plan_of(java(), &list, None);
        assert_eq!(
            p.targets(),
            vec![
                "Klasse1.java",
                "x/Richtig.java",
                "util/Helper.java",
                "Klasse2.java",
                "Main.java"
            ]
        );
        assert_eq!(p.run, java_run("Main"));
        let w = p.warnings.join("\n");
        assert!(w.contains("als „x/Richtig.java“ übersetzt"), "{w}");
        assert!(
            w.contains("`package y;`") && w.contains("package x;"),
            "{w}"
        );
        assert!(
            w.contains("util/Helper.java") && w.contains("keine `package`-Zeile"),
            "{w}"
        );
        // Two files that would get the same name.
        let e = plan(
            java(),
            &files(&[
                ("A.java", "public class B {}"),
                ("B.java", "public class B {}"),
            ]),
            None,
        )
        .unwrap_err()
        .to_string();
        assert!(e.contains("beide als „B.java“"), "{e}");
        let e = plan(
            java(),
            &files(&[
                ("X.java", "public class A {}"),
                ("A.java/B.java", "class B {}"),
            ]),
            None,
        )
        .unwrap_err()
        .to_string();
        assert!(e.contains("zugleich Datei und Ordner"), "{e}");
        // No main at all: the old hint.
        let p = plan_of(
            java(),
            &[("A.java", "class A {}"), ("B.java", "class B {}")],
            None,
        );
        assert!(p
            .hint
            .unwrap()
            .starts_with("Keine Klasse mit einer main-Methode"));
    }

    #[test]
    fn python_modules_and_packages() {
        let list = [
            (
                "main.py",
                "from geometrie.punkt import Punkt\nprint(Punkt())",
            ),
            ("geometrie/__init__.py", ""),
            ("geometrie/punkt.py", "class Punkt: pass"),
        ];
        let p = plan_of(py(), &list, None);
        assert_eq!(
            p.targets(),
            vec!["main.py", "geometrie/__init__.py", "geometrie/punkt.py"]
        );
        assert_eq!(
            p.compile.unwrap(),
            vec![
                "python",
                "-m",
                "py_compile",
                "main.py",
                "geometrie/__init__.py",
                "geometrie/punkt.py"
            ]
        );
        assert_eq!(p.run, vec!["python", "-u", "main.py"]);
        assert_eq!(p.entry.as_deref(), Some("main.py"));

        // Start file in a sub folder: as module.
        let guard = "if __name__ == \"__main__\":\n    print(1)\n";
        let list = [("bank.py", "x = 1"), ("app/start.py", guard)];
        let p = plan_of(py(), &list, None);
        assert_eq!(p.run, vec!["python", "-u", "-m", "app.start"]);
        let p = plan_of(py(), &list, Some("bank.py"));
        assert_eq!(p.run, vec!["python", "-u", "bank.py"]);
        let e = plan(py(), &files(&list), Some("fehlt.py"))
            .unwrap_err()
            .to_string();
        assert!(e.contains("„fehlt.py“"), "{e}");

        // Ambiguous: hint, nothing started.
        let p = plan_of(py(), &[("a.py", guard), ("b.py", guard)], None);
        assert!(p.hint.unwrap().contains("Startdatei"));
        assert_eq!(p.candidates, vec!["a.py", "b.py"]);
        // A start file that cannot run as module: hint.
        let p = plan_of(py(), &[("my-app/main.py", "print(1)")], None);
        assert!(p.hint.unwrap().contains("als Modul"));
    }

    #[test]
    fn placeholders_expand_to_whole_arguments_only() {
        let files = vec!["a b.py".to_string(), "c.py".to_string()];
        assert_eq!(
            expand(
                &["x", "{files}", "pre{files}", "{start}"],
                &files,
                &["-m".into(), "m".into()]
            ),
            vec!["x", "a b.py", "c.py", "pre{files}", "-m", "m"]
        );
    }

    #[test]
    fn inspect_reports_without_engine() {
        let info = inspect(
            "java",
            &files(&[(
                "app/Main.java",
                "package app;\npublic class Main { public static void main(String[] a) {} }",
            )]),
            None,
        );
        assert_eq!(info.entries, vec!["app.Main"]);
        assert_eq!(info.entry.as_deref(), Some("app.Main"));
        assert_eq!(info.targets, vec!["app/Main.java"]);
        assert_eq!(info.hint, None);
        let info = inspect("python", &files(&[("../x.py", "")]), None);
        assert!(info.hint.unwrap().contains(".."));
        let info = inspect("cobol", &[], None);
        assert!(info.hint.unwrap().contains("Unbekannte Sprache"));
        let json = serde_json::to_value(inspect("python", &files(&[("a.py", "")]), None)).unwrap();
        assert_eq!(json["entries"], serde_json::json!(["a.py"]));
        assert_eq!(json["targets"], serde_json::json!(["a.py"]));
    }
}
