//! Test programs (issue #59): a test case can carry a small program that
//! calls the submission's classes and methods directly (Java class
//! `CodePrueferTest` with `main`, Python script), instead of a stdin input.
//! The submission is compiled once; every test program is compiled and run
//! on its own, below [`DIR`] (hidden from the submission's paths, see
//! `sources::validate_path`).
//!
//! - Java: `import <paket>.*;` for every package of the submission is put
//!   in front of the program; compiled with `-cp /work` into
//!   `/work/.code-pruefer/t<N>`, started with `-cp t<N>:/work`. A program
//!   without a class with `main` is wrapped as the body of
//!   `CodePrueferTest.main` (import lines at its start stay in front).
//! - Python: the fixed loader [`LOADER`] imports every module of the
//!   submission (no `__main__` demo, empty stdin, output dropped) and runs
//!   the program with all public names of the submission defined.
//!
//! Pure (planning only); the sandbox executes the plan.

use super::java;
use super::languages::{LanguageConfig, FILES_PLACEHOLDER, START_PLACEHOLDER};
use super::project::BuildPlan;
use super::python;

/// Folder of the test programs in the container.
pub const DIR: &str = "/work/.code-pruefer";
/// Name of a Java test program's class.
pub const JAVA_CLASS: &str = "CodePrueferTest";
/// The fixed Python loader (see the file's documentation).
pub const LOADER: &str = include_str!("py_loader.py");
/// Path of the loader in the container.
pub const LOADER_PATH: &str = "/work/.code-pruefer/loader.py";

/// Languages with test programs.
pub fn supported(lang: &LanguageConfig) -> bool {
    matches!(lang.id, "java" | "python")
}

/// What test programs need to know about the compiled submission.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Context {
    /// Java: packages of the submission (sorted, each imported with `.*`).
    pub packages: Vec<String>,
    /// Python: importable modules of the submission, start module last.
    pub modules: Vec<String>,
    /// German reason why no test program can run with this submission.
    pub error: Option<String>,
}

/// The context of a planned submission.
pub fn context(lang: &LanguageConfig, plan: &BuildPlan) -> Context {
    match lang.id {
        "java" => {
            let mut packages: Vec<String> = Vec::new();
            let mut error = None;
            for (path, content) in &plan.files {
                let program = java::analyze(content);
                if program
                    .public_types
                    .iter()
                    .chain(&program.main_types)
                    .any(|t| t == JAVA_CLASS)
                {
                    error = Some(format!(
                        "„{path}“ enthält eine Klasse {JAVA_CLASS}. Dieser Name ist für die \
                         Testprogramme des Code-Prüfers reserviert – bitte die Klasse umbenennen."
                    ));
                }
                if let Some(p) = program.package {
                    if !packages.contains(&p) {
                        packages.push(p);
                    }
                }
            }
            packages.sort();
            Context {
                packages,
                modules: Vec::new(),
                error,
            }
        }
        _ => {
            let start = plan.entry.as_deref();
            let mut modules: Vec<(bool, String)> = plan
                .files
                .iter()
                .map(|(p, _)| p)
                .filter(|p| p.ends_with(".py") && python::is_importable(p))
                .map(|p| (Some(p.as_str()) == start, python::module_name(p)))
                .collect();
            // Start module last (its names win), else in path order.
            modules.sort();
            Context {
                packages: Vec::new(),
                modules: modules.into_iter().map(|(_, m)| m).collect(),
                error: None,
            }
        }
    }
}

/// Java source of a test program and the class to start: `import p.*;`
/// for every package, then the program; a program without a class with
/// `main` becomes the body of `CodePrueferTest.main`. Returns (file stem,
/// source, class to start) or a German error.
pub fn java_source(program: &str, packages: &[String]) -> Result<(String, String, String), String> {
    let imports: String = packages
        .iter()
        .map(|p| format!("import {p}.*;\n"))
        .collect();
    let analysed = java::analyze(program);
    if analysed.package.is_some() {
        return Err(
            "Das Testprogramm darf keine package-Zeile haben (es liegt im Default-Package).".into(),
        );
    }
    match analysed.main_types.as_slice() {
        [main] => {
            let stem = analysed.file_stem().to_string();
            Ok((stem, format!("{imports}{program}"), main.clone()))
        }
        [] if program.contains("void main") => Err(format!(
            "Das Testprogramm hat eine main-Methode, aber nicht in der Form `public static void \
             main(String[] args)` in einer Klasse (z. B. `public class {JAVA_CLASS}`)."
        )),
        [] => {
            // Statements only: leading import lines stay in front.
            let mut head = String::new();
            let mut body = String::new();
            let mut in_head = true;
            for line in program.lines() {
                let t = line.trim();
                if in_head && (t.starts_with("import ") || t.is_empty()) {
                    head.push_str(line);
                    head.push('\n');
                } else {
                    in_head = false;
                    body.push_str("        ");
                    body.push_str(line);
                    body.push('\n');
                }
            }
            let source = format!(
                "{imports}{head}public class {JAVA_CLASS} {{\n    public static void main(String[] \
                 args) throws Exception {{\n{body}    }}\n}}\n"
            );
            Ok((JAVA_CLASS.to_string(), source, JAVA_CLASS.to_string()))
        }
        many => Err(format!(
            "Das Testprogramm enthält mehrere Klassen mit main-Methode ({}). Erlaubt ist genau \
             eine (z. B. `public class {JAVA_CLASS}`).",
            many.join(", ")
        )),
    }
}

/// Files and commands of one test program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    /// (absolute path in the container, content).
    pub files: Vec<(String, String)>,
    pub compile: Vec<String>,
    pub run: Vec<String>,
    /// Path of the program in the container (named in tracebacks).
    pub program_path: String,
}

/// Plans test program `index` (0-based) for a submission with `ctx`.
/// German error if the program cannot be run at all.
pub fn prepare(
    lang: &LanguageConfig,
    ctx: &Context,
    index: usize,
    program: &str,
) -> Result<Prepared, String> {
    if let Some(e) = &ctx.error {
        return Err(e.clone());
    }
    if !supported(lang) {
        return Err(format!("Testprogramme gibt es für {} nicht.", lang.name));
    }
    let program = super::compare::normalize_newlines(program);
    let program = program.strip_prefix('\u{feff}').unwrap_or(&program);
    if program.trim().is_empty() {
        return Err("Das Testprogramm ist leer.".into());
    }
    match lang.id {
        "java" => {
            let dir = format!("{DIR}/t{}", index + 1);
            let (stem, source, class) = java_source(program, &ctx.packages)?;
            let file = format!("{dir}/{stem}.java");
            let compile = javac(lang, &dir, &file);
            let start = ["-cp".to_string(), format!("{dir}:/work"), class];
            let run = super::project::expand(lang.run_cmd, &[], &start);
            Ok(Prepared {
                files: vec![(file.clone(), source)],
                compile,
                run,
                program_path: file,
            })
        }
        _ => {
            let file = format!("{DIR}/t{}.py", index + 1);
            let compile = vec![
                "python".to_string(),
                "-m".into(),
                "py_compile".into(),
                file.clone(),
            ];
            let mut start = vec![LOADER_PATH.to_string(), file.clone()];
            start.extend(ctx.modules.iter().cloned());
            let run = super::project::expand(lang.run_cmd, &[], &start);
            Ok(Prepared {
                files: vec![
                    (LOADER_PATH.to_string(), LOADER.to_string()),
                    (file.clone(), program.to_string()),
                ],
                compile,
                run,
                program_path: file,
            })
        }
    }
}

/// `javac` of the language table for one test program: the submission's
/// classes come from `/work` (classpath only, no sources), output into
/// `dir`.
fn javac(lang: &LanguageConfig, dir: &str, file: &str) -> Vec<String> {
    let base = lang.compile_cmd.unwrap_or(&[]);
    let mut out = Vec::with_capacity(base.len() + 8);
    let mut skip = false;
    for part in base {
        if skip {
            skip = false;
            continue;
        }
        match *part {
            // The table's `-d .` is replaced below.
            "-d" => skip = true,
            FILES_PLACEHOLDER => out.extend(
                [
                    "-cp",
                    "/work",
                    "-sourcepath",
                    dir,
                    "-implicit:none",
                    "-d",
                    dir,
                    file,
                ]
                .map(String::from),
            ),
            START_PLACEHOLDER => {}
            other => out.push(other.to_string()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::languages;
    use crate::runner::project::plan;
    use crate::runner::sources::{normalize, SourceFile};

    fn java() -> &'static LanguageConfig {
        languages::get("java").unwrap()
    }
    fn py() -> &'static LanguageConfig {
        languages::get("python").unwrap()
    }
    fn plan_of(lang: &LanguageConfig, files: &[(&str, &str)]) -> BuildPlan {
        let files: Vec<SourceFile> = files.iter().map(|(p, c)| SourceFile::new(*p, *c)).collect();
        plan(lang, &normalize(lang, "", &files).unwrap(), None).unwrap()
    }

    #[test]
    fn java_context_collects_packages() {
        let p = plan_of(
            java(),
            &[
                (
                    "bank/BankAccount.java",
                    "package bank; public class BankAccount {}",
                ),
                (
                    "app/Main.java",
                    "package app; public class Main { public static void main(String[] a) {} }",
                ),
                ("bank/Util.java", "package bank; class Util {}"),
                ("Hilfe.java", "class Hilfe {}"),
            ],
        );
        let ctx = context(java(), &p);
        assert_eq!(ctx.packages, vec!["app", "bank"]);
        assert_eq!(ctx.error, None);
        let (stem, source, class) = java_source(
            "public class CodePrueferTest { public static void main(String[] a) {} }",
            &ctx.packages,
        )
        .unwrap();
        assert_eq!(stem, "CodePrueferTest");
        assert_eq!(class, "CodePrueferTest");
        assert!(
            source.starts_with("import app.*;\nimport bank.*;\npublic class"),
            "{source}"
        );
    }

    #[test]
    fn java_student_class_named_like_the_test_is_rejected() {
        let p = plan_of(
            java(),
            &[(
                "CodePrueferTest.java",
                "public class CodePrueferTest { public static void main(String[] a) {} }",
            )],
        );
        let ctx = context(java(), &p);
        let e = prepare(java(), &ctx, 0, "System.out.println(1);").unwrap_err();
        assert!(e.contains("reserviert"), "{e}");
    }

    #[test]
    fn java_statements_are_wrapped() {
        let (stem, source, class) = java_source(
            "import java.util.*;\n\nBankAccount a = new BankAccount(\"Max\");\nSystem.out.println(a.deposit(100));\n",
            &[],
        )
        .unwrap();
        assert_eq!(
            (stem.as_str(), class.as_str()),
            ("CodePrueferTest", "CodePrueferTest")
        );
        assert!(
            source.starts_with("import java.util.*;\n\npublic class CodePrueferTest {"),
            "{source}"
        );
        assert!(
            source.contains("        System.out.println(a.deposit(100));\n"),
            "{source}"
        );
        assert_eq!(java::analyze(&source).main_types, vec!["CodePrueferTest"]);
    }

    #[test]
    fn java_other_class_names_and_errors() {
        // Another name works: the class with main is started.
        let (stem, _, class) = java_source(
            "public class Test { public static void main(String[] a) {} }",
            &[],
        )
        .unwrap();
        assert_eq!((stem.as_str(), class.as_str()), ("Test", "Test"));
        let e = java_source(
            "package x; public class T { public static void main(String[] a) {} }",
            &[],
        )
        .unwrap_err();
        assert!(e.contains("package"), "{e}");
        let e = java_source(
            "class A { public static void main(String[] a) {} }\nclass B { public static void main(String[] a) {} }",
            &[],
        )
        .unwrap_err();
        assert!(e.contains("A, B"), "{e}");
        let e = java_source(
            "class CodePrueferTest { static void main(String[] a) {} }",
            &[],
        )
        .unwrap_err();
        assert!(e.contains("public static void main"), "{e}");
        let e = prepare(java(), &Context::default(), 0, "  \n").unwrap_err();
        assert!(e.contains("leer"), "{e}");
    }

    #[test]
    fn java_commands() {
        let p = prepare(
            java(),
            &Context::default(),
            1,
            "public class CodePrueferTest { public static void main(String[] a) {} }",
        )
        .unwrap();
        let file = "/work/.code-pruefer/t2/CodePrueferTest.java";
        assert_eq!(p.files[0].0, file);
        assert_eq!(p.program_path, file);
        assert_eq!(p.compile[0], "javac");
        let tail: Vec<&str> = p.compile.iter().map(String::as_str).skip(5).collect();
        assert_eq!(
            tail,
            vec![
                "-encoding",
                "UTF-8",
                "-cp",
                "/work",
                "-sourcepath",
                "/work/.code-pruefer/t2",
                "-implicit:none",
                "-d",
                "/work/.code-pruefer/t2",
                file
            ]
        );
        assert!(!p.compile.contains(&".".to_string()));
        let n = p.run.len();
        assert_eq!(p.run[0], "java");
        assert_eq!(
            &p.run[n - 3..],
            &["-cp", "/work/.code-pruefer/t2:/work", "CodePrueferTest"]
        );
    }

    #[test]
    fn python_context_and_commands() {
        let p = plan_of(
            py(),
            &[
                ("main.py", "from bank import BankAccount\nprint(1)\n"),
                ("bank.py", "class BankAccount: pass\n"),
                ("geo/__init__.py", ""),
                ("geo/punkt.py", "class Punkt: pass\n"),
                ("mein-tool.py", "x = 1\n"),
            ],
        );
        let ctx = context(py(), &p);
        // Start module last; not importable files left out.
        assert_eq!(ctx.modules, vec!["bank", "geo", "geo.punkt", "main"]);
        let prep = prepare(py(), &ctx, 0, "print(BankAccount)\r\n").unwrap();
        assert_eq!(prep.files[0], (LOADER_PATH.to_string(), LOADER.to_string()));
        assert_eq!(
            prep.files[1],
            (
                "/work/.code-pruefer/t1.py".to_string(),
                "print(BankAccount)\n".to_string()
            )
        );
        assert_eq!(
            prep.compile,
            vec!["python", "-m", "py_compile", "/work/.code-pruefer/t1.py"]
        );
        assert_eq!(
            prep.run,
            vec![
                "python",
                "-u",
                LOADER_PATH,
                "/work/.code-pruefer/t1.py",
                "bank",
                "geo",
                "geo.punkt",
                "main"
            ]
        );
    }

    #[test]
    fn test_programs_live_outside_the_submission_paths() {
        // A submission can never write below DIR (hidden folders are rejected).
        assert!(crate::runner::sources::validate_path(".code-pruefer/t1.py", py()).is_err());
        assert!(DIR.starts_with(crate::runner::docker::WORK_DIR));
        assert!(LOADER.contains("def main()"));
    }
}
