//! Integration tests against a real Podman engine (CLI: `podman` or
//! `CONTAINER_CLI`; API: Podman's socket, e.g. via `CONTAINER_HOST`).
//!
//! They are `#[ignore]`d because they need a running engine and the runner
//! images. Run them with locally built images:
//!
//! ```sh
//! podman build -t code-pruefer-python:dev images/python
//! podman build -t code-pruefer-java:dev images/java
//! cd src-tauri && cargo test -- --ignored --test-threads=1
//! ```
//!
//! Without `CODE_PRUEFER_*_IMAGE` set, the tests use the `:dev` tags above
//! (env overrides and the `:dev` fallback only exist in debug builds, which
//! `cargo test` uses).

use code_pruefer_lib::runner::compare::CompareMode;
use code_pruefer_lib::runner::sources::SourceFile;
use code_pruefer_lib::runner::{self, docker, RunReport, RunRequest, TestCase, TestStatus};

fn setup() {
    for (var, img) in [
        ("CODE_PRUEFER_PYTHON_IMAGE", "code-pruefer-python:dev"),
        ("CODE_PRUEFER_JAVA_IMAGE", "code-pruefer-java:dev"),
    ] {
        if std::env::var(var).is_err() {
            std::env::set_var(var, img);
        }
    }
}

/// Image reference that is never present and can never be pulled
/// (`.invalid` is a reserved TLD), independent of what GHCR contains.
const UNRESOLVABLE_IMAGE: &str = "code-pruefer-does-not-exist.invalid/nope:0";

fn tc(input: &str, expected: &str) -> TestCase {
    TestCase {
        name: String::new(),
        input: input.into(),
        expected: expected.into(),
        origin: None,
        program: None,
    }
}

async fn run(language: &str, code: &str, tests: Vec<TestCase>) -> RunReport {
    setup();
    runner::run_submission(
        RunRequest {
            language: language.into(),
            code: code.into(),
            files: Vec::new(),
            entry: None,
            tests,
            trim_whitespace: true,
            compare_mode: None,
            forbid_trailing_newline: false,
            output_templates: Vec::new(),
        },
        |_| {},
    )
    .await
    .expect("run_submission failed")
}

fn statuses(r: &RunReport) -> Vec<TestStatus> {
    r.tests.iter().map(|t| t.status).collect()
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn python_pass_fail_crlf() {
    let code = "a, b = map(int, input().split())\r\nprint(a + b)\r\n";
    let r = run(
        "python",
        code,
        vec![tc("1 2\r\n", "3\r\n"), tc("2 2\n", "5\n")],
    )
    .await;
    assert!(r.compile_ok);
    assert_eq!(statuses(&r), vec![TestStatus::Passed, TestStatus::Failed]);
    assert!(!r.tests[1].diff.is_empty());
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn python_syntax_error_is_compile_error() {
    let r = run("python", "print(\n", vec![tc("", "")]).await;
    assert!(!r.compile_ok);
    assert!(r.compile.unwrap().stderr.contains("SyntaxError"));
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn python_timeout_is_killed_and_next_test_still_runs() {
    let code = "import sys\nif input() == 'loop':\n    while True: pass\nprint('ok')\n";
    let r = run("python", code, vec![tc("loop\n", ""), tc("x\n", "ok\n")]).await;
    assert_eq!(statuses(&r), vec![TestStatus::Timeout, TestStatus::Passed]);
}

/// Nothing a test leaves running survives into the next test: neither a
/// detached background process nor one that closed its output.
#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn left_over_processes_are_killed_after_each_test() {
    let code = r#"
import os, time
mode = input()
if mode == 'fork':
    if os.fork() == 0:
        os.setsid()
        for fd in (0, 1, 2):
            os.close(fd)
        time.sleep(100)
        os._exit(0)
    print('ok')
elif mode == 'close':
    print('ok', flush=True)
    os.close(1)
    os.close(2)
    time.sleep(100)
else:
    me = os.getpid()
    # Killed orphans stay as zombies of PID 1 (`sleep`); only live ones count.
    def alive(p):
        return open(f'/proc/{p}/stat').read().rsplit(')', 1)[1].split()[0] != 'Z'
    print(len([p for p in os.listdir('/proc') if p.isdigit() and int(p) not in (1, me) and alive(p)]))
"#;
    let r = run(
        "python",
        code,
        vec![
            tc("fork\n", "ok\n"),
            tc("count\n", "0\n"),
            tc("close\n", "ok\n"),
            tc("count\n", "0\n"),
        ],
    )
    .await;
    assert_eq!(
        statuses(&r),
        vec![
            TestStatus::Passed,
            TestStatus::Passed,
            TestStatus::Timeout,
            TestStatus::Passed
        ],
        "{:?}",
        r.tests
    );
    assert_eq!(r.tests[2].output.as_ref().unwrap().exit_code, None);
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn python_runtime_error_and_truncation() {
    let r = run(
        "python",
        "import sys\nif input() == 'big':\n    print('x' * 200000)\nelse:\n    raise ValueError('kaputt')\n",
        vec![tc("err\n", ""), tc("big\n", "")],
    )
    .await;
    assert_eq!(r.tests[0].status, TestStatus::RuntimeError);
    assert!(r.tests[0]
        .output
        .as_ref()
        .unwrap()
        .stderr
        .contains("ValueError"));
    assert!(r.tests[1].output.as_ref().unwrap().stdout_truncated);
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn sandbox_is_hardened() {
    let code = r#"
import os, socket
print(os.getuid())
try:
    open('/etc/x', 'w'); print('rootfs-writable')
except OSError:
    print('rootfs-ro')
try:
    socket.create_connection(('1.1.1.1', 53), timeout=2); print('net')
except OSError:
    print('no-net')
open('/work/ok.txt', 'w').write('x'); print('work-ok')
"#;
    let r = run(
        "python",
        code,
        vec![tc("", "1000\nrootfs-ro\nno-net\nwork-ok\n")],
    )
    .await;
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn tokens_mode_ignores_line_structure() {
    setup();
    let code = "n = int(input())\nfor i in range(n):\n    print(i, end='  ')\n";
    let request = |mode| RunRequest {
        language: "python".into(),
        code: code.into(),
        files: Vec::new(),
        entry: None,
        tests: vec![tc("3\n", "0\n1\n2\n")],
        trim_whitespace: true,
        compare_mode: Some(mode),
        forbid_trailing_newline: false,
        output_templates: Vec::new(),
    };
    let tokens = CompareMode::Tokens {
        case_sensitive: true,
    };
    let r = runner::run_submission(request(tokens), |_| {})
        .await
        .unwrap();
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
    let r = runner::run_submission(request(CompareMode::lines(true)), |_| {})
        .await
        .unwrap();
    assert_eq!(statuses(&r), vec![TestStatus::Failed]);
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn forbid_trailing_newline_rejects_print() {
    setup();
    let request = |code: &str, forbid| RunRequest {
        language: "python".into(),
        code: code.into(),
        files: Vec::new(),
        entry: None,
        tests: vec![tc("", "Hallo")],
        trim_whitespace: true,
        compare_mode: None,
        forbid_trailing_newline: forbid,
        output_templates: Vec::new(),
    };
    let with_newline = "print('Hallo')\n";
    let without = "print('Hallo', end='')\n";
    let r = runner::run_submission(request(with_newline, true), |_| {})
        .await
        .unwrap();
    assert_eq!(statuses(&r), vec![TestStatus::Failed]);
    assert_eq!(
        r.tests[0].message.as_deref(),
        Some(runner::TRAILING_NEWLINE_FORBIDDEN)
    );
    let r = runner::run_submission(request(without, true), |_| {})
        .await
        .unwrap();
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
    // Off (trimmed lines): both pass.
    let r = runner::run_submission(request(with_newline, false), |_| {})
        .await
        .unwrap();
    assert_eq!(statuses(&r), vec![TestStatus::Passed]);
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn collect_outputs_runs_every_input() {
    setup();
    let inputs: Vec<String> = vec!["2\n".into(), "5\n".into(), "x\n".into()];
    let mut phases = Vec::new();
    let c = runner::collect_outputs("python", "print(int(input()) ** 2)\n", &inputs, None, |p| {
        phases.push(p)
    })
    .await
    .unwrap();
    assert!(c.compile_ok);
    let stdout: Vec<&str> = c.outputs.iter().map(|o| o.stdout.as_str()).collect();
    assert_eq!(stdout, vec!["4\n", "25\n", ""]);
    assert_eq!(c.outputs[0].exit_code, Some(0));
    assert_ne!(c.outputs[2].exit_code, Some(0));
    assert!(c.outputs[2].stderr.contains("ValueError"));
    assert!(!phases.is_empty());

    // Java: compiled once; a compile error gives no outputs.
    let java = "public class Main { public static void main(String[] a) { \
                System.out.println(new java.util.Scanner(System.in).nextInt() + 1); } }\n";
    let c = runner::collect_outputs("java", java, &inputs[..2], None, |_| {})
        .await
        .unwrap();
    assert!(c.compile_ok, "{:?}", c.compile);
    let stdout: Vec<&str> = c.outputs.iter().map(|o| o.stdout.as_str()).collect();
    assert_eq!(stdout, vec!["3\n", "6\n"]);
    let c = runner::collect_outputs("java", "class Main {", &inputs, None, |_| {})
        .await
        .unwrap();
    assert!(!c.compile_ok);
    assert!(c.outputs.is_empty());
    assert!(
        sandbox_containers().is_empty(),
        "sandbox containers left behind"
    );
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn java_compile_and_run() {
    let code = "import java.util.*;\npublic class Main { public static void main(String[] a) { Scanner s = new Scanner(System.in); System.out.println(\"Hallo \" + s.nextLine() + \" ä\"); } }\n";
    let r = run("java", code, vec![tc("Welt\n", "Hallo Welt ä\n")]).await;
    assert!(r.compile_ok, "{:?}", r.compile);
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn java_wrong_class_name_gives_hint() {
    let r = run("java", "public class Aufgabe { }\n", vec![tc("", "")]).await;
    assert!(!r.compile_ok);
    assert!(r.hint.is_some());
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn java_any_class_name_and_package() {
    // Class named after the task sheet: stored as Time.java, run as Time.
    let code = "import java.util.Scanner;\n// class Fake { }\npublic class Time {\n    \
                public static void main(String... args) {\n        \
                System.out.println(new Scanner(System.in).nextInt() * 2);\n    }\n}\n";
    let r = run("java", code, vec![tc("21\n", "42\n")]).await;
    assert!(r.compile_ok, "{:?}", r.compile);
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
    // Public data class plus a separate main class.
    let code = "public class Time { int h = 7; }\nclass Start {\n    \
                public static void main(String[] a) { System.out.println(new Time().h); }\n}\n";
    let r = run("java", code, vec![tc("", "7\n")]).await;
    assert!(r.compile_ok, "{:?}", r.compile);
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
    // Package declaration: compiled with -d, started qualified.
    let code = "package de.uni.blatt3;\npublic class Time {\n    \
                public static void main(String[] a) { System.out.println(\"ok\"); }\n}\n";
    let r = run("java", code, vec![tc("", "ok\n")]).await;
    assert!(r.compile_ok, "{:?}", r.compile);
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
    // Two classes with main: not started, German hint.
    let code = "class A { public static void main(String[] a) {} }\n\
                class B { public static void main(String[] a) {} }\n";
    let r = run("java", code, vec![tc("", "")]).await;
    assert!(!r.compile_ok);
    assert!(r.hint.unwrap().contains("Mehrere Klassen"));
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn containers_are_removed() {
    let _ = run("python", "print(1)\n", vec![tc("", "1")]).await;
    assert!(
        sandbox_containers().is_empty(),
        "sandbox containers left behind"
    );
}

/// Container CLI: `CONTAINER_CLI` or `podman`.
fn cli() -> String {
    std::env::var("CONTAINER_CLI").unwrap_or_else(|_| "podman".to_string())
}

fn sandbox_containers() -> Vec<String> {
    let out = std::process::Command::new(cli())
        .args(["ps", "-aq", "--filter", "label=de.code-pruefer.sandbox"])
        .output()
        .expect("container CLI");
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .map(String::from)
        .collect()
}

/// `podman create` of an idle container with the sandbox labels.
fn create_labeled(instance: &str) -> String {
    let instance_label = format!("{}={instance}", docker::INSTANCE_LABEL);
    let out = std::process::Command::new(cli())
        .args(["create", "--label", "de.code-pruefer.sandbox=1", "--label"])
        .arg(&instance_label)
        .args(["code-pruefer-python:dev", "sleep", "infinity"])
        .output()
        .expect("container CLI");
    assert!(out.status.success(), "{out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn orphaned_sandboxes_are_removed() {
    let client = docker::connect().await.expect("engine");
    let own = create_labeled(docker::instance_id());
    let foreign = create_labeled("anderer-prozess");
    let present = |id: &str| {
        sandbox_containers()
            .iter()
            .any(|c| id.starts_with(c.as_str()))
    };
    assert!(present(&own) && present(&foreign));

    // Own left-over: removed at once; another instance's: only when old.
    docker::remove_orphans(&client, docker::ORPHAN_AGE)
        .await
        .unwrap();
    assert!(!present(&own));
    assert!(present(&foreign));
    docker::remove_orphans(&client, std::time::Duration::ZERO)
        .await
        .unwrap();
    assert!(!present(&foreign));
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn falls_back_to_local_dev_image_without_override() {
    // Simulates a Windows start without env vars where the published default
    // image is neither present nor downloadable: the locally built `:dev` tag
    // must be used. Hermetic: the pinned reference of the real table may exist
    // locally or in GHCR (it does once a version is released), so the test
    // uses a copy of the Python config whose pinned image can never resolve
    // (`.invalid` is a reserved TLD, so no pull can satisfy it). No bundle
    // dir is set in this process, so there is no archive either.
    let old = std::env::var("CODE_PRUEFER_PYTHON_IMAGE").ok();
    std::env::remove_var("CODE_PRUEFER_PYTHON_IMAGE");
    let mut lang = runner::language("python").unwrap().clone();
    lang.default_image = UNRESOLVABLE_IMAGE;
    let lang: &'static runner::languages::LanguageConfig = Box::leak(Box::new(lang));
    let client = docker::connect().await.expect("engine");
    let image = runner::prepare(&client, lang, &mut |_| {}).await;
    let out = match &image {
        Ok(image) => Some(
            runner::run_program(
                &client,
                lang,
                image,
                "print(input())",
                &["x\n".into()],
                |_| {},
            )
            .await,
        ),
        Err(_) => None,
    };
    if let Some(v) = old {
        std::env::set_var("CODE_PRUEFER_PYTHON_IMAGE", v);
    }
    let image = image.expect("prepare failed");
    assert_eq!(image, "code-pruefer-python:dev");
    let out = out.unwrap().expect("run_program failed");
    assert!(out.compile_ok);
    assert_eq!(out.outputs.len(), 1);
    assert_eq!(out.outputs[0].stdout, "x\n");
}

#[tokio::test]
#[ignore = "benötigt Podman"]
async fn missing_override_image_gives_actionable_error() {
    let old = std::env::var("CODE_PRUEFER_PYTHON_IMAGE").ok();
    std::env::set_var("CODE_PRUEFER_PYTHON_IMAGE", UNRESOLVABLE_IMAGE);
    let r = runner::run_submission(
        RunRequest {
            language: "python".into(),
            code: "print(1)".into(),
            files: Vec::new(),
            entry: None,
            tests: vec![tc("", "1")],
            trim_whitespace: true,
            compare_mode: None,
            forbid_trailing_newline: false,
            output_templates: Vec::new(),
        },
        |_| {},
    )
    .await;
    match old {
        Some(v) => std::env::set_var("CODE_PRUEFER_PYTHON_IMAGE", v),
        None => std::env::remove_var("CODE_PRUEFER_PYTHON_IMAGE"),
    }
    let msg = match r {
        Ok(_) => panic!("must fail"),
        Err(e) => e.to_string(),
    };
    assert!(
        msg.contains("podman build -t code-pruefer-python:dev images/python"),
        "{msg}"
    );
}

#[tokio::test]
#[ignore = "benötigt Podman"]
async fn start_is_a_no_op_when_engine_already_answers() {
    let mut messages = Vec::new();
    code_pruefer_lib::engine::start(|m| messages.push(m))
        .await
        .expect("engine should already be reachable");
    assert!(messages.is_empty(), "{messages:?}");
}

/// Automatic removal of outdated runner images (`runner/cleanup.rs`) on a
/// test repository: tags the local `code-pruefer-python:dev` several times
/// and checks which tags survive.
#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn cleanup_removes_outdated_tags() {
    use code_pruefer_lib::runner::cleanup;

    let docker = docker::connect().await.expect("keine Engine");
    let base = "code-pruefer-python:dev";
    let repo = format!(
        "ghcr.io/bernhardgoetz/code-pruefer-test-cleanup-{}",
        std::process::id()
    );
    let tags = [
        "1.2.0",
        "1.1.0",
        "1.0.0",
        "0.9.0",
        "1.1.0-qas.2",
        "0.9.0-qas.1",
        "2.0.0",
        "dev",
    ];
    for tag in tags {
        docker::tag_image(&docker, base, &format!("{repo}:{tag}"))
            .await
            .expect("taggen fehlgeschlagen");
    }
    let protect = vec![format!("{repo}:0.9.0-qas.1")];
    let report = cleanup::remove_outdated_in(
        &docker,
        &semver::Version::parse("1.2.0").unwrap(),
        &[repo.as_str()],
        &protect,
    )
    .await
    .expect("Aufräumen fehlgeschlagen");
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert_eq!(
        report.removed,
        vec![format!("{repo}:0.9.0"), format!("{repo}:1.0.0")]
    );
    let left: Vec<String> = cleanup::list_refs(&docker)
        .await
        .unwrap()
        .into_iter()
        .map(|r| r.reference)
        .filter(|r| r.starts_with(&format!("{repo}:")))
        .collect();
    for tag in tags {
        let reference = format!("{repo}:{tag}");
        let removed = tag == "0.9.0" || tag == "1.0.0";
        assert_eq!(!left.contains(&reference), removed, "{reference}");
        if !removed {
            docker::remove_image(&docker, &reference).await;
        }
    }
    // The base image itself is untouched (only tags were removed).
    assert!(docker::image_exists(&docker, base).await.unwrap());
}

// --- Several files (1.2.0, P1) ---

fn sf(path: &str, content: &str) -> SourceFile {
    SourceFile::new(path, content)
}

async fn run_files(
    language: &str,
    files: Vec<SourceFile>,
    entry: Option<&str>,
    tests: Vec<TestCase>,
) -> RunReport {
    setup();
    runner::run_submission(
        RunRequest {
            language: language.into(),
            code: String::new(),
            files,
            entry: entry.map(str::to_string),
            tests,
            trim_whitespace: true,
            compare_mode: None,
            forbid_trailing_newline: false,
            output_templates: Vec::new(),
        },
        |_| {},
    )
    .await
    .expect("run_submission failed")
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn java_multi_file_with_packages() {
    let konto = "package bank;\n\npublic class BankAccount {\n    private double balance;\n    \
                 public String deposit(double amount) {\n        balance += amount;\n        \
                 return \"Your current balance is €\" + balance;\n    }\n}\n";
    let main = "package app;\n\nimport bank.BankAccount;\nimport java.util.Scanner;\n\n\
                public class Main {\n    public static void main(String[] args) {\n        \
                Scanner sc = new Scanner(System.in);\n        BankAccount a = new BankAccount();\n        \
                System.out.println(a.deposit(sc.nextDouble()));\n    }\n}\n";
    let r = run_files(
        "java",
        vec![
            sf("bank/BankAccount.java", konto),
            sf("app/Main.java", main),
        ],
        None,
        vec![tc("100\n", "Your current balance is €100.0\n")],
    )
    .await;
    assert!(r.compile_ok, "{:?} {:?}", r.hint, r.compile);
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
    assert_eq!(r.entry.as_deref(), Some("app.Main"));
    assert_eq!(r.files, vec!["bank/BankAccount.java", "app/Main.java"]);
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);

    // A compile error names the user's folder.
    let broken = main.replace("a.deposit(", "a.einzahlen(");
    let r = run_files(
        "java",
        vec![
            sf("bank/BankAccount.java", konto),
            sf("app/Main.java", &broken),
        ],
        None,
        vec![tc("1\n", "")],
    )
    .await;
    assert!(!r.compile_ok);
    let stderr = &r.compile.unwrap().stderr;
    assert!(stderr.contains("app/Main.java"), "{stderr}");
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn java_three_classes_and_main_default_package() {
    let files = vec![
        sf(
            "Klasse1.java",
            "public class Klasse1 { int wert() { return 1; } }\n",
        ),
        sf(
            "Klasse2.java",
            "public class Klasse2 { int wert() { return 2; } }\n",
        ),
        // Not public: the file name stays.
        sf(
            "Klasse3.java",
            "class Klasse3 { int wert() { return 3; } }\n",
        ),
        sf(
            "Main.java",
            "public class Main { public static void main(String[] a) { System.out.println(\
             new Klasse1().wert() + new Klasse2().wert() + new Klasse3().wert()); } }\n",
        ),
    ];
    let r = run_files("java", files, None, vec![tc("", "6\n")]).await;
    assert!(r.compile_ok, "{:?} {:?}", r.hint, r.compile);
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
    assert_eq!(r.entry.as_deref(), Some("Main"));
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn java_two_mains_needs_entry() {
    let files = || {
        vec![
            sf(
                "app/Main.java",
                "package app;\npublic class Main { public static void main(String[] a) { \
                 System.out.println(\"app\"); } }\n",
            ),
            sf(
                "test/Demo.java",
                "package test;\npublic class Demo { public static void main(String[] a) { \
                 System.out.println(\"demo\"); } }\n",
            ),
        ]
    };
    let r = run_files("java", files(), None, vec![tc("", "app\n")]).await;
    assert!(!r.compile_ok);
    let hint = r.hint.unwrap();
    assert!(
        hint.contains("app.Main, test.Demo") && hint.contains("Startklasse"),
        "{hint}"
    );
    let r = run_files("java", files(), Some("app.Main"), vec![tc("", "app\n")]).await;
    assert!(r.compile_ok, "{:?}", r.compile);
    assert_eq!(statuses(&r), vec![TestStatus::Passed]);
    let r = run_files("java", files(), Some("test.Demo"), vec![tc("", "demo\n")]).await;
    assert_eq!(statuses(&r), vec![TestStatus::Passed]);
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn python_modules_and_package() {
    // Package with __init__.py, start file main.py in the root folder.
    let punkt =
        "class Punkt:\n    def __init__(self, x, y):\n        self.x, self.y = x, y\n\n    \
                 def summe(self):\n        return self.x + self.y\n";
    let main =
        "from geometrie.punkt import Punkt\nimport hilfe\n\nx, y = map(int, input().split())\n\
                print(hilfe.doppelt(Punkt(x, y).summe()))\n";
    let r = run_files(
        "python",
        vec![
            sf("main.py", main),
            sf("geometrie/__init__.py", ""),
            sf("geometrie/punkt.py", punkt),
            sf("hilfe.py", "def doppelt(n):\n    return 2 * n\n"),
        ],
        None,
        vec![tc("2 3\n", "10\n")],
    )
    .await;
    assert!(r.compile_ok, "{:?} {:?}", r.hint, r.compile);
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
    assert_eq!(r.entry.as_deref(), Some("main.py"));

    // Namespace package (no __init__.py).
    let r = run_files(
        "python",
        vec![
            sf("main.py", main),
            sf("geometrie/punkt.py", punkt),
            sf("hilfe.py", "def doppelt(n):\n    return 2 * n\n"),
        ],
        None,
        vec![tc("1 1\n", "4\n")],
    )
    .await;
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);

    // Start file in a sub folder (started with -m): imports from the root
    // folder work.
    let start = "import bank\n\nif __name__ == \"__main__\":\n    print(bank.zins(int(input())))\n";
    let r = run_files(
        "python",
        vec![
            sf("bank.py", "def zins(n):\n    return n * 3\n"),
            sf("app/start.py", start),
        ],
        None,
        vec![tc("5\n", "15\n")],
    )
    .await;
    assert!(r.compile_ok, "{:?} {:?}", r.hint, r.compile);
    assert_eq!(r.entry.as_deref(), Some("app/start.py"));
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn stale_files_are_removed_between_compiles() {
    setup();
    let lang = runner::language("java").unwrap();
    let client = docker::connect().await.expect("engine");
    let image = runner::prepare(&client, lang, &mut |_| {})
        .await
        .expect("image");
    let session = runner::SandboxSession::open(&client, lang, &image)
        .await
        .expect("session");
    let result = async {
        // Program A brings the class Extra along.
        let a = "public class Main { public static void main(String[] a) { \
                 System.out.println(new Extra().f()); } }\nclass Extra { int f() { return 7; } }\n";
        let (_, ok) = session.compile(a, &mut |_| {}).await.unwrap();
        assert!(ok);
        let out = session.run(&[String::new()], &mut |_| {}).await.unwrap();
        assert_eq!(out[0].stdout, "7\n");
        // Program B looks for Extra at run time: it must be gone.
        let b = "public class Main { public static void main(String[] a) throws Exception { \
                 try { Class.forName(\"Extra\"); System.out.println(\"alt\"); } \
                 catch (ClassNotFoundException e) { System.out.println(\"weg\"); } } }\n";
        let (_, ok) = session.compile(b, &mut |_| {}).await.unwrap();
        assert!(ok);
        let out = session.run(&[String::new()], &mut |_| {}).await.unwrap();
        assert_eq!(out[0].stdout, "weg\n", "{:?}", out[0]);
        // Several files through the session, then a single file again.
        let files = vec![
            sf(
                "p/A.java",
                "package p;\npublic class A { public static int v() { return 1; } }\n",
            ),
            sf(
                "Main.java",
                "public class Main { public static void main(String[] a) { \
                 System.out.println(p.A.v()); } }\n",
            ),
        ];
        let (_, ok) = session
            .compile_files("", &files, None, &mut |_| {})
            .await
            .unwrap();
        assert!(ok);
        let out = session.run(&[String::new()], &mut |_| {}).await.unwrap();
        assert_eq!(out[0].stdout, "1\n");
        let (_, ok) = session.compile(b, &mut |_| {}).await.unwrap();
        assert!(ok);
        let out = session.run(&[String::new()], &mut |_| {}).await.unwrap();
        assert_eq!(out[0].stdout, "weg\n");
    }
    .await;
    session.close().await;
    result
}

// --- Test programs (issue #59) ---------------------------------------------

fn tp(program: &str, expected: &str) -> TestCase {
    TestCase {
        program: Some(program.into()),
        ..tc("", expected)
    }
}

/// Aufgabe 6.2 BankAccount as a student would write it, with an own main
/// that reads stdin (it must not disturb the test programs).
const BANK_ACCOUNT: &str = r#"import java.util.Scanner;

public class BankAccount {
    private String ownerName;
    private double balance = 0.0;

    public BankAccount(String ownerName) { this.ownerName = ownerName; }
    public BankAccount() { this("Unknown"); }

    public String getOwnerName() { return ownerName; }
    public void setOwnerName(String ownerName) { this.ownerName = ownerName; }
    public double getBalance() { return balance; }

    public String deposit(double amount) {
        if (amount <= 0) return "The amount must be greater than zero.";
        balance += amount;
        return "Your current balance is €" + balance;
    }

    public String withdraw(double amount) {
        if (amount > balance) return "You have insufficient funds.";
        balance -= amount;
        return "Your current balance is €" + balance;
    }

    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        System.out.println(new BankAccount(sc.nextLine()).deposit(sc.nextDouble()));
    }
}
"#;

const BANK_TEST: &str = r#"public class CodePrueferTest {
    public static void main(String[] args) {
        BankAccount a = new BankAccount("Max");
        System.out.println(a.deposit(100));
        System.out.println(a.withdraw(500));
        System.out.println(a.deposit(-5));
        System.out.println(new BankAccount().getOwnerName());
    }
}
"#;

const BANK_EXPECTED: &str = "Your current balance is €100.0\nYou have insufficient funds.\n\
                             The amount must be greater than zero.\nUnknown\n";

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn java_test_program_with_student_main() {
    let statements = "BankAccount a = new BankAccount();\nSystem.out.println(a.withdraw(1));\n";
    let r = run(
        "java",
        BANK_ACCOUNT,
        vec![
            tp(BANK_TEST, BANK_EXPECTED),
            // Statements only: wrapped into CodePrueferTest.main.
            tp(statements, "You have insufficient funds.\n"),
            tp(statements, "falsch\n"),
            // A stdin test next to the test programs still uses the main.
            tc("Eva\n7\n", "Your current balance is €7.0\n"),
        ],
    )
    .await;
    assert!(r.compile_ok, "{:?} {:?}", r.hint, r.compile);
    assert_eq!(
        statuses(&r),
        vec![
            TestStatus::Passed,
            TestStatus::Passed,
            TestStatus::Failed,
            TestStatus::Passed
        ],
        "{:#?}",
        r.tests
    );
    assert_eq!(r.tests[0].program.as_deref(), Some(BANK_TEST));
    assert!(r.tests[3].program.is_none());
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn java_test_program_class_without_main_and_mismatch() {
    // Only the class (Aufgabe 6.2 asks for no main).
    let code = BANK_ACCOUNT
        .split("    public static void main")
        .next()
        .unwrap()
        .to_string()
        + "}\n";
    let renamed = code.replace("deposit(", "einzahlen(");
    let r = run(
        "java",
        &renamed,
        vec![
            tp(BANK_TEST, BANK_EXPECTED),
            tp(
                "System.out.println(new BankAccount(\"Max\", 5).getBalance());",
                "5.0\n",
            ),
            tp("System.out.println(Konto.x());", "1\n"),
            tc("", "x\n"),
        ],
    )
    .await;
    // Compiled; the stdin test cannot start (no main), the hint says why.
    assert!(r.compile_ok, "{:?} {:?}", r.hint, r.compile);
    assert!(
        r.hint.as_deref().unwrap_or("").contains("main"),
        "{:?}",
        r.hint
    );
    assert_eq!(
        statuses(&r),
        vec![
            TestStatus::ApiMismatch,
            TestStatus::ApiMismatch,
            TestStatus::ApiMismatch,
            TestStatus::Error
        ],
        "{:#?}",
        r.tests
    );
    let msg = |i: usize| r.tests[i].message.clone().unwrap_or_default();
    assert!(
        msg(0).contains("Methode deposit(int) fehlt in BankAccount"),
        "{}",
        msg(0)
    );
    assert!(
        msg(1).contains("Konstruktor BankAccount(String, int) fehlt in BankAccount"),
        "{}",
        msg(1)
    );
    assert!(msg(2).contains("Konto nicht gefunden"), "{}", msg(2));
    assert!(msg(3).starts_with("Nicht startbar"), "{}", msg(3));

    // Only test programs: no hint about the missing main.
    let r = run("java", &code, vec![tp(BANK_TEST, BANK_EXPECTED)]).await;
    assert!(r.compile_ok);
    assert_eq!(r.hint, None);
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:#?}", r.tests);

    // A compile error of the submission stays a compile error.
    let r = run(
        "java",
        "public class BankAccount {",
        vec![tp(BANK_TEST, "")],
    )
    .await;
    assert!(!r.compile_ok);
    assert!(r.tests.is_empty());
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn java_test_program_with_packages() {
    let konto = "package bank;\n\npublic class BankAccount {\n    private double balance;\n    \
                 public String deposit(double amount) {\n        balance += amount;\n        \
                 return \"Your current balance is €\" + balance;\n    }\n}\n";
    let util =
        "package app.util;\n\npublic class Format {\n    public static String fett(String s) \
                { return \"*\" + s + \"*\"; }\n}\n";
    let main = "package app;\n\nimport bank.BankAccount;\nimport java.util.Scanner;\n\n\
                public class Main {\n    public static void main(String[] args) {\n        \
                Scanner sc = new Scanner(System.in);\n        \
                System.out.println(new BankAccount().deposit(sc.nextDouble()));\n    }\n}\n";
    let files = vec![
        sf("bank/BankAccount.java", konto),
        sf("app/util/Format.java", util),
        sf("app/Main.java", main),
    ];
    let program = "import java.util.List;\n\nBankAccount a = new BankAccount();\n\
                   System.out.println(a.deposit(2.5));\nSystem.out.println(Format.fett(\"x\") + List.of(1));\n";
    let r = run_files(
        "java",
        files.clone(),
        None,
        vec![
            tp(program, "Your current balance is €2.5\n*x*[1]\n"),
            tc("3\n", "Your current balance is €3.0\n"),
        ],
    )
    .await;
    assert!(r.compile_ok, "{:?} {:?}", r.hint, r.compile);
    assert_eq!(
        statuses(&r),
        vec![TestStatus::Passed, TestStatus::Passed],
        "{:#?}",
        r.tests
    );

    // The same class name in two packages: ambiguous for `import p.*`.
    let mut files = files;
    files.push(sf(
        "app/BankAccount.java",
        "package app;\npublic class BankAccount { }\n",
    ));
    let r = run_files(
        "java",
        files,
        None,
        vec![tp("System.out.println(new BankAccount());", "")],
    )
    .await;
    assert_eq!(
        statuses(&r),
        vec![TestStatus::ApiMismatch],
        "{:#?}",
        r.tests
    );
    let msg = r.tests[0].message.clone().unwrap_or_default();
    assert!(msg.contains("mehreren Paketen"), "{msg}");
}

const PY_BANK: &str = r#"class BankAccount:
    def __init__(self, owner_name="Unknown"):
        self.owner_name = owner_name
        self.balance = 0.0

    def deposit(self, amount):
        if amount <= 0:
            return "The amount must be greater than zero."
        self.balance += amount
        return f"Your current balance is €{self.balance}"


name = input("Name: ")
print("Demo", BankAccount(name).deposit(1))
"#;

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn python_test_program_with_input_on_import() {
    // The module reads input on import: EOFError while loading, the class
    // stays defined; its demo output is not part of the test output.
    let r = run(
        "python",
        PY_BANK,
        vec![
            tp(
                "a = BankAccount(\"Max\")\nprint(a.deposit(100))\nprint(a.deposit(-5))\n",
                "Your current balance is €100.0\nThe amount must be greater than zero.\n",
            ),
            // Importing the submission under any name works.
            tp(
                "from bankaccount import BankAccount\nprint(BankAccount().owner_name)\n",
                "Unknown\n",
            ),
            tp("print(BankAccount().withdraw(5))\n", ""),
            tp("print(BankAccount(1, 2, 3))\n", ""),
            tp("print(Konto())\n", ""),
            tp("def f(:\n", ""),
            // A stdin test still runs the module as program.
            tc("Eva\n", "Name: Demo Your current balance is €1.0\n"),
        ],
    )
    .await;
    assert!(r.compile_ok, "{:?}", r.compile);
    assert_eq!(
        statuses(&r),
        vec![
            TestStatus::Passed,
            TestStatus::Passed,
            TestStatus::ApiMismatch,
            TestStatus::ApiMismatch,
            TestStatus::ApiMismatch,
            TestStatus::ApiMismatch,
            TestStatus::Passed,
        ],
        "{:#?}",
        r.tests
    );
    let msg = |i: usize| r.tests[i].message.clone().unwrap_or_default();
    assert!(
        msg(2).contains("„withdraw“ fehlt in BankAccount"),
        "{}",
        msg(2)
    );
    assert!(msg(3).contains("andere Parameter"), "{}", msg(3));
    assert!(msg(4).contains("„Konto“ nicht gefunden"), "{}", msg(4));
    // The loader names the aborted import on stderr.
    let stderr = &r.tests[0].output.as_ref().unwrap().stderr;
    assert!(stderr.contains("EOFError"), "{stderr}");
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn python_test_program_respects_main_guard() {
    let files = vec![
        sf(
            "main.py",
            "from geometrie.punkt import Punkt\n\n\ndef abstand(a, b):\n    \
             return ((a.x - b.x) ** 2 + (a.y - b.y) ** 2) ** 0.5\n\n\n\
             if __name__ == \"__main__\":\n    print(\"Demo\")\n    print(abstand(Punkt(0, 0), Punkt(int(input()), 4)))\n",
        ),
        sf("geometrie/__init__.py", ""),
        sf(
            "geometrie/punkt.py",
            "class Punkt:\n    def __init__(self, x, y):\n        self.x = x\n        self.y = y\n\n\n\
             if __name__ == \"__main__\":\n    print(\"Punkt-Demo\")\n",
        ),
    ];
    let r = run_files(
        "python",
        files,
        None,
        vec![
            tp(
                "print(abstand(Punkt(0, 0), Punkt(3, 4)))\nimport geometrie.punkt as gp\nprint(gp.Punkt(1, 2).y)\n",
                "5.0\n2\n",
            ),
            tc("3\n", "Demo\n5.0\n"),
        ],
    )
    .await;
    assert!(r.compile_ok, "{:?} {:?}", r.hint, r.compile);
    assert_eq!(
        statuses(&r),
        vec![TestStatus::Passed, TestStatus::Passed],
        "{:#?}",
        r.tests
    );
    let stderr = &r.tests[0].output.as_ref().unwrap().stderr;
    assert!(stderr.is_empty(), "{stderr}");
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn session_runs_test_programs_for_the_ai() {
    setup();
    let lang = runner::language("java").unwrap();
    let client = docker::connect().await.expect("engine");
    let image = runner::prepare(&client, lang, &mut |_| {})
        .await
        .expect("image");
    let session = runner::SandboxSession::open(&client, lang, &image)
        .await
        .expect("session");
    let result = async {
        let class = "public class Backwards {\n    public static String reverseString(String str) {\n        \
                     return new StringBuilder(str).reverse().toString();\n    }\n}\n";
        let c = session
            .compile_detailed(class, &[], None, &mut |_| {})
            .await
            .unwrap();
        assert!(c.compiled && !c.startable, "{c:?}");
        let programs = vec![
            "System.out.println(Backwards.reverseString(\"Uni\"));".to_string(),
            "System.out.println(Backwards.umkehren(\"Uni\"));".to_string(),
            "throw new RuntimeException(\"x\");".to_string(),
        ];
        let out = session.run_programs(&programs, &mut |_| {}).await.unwrap();
        assert!(out[0].compiled);
        assert_eq!(out[0].output.as_ref().unwrap().stdout, "inU\n");
        assert!(!out[1].compiled);
        assert!(out[1].output.is_none());
        assert!(out[1].compile.as_ref().unwrap().stderr.contains("cannot find symbol"));
        assert!(out[2].compiled);
        assert_eq!(out[2].output.as_ref().unwrap().exit_code, Some(1));
    }
    .await;
    session.close().await;
    result
}

// --- Opening a submission (1.2.0, P2): import, then check ---

/// A ZIP as students hand it in (folder „Übung 1/“ with umlaut and space,
/// macOS clutter, a text file, a Windows-1252 file) is imported and the
/// files are checked like typed ones.
#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn imported_zip_and_folder_run() {
    use code_pruefer_lib::picker::PickKind;
    use code_pruefer_lib::sources_import;
    use std::io::Write;

    let dir = std::env::temp_dir().join(format!("cp-import-it-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // Python package with wrapping folder.
    let zip_path = dir.join("abgabe.zip");
    {
        let file = std::fs::File::create(&zip_path).unwrap();
        let mut z = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();
        for (name, data) in [
            (
                "Übung 1/main.py",
                &b"from geometrie.punkt import abstand\nprint(abstand(int(input())))\n"[..],
            ),
            ("Übung 1/geometrie/__init__.py", b""),
            // Windows-1252: „ä“ = 0xE4.
            (
                "Übung 1/geometrie/punkt.py",
                b"def abstand(x):\n    return f'L\xe4nge {abs(x)}'\n",
            ),
            ("Übung 1/notizen.txt", b"x"),
            ("__MACOSX/Übung 1/._main.py", b"junk"),
        ] {
            z.start_file(name, opts).unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap();
    }
    let imported = sources_import::import(PickKind::SourceZip, &[zip_path], "java").unwrap();
    assert_eq!(imported.language, "python");
    let r = run_files(
        "python",
        imported.files,
        None,
        vec![tc("-3\n", "Länge 3\n")],
    )
    .await;
    assert!(r.compile_ok, "{:?} {:?}", r.hint, r.compile);
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);

    // Java folder with packages below „Abgabe/src/“.
    let src = dir.join("Abgabe/src");
    std::fs::create_dir_all(src.join("bank")).unwrap();
    std::fs::create_dir_all(src.join("app")).unwrap();
    std::fs::write(
        src.join("bank/Konto.java"),
        "package bank;\npublic class Konto { public int doppelt(int x) { return 2 * x; } }\n",
    )
    .unwrap();
    std::fs::write(
        src.join("app/Main.java"),
        "package app;\nimport bank.Konto;\nimport java.util.Scanner;\npublic class Main {\n    \
         public static void main(String[] a) {\n        \
         System.out.println(new Konto().doppelt(new Scanner(System.in).nextInt()));\n    }\n}\n",
    )
    .unwrap();
    let imported =
        sources_import::import(PickKind::SourceFolder, &[dir.join("Abgabe")], "python").unwrap();
    assert_eq!(imported.language, "java");
    let paths: Vec<&str> = imported.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["app/Main.java", "bank/Konto.java"]);
    let r = run_files("java", imported.files, None, vec![tc("21\n", "42\n")]).await;
    assert!(r.compile_ok, "{:?} {:?}", r.hint, r.compile);
    assert_eq!(statuses(&r), vec![TestStatus::Passed], "{:?}", r.tests[0]);
    assert_eq!(r.entry.as_deref(), Some("app.Main"));

    let _ = std::fs::remove_dir_all(&dir);
}

/// The probe container applies exactly the sandbox limits and reads them
/// back. With `EXPECT_LIMITS_ERROR=1` (an engine without working limits,
/// e.g. rootless Podman on cgroup v1, which ignores limits with a warning)
/// the probe must fail with the German limits message instead.
#[tokio::test]
#[ignore = "needs a running Podman engine"]
async fn limits_probe_reads_the_sandbox_limits_back() {
    setup();
    let image = std::env::var("CODE_PRUEFER_PYTHON_IMAGE").unwrap();
    let engine = docker::connect().await.expect("engine");
    let r = runner::probe_limits(&engine, &image).await;
    if std::env::var("EXPECT_LIMITS_ERROR").as_deref() == Ok("1") {
        match r {
            Err(runner::RunnerError::Limits(msg)) => {
                assert!(msg.contains("Podman-Umgebung reparieren"), "{msg}");
                assert!(msg.contains("cgroup-Controller"), "{msg}");
                println!("{msg}");
            }
            other => panic!("expected a limits error, got {other:?}"),
        }
    } else {
        r.expect("limits must work on this engine");
    }
}
