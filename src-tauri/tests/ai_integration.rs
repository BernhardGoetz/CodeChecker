//! Integration tests for the local AI: a real llama-server and, for the
//! pipeline, the real sandbox (Docker/Podman with the runner images).
//!
//! `#[ignore]`d; they need
//! - `CODE_PRUEFER_LLAMA_SERVER`: path to llama-server (debug builds only),
//!   e.g. `scripts/fetch-llama-server.sh linux-x64 /tmp/llama` and
//!   `/tmp/llama/llama-server`,
//! - `CODE_PRUEFER_TEST_MODEL`: a GGUF model, ideally the app's
//!   Qwen2.5-Coder-7B-Instruct Q4_K_M (any GGUF with a chat template works
//!   for the plumbing test),
//! - for `pipeline_on_sample_tasks` additionally the `:dev` runner images
//!   (see `docker_integration.rs`).
//!
//! ```sh
//! cd src-tauri && cargo test --test ai_integration -- --ignored --nocapture --test-threads=1
//! ```

use std::path::PathBuf;
use std::time::Instant;

use code_pruefer_lib::ai::llama::{
    self, ChatMessage, ChatRequest, ChatTemplate, LlamaClient, Llm, PidRecord,
};
use code_pruefer_lib::ai::pipeline::{
    self, ConfidenceLevel, GenerateRequest, SandboxExecutor, Settings,
};
use code_pruefer_lib::ai::prompts;
use code_pruefer_lib::ai::AiError;
use tokio_util::sync::CancellationToken;

fn model() -> PathBuf {
    PathBuf::from(std::env::var("CODE_PRUEFER_TEST_MODEL").expect("CODE_PRUEFER_TEST_MODEL setzen"))
}

fn setup_images() {
    for (var, img) in [
        ("CODE_PRUEFER_PYTHON_IMAGE", "code-pruefer-python:dev"),
        ("CODE_PRUEFER_JAVA_IMAGE", "code-pruefer-java:dev"),
    ] {
        if std::env::var(var).is_err() {
            std::env::set_var(var, img);
        }
    }
}

#[tokio::test]
#[ignore = "benötigt llama-server (CODE_PRUEFER_LLAMA_SERVER) und ein GGUF-Modell (CODE_PRUEFER_TEST_MODEL)"]
async fn llama_server_answers_with_json_schema() {
    let cancel = CancellationToken::new();
    let started = Instant::now();
    let endpoint = llama::ensure_running(&model(), 4, ChatTemplate::FromModel, &cancel, |m| {
        eprintln!("{m}")
    })
    .await
    .expect("llama-server starten");
    eprintln!(
        "Server bereit nach {:.1} s",
        started.elapsed().as_secs_f64()
    );

    // Reuse: same model, same endpoint.
    let again = llama::ensure_running(&model(), 4, ChatTemplate::FromModel, &cancel, |_| {})
        .await
        .unwrap();
    assert_eq!(again.endpoint.base_url, endpoint.endpoint.base_url);

    // Without the API key the server refuses.
    let resp = reqwest::Client::builder()
        .no_proxy()
        .build()
        .unwrap()
        .post(format!(
            "{}/v1/chat/completions",
            endpoint.endpoint.base_url
        ))
        .json(&serde_json::json!({"messages": [{"role": "user", "content": "hi"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 401);

    let client = LlamaClient::new(endpoint.endpoint, cancel.clone()).unwrap();
    let schema = serde_json::json!({
        "type": "object",
        "properties": { "inputs": { "type": "array", "maxItems": 3, "items": { "type": "string" } } },
        "required": ["inputs"]
    });
    let r = client
        .chat(&ChatRequest {
            messages: vec![
                ChatMessage::system("Answer with JSON."),
                ChatMessage::user("Give three test inputs for a program that doubles a number."),
            ],
            temperature: 0.7,
            max_tokens: 256,
            json_schema: Some(schema),
            seed: Some(1),
            prefill: None,
            stop: Vec::new(),
        })
        .await
        .expect("chat");
    eprintln!("Antwort: {}", r.content);
    eprintln!(
        "Token/s: {:?}, Tokens: {:?}, Ende: {:?}",
        r.tokens_per_second, r.completion_tokens, r.finish_reason
    );
    assert!(r.tokens_per_second.is_some());
    if r.finish_reason.as_deref() == Some("stop") {
        // Grammar-constrained: valid JSON of the schema even from a weak model.
        let v: serde_json::Value = serde_json::from_str(&r.content).expect("JSON laut Schema");
        assert!(v["inputs"].is_array());
        assert!(v["inputs"].as_array().unwrap().len() <= 3);
    }

    // Cancelling an ongoing request.
    let cancel2 = CancellationToken::new();
    let endpoint = llama::ensure_running(&model(), 4, ChatTemplate::FromModel, &cancel2, |_| {})
        .await
        .unwrap();
    let client = LlamaClient::new(endpoint.endpoint, cancel2.clone()).unwrap();
    let c = cancel2.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        c.cancel();
    });
    let r = client
        .chat(&ChatRequest {
            messages: vec![ChatMessage::user("Write a very long story.")],
            temperature: 0.7,
            max_tokens: 4000,
            json_schema: None,
            seed: None,
            prefill: None,
            stop: Vec::new(),
        })
        .await;
    match &r {
        Err(AiError::Cancelled) => {}
        // Tiny test models reach their end-of-text within the 20 ms.
        Ok(a) if a.finish_reason.as_deref() == Some("stop") => {
            eprintln!(
                "Antwort vor dem Abbruch fertig ({:?} Tokens)",
                a.completion_tokens
            )
        }
        _ => panic!("{r:?}"),
    }

    // Parallel slots: four requests at once (as the solutions), with the
    // answer starting inside a code block and a stop string.
    let cancel3 = CancellationToken::new();
    let endpoint = llama::ensure_running(&model(), 4, ChatTemplate::FromModel, &cancel3, |_| {})
        .await
        .unwrap();
    let client = LlamaClient::new(endpoint.endpoint, cancel3).unwrap();
    let req = ChatRequest {
        messages: vec![ChatMessage::user("Print 42 in Python.")],
        temperature: 0.7,
        max_tokens: 64,
        json_schema: None,
        seed: None,
        prefill: Some("```python\n".into()),
        stop: vec!["\n```".into()],
    };
    let started = Instant::now();
    let answers = futures_util::future::join_all((0..4).map(|_| client.chat(&req))).await;
    eprintln!(
        "4 parallele Anfragen: {:.2} s",
        started.elapsed().as_secs_f64()
    );
    for a in &answers {
        let a = a.as_ref().expect("parallele Anfrage");
        assert!(a.content.starts_with("```python\n"), "{:?}", a.content);
    }
    assert_eq!(
        client.template_calls(),
        1,
        "identische Anfragen: ein Template-Aufruf"
    );
    llama::shutdown().await;
}

/// Pid of the running llama-server from the pid file in `dir`.
#[cfg(unix)]
fn server_pid(dir: &std::path::Path) -> Option<u32> {
    let raw = std::fs::read(dir.join(llama::PID_FILE)).ok()?;
    serde_json::from_slice::<PidRecord>(&raw)
        .ok()
        .map(|r| r.pid)
}

/// Waits until the pid file names a running server other than `not`, then
/// waits `delay` (the request is under way) and kills it with SIGKILL.
#[cfg(unix)]
async fn kill_server_later(dir: PathBuf, not: Option<u32>, delay: std::time::Duration) -> u32 {
    let pid = loop {
        if let Some(p) = server_pid(&dir).filter(|p| Some(*p) != not) {
            break p;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    };
    tokio::time::sleep(delay).await;
    eprintln!("kill -9 {pid}");
    std::process::Command::new("kill")
        .args(["-9", &pid.to_string()])
        .status()
        .unwrap();
    pid
}

/// Monitoring and restart with a real llama-server: killed during a
/// request, it is restarted and the step repeated once; killed again in
/// the same step, the step fails with a clear message. Prints the log file.
#[cfg(unix)]
#[tokio::test]
#[ignore = "benötigt llama-server (CODE_PRUEFER_LLAMA_SERVER) und ein GGUF-Modell (CODE_PRUEFER_TEST_MODEL)"]
async fn killed_runtime_is_restarted_once_per_step() {
    use std::sync::{Arc, Mutex};
    let dir = std::env::temp_dir().join(format!("cp-kill-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    code_pruefer_lib::applog::init(dir.join("logs"));
    llama::init_state_dir(dir.clone());
    let cancel = CancellationToken::new();
    let spec = llama::ServerSpec {
        model: model(),
        parallel: 1,
        template: ChatTemplate::FromModel,
    };
    let instance = llama::ensure_running(&spec.model, 1, spec.template, &cancel, |_| {})
        .await
        .expect("llama-server starten");
    let key = instance.endpoint.api_key.clone();
    let notices = Arc::new(Mutex::new(Vec::<String>::new()));
    let n = notices.clone();
    let client = LlamaClient::supervised(instance, spec, cancel.clone(), move |m| {
        eprintln!("Hinweis: {m}");
        n.lock().unwrap().push(m);
    })
    .unwrap();
    let req = ChatRequest {
        messages: vec![ChatMessage::user(
            "Write a Python function that checks whether a number is prime, with comments.",
        )],
        temperature: 0.2,
        max_tokens: 200,
        json_schema: None,
        seed: Some(1),
        prefill: None,
        stop: Vec::new(),
    };

    // 1. One kill during the request: restart, the step is repeated.
    let first = server_pid(&dir);
    let killer = tokio::spawn(kill_server_later(
        dir.clone(),
        None,
        std::time::Duration::from_secs(3),
    ));
    let started = Instant::now();
    let r = client.chat(&req).await;
    let killed = killer.await.unwrap();
    assert_eq!(Some(killed), first);
    eprintln!(
        "Nach einem Kill: {:?} in {:.1} s",
        r.as_ref().map(|a| a.completion_tokens),
        started.elapsed().as_secs_f64()
    );
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(client.restarts(), 1);
    assert!(notices
        .lock()
        .unwrap()
        .iter()
        .any(|m| m == llama::RESTART_NOTICE));

    // 2. Killed, restarted, killed again in the same step: final.
    let second = server_pid(&dir);
    let k1 = tokio::spawn({
        let dir = dir.clone();
        async move {
            let a = kill_server_later(dir.clone(), None, std::time::Duration::from_secs(3)).await;
            // After the restart has loaded the model (a few seconds), during
            // the repeated request; a kill while it still loads would end
            // the step as a failed start instead.
            kill_server_later(dir, Some(a), std::time::Duration::from_secs(12)).await
        }
    });
    let r = client.chat(&req).await;
    k1.await.unwrap();
    let e = r.expect_err("zweiter Kill im selben Schritt");
    eprintln!("Meldung:\n{e}");
    assert!(matches!(&e, AiError::Runtime(f) if f.retried), "{e:?}");
    assert!(e.to_string().contains("ohne Erfolg"));
    assert!(e.ends_run());
    assert_ne!(server_pid(&dir), second);

    llama::shutdown().await;
    let log = std::fs::read_to_string(dir.join("logs").join("ki-laufzeit.log")).unwrap();
    eprintln!("--- ki-laufzeit.log ---\n{log}");
    // No key, no prompt, no answer in the log.
    assert!(!log.contains(&key), "Schlüssel im Log");
    assert!(!log.contains("prime"), "Prompt im Log");
    assert!(!log.contains("def "), "Antwort im Log");
    assert!(log.contains("[neustart]") && log.contains("Signal 9"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A broken connection to a healthy runtime (W1): the request fails with
/// "connection lost" while the process runs and `/health` answers. The
/// step is repeated on the same server; nothing is restarted. The log is
/// only checked if it can be read (an earlier test of the same process
/// may have removed the log folder).
#[cfg(unix)]
#[tokio::test]
#[ignore = "benötigt llama-server (CODE_PRUEFER_LLAMA_SERVER) und ein GGUF-Modell (CODE_PRUEFER_TEST_MODEL)"]
async fn lost_connection_to_a_healthy_runtime_does_not_restart_it() {
    use std::sync::{Arc, Mutex};
    use tokio::io::AsyncReadExt;
    let dir = std::env::temp_dir().join(format!("cp-lost-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // The log stays where the first test of this process put it.
    code_pruefer_lib::applog::init(dir.join("logs"));
    let log_file =
        code_pruefer_lib::applog::log_file(&code_pruefer_lib::applog::log_dir().unwrap());
    const MARK: &str = "Test: Verbindungsabbruch";
    code_pruefer_lib::applog::event("test", MARK);
    llama::init_state_dir(dir.clone());
    let cancel = CancellationToken::new();
    let spec = llama::ServerSpec {
        model: model(),
        parallel: 1,
        template: ChatTemplate::FromModel,
    };
    let instance = llama::ensure_running(&spec.model, 1, spec.template, &cancel, |_| {})
        .await
        .expect("llama-server starten");
    let pid = server_pid(&dir);
    // The first request goes to a stub that resets the connection, like
    // a connection the server closed just before it was reused.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let mut buf = [0u8; 4096];
            let _ = sock.read(&mut buf).await;
            #[allow(deprecated)]
            let _ = sock.set_linger(Some(std::time::Duration::ZERO));
            drop(sock);
        }
    });
    let mut broken = instance.clone();
    broken.endpoint.base_url = format!("http://{addr}");
    let notices = Arc::new(Mutex::new(Vec::<String>::new()));
    let n = notices.clone();
    let client = LlamaClient::supervised(broken, spec, cancel.clone(), move |m| {
        eprintln!("Hinweis: {m}");
        n.lock().unwrap().push(m);
    })
    .unwrap();
    let req = ChatRequest {
        messages: vec![ChatMessage::user("Say hello.")],
        temperature: 0.2,
        max_tokens: 20,
        json_schema: None,
        seed: Some(1),
        prefill: None,
        stop: Vec::new(),
    };
    let started = Instant::now();
    let r = client.chat(&req).await;
    eprintln!(
        "Nach Verbindungsabbruch: {:?} in {:.1} s",
        r.as_ref().map(|a| a.completion_tokens),
        started.elapsed().as_secs_f64()
    );
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(client.restarts(), 0);
    assert_eq!(server_pid(&dir), pid, "kein Neustart");
    assert!(!notices
        .lock()
        .unwrap()
        .iter()
        .any(|m| m == llama::RESTART_NOTICE));
    // The next step goes to the real server directly.
    assert!(client.chat(&req).await.is_ok());
    llama::shutdown().await;
    match std::fs::read_to_string(&log_file) {
        Ok(all) if all.contains(MARK) => {
            let log = &all[all.rfind(MARK).unwrap()..];
            eprintln!("--- ki-laufzeit.log ---\n{log}");
            assert!(log.contains("kein Neustart"));
            assert!(!log.contains("– Neustart"));
        }
        _ => eprintln!("Logdatei nicht lesbar (von einem früheren Test entfernt); übersprungen"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

fn local() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().build().unwrap()
}

async fn props(endpoint: &llama::Endpoint) -> serde_json::Value {
    local()
        .get(format!("{}/props", endpoint.base_url))
        .bearer_auth(&endpoint.api_key)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

/// N4/N5/I1 (audit 2): built-in chat template for unverified models, API
/// key only in the environment, alias identity, stale server cleanup.
#[tokio::test]
#[ignore = "benötigt llama-server (CODE_PRUEFER_LLAMA_SERVER) und ein GGUF-Modell (CODE_PRUEFER_TEST_MODEL)"]
async fn llama_server_hardening() {
    let state = std::env::temp_dir().join(format!("code-pruefer-llama-{}", std::process::id()));
    std::fs::create_dir_all(&state).unwrap();
    llama::init_state_dir(state.clone());
    let pid_file = state.join(llama::PID_FILE);
    let cancel = CancellationToken::new();
    // A real model passes the import's metadata check.
    let file = std::fs::File::open(model()).unwrap();
    assert_eq!(
        code_pruefer_lib::ai::gguf::check_header(std::io::BufReader::new(file)),
        Ok(())
    );

    let from_model = llama::ensure_running(&model(), 1, ChatTemplate::FromModel, &cancel, |_| {})
        .await
        .expect("llama-server starten")
        .endpoint;
    let file_template = props(&from_model).await["chat_template"]
        .as_str()
        .unwrap()
        .to_string();
    // Pid file of the running server.
    let record: PidRecord = serde_json::from_slice(&std::fs::read(&pid_file).unwrap()).unwrap();
    assert_eq!(record.exe, llama::server_path().unwrap());

    // The key is not on any command line (only in llama-server's env).
    let mut system = sysinfo::System::new().unwrap();
    system.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing().with_cmd(sysinfo::UpdateKind::Always),
    );
    let server = system
        .process(sysinfo::Pid::from_u32(record.pid))
        .expect("llama-server-Prozess");
    let cmd: Vec<String> = server
        .cmd()
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert!(cmd.iter().any(|a| a == "--alias"), "{cmd:?}");
    for p in system.processes().values() {
        assert!(
            !p.cmd()
                .iter()
                .any(|a| a.to_string_lossy().contains(&from_model.api_key)),
            "API-Schlüssel in der Kommandozeile von {:?}",
            p.name()
        );
    }
    // The key in the environment works; without it: 401, also for /v1/models.
    let resp = local()
        .get(format!("{}/v1/models", from_model.base_url))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 401);
    let models: serde_json::Value = local()
        .get(format!("{}/v1/models", from_model.base_url))
        .bearer_auth(&from_model.api_key)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    eprintln!("/v1/models: {models}");
    let alias = cmd[cmd.iter().position(|a| a == "--alias").unwrap() + 1].clone();
    assert!(llama::is_our_server(&models, &alias));

    // Unverified model: built-in ChatML, not the file's template.
    let builtin = llama::ensure_running(&model(), 1, ChatTemplate::BuiltinChatml, &cancel, |_| {})
        .await
        .expect("llama-server mit eingebautem Template")
        .endpoint;
    assert_ne!(builtin.base_url, from_model.base_url, "neu gestartet");
    let template = props(&builtin).await["chat_template"]
        .as_str()
        .unwrap()
        .to_string();
    eprintln!("Template der Datei: {file_template:?}\nEingebaut: {template:?}");
    assert_ne!(template, file_template);
    assert!(template.contains("<|im_start|>"), "{template}");
    let client = LlamaClient::new(builtin.clone(), cancel.clone()).unwrap();
    let r = client
        .chat(&ChatRequest {
            messages: vec![ChatMessage::user("Print 42 in Python.")],
            temperature: 0.0,
            max_tokens: 16,
            json_schema: None,
            seed: Some(1),
            prefill: None,
            stop: Vec::new(),
        })
        .await
        .expect("Antwort mit eingebautem Template");
    eprintln!("Antwort: {:?}", r.content);

    llama::shutdown().await;
    assert!(!pid_file.exists(), "Pid-Datei nach dem Beenden entfernt");

    // A server left over from a crashed app (started like the app does,
    // own process group) is killed on the next start via its pid file.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let binary = llama::server_path().unwrap();
        let mut orphan = std::process::Command::new(&binary)
            .args([
                "-m",
                &model().display().to_string(),
                "--host",
                "127.0.0.1",
                "--port",
            ])
            .arg(llama::free_port().unwrap().to_string())
            .current_dir(binary.parent().unwrap())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap();
        let record = PidRecord {
            pid: orphan.id(),
            exe: binary.clone(),
        };
        std::fs::write(&pid_file, serde_json::to_vec(&record).unwrap()).unwrap();
        assert_eq!(llama::kill_stale(&pid_file, &binary), Some(orphan.id()));
        let status = orphan.wait().unwrap();
        assert!(!status.success(), "{status:?}");
        assert!(!pid_file.exists());
    }
    std::fs::remove_dir_all(&state).unwrap();
}

struct Sample {
    name: &'static str,
    language: &'static str,
    text: &'static str,
}

const SAMPLES: &[Sample] = &[
    Sample {
        name: "Python, mit Beispielen: Summe",
        language: "python",
        text: "Summe zweier Zahlen\n\nLies zwei ganze Zahlen a und b (durch ein Leerzeichen getrennt, \
               in einer Zeile) und gib ihre Summe aus.\n\nBeispiel 1\nEingabe:\n3 4\nAusgabe:\n7\n\n\
               Beispiel 2\nEingabe:\n-5 12\nAusgabe:\n7\n",
    },
    Sample {
        name: "Java, mit Beispiel: Fakultät",
        language: "java",
        text: "Fakultät\n\nLies eine ganze Zahl n (0 <= n <= 20) und gib n! aus.\n\nBeispiel\nEingabe:\n5\n\
               Ausgabe:\n120\n",
    },
    Sample {
        name: "Python, ohne Beispiele: Vokale zählen",
        language: "python",
        text: "Lies eine Zeile Text und gib aus, wie viele Vokale (a, e, i, o, u, Groß- und \
               Kleinschreibung egal) sie enthält.",
    },
    Sample {
        name: "Java, mehrdeutig/schwer",
        language: "java",
        text: "Schreibe ein Programm, das die Eingabe sinnvoll verarbeitet und das richtige Ergebnis \
               ausgibt. Beispiel: Eingabe 3, Ausgabe 11.",
    },
];

#[tokio::test]
#[ignore = "benötigt llama-server, ein GGUF-Modell und Podman mit den Runner-Images"]
async fn pipeline_on_sample_tasks() {
    setup_images();
    let cancel = CancellationToken::new();
    // At most three (llama slots and sandbox containers, see
    // llama::MAX_PARALLEL_REQUESTS and docker::MAX_SANDBOXES).
    let solutions: usize = llama::server_slots(
        std::env::var("CODE_PRUEFER_TEST_SOLUTIONS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(3),
    );
    // As in the app: one slot per solution (they are requested together
    // with "n"), at most three; the inputs wait for a free slot.
    let endpoint = llama::ensure_running(
        &model(),
        llama::server_slots(solutions),
        ChatTemplate::FromModel,
        &cancel,
        |m| eprintln!("{m}"),
    )
    .await
    .expect("llama-server starten");
    let llm = LlamaClient::new(endpoint.endpoint, cancel.clone()).unwrap();
    let exec = SandboxExecutor::connect(cancel.clone(), |m| eprintln!("{m}"))
        .await
        .expect("Engine");
    let only = std::env::var("CODE_PRUEFER_TEST_SAMPLE").ok();
    for s in SAMPLES
        .iter()
        .filter(|s| only.as_deref().is_none_or(|o| s.name.contains(o)))
    {
        let started = Instant::now();
        let req = GenerateRequest {
            task_text: s.text.into(),
            language: s.language.into(),
            compare_mode: None,
        };
        let r = pipeline::generate(
            &llm,
            &exec,
            &req,
            Settings {
                solutions,
                repair_rounds: 1,
                speeds: None,
            },
            &cancel,
            |p| eprintln!("  [{:?}] {}", p.phase, p.message),
        )
        .await
        .expect("Pipeline");
        eprintln!(
            "== {}: {:?}, {} Tests, {:.0} s, {:.1} Token/s\n   Gründe: {:?}\n   Statistik: {:?}",
            s.name,
            r.confidence.level,
            r.tests.len(),
            started.elapsed().as_secs_f64(),
            r.stats.tokens_per_second.unwrap_or(0.0),
            r.confidence.reasons,
            r.stats
        );
        for t in &r.tests {
            eprintln!(
                "   {}: {:?} -> {:?} ({:.0} %)",
                t.name,
                t.input,
                t.expected,
                t.agreement * 100.0
            );
        }
        // Invariants that hold for every model.
        if r.confidence.level == ConfidenceLevel::Red {
            assert!(r.tests.is_empty());
            assert!(r.reference_solution.is_none());
        } else {
            assert!(!r.tests.is_empty());
            assert!(r.reference_solution.is_some());
        }
        assert!(r.tests.len() <= 15);
    }
    llama::shutdown().await;
}

/// Scripted model with real programs: checks the pipeline against the real
/// sandbox (expected outputs come from executing the solutions).
struct ScriptedLlm {
    calls: std::sync::Mutex<usize>,
    solutions: Vec<&'static str>,
    structure: &'static str,
    inputs: &'static str,
}

impl Llm for ScriptedLlm {
    async fn chat(&self, req: &ChatRequest) -> Result<llama::ChatResponse, AiError> {
        let content = if prompts::is_step(&req.messages, prompts::STRUCTURE_RULES) {
            self.structure.to_string()
        } else if prompts::is_step(&req.messages, prompts::INPUTS_RULES) {
            self.inputs.to_string()
        } else if req.messages.len() > 2 {
            // Repair round.
            self.solutions[0].to_string()
        } else {
            let mut c = self.calls.lock().unwrap();
            *c += 1;
            self.solutions[*c % self.solutions.len()].to_string()
        };
        Ok(llama::ChatResponse {
            content,
            ..Default::default()
        })
    }
}

#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn pipeline_with_real_sandbox() {
    setup_images();
    let cancel = CancellationToken::new();
    let exec = SandboxExecutor::connect(cancel.clone(), |m| eprintln!("{m}"))
        .await
        .expect("Engine");
    let task = "Lies zwei ganze Zahlen a und b und gib a + b aus.\n\nBeispiel\nEingabe:\n3 4\nAusgabe:\n7\n";
    let req = |language: &str| GenerateRequest {
        task_text: task.into(),
        language: language.into(),
        compare_mode: None,
    };
    let structure = r#"{"inputFormat":"a b","outputFormat":"a+b","examples":[{"input":"3 4","output":"7"},{"input":"1 1","output":"2"}],"compareMode":"tokens"}"#;
    let inputs = r#"{"inputs":["0 0","-5 12","2000000000 2000000000"]}"#;

    let python = ScriptedLlm {
        calls: Default::default(),
        solutions: vec![
            "```python\na, b = map(int, input().split())\nprint(a + b)\n```",
            "```python\nimport sys\nprint(sum(map(int, sys.stdin.read().split())))\n```",
            // Wrong: fails the sheet example.
            "```python\na, b = map(int, input().split())\nprint(a * b)\n```",
            // Syntax error -> repaired with solution 0.
            "```python\nprint(\n```",
        ],
        structure,
        inputs,
    };
    let r = pipeline::generate(
        &python,
        &exec,
        &req("python"),
        Settings {
            solutions: 4,
            repair_rounds: 1,
            speeds: None,
        },
        &cancel,
        |_| {},
    )
    .await
    .expect("Pipeline Python");
    eprintln!("Python: {:?} {:?}\n{:?}", r.confidence, r.stats, r.tests);
    // One container and one compile per solution (+1 compile for the repair).
    assert_eq!(exec.counts(), (4, 5));
    assert_eq!(r.stats.examples_found, 1, "invented example dropped");
    assert_eq!(r.stats.solutions_repaired, 1);
    assert_eq!(r.stats.solutions_passed, 3);
    assert_eq!(r.confidence.level, ConfidenceLevel::Green);
    let expected: Vec<&str> = r.tests.iter().map(|t| t.expected.as_str()).collect();
    assert_eq!(expected, vec!["7\n", "0\n", "7\n", "4000000000\n"]);
    assert_eq!(
        r.compare_mode,
        code_pruefer_lib::runner::compare::CompareMode::Tokens {
            case_sensitive: true
        }
    );

    let java = ScriptedLlm {
        calls: Default::default(),
        solutions: vec![
            "```java\nimport java.util.Scanner;\npublic class Main { public static void main(String[] x) { Scanner s = new Scanner(System.in); long a = s.nextLong(), b = s.nextLong(); System.out.println(a + b); } }\n```",
            "```java\nimport java.util.Scanner;\npublic class Main { public static void main(String[] x) { Scanner s = new Scanner(System.in); long a = s.nextLong(), b = s.nextLong(); System.out.println(a + b); } }\n```",
            // int overflow on the last input: outvoted.
            "```java\nimport java.util.Scanner;\npublic class Main { public static void main(String[] x) { Scanner s = new Scanner(System.in); int a = s.nextInt(), b = s.nextInt(); System.out.println(a + b); } }\n```",
        ],
        structure,
        inputs,
    };
    let r = pipeline::generate(
        &java,
        &exec,
        &req("java"),
        Settings {
            solutions: 3,
            repair_rounds: 1,
            speeds: None,
        },
        &cancel,
        |_| {},
    )
    .await
    .expect("Pipeline Java");
    eprintln!("Java: {:?} {:?}\n{:?}", r.confidence, r.stats, r.tests);
    assert_eq!(exec.counts(), (4 + 3, 5 + 3));
    assert_eq!(r.stats.solutions_passed, 3);
    // Two solutions (long) agree, one (int) overflows: 2 of 3 = 67 % -> yellow.
    assert_eq!(r.confidence.level, ConfidenceLevel::Yellow);
    assert_eq!(r.tests.last().unwrap().expected, "4000000000\n");
    assert!(r.reference_solution.unwrap().contains("long a"));
}

/// Several files (1.2.0, P4): solutions with packages and modules are
/// compiled together in the real sandbox; a solution with an invalid path
/// is repaired.
#[tokio::test]
#[ignore = "benötigt Podman und die Runner-Images"]
async fn pipeline_with_real_sandbox_multi_file() {
    setup_images();
    let cancel = CancellationToken::new();
    let exec = SandboxExecutor::connect(cancel.clone(), |m| eprintln!("{m}"))
        .await
        .expect("Engine");
    let structure = r#"{"inputFormat":"a b","outputFormat":"a+b","examples":[{"input":"3 4","output":"7"}],"compareMode":"tokens"}"#;
    let inputs = r#"{"inputs":["0 0","-5 12","2000000000 2000000000"]}"#;
    let settings = || Settings {
        solutions: 3,
        repair_rounds: 1,
        speeds: None,
    };

    let java_task = "Die Klasse Konto im Paket `bank` (Datei bank/Konto.java) hat die Methode \
        summe. Die Klasse Main im Paket `app` liest zwei ganze Zahlen a und b und gibt a + b \
        aus.\n\nBeispiel\nEingabe:\n3 4\nAusgabe:\n7\n";
    let java_ok = "```java\n// File: bank/Konto.java\npackage bank;\n\npublic class Konto {\n    public static long summe(long a, long b) { return a + b; }\n}\n```\n\n```java\n// File: app/Main.java\npackage app;\n\nimport bank.Konto;\nimport java.util.Scanner;\n\npublic class Main {\n    public static void main(String[] x) {\n        Scanner s = new Scanner(System.in);\n        System.out.println(Konto.summe(s.nextLong(), s.nextLong()));\n    }\n}\n```";
    let java_bad = "```java\n// File: ../Konto.java\npackage bank;\npublic class Konto {}\n```\n```java\n// File: app/Main.java\npackage app;\npublic class Main { public static void main(String[] x) {} }\n```";
    let java = ScriptedLlm {
        calls: Default::default(),
        solutions: vec![
            java_ok, // Invalid path (twice): repaired with solution 0.
            java_bad, java_bad,
        ],
        structure,
        inputs,
    };
    let r = pipeline::generate(
        &java,
        &exec,
        &GenerateRequest {
            task_text: java_task.into(),
            language: "java".into(),
            compare_mode: None,
        },
        settings(),
        &cancel,
        |_| {},
    )
    .await
    .expect("Pipeline Java");
    eprintln!("Java: {:?} {:?}\n{:?}", r.confidence, r.stats, r.tests);
    assert!(r.stats.multi_file);
    assert_eq!(r.stats.solutions_passed, 3);
    assert_eq!(r.stats.solutions_repaired, 2);
    assert_eq!(r.confidence.level, ConfidenceLevel::Green);
    let expected: Vec<&str> = r.tests.iter().map(|t| t.expected.as_str()).collect();
    assert_eq!(expected, vec!["7\n", "0\n", "7\n", "4000000000\n"]);
    let paths: Vec<String> = r
        .reference_files
        .unwrap()
        .into_iter()
        .map(|f| f.path)
        .collect();
    assert_eq!(paths, ["bank/Konto.java", "app/Main.java"]);
    assert!(r.reference_solution.unwrap().contains("package app;"));

    let python_task = "Schreiben Sie das Modul `rechnen` mit der Funktion summe(a, b) und das \
        Hauptprogramm main.py, das zwei ganze Zahlen a und b liest und a + b ausgibt.\n\n\
        Beispiel\nEingabe:\n3 4\nAusgabe:\n7\n";
    let python_ok = "```python\n# File: rechnen.py\ndef summe(a, b):\n    return a + b\n```\n```python\n# File: main.py\nfrom rechnen import summe\n\na, b = map(int, input().split())\nprint(summe(a, b))\n```";
    let python = ScriptedLlm {
        calls: Default::default(),
        solutions: vec![
            python_ok,
            // A package with `-m` start would also do; here a sub module.
            "```python\n# File: rechnen/__init__.py\nfrom rechnen.kern import summe\n```\n```python\n# File: rechnen/kern.py\ndef summe(a, b):\n    return a + b\n```\n```python\n# File: main.py\nfrom rechnen import summe\nimport sys\nprint(summe(*map(int, sys.stdin.read().split())))\n```",
            python_ok,
        ],
        structure,
        inputs,
    };
    let r = pipeline::generate(
        &python,
        &exec,
        &GenerateRequest {
            task_text: python_task.into(),
            language: "python".into(),
            compare_mode: None,
        },
        settings(),
        &cancel,
        |_| {},
    )
    .await
    .expect("Pipeline Python");
    eprintln!("Python: {:?} {:?}\n{:?}", r.confidence, r.stats, r.tests);
    assert!(r.stats.multi_file);
    assert_eq!(r.stats.solutions_passed, 3);
    assert_eq!(r.confidence.level, ConfidenceLevel::Green);
    let expected: Vec<&str> = r.tests.iter().map(|t| t.expected.as_str()).collect();
    assert_eq!(expected, vec!["7\n", "0\n", "7\n", "4000000000\n"]);
    assert!(r.reference_files.unwrap().len() >= 2);
}

/// Container CLI: `CONTAINER_CLI` or `podman`.
fn cli() -> String {
    std::env::var("CONTAINER_CLI").unwrap_or_else(|_| "podman".to_string())
}

/// Sandbox containers of this test process (label `de.code-pruefer.sandbox`).
fn sandbox_containers() -> Vec<String> {
    let out = std::process::Command::new(cli())
        .args(["ps", "-aq", "--filter", "label=de.code-pruefer.sandbox"])
        .output()
        .expect("podman ps");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(String::from)
        .collect()
}

/// Podman's API service (`podman system service`) answers.
fn engine_running() -> bool {
    let host = service_uri();
    let Some(path) = host.strip_prefix("unix://") else {
        return false;
    };
    #[cfg(unix)]
    return std::os::unix::net::UnixStream::connect(path).is_ok();
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

/// API endpoint of the test engine: `CONTAINER_HOST`, `DOCKER_HOST` or
/// Podman's rootful default socket.
fn service_uri() -> String {
    ["CONTAINER_HOST", "DOCKER_HOST"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|h| !h.is_empty()))
        .unwrap_or_else(|| "unix:///run/podman/podman.sock".to_string())
}

/// Stops Podman's API service, removes the sandbox containers (as a
/// restarting Podman machine does) and starts the service again a few
/// seconds later in the background.
fn restart_engine() {
    let pattern = "podman system service";
    let _ = std::process::Command::new("pkill")
        .args(["-f", pattern])
        .status();
    let alive = || {
        std::process::Command::new("pgrep")
            .args(["-f", pattern])
            .stdout(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    };
    for _ in 0..300 {
        if !alive() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(!alive(), "podman system service läuft noch");
    let _ = std::process::Command::new(cli())
        .args(["rm", "-f", "--filter", "label=de.code-pruefer.sandbox"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let log = std::env::temp_dir().join("code-pruefer-podman-restart.log");
    std::process::Command::new("sh")
        .args([
            "-c",
            &format!(
                "setsid sh -c 'sleep 3; exec {} system service --time=0 {}' > {} 2>&1 < /dev/null &",
                cli(),
                service_uri(),
                log.display()
            ),
        ])
        .status()
        .expect("podman system service starten");
}

/// Model that restarts the engine while it "writes" the second solution.
struct RestartingLlm {
    inner: ScriptedLlm,
    solution_calls: std::sync::Mutex<usize>,
}

impl Llm for RestartingLlm {
    async fn chat(&self, req: &ChatRequest) -> Result<llama::ChatResponse, AiError> {
        let solution = !prompts::is_step(&req.messages, prompts::STRUCTURE_RULES)
            && !prompts::is_step(&req.messages, prompts::INPUTS_RULES);
        if solution {
            let n = {
                let mut c = self.solution_calls.lock().unwrap();
                *c += 1;
                *c
            };
            if n == 2 {
                eprintln!("-- Podman-Dienst wird neu gestartet --");
                tokio::task::spawn_blocking(restart_engine).await.unwrap();
            }
        }
        self.inner.chat(req).await
    }
}

/// The engine fails in the middle of a test generation (Podman's API service
/// is stopped, the sandbox containers die, and it comes back a few seconds
/// later): the run must reconnect and finish with the same result. Needs a
/// `podman system service` that may be restarted (Linux CI or dev
/// container), so it is opt-in: `CODE_PRUEFER_TEST_ENGINE_RESTART=1`.
#[tokio::test]
#[ignore = "startet podman system service neu; CODE_PRUEFER_TEST_ENGINE_RESTART=1"]
async fn pipeline_survives_engine_restart() {
    if std::env::var("CODE_PRUEFER_TEST_ENGINE_RESTART").as_deref() != Ok("1") {
        eprintln!("übersprungen: CODE_PRUEFER_TEST_ENGINE_RESTART=1 setzen");
        return;
    }
    setup_images();
    assert!(engine_running());
    let before = sandbox_containers();
    let cancel = CancellationToken::new();
    let messages = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let m = messages.clone();
    let exec = SandboxExecutor::connect(cancel.clone(), move |msg| {
        eprintln!("  [Engine] {msg}");
        m.lock().unwrap().push(msg);
    })
    .await
    .expect("Engine");
    let llm = RestartingLlm {
        inner: ScriptedLlm {
            calls: Default::default(),
            solutions: vec![
                "```python\na, b = map(int, input().split())\nprint(a + b)\n```",
                "```python\nimport sys\nprint(sum(map(int, sys.stdin.read().split())))\n```",
                "```python\na, b = map(int, input().split())\nprint(b + a)\n```",
            ],
            structure: r#"{"inputFormat":"a b","outputFormat":"a+b","examples":[{"input":"3 4","output":"7"}],"compareMode":"tokens"}"#,
            inputs: r#"{"inputs":["0 0","-5 12"]}"#,
        },
        solution_calls: Default::default(),
    };
    let req = GenerateRequest {
        task_text: "Lies a und b und gib a + b aus.\n\nBeispiel\nEingabe:\n3 4\nAusgabe:\n7\n"
            .into(),
        language: "python".into(),
        compare_mode: None,
    };
    let started = Instant::now();
    let r = pipeline::generate(
        &llm,
        &exec,
        &req,
        Settings {
            solutions: 3,
            repair_rounds: 1,
            speeds: None,
        },
        &cancel,
        |p| eprintln!("  [{:?}] {}", p.phase, p.message),
    )
    .await
    .expect("Pipeline übersteht den Neustart der Engine");
    eprintln!(
        "Nach Neustart: {:?}, {:.1} s, {} Wiederherstellung(en)\n{:?}",
        r.confidence.level,
        started.elapsed().as_secs_f64(),
        exec.recoveries(),
        r.tests
    );
    assert!(engine_running());
    assert!(exec.recoveries() >= 1, "kein Engine-Fehler beobachtet");
    assert_eq!(r.stats.solutions_passed, 3);
    assert_eq!(r.confidence.level, ConfidenceLevel::Green);
    let expected: Vec<&str> = r.tests.iter().map(|t| t.expected.as_str()).collect();
    assert_eq!(expected, vec!["7\n", "0\n", "7\n"]);
    // Containers left over from the restart are cleaned up as orphans.
    let docker = code_pruefer_lib::runner::docker::connect().await.unwrap();
    code_pruefer_lib::runner::docker::remove_orphans(&docker, std::time::Duration::ZERO)
        .await
        .unwrap();
    let after = sandbox_containers();
    assert!(after.iter().all(|c| before.contains(c)), "{after:?}");
}
