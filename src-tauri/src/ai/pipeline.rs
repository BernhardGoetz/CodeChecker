//! Test generation from a confirmed task text.
//!
//! Core rule: the model never writes expected outputs. It writes candidate
//! solutions and test inputs; expected outputs are the outputs of verified
//! solutions, executed in the sandbox (`runner::collect_outputs`).
//!
//! 1. Structure (JSON): input/output format, examples, comparison mode.
//!    Examples must appear verbatim in the task text, else they are dropped.
//! 2. N candidate solutions (temperature 0.7), precheck.
//! 3. Compile in the sandbox, at most one repair round with the compiler
//!    message.
//! 4. Run against the sheet's examples; failing solutions are dropped.
//! 5. Test inputs only (JSON array, at most 10).
//! 6. Majority vote: every surviving solution runs every input; outputs are
//!    grouped per comparison mode, the largest group gives the expectation.
//! 7. Confidence green / yellow / red; red yields no tests.
//!
//! The flow is generic over the model ([`Llm`]) and the sandbox
//! ([`Executor`]), so it is unit-tested with mocks.

use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use super::eta;
use super::llama::{ChatRequest, ChatResponse, Llm};
use super::multi_file::{self, FileLayout};
use super::no_input;
use super::prompts::{self, SolutionContext, SolutionFormat, MAX_EXAMPLES, MAX_INPUTS};
use super::AiError;
use crate::engine;
use crate::runner::compare::{group_outputs, normalize_newlines, CompareMode};
use crate::runner::prompt_tolerance::{matches_ignoring_prompts, prompt_budget};
use crate::runner::sources::SourceFile;
use crate::runner::template::{self, OutputTemplate};
use crate::runner::{self, languages, StepOutput};

/// Longest accepted task text (the model context is 8192 tokens).
pub const MAX_TASK_CHARS: usize = 12_000;
/// Longest generated test input.
pub const MAX_GENERATED_INPUT_BYTES: usize = 16 * 1024;
/// Share of solutions that must agree for "green": all of them. A test on
/// which the solutions disagree is at most yellow, also with a clear
/// majority.
pub const GREEN_AGREEMENT: f64 = 1.0;
/// Java tests whose expected output has a negative number at least this
/// large although input and sheet outputs have none look like an `int`
/// overflow (see [`overflow_suspect`]).
pub const OVERFLOW_MAGNITUDE: f64 = 1_000_000.0;
pub const SOLUTION_TEMPERATURE: f32 = 0.7;
const STRUCTURE_TEMPERATURE: f32 = 0.0;
const INPUTS_TEMPERATURE: f32 = 0.4;
const RETRY_TEMPERATURE: f32 = 0.3;
const STRUCTURE_MAX_TOKENS: u32 = 1024;
/// Token limit of every solution answer. The answer ends at the closing code
/// fence, so this only bounds runaways: a higher limit changes no answer
/// that fits. It was 640 until issue #97: a sheet with four classes and a
/// `main` needs 1 500 to 2 000 tokens, every solution and repair was cut off
/// and the confidence always red. A cut-off answer is not compiled but
/// repaired with [`prompts::TRUNCATED_REPAIR`]; `llama::CTX_PER_SLOT` leaves
/// room for such a repair.
pub const SOLUTION_MAX_TOKENS: u32 = 2500;

/// Expected length of a solution relative to one file, for the remaining-time
/// estimate only: several files are longer. Pure.
pub fn solution_scale(layout: Option<&FileLayout>) -> f64 {
    match layout {
        None => 1.0,
        Some(l) => {
            let extra = l.file_count().saturating_sub(1).max(1) as f64;
            (1.0 + 0.6 * extra).min(2.5)
        }
    }
}
const INPUTS_MAX_TOKENS: u32 = 1024;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateRequest {
    pub task_text: String,
    pub language: String,
    /// The user's comparison mode (wins over the model's suggestion).
    #[serde(default)]
    pub compare_mode: Option<CompareMode>,
}

impl GenerateRequest {
    /// Backend gate (the confirmation checkbox is the frontend gate).
    pub fn validate(&self) -> Result<&'static languages::LanguageConfig, AiError> {
        if self.task_text.trim().is_empty() {
            return Err(AiError::Other(
                "Die Aufgabenstellung ist leer – bitte zuerst den Aufgabentext einfügen.".into(),
            ));
        }
        let chars = self.task_text.chars().count();
        if chars > MAX_TASK_CHARS {
            return Err(AiError::Other(format!(
                "Die Aufgabenstellung ist zu lang für das KI-Modell ({chars} Zeichen, höchstens \
                 {MAX_TASK_CHARS}). Bitte auf die eigentliche Aufgabe kürzen."
            )));
        }
        if let Some(mode) = &self.compare_mode {
            mode.validate().map_err(AiError::Other)?;
        }
        languages::get(&self.language)
            .ok_or_else(|| AiError::Other(format!("Unbekannte Sprache: {}", self.language)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TestSource {
    /// Example from the task sheet (input verbatim in the text).
    Sheet,
    /// Input generated by the model.
    Generated,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedTest {
    pub name: String,
    pub input: String,
    /// Output of the majority of verified solutions (executed, never
    /// written by the model).
    pub expected: String,
    pub source: TestSource,
    /// Share of surviving solutions that produced this output.
    pub agreement: f64,
    /// Outputs of the solutions outside the majority (agreement below
    /// 100 %): shown so that the expectation can be checked by hand.
    pub alternatives: Vec<Alternative>,
    /// Test program (class and method tasks, see [`super::api_tests`]):
    /// `expected` is its output; `input` is empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
}

/// A differing output of the minority (see [`alternatives`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Alternative {
    /// The output, cut to [`MAX_ALTERNATIVE_CHARS`].
    pub output: String,
    pub truncated: bool,
    /// Number of solutions that printed it.
    pub count: usize,
}

/// Longest alternative output shown.
pub const MAX_ALTERNATIVE_CHARS: usize = 400;
/// At most this many different alternative outputs per test.
pub const MAX_ALTERNATIVES: usize = 3;

/// The valid outputs of the solutions outside `members` (the majority
/// including outputs merged for input prompts), grouped per comparison
/// mode, largest group first, cut to [`MAX_ALTERNATIVES`] and
/// [`MAX_ALTERNATIVE_CHARS`]. Crashes and timeouts are not shown (they
/// have no output to compare). Pure.
pub fn alternatives(
    mode: &CompareMode,
    outputs: &[Option<&StepOutput>],
    members: &[usize],
) -> Vec<Alternative> {
    let others: Vec<&str> = outputs
        .iter()
        .enumerate()
        .filter(|(i, o)| !members.contains(i) && o.is_some_and(valid))
        .map(|(_, o)| o.map_or("", |o| o.stdout.as_str()))
        .collect();
    group_outputs(mode, &others)
        .into_iter()
        .take(MAX_ALTERNATIVES)
        .map(|g| {
            let text = others[g[0]];
            let truncated = text.chars().count() > MAX_ALTERNATIVE_CHARS;
            Alternative {
                output: if truncated {
                    text.chars().take(MAX_ALTERNATIVE_CHARS).collect()
                } else {
                    text.to_string()
                },
                truncated,
                count: g.len(),
            }
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ConfidenceLevel {
    Green,
    Yellow,
    Red,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Confidence {
    pub level: ConfidenceLevel,
    /// German reasons.
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub solutions_requested: usize,
    pub solutions_compiled: usize,
    pub solutions_repaired: usize,
    pub solutions_passed: usize,
    pub examples_found: usize,
    pub examples_discarded: usize,
    /// Output templates with placeholders accepted from the task text.
    pub templates_found: usize,
    /// Templates rejected by the checks (not verbatim, …) or cut off.
    pub templates_discarded: usize,
    /// Model templates joined into one or subsumed by a longer one.
    pub templates_merged: usize,
    pub inputs_generated: usize,
    /// Class and method tasks: test programs written by the model (after
    /// removing duplicates) and the ones that became no test (did not
    /// compile against the majority of the solutions, crashed everywhere,
    /// printed nothing, no majority, same output as three tests already).
    pub programs_generated: usize,
    pub programs_discarded: usize,
    pub tests_dropped: usize,
    /// Model inputs on which every solution crashed or timed out: invalid
    /// for the task (not counted as dropped).
    pub inputs_invalid: usize,
    /// Model tests left out because more than [`MAX_TESTS_PER_OUTPUT`]
    /// had the same expected output.
    pub tests_redundant: usize,
    /// Model inputs outside the limits the task states (dropped before
    /// running, see [`super::limits`]).
    pub inputs_out_of_range: usize,
    /// Model inputs that were really outputs (they contain a line of the
    /// output format, see [`looks_like_output`]); dropped before running.
    pub inputs_like_output: usize,
    /// Model tests dropped as a suspected integer overflow
    /// ([`overflow_suspect`]).
    pub tests_overflow: usize,
    /// The task reads no input (confirmed by running): no inputs were
    /// requested from the model.
    pub no_input: bool,
    /// The task text gives fixed values and asks for no input (see
    /// [`no_input::task_without_input`]): no inputs, reading counts as failure.
    pub fixed_values: bool,
    /// Solutions that read input although the task reads none (after the
    /// repair round).
    pub solutions_read_input: usize,
    /// The opposite: surviving solutions that ignore the input although the
    /// task reads some (same output for different inputs, see
    /// [`ignoring_input`]; after the repair).
    pub solutions_ignoring_input: usize,
    pub llm_calls: usize,
    pub completion_tokens: u64,
    /// Prompt tokens processed (without the prompt cache; a prompt shared
    /// by several answers of one request once) and the wall time of the
    /// prompt processing (concurrent requests counted once).
    pub prompt_tokens: u64,
    pub prompt_ms: u64,
    /// Prompt tokens taken from the server's prompt cache (a prompt shared
    /// by several answers of one request once). Only measured.
    pub cached_tokens: u64,
    /// Completion tokens of every solution answer (first round and
    /// repairs), in the order they arrived. Only measured.
    pub solution_tokens: Vec<u64>,
    /// Solution answers cut off at the token limit (`finish_reason`
    /// "length", first round and repairs). They are not compiled but
    /// repaired with [`prompts::TRUNCATED_REPAIR`] – except multi-file
    /// answers cut off in prose after complete files (see `Run::cut_off`),
    /// which are counted here too.
    pub solutions_truncated: usize,
    /// Solution checks that ended on every example with an error that does
    /// not depend on the input ([`startup_error`], first round and
    /// repairs): reason for a repair round with the error message.
    pub solutions_crashed: usize,
    /// The inputs answer was cut off at the token limit and its complete
    /// inputs were kept (see [`salvage_inputs`]). Only measured.
    pub inputs_salvaged: bool,
    /// The task asks for several files (see [`super::multi_file`]): the
    /// solutions were written and checked as files.
    pub multi_file: bool,
    pub tokens_per_second: Option<f64>,
    pub duration_ms: u64,
    /// Duration per step (for measuring where the time goes).
    pub phase_ms: PhaseTimes,
    /// Measured throughput of the server (all slots together), stored as
    /// the start value of the next run; `None` if too little was measured.
    pub measured_speeds: Option<eta::Speeds>,
}

/// Duration of the steps in milliseconds. The inputs are requested while
/// the solutions are written (in parallel); only a request made afterwards
/// (no-input guess was wrong) adds to the total.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseTimes {
    pub structure: u64,
    /// Writing and checking the solutions (first round).
    pub solutions: u64,
    pub repairs: u64,
    pub inputs: u64,
    /// Running the inputs in the sandbox and the vote.
    pub majority: u64,
}

fn ms(d: Duration) -> u64 {
    d.as_millis() as u64
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateResult {
    pub tests: Vec<GeneratedTest>,
    /// The solution that agreed with the majority most often (several
    /// files: the start file, else the first file).
    pub reference_solution: Option<String>,
    /// The same solution as files, if it has several (a task asking for
    /// several files, see [`super::multi_file`]); absent for one file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_files: Option<Vec<SourceFile>>,
    pub confidence: Confidence,
    /// The model's suggestion; only applied when the user accepts it.
    pub suggested_compare_mode: Option<CompareMode>,
    /// The mode used for verification and majority vote.
    pub compare_mode: CompareMode,
    /// Output templates of the task sheet (format check only, never tests).
    pub output_templates: Vec<OutputTemplate>,
    /// Input format from the structure step (for the variation check).
    pub input_format: String,
    /// Input limits from the structure step (for the variation check).
    pub input_constraints: String,
    pub stats: Stats,
    /// Whether the variation check is suggested for this task: the task
    /// gives fixed values or reads no input (there a solution that is only
    /// right for the given values is most likely). The app sets its switch
    /// to this after every generation; the user can change it.
    pub variation_suggested: bool,
    /// The task is of a kind the test generation cannot check yet (no
    /// tests, no traffic light; the reason is in `confidence.reasons`).
    pub unsupported: Option<Unsupported>,
    /// Method task with a demo program (see
    /// [`super::api_task::method_demo_task`]) before 1.2.0: the tests'
    /// input/output was an assumption. Since 1.2.0 such tasks get test
    /// programs (`task_kind` = api) and this is `None`; kept for older
    /// result files.
    pub io_assumption_note: Option<String>,
    /// Program task (stdin → stdout tests) or class/method task (test
    /// programs, see [`super::api_tests`]).
    pub task_kind: TaskKind,
}

/// What the generated tests are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TaskKind {
    /// Inputs on stdin, expected stdout of the main program.
    #[default]
    Program,
    /// Test programs calling classes and methods directly (issue #59).
    Api,
}

/// Kinds of tasks the test generation cannot check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Unsupported {
    /// Only a class with methods, no main program (see
    /// [`super::api_task::class_only_task`]), in a language without test
    /// programs (fallback; Java and Python get test programs since 1.2.0,
    /// issue #59).
    ApiTask,
}

/// German message for [`Unsupported::ApiTask`].
pub const API_TASK_REASON: &str = "Diese Aufgabe verlangt nur eine Klasse bzw. Methoden ohne \
Hauptprogramm (keine Ein- und Ausgabe über die Konsole). Testprogramme, die die Methoden direkt \
aufrufen, gibt es für diese Sprache nicht – bitte Testfälle von Hand anlegen.";

/// Result for a class-only task in a language without test programs (see
/// [`Unsupported::ApiTask`]): no model call, no tests, no traffic light.
pub fn api_task_result(
    req: &GenerateRequest,
    settings: &Settings,
    started: Instant,
) -> GenerateResult {
    GenerateResult {
        tests: Vec::new(),
        reference_solution: None,
        reference_files: None,
        confidence: Confidence {
            level: ConfidenceLevel::Red,
            reasons: vec![API_TASK_REASON.into()],
        },
        suggested_compare_mode: None,
        compare_mode: req.compare_mode.unwrap_or_default(),
        output_templates: Vec::new(),
        input_format: String::new(),
        input_constraints: String::new(),
        stats: Stats {
            solutions_requested: settings.solutions,
            duration_ms: ms(started.elapsed()),
            ..Stats::default()
        },
        variation_suggested: false,
        unsupported: Some(Unsupported::ApiTask),
        io_assumption_note: None,
        task_kind: TaskKind::Api,
    }
}

/// German note for a method task with a demo program (see
/// [`GenerateResult::io_assumption_note`]). `method`: the method's name if
/// known; `tests`: whether tests were generated, `reads_input`: whether
/// they assume the program reads input.
pub fn method_demo_note(method: Option<&str>, tests: bool, reads_input: bool) -> String {
    let what = match method {
        Some(m) => format!("die Methode {m}"),
        None => "eine Methode".to_string(),
    };
    let mut note = format!(
        "Die Aufgabe verlangt vor allem {what}; ob das Programm etwas über die Konsole einlesen \
         oder ausgeben soll, steht nicht im Text."
    );
    if tests {
        note.push_str(if reads_input {
            " Die Testfälle nehmen an, dass das Programm eine Zeile einliest und das Ergebnis \
             ausgibt – bitte selbst prüfen. Eine richtige Lösung, deren main nur ein festes \
             Beispiel ausgibt, besteht diese Testfälle nicht."
        } else {
            " Die Testfälle nehmen an, dass das Programm ohne Eingabe genau diese Ausgabe macht – \
             bitte selbst prüfen. Eine richtige Lösung mit einem anderen Beispiel in main \
             besteht diese Testfälle nicht."
        });
    }
    note
}

/// Caps the confidence of a method task with a demo program at yellow and
/// puts `note` first. Green becomes yellow (the tests rest on an assumed
/// input/output); red stays red: it only comes from the pipeline itself (no
/// solution passed, no majority, no output fitting the templates – there
/// are no tests then, so no student solution can fail them), never from the
/// input/output assumption, because such a task never counts as requiring
/// input (see `input_required` in [`generate`]).
pub fn cap_for_method_demo(confidence: &mut Confidence, note: &str) {
    if confidence.level == ConfidenceLevel::Green {
        confidence.level = ConfidenceLevel::Yellow;
        confidence.reasons.push(
            "Die erwarteten Ausgaben sind nur ein Hinweis – bitte prüfen, bevor danach bewertet \
             wird."
                .into(),
        );
    }
    confidence.reasons.insert(0, note.to_string());
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// Checking or starting the container engine, preparing the image.
    Engine,
    Model,
    Structure,
    Solutions,
    Inputs,
    Majority,
    /// OCR correction (`ocr_fix`).
    Correction,
    /// Variation check (`variation`).
    Variation,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiProgress {
    pub phase: Phase,
    /// German status line.
    pub message: String,
    pub current: Option<usize>,
    pub total: Option<usize>,
    pub tokens_per_second: Option<f64>,
    /// Remaining time of the test generation, upper end of the range (see
    /// [`eta`]).
    pub eta_seconds: Option<u64>,
    /// Lower end of the range.
    pub eta_low_seconds: Option<u64>,
    /// The range as German text ("ca. 4–6 Min.").
    pub eta_text: Option<String>,
}

impl AiProgress {
    pub fn new(phase: Phase, message: impl Into<String>) -> Self {
        Self {
            phase,
            message: message.into(),
            current: None,
            total: None,
            tokens_per_second: None,
            eta_seconds: None,
            eta_low_seconds: None,
            eta_text: None,
        }
    }
}

/// Result of compiling a program in a [`Session`].
#[derive(Debug, Clone)]
pub struct CompileOutcome {
    /// Compiler output (`None` for languages without a compile step).
    pub output: Option<StepOutput>,
    pub ok: bool,
}

/// One sandbox for one candidate solution: compiled once, then run on the
/// sheet's examples and later on the generated inputs (the majority vote),
/// without a second container or compile run. Errors (no engine, …) abort
/// the pipeline; compile failures are part of the result.
pub trait Session: Send + Sync {
    /// Writes `code` (replacing an earlier program, e.g. after a repair)
    /// and compiles it.
    fn compile(&self, code: &str) -> impl Future<Output = Result<CompileOutcome, AiError>> + Send;
    /// Runs the compiled program once per input.
    fn run(
        &self,
        inputs: &[String],
    ) -> impl Future<Output = Result<Vec<StepOutput>, AiError>> + Send;
    /// Like [`Session::compile`] for a class or method task: `ok` once the
    /// code compiles, also without a main program (test programs call it).
    fn compile_api(
        &self,
        _code: &str,
    ) -> impl Future<Output = Result<CompileOutcome, AiError>> + Send {
        async { Err(AiError::Other(NO_TEST_PROGRAMS.into())) }
    }
    /// Compiles and runs every test program against the program compiled
    /// last (see `runner::test_program`).
    fn run_programs(
        &self,
        _programs: &[String],
    ) -> impl Future<Output = Result<Vec<runner::ProgramOutcome>, AiError>> + Send {
        async { Err(AiError::Other(NO_TEST_PROGRAMS.into())) }
    }
    /// Like [`Session::compile`] (`api`: [`Session::compile_api`]) for a
    /// program of several files (see [`super::multi_file`]); the start is
    /// chosen automatically.
    fn compile_files(
        &self,
        files: &[SourceFile],
        api: bool,
    ) -> impl Future<Output = Result<CompileOutcome, AiError>> + Send {
        async move {
            match files {
                [only] if api => self.compile_api(&only.content).await,
                [only] => self.compile(&only.content).await,
                _ => Err(AiError::Other(NO_FILES.into())),
            }
        }
    }
    /// Removes the sandbox.
    fn close(self) -> impl Future<Output = ()> + Send;
}

/// Error of a [`Session`] without test programs.
const NO_TEST_PROGRAMS: &str = "Testprogramme werden hier nicht unterstützt.";
/// Error of a [`Session`] without programs of several files.
const NO_FILES: &str = "Programme aus mehreren Dateien werden hier nicht unterstützt.";

/// Opens sandbox sessions.
pub trait Executor: Sync {
    type Session: Session;
    fn open(&self, language: &str) -> impl Future<Output = Result<Self::Session, AiError>> + Send;
}

/// Engine status messages ("Podman wird gestartet …").
pub type Notify = Arc<dyn Fn(String) + Send + Sync>;

/// How often one test generation may restart/reconnect the engine.
const MAX_ENGINE_RECOVERIES: usize = 3;
/// How long a recovery waits for an engine that does not answer.
const RECOVERY_WAIT: Duration = Duration::from_secs(60);
const RECOVERY_POLL: Duration = Duration::from_secs(2);
/// Removing a container of an engine that just failed must not hang.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

/// The connection of a run; `generation` counts reconnects.
struct Connection {
    docker: bollard::Docker,
    generation: u64,
}

struct ExecInner {
    cancel: CancellationToken,
    notify: Notify,
    conn: tokio::sync::Mutex<Connection>,
    /// Image per language, from [`runner::prepare`].
    images: tokio::sync::Mutex<HashMap<&'static str, String>>,
    recoveries: AtomicUsize,
    containers: AtomicUsize,
    compiles: AtomicUsize,
    /// [`runner::docker::multi_sandbox_lock`] for the whole run: this run
    /// keeps several containers at once.
    _multi: tokio::sync::OwnedMutexGuard<()>,
}

/// [`Executor`] using the real sandbox. One engine connection per test
/// generation: orphan cleanup and the image check run once per language,
/// not before every program; one container per candidate solution. If the
/// engine fails (e.g. the Podman machine restarts or answers too slowly), it is
/// started again via [`engine::ensure_running`], the container is
/// recreated, the program recompiled and the step repeated.
pub struct SandboxExecutor {
    inner: Arc<ExecInner>,
}

impl SandboxExecutor {
    /// Makes sure the engine runs (starting it if needed) and connects.
    pub async fn connect(
        cancel: CancellationToken,
        notify: impl Fn(String) + Send + Sync + 'static,
    ) -> Result<Self, AiError> {
        let notify: Notify = Arc::new(notify);
        let lock = runner::docker::multi_sandbox_lock().clone();
        let multi = match lock.clone().try_lock_owned() {
            Ok(g) => g,
            Err(_) => {
                notify("Warte, bis eine andere KI-Prüfung ihre Prüf-Container freigibt …".into());
                cancellable(&cancel, async { Ok(lock.lock_owned().await) }).await?
            }
        };
        let n = notify.clone();
        let docker = cancellable(&cancel, async {
            engine::ensure_running(move |m| n(m))
                .await
                .map_err(AiError::Other)
        })
        .await?;
        Ok(Self {
            inner: Arc::new(ExecInner {
                cancel,
                notify,
                conn: tokio::sync::Mutex::new(Connection {
                    docker,
                    generation: 0,
                }),
                images: tokio::sync::Mutex::new(HashMap::new()),
                recoveries: AtomicUsize::new(0),
                containers: AtomicUsize::new(0),
                compiles: AtomicUsize::new(0),
                _multi: multi,
            }),
        })
    }

    /// Number of engine recoveries so far.
    pub fn recoveries(&self) -> usize {
        self.inner.recoveries.load(AtomicOrdering::SeqCst)
    }

    /// Containers started and compile runs so far.
    pub fn counts(&self) -> (usize, usize) {
        (
            self.inner.containers.load(AtomicOrdering::SeqCst),
            self.inner.compiles.load(AtomicOrdering::SeqCst),
        )
    }

    /// Removes orphans and checks the image of `language` (once per language).
    pub async fn prepare(&self, language: &str) -> Result<String, AiError> {
        self.inner.prepare(language).await
    }
}

impl ExecInner {
    async fn client(&self) -> (bollard::Docker, u64) {
        let c = self.conn.lock().await;
        (c.docker.clone(), c.generation)
    }

    async fn prepare(&self, language: &str) -> Result<String, AiError> {
        let lang = runner::language(language).map_err(|e| AiError::Other(e.to_string()))?;
        let mut images = self.images.lock().await;
        if let Some(image) = images.get(lang.id) {
            return Ok(image.clone());
        }
        loop {
            let (docker, generation) = self.client().await;
            let notify = self.notify.clone();
            let r = cancellable(&self.cancel, async {
                Ok(runner::prepare(&docker, lang, &mut |p| notify(engine_progress_text(&p))).await)
            })
            .await?;
            match r {
                Ok(image) => {
                    images.insert(lang.id, image.clone());
                    return Ok(image);
                }
                Err(e) => self.handle(e, generation).await?,
            }
        }
    }

    /// After an engine error: recover (the caller repeats its step) or
    /// give up with the error.
    async fn handle(&self, e: runner::RunnerError, generation: u64) -> Result<(), AiError> {
        if !e.is_engine_error()
            || self.recoveries.fetch_add(1, AtomicOrdering::SeqCst) >= MAX_ENGINE_RECOVERIES
        {
            return Err(AiError::Other(e.to_string()));
        }
        self.recover(generation).await
    }

    /// New connection after an engine error; concurrent callers share one
    /// recovery (the generation tells whether another caller already did it).
    async fn recover(&self, failed: u64) -> Result<(), AiError> {
        let mut conn = self.conn.lock().await;
        if conn.generation != failed {
            return Ok(());
        }
        (self.notify)("Verbindung zur Container-Engine unterbrochen – neuer Versuch …".into());
        let started = Instant::now();
        let docker = loop {
            let notify = self.notify.clone();
            let r = cancellable(&self.cancel, async {
                Ok(engine::ensure_running(move |m| notify(m)).await)
            })
            .await?;
            match r {
                Ok(docker) => break docker,
                // The engine may be restarting by itself (the Podman
                // machine after an update or crash, a service restart): wait a while.
                Err(_) if started.elapsed() < RECOVERY_WAIT => {
                    (self.notify)(format!(
                        "Warte auf die Container-Engine … ({} s)",
                        started.elapsed().as_secs()
                    ));
                    cancellable(&self.cancel, async {
                        tokio::time::sleep(RECOVERY_POLL).await;
                        Ok(())
                    })
                    .await?;
                }
                Err(e) => return Err(AiError::Other(e)),
            }
        };
        conn.docker = docker;
        conn.generation += 1;
        Ok(())
    }
}

/// Container of a [`SandboxSession`] and the connection it belongs to.
struct SessionState {
    sandbox: Option<(runner::SandboxSession, u64)>,
    /// The program (code or files), recompiled after a recovery (`true`:
    /// as class or method code for test programs, see
    /// [`Session::compile_api`]).
    code: Option<(String, Vec<SourceFile>, bool)>,
}

/// [`Session`] of the [`SandboxExecutor`].
pub struct SandboxSession {
    inner: Arc<ExecInner>,
    lang: &'static languages::LanguageConfig,
    image: String,
    state: tokio::sync::Mutex<SessionState>,
}

impl SandboxSession {
    /// Makes sure a container exists; `true` if it was (re)created.
    async fn ensure(&self, st: &mut SessionState) -> Result<(u64, bool), AiError> {
        if let Some((_, generation)) = &st.sandbox {
            return Ok((*generation, false));
        }
        loop {
            let (docker, generation) = self.inner.client().await;
            let r = cancellable(&self.inner.cancel, async {
                Ok(runner::SandboxSession::open(&docker, self.lang, &self.image).await)
            })
            .await?;
            match r {
                Ok(s) => {
                    self.inner.containers.fetch_add(1, AtomicOrdering::SeqCst);
                    st.sandbox = Some((s, generation));
                    return Ok((generation, true));
                }
                Err(e) => self.inner.handle(e, generation).await?,
            }
        }
    }

    /// Drops the (dead) container and recovers the engine.
    async fn fail(
        &self,
        st: &mut SessionState,
        e: runner::RunnerError,
        generation: u64,
    ) -> Result<(), AiError> {
        if e.is_engine_error() {
            if let Some((s, _)) = st.sandbox.take() {
                let _ = tokio::time::timeout(CLOSE_TIMEOUT, s.close()).await;
            }
        }
        self.inner.handle(e, generation).await
    }

    async fn compile_locked(
        &self,
        st: &mut SessionState,
        code: &str,
        files: &[SourceFile],
        api: bool,
    ) -> Result<CompileOutcome, AiError> {
        loop {
            let (generation, _) = self.ensure(st).await?;
            let sandbox = &st.sandbox.as_ref().expect("ensured").0;
            self.inner.compiles.fetch_add(1, AtomicOrdering::SeqCst);
            let r = cancellable(&self.inner.cancel, async {
                Ok(sandbox
                    .compile_detailed(code, files, None, &mut |_| {})
                    .await)
            })
            .await?;
            match r {
                Ok(c) => {
                    return Ok(CompileOutcome {
                        ok: if api { c.compiled } else { c.startable },
                        output: c.output,
                    })
                }
                Err(e) => self.fail(st, e, generation).await?,
            }
        }
    }

    /// Makes sure the container exists and holds the compiled program
    /// (recompiled after a recovery).
    async fn ready(&self, st: &mut SessionState) -> Result<u64, AiError> {
        loop {
            let (generation, fresh) = self.ensure(st).await?;
            if !fresh {
                return Ok(generation);
            }
            // New container after a recovery: compile the program again.
            let Some((code, files, api)) = st.code.clone() else {
                return Err(AiError::Other("Kein Programm übersetzt.".into()));
            };
            if !self.compile_locked(st, &code, &files, api).await?.ok {
                return Err(AiError::Other(
                    "Das Programm ließ sich nach dem Neustart der Container-Engine nicht \
                     mehr übersetzen."
                        .into(),
                ));
            }
        }
    }
}

impl Session for SandboxSession {
    async fn compile(&self, code: &str) -> Result<CompileOutcome, AiError> {
        let mut st = self.state.lock().await;
        st.code = Some((code.to_string(), Vec::new(), false));
        self.compile_locked(&mut st, code, &[], false).await
    }

    async fn compile_api(&self, code: &str) -> Result<CompileOutcome, AiError> {
        let mut st = self.state.lock().await;
        st.code = Some((code.to_string(), Vec::new(), true));
        self.compile_locked(&mut st, code, &[], true).await
    }

    async fn compile_files(
        &self,
        files: &[SourceFile],
        api: bool,
    ) -> Result<CompileOutcome, AiError> {
        let mut st = self.state.lock().await;
        st.code = Some((String::new(), files.to_vec(), api));
        self.compile_locked(&mut st, "", files, api).await
    }

    async fn run(&self, inputs: &[String]) -> Result<Vec<StepOutput>, AiError> {
        let mut st = self.state.lock().await;
        loop {
            let generation = self.ready(&mut st).await?;
            let sandbox = &st.sandbox.as_ref().expect("ensured").0;
            let r = cancellable(&self.inner.cancel, async {
                Ok(sandbox.run(inputs, &mut |_| {}).await)
            })
            .await?;
            match r {
                Ok(outputs) => return Ok(outputs),
                Err(e) => self.fail(&mut st, e, generation).await?,
            }
        }
    }

    async fn run_programs(
        &self,
        programs: &[String],
    ) -> Result<Vec<runner::ProgramOutcome>, AiError> {
        let mut st = self.state.lock().await;
        loop {
            let generation = self.ready(&mut st).await?;
            let sandbox = &st.sandbox.as_ref().expect("ensured").0;
            let r = cancellable(&self.inner.cancel, async {
                Ok(sandbox.run_programs(programs, &mut |_| {}).await)
            })
            .await?;
            match r {
                Ok(outputs) => return Ok(outputs),
                Err(e) => self.fail(&mut st, e, generation).await?,
            }
        }
    }

    async fn close(self) {
        if let Some((s, _)) = self.state.into_inner().sandbox {
            let _ = tokio::time::timeout(CLOSE_TIMEOUT, s.close()).await;
        }
    }
}

impl Executor for SandboxExecutor {
    type Session = SandboxSession;

    async fn open(&self, language: &str) -> Result<SandboxSession, AiError> {
        let lang = runner::language(language).map_err(|e| AiError::Other(e.to_string()))?;
        let image = self.inner.prepare(language).await?;
        let session = SandboxSession {
            inner: self.inner.clone(),
            lang,
            image,
            state: tokio::sync::Mutex::new(SessionState {
                sandbox: None,
                code: None,
            }),
        };
        // Start the container right away (it starts while the model writes).
        let mut st = session.state.lock().await;
        session.ensure(&mut st).await?;
        drop(st);
        Ok(session)
    }
}

/// Runs `f` unless `cancel` fires first.
pub(crate) async fn cancellable<T>(
    cancel: &CancellationToken,
    f: impl Future<Output = Result<T, AiError>>,
) -> Result<T, AiError> {
    tokio::select! {
        biased;
        _ = cancel.cancelled() => Err(AiError::Cancelled),
        r = f => r,
    }
}

/// German status line for image preparation progress.
fn engine_progress_text(p: &runner::Progress) -> String {
    match p {
        runner::Progress::Phase { message } => message.clone(),
        runner::Progress::Load { image, percent } => format!(
            "Lade Image {image} aus dem Installationspaket (einmalig){}",
            percent.map(|p| format!(": {p} %")).unwrap_or_default()
        ),
        runner::Progress::Pull(p) => format!(
            "Lade Image {} herunter{}",
            p.image,
            p.percent.map(|x| format!(": {x} %")).unwrap_or_default()
        ),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    pub solutions: usize,
    pub repair_rounds: usize,
    /// Server throughput for the remaining-time estimate before anything
    /// is measured (last run of the model); `None`: conservative defaults.
    pub speeds: Option<eta::Speeds>,
}

// ---------------------------------------------------------------------------
// Pure helpers

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Structure {
    pub input_format: String,
    /// Limits for the input stated by the task (empty: none stated).
    pub input_constraints: String,
    pub output_format: String,
    pub examples: Vec<Example>,
    pub output_templates: Vec<OutputTemplate>,
    /// Whether the program reads standard input (`None`: not answered).
    pub reads_input: Option<bool>,
    pub compare_mode: Option<String>,
}

/// Whether the task reads input: the model's `readsInput`, else the input
/// format ("keine Eingabe", "none", "no input", empty count as no input).
/// Unclear means "reads input" (no empty test is forced then).
pub fn reads_input(s: &Structure) -> bool {
    if let Some(r) = s.reads_input {
        return r;
    }
    let f = s.input_format.trim().to_lowercase();
    let none = f.is_empty()
        || [
            "none",
            "no input",
            "nothing",
            "n/a",
            "keine",
            "kein",
            "ohne eingabe",
        ]
        .iter()
        .any(|k| f == *k || f.starts_with(&format!("{k} ")) || f.starts_with(&format!("{k}.")))
        || f.contains("no input")
        || f.contains("keine eingabe")
        || f.contains("does not read")
        || f.contains("reads nothing");
    !none
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Example {
    pub input: String,
    pub output: String,
}

/// Parses the model's JSON (tolerates text around the object).
pub fn parse_json<T: serde::de::DeserializeOwned>(answer: &str) -> Option<T> {
    if let Ok(v) = serde_json::from_str(answer.trim()) {
        return Some(v);
    }
    let start = answer.find('{')?;
    let end = answer.rfind('}')?;
    (end > start)
        .then(|| serde_json::from_str(&answer[start..=end]).ok())
        .flatten()
}

/// Mode suggested by the structure step.
pub fn suggested_mode(s: &Structure) -> Option<CompareMode> {
    match s.compare_mode.as_deref()? {
        "lines" => Some(CompareMode::Lines { trim: true }),
        "tokens" => Some(CompareMode::Tokens {
            case_sensitive: true,
        }),
        "float" => Some(CompareMode::Float {
            abs_tol: 1e-6,
            rel_tol: 1e-6,
        }),
        _ => None,
    }
}

pub use crate::runner::compare::normalize_for_match;

/// How far the output of an example may start after its input: at most
/// this many characters (after [`normalize_for_match`]) …
pub const MAX_PAIR_GAP_CHARS: usize = 400;
/// … or at most this many line breaks (layouts with all inputs first and
/// then all outputs), but never more than [`MAX_PAIR_GAP_CHARS_LINES`]
/// characters.
pub const MAX_PAIR_GAP_LINES: usize = 15;
pub const MAX_PAIR_GAP_CHARS_LINES: usize = 1200;

/// Whether the text between an input and its output is short enough for
/// them to belong together.
fn close_enough(gap: &str) -> bool {
    let chars = gap.chars().count();
    chars <= MAX_PAIR_GAP_CHARS
        || (chars <= MAX_PAIR_GAP_CHARS_LINES && gap.matches('\n').count() <= MAX_PAIR_GAP_LINES)
}

/// Words in the text between an input and its output that mark the output
/// of an example („Ausgabe:“, "Output", „→“).
const OUTPUT_MARKERS: &[&str] = &["ausgabe", "output", "erwartet", "expected", "→", "->", "=>"];

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether `pat` occurs in `text` at byte offset `p` as a whole token:
/// where it starts (ends) with a letter or digit, no letter or digit
/// directly before (after) it, and no decimal part after a number (`3`
/// is not in `3.5`).
fn token_at(text: &str, p: usize, pat: &str) -> bool {
    let end = p + pat.len();
    let first = pat.chars().next().is_some_and(is_word_char);
    let last = pat.chars().next_back();
    let before = text[..p].chars().next_back();
    let mut after = text[end..].chars();
    let next = after.next();
    let decimal = last.is_some_and(|c| c.is_ascii_digit())
        && matches!(next, Some('.' | ','))
        && after.next().is_some_and(|c| c.is_ascii_digit());
    !(first && before.is_some_and(is_word_char))
        && !(last.is_some_and(is_word_char) && next.is_some_and(is_word_char))
        && !decimal
}

/// An example counts only if its output (non-empty) and its input appear
/// verbatim in the task text (after [`normalize_for_match`]) as whole
/// tokens (`3` is not in `30` or `3.5`) and belong together: with a
/// non-empty input, the output must start at or after an occurrence of the
/// input and close to it (see [`MAX_PAIR_GAP_CHARS`]). A pair whose input
/// and output only appear far apart is not an example. If other numbers
/// stand between input and output, the pair only counts with an output
/// marker in between ([`OUTPUT_MARKERS`], e.g. all inputs first and then
/// „Ausgabe 1: …“): numbers that only appear scattered in the prose („75
/// bis 89 Punkte 2, 60 bis 74 Punkte 3“) are no example `75 → 3`
/// (regression 1.1.1, „java-note“: an invented example survived and the
/// correct solutions were discarded).
pub fn example_in_text(normalized_text: &str, ex: &Example) -> bool {
    let input = normalize_for_match(&ex.input);
    let output = normalize_for_match(&ex.output);
    if output.is_empty() {
        return false;
    }
    let outputs: Vec<usize> = normalized_text
        .match_indices(output.as_str())
        .map(|(q, _)| q)
        .filter(|&q| token_at(normalized_text, q, &output))
        .collect();
    if outputs.is_empty() {
        return false;
    }
    if input.is_empty() {
        return true;
    }
    normalized_text
        .match_indices(input.as_str())
        .filter(|&(p, _)| token_at(normalized_text, p, &input))
        .any(|(p, _)| {
            let end = p + input.len();
            // The nearest occurrence of the output from here on.
            let Some(q) = outputs.iter().copied().find(|&q| q >= p) else {
                return false;
            };
            // An output starting inside the input (overlap) is close.
            if q <= end {
                return true;
            }
            let gap = &normalized_text[end..q];
            let lower = gap.to_lowercase();
            close_enough(gap)
                && (!gap.chars().any(|c| c.is_ascii_digit())
                    || OUTPUT_MARKERS.iter().any(|m| lower.contains(m)))
        })
}

/// Splits the model's examples into (verbatim, discarded count); at most
/// [`MAX_EXAMPLES`], duplicates removed.
pub fn verify_examples(task_text: &str, examples: &[Example]) -> (Vec<Example>, usize) {
    let text = normalize_for_match(task_text);
    let mut kept: Vec<Example> = Vec::new();
    let mut discarded = 0;
    for ex in examples {
        if !example_in_text(&text, ex) {
            discarded += 1;
            continue;
        }
        let dup = kept.iter().any(|k| {
            normalize_for_match(&k.input) == normalize_for_match(&ex.input)
                && normalize_for_match(&k.output) == normalize_for_match(&ex.output)
        });
        if !dup && kept.len() < MAX_EXAMPLES {
            kept.push(ex.clone());
        }
    }
    (kept, discarded)
}

/// Safety net against placeholder templates extracted as examples (a
/// placeholder must never become an expected output). Independent of the
/// input, an example is dropped if its output
/// - contains a placeholder token of an accepted template (word boundary),
/// - or fits a template as a whole.
///
/// Returns the kept examples and the number dropped.
pub fn drop_template_examples(
    examples: Vec<Example>,
    templates: &[OutputTemplate],
) -> (Vec<Example>, usize) {
    if templates.is_empty() {
        return (examples, 0);
    }
    let before = examples.len();
    let kept: Vec<Example> = examples
        .into_iter()
        .filter(|e| {
            let has_placeholder = templates
                .iter()
                .flat_map(|t| &t.placeholders)
                .any(|p| template::contains_token(&e.output, p));
            let is_template = templates
                .iter()
                .any(|t| normalize_for_match(&t.text) == normalize_for_match(&e.output));
            !(has_placeholder || is_template)
        })
        .collect();
    let dropped = before - kept.len();
    (kept, dropped)
}

/// Whether an output fits the output templates (always without templates).
pub fn fits_templates(templates: &[OutputTemplate], o: &StepOutput) -> bool {
    template::check_output(templates, &o.stdout).is_none()
}

/// German confidence reason when output templates were found.
pub const TEMPLATE_REASON: &str = "Ausgabevorlage mit Platzhaltern erkannt – sie wird nur als \
Formatprüfung verwendet, nicht als Beispiel.";

/// German confidence reason when the templates were dropped for this run.
pub const TEMPLATE_FALLBACK_REASON: &str = "Die Ausgaben aller Lösungen passten nicht zur \
erkannten Ausgabevorlage; die Vorlage wurde verworfen. Bitte das Format von Hand prüfen.";

/// German red reason when no output fitted the templates.
pub const TEMPLATE_MISMATCH_REASON: &str = "Die Ausgaben der Lösungen passten nicht zur erkannten \
Ausgabevorlage; es werden keine Testfälle erzeugt. Bitte Vorlage und Aufgabentext prüfen und \
Testfälle von Hand anlegen.";

/// Templates found only without the model (see
/// [`template::detect_templates`]) lose against a verified example with
/// non-empty input that they would drop: a verbatim input/output pair is
/// the stronger evidence. Templates whose placeholders the sheet declares
/// explicitly stay. Returns the kept templates and the number dropped.
pub fn drop_contradicted_templates(
    templates: Vec<OutputTemplate>,
    from_model: &[bool],
    declared: &[String],
    examples: &[Example],
) -> (Vec<OutputTemplate>, usize) {
    let before = templates.len();
    let kept: Vec<OutputTemplate> = templates
        .into_iter()
        .enumerate()
        .filter(|(i, t)| {
            let weak = !from_model.get(*i).copied().unwrap_or(true)
                && !t.placeholders.iter().all(|p| declared.contains(p));
            !weak
                || !examples.iter().any(|e| {
                    !normalize_for_match(&e.input).is_empty()
                        && drop_template_examples(vec![e.clone()], std::slice::from_ref(t)).1 > 0
                })
        })
        .map(|(_, t)| t)
        .collect();
    let dropped = before - kept.len();
    (kept, dropped)
}

/// The templates together must describe a verified example of the sheet:
/// if an example's output does not fit them (e.g. one line of the output
/// has no template, because the model's template for it was discarded),
/// the verbatim input/output pair wins and all templates are dropped –
/// otherwise every correct solution would fail the example. Returns the
/// kept templates and the number dropped.
pub fn drop_incomplete_templates(
    templates: Vec<OutputTemplate>,
    examples: &[Example],
) -> (Vec<OutputTemplate>, usize) {
    if examples
        .iter()
        .any(|e| template::check_output(&templates, &e.output).is_some())
    {
        let n = templates.len();
        return (Vec::new(), n);
    }
    (templates, 0)
}

/// Whether the task reads input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputNeed {
    /// The model says so (or the input format says "keine Eingabe"); still
    /// confirmed by running the solutions with [`PROBE_INPUT`].
    NoInput,
    Reads,
    /// Nothing known (e.g. the structure step failed).
    Unknown,
}

/// Input a program without input ignores (never a test case).
pub const PROBE_INPUT: &str = "1\n2\n3\n";

/// Whether the task reads input. An empty structure (failed structure
/// step) is `Unknown`, never `NoInput`: [`reads_input`] alone would say
/// "no input" there.
pub fn input_need(s: &Structure, examples: &[Example]) -> InputNeed {
    if s.reads_input == Some(true)
        || examples
            .iter()
            .any(|e| !normalize_for_match(&e.input).is_empty())
    {
        return InputNeed::Reads;
    }
    if s.reads_input == Some(false) {
        return InputNeed::NoInput;
    }
    if s.input_format.trim().is_empty() {
        InputNeed::Unknown
    } else if reads_input(s) {
        InputNeed::Reads
    } else {
        InputNeed::NoInput
    }
}

/// Name of the test with empty input that is added when the task has an
/// output template or reads no input, but has no test without input.
pub const EMPTY_INPUT_TEST: &str = "KI-Test (ohne Eingabe)";

/// stdin text: LF line ends and a final newline (unless empty).
pub fn as_stdin(s: &str) -> String {
    let s = normalize_newlines(s);
    if s.is_empty() || s.ends_with('\n') {
        s
    } else {
        format!("{s}\n")
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct InputsAnswer {
    pub inputs: Vec<String>,
}

/// Inputs from an answer cut off at the token limit: every string of the
/// `"inputs"` array that was closed before the cut. `None` if the answer
/// has no such array or not one complete string.
///
/// The model sometimes writes one very long input (e.g. a thousand lines)
/// and runs into the limit; a second request mostly does the same. The
/// complete inputs before it are kept instead.
pub fn salvage_inputs(answer: &str) -> Option<InputsAnswer> {
    let key = answer.find("\"inputs\"")?;
    let rest = &answer[key + "\"inputs\"".len()..];
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();
    let mut rest = rest.strip_prefix('[')?;
    let mut inputs = Vec::new();
    loop {
        rest = rest.trim_start();
        if !rest.starts_with('"') {
            break;
        }
        // End of the string: the next quote not escaped by a backslash.
        let mut end = None;
        let mut escaped = false;
        for (i, c) in rest.char_indices().skip(1) {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => {
                    end = Some(i);
                    break;
                }
                _ => {}
            }
        }
        let Some(end) = end else { break };
        let Ok(s) = serde_json::from_str::<String>(&rest[..=end]) else {
            break;
        };
        inputs.push(s);
        rest = rest[end + 1..].trim_start();
        match rest.strip_prefix(',') {
            Some(r) => rest = r,
            None => break,
        }
    }
    (!inputs.is_empty()).then_some(InputsAnswer { inputs })
}

/// Generated inputs: stdin form, no duplicates (also of `existing`), not
/// too long, at most [`MAX_INPUTS`].
pub fn clean_inputs(raw: &[String], existing: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in raw {
        let s = as_stdin(r);
        if s.len() > MAX_GENERATED_INPUT_BYTES {
            continue;
        }
        let key = normalize_for_match(&s);
        let seen = out
            .iter()
            .chain(existing.iter())
            .any(|e| normalize_for_match(e) == key);
        if !seen {
            out.push(s);
        }
        if out.len() >= MAX_INPUTS {
            break;
        }
    }
    out
}

/// Shortest input line (characters) that [`looks_like_output`] compares.
pub const MIN_OUTPUT_LINE_CHARS: usize = 8;

/// Whether a generated input is really an output: one of its lines (at
/// least [`MIN_OUTPUT_LINE_CHARS`] characters, at least three letters) is
/// literally part of the output format or of an output template, e.g. the
/// heading „Temperaturrechner“ of a whole transcript „Temperaturrechner\nGeben
/// Sie … ein: 100 °C entspricht 373.15 K …“ that the model wrote as input
/// (KI-Benchmark py-temperaturrechner, 1.2.0). Such an input is not one the
/// task requires; every correct solution rejects it, and solutions with
/// different error handling then never agree. Pure, unit-tested.
pub fn looks_like_output(input: &str, output_texts: &[&str]) -> bool {
    output_line(input, output_texts).is_some()
}

/// The first line of `input` that makes it an output (see
/// [`looks_like_output`]). Pure.
pub fn output_line(input: &str, output_texts: &[&str]) -> Option<String> {
    normalize_newlines(input)
        .lines()
        .map(str::trim)
        .find(|line| {
            line.chars().count() >= MIN_OUTPUT_LINE_CHARS
                && line.chars().filter(|c| c.is_alphabetic()).count() >= 3
                && output_texts.iter().any(|o| o.contains(line))
        })
        .map(str::to_string)
}

/// [`clean_inputs`] without the inputs that are really outputs; returns
/// the kept inputs and how many were outputs. Pure, unit-tested.
pub fn keep_inputs(
    raw: &[String],
    existing: &[String],
    output_texts: &[&str],
) -> (Vec<String>, usize) {
    let cleaned = clean_inputs(raw, existing);
    let before = cleaned.len();
    let kept: Vec<String> = cleaned
        .into_iter()
        .filter(|i| !looks_like_output(i, output_texts))
        .collect();
    let dropped = before - kept.len();
    (kept, dropped)
}

/// German red reason: no test because the model wrote outputs instead of
/// test inputs (also after the follow-up).
pub const INPUTS_LIKE_OUTPUT_REASON: &str = "Die KI schrieb statt Testeingaben mehrfach \
Bildschirmausgaben des Programms; es werden keine Testfälle erzeugt. Testfälle bitte von Hand \
anlegen.";

/// The input format, unless it says „no input“ while the task reads input
/// (the model's `readsInput` or a verified example with input): such a
/// contradiction made the model write whole output transcripts as test
/// inputs (KI-Benchmark py-temperaturrechner, 1.2.0). Then the prompts get
/// no input format. Pure, unit-tested.
pub fn usable_input_format(s: &Structure, no_input: bool) -> &str {
    let says_none = !s.input_format.trim().is_empty()
        && !reads_input(&Structure {
            input_format: s.input_format.clone(),
            reads_input: None,
            ..Structure::default()
        });
    if !no_input && says_none {
        ""
    } else {
        &s.input_format
    }
}

/// A usable run: exited normally, in time, output complete.
pub fn valid(o: &StepOutput) -> bool {
    o.exit_code == Some(0) && !o.timed_out && !o.stdout_truncated
}

/// Python errors that a program hits whatever its input: a name that was
/// never defined or imported, an import that fails (last line of the
/// traceback).
const PYTHON_STARTUP_ERRORS: &[&str] = &["NameError:", "ImportError:", "ModuleNotFoundError:"];

/// Java errors of the same kind: a class, method or field the program
/// needs is missing at run time, or the start class cannot be started.
const JAVA_STARTUP_ERRORS: &[&str] = &[
    "java.lang.NoClassDefFoundError",
    "java.lang.ClassNotFoundException",
    "java.lang.NoSuchMethodError",
    "java.lang.NoSuchFieldError",
    "java.lang.ExceptionInInitializerError",
    "java.lang.IncompatibleClassChangeError",
    "java.lang.AbstractMethodError",
    "Error: Could not find or load main class",
    "Error: Main method not found",
];

/// The error message of a run that stopped with an error that does not
/// depend on the input ([`PYTHON_STARTUP_ERRORS`], [`JAVA_STARTUP_ERRORS`]),
/// e.g. `NameError: name 'Punkt' is not defined` because `main.py` forgot
/// an import. `None` for a valid run, a time-out or any other error (a
/// `ValueError` or an exception of the task's own logic can depend on the
/// input). Pure.
pub fn startup_error(language: &str, o: &StepOutput) -> Option<String> {
    if o.timed_out || o.exit_code == Some(0) || o.exit_code.is_none() {
        return None;
    }
    let found = match language {
        "python" => o.stderr.lines().any(|l| {
            let l = l.trim_start();
            PYTHON_STARTUP_ERRORS.iter().any(|e| l.starts_with(e))
        }),
        "java" => JAVA_STARTUP_ERRORS.iter().any(|e| o.stderr.contains(e)),
        _ => false,
    };
    found.then(|| o.stderr.trim().to_string())
}

/// Majority for one input over all surviving solutions (`None` = no valid
/// output). Returns (index of a solution in the largest group, its group's
/// members). Crashes count as disagreement.
pub fn majority(
    mode: &CompareMode,
    outputs: &[Option<&StepOutput>],
) -> Option<(usize, Vec<usize>)> {
    let valid_idx: Vec<usize> = outputs
        .iter()
        .enumerate()
        .filter(|(_, o)| o.is_some_and(valid))
        .map(|(i, _)| i)
        .collect();
    let texts: Vec<&str> = valid_idx
        .iter()
        .map(|&i| outputs[i].map_or("", |o| o.stdout.as_str()))
        .collect();
    let groups = group_outputs(mode, &texts);
    let top = groups.first()?;
    let members: Vec<usize> = top.iter().map(|&g| valid_idx[g]).collect();
    Some((members[0], members))
}

/// Majority vote that tolerates input prompts (see
/// [`majority_ignoring_prompts`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptMajority {
    /// A solution of the prompt-free group: its output is the expectation.
    pub rep: usize,
    /// All solutions of the merged group (counts for the majority).
    pub members: Vec<usize>,
    /// The solutions of the prompt-free group (they get the wins).
    pub exact_members: Vec<usize>,
    /// Size of the largest group of equal outputs within `members` (counts
    /// for the agreement: merging can save a test, but not make it green).
    pub exact: usize,
}

impl PromptMajority {
    /// Whether outputs with prompts were merged into the group.
    pub fn merged(&self) -> bool {
        self.members.len() > self.exact_members.len()
    }
}

/// Like [`majority`], but a group whose output matches another group's
/// output once input prompts are removed (the same tolerance as for AI tests,
/// budget from `input`) is merged into that group; the expectation is the
/// output of the prompt-free group, i.e. an output a solution really wrote.
/// Without input there is no merging and the result equals [`majority`].
pub fn majority_ignoring_prompts(
    mode: &CompareMode,
    outputs: &[Option<&StepOutput>],
    input: &str,
) -> Option<PromptMajority> {
    let valid_idx: Vec<usize> = outputs
        .iter()
        .enumerate()
        .filter(|(_, o)| o.is_some_and(valid))
        .map(|(i, _)| i)
        .collect();
    let texts: Vec<&str> = valid_idx
        .iter()
        .map(|&i| outputs[i].map_or("", |o| o.stdout.as_str()))
        .collect();
    let groups = group_outputs(mode, &texts);
    let budget = prompt_budget(input);
    let mut best: Option<PromptMajority> = None;
    for (y, group) in groups.iter().enumerate() {
        let mut members = group.clone();
        let mut exact = group.len();
        if budget > 0 {
            for (x, other) in groups.iter().enumerate() {
                if x != y
                    && matches_ignoring_prompts(mode, texts[group[0]], texts[other[0]], budget)
                        .is_some()
                {
                    members.extend(other);
                    exact = exact.max(other.len());
                }
            }
        }
        if best
            .as_ref()
            .is_none_or(|b| members.len() > b.members.len())
        {
            members.sort_unstable();
            best = Some(PromptMajority {
                rep: valid_idx[group[0]],
                members: members.iter().map(|&g| valid_idx[g]).collect(),
                exact_members: group.iter().map(|&g| valid_idx[g]).collect(),
                exact,
            });
        }
    }
    best
}

/// German confidence reason when outputs with prompts were merged.
pub const PROMPT_MERGED_REASON: &str = "Einige Lösungen gaben zusätzlich \
Eingabeaufforderungen oder Beschriftungen aus; erwartet wird die Ausgabe ohne sie – bitte prüfen.";

/// Inputs to [`decide_confidence`].
#[derive(Debug, Clone, Default)]
pub struct Evidence {
    pub solutions: usize,
    pub compiled: usize,
    pub survivors: usize,
    pub examples: usize,
    pub tests: usize,
    pub dropped: usize,
    /// Lowest agreement over the generated tests.
    pub min_agreement: Option<f64>,
    /// The templates were dropped: no output fitted them.
    pub template_fallback: bool,
    /// No test because no output fitted the templates.
    pub template_mismatch: bool,
    /// Tests whose majority needed merging outputs with input prompts.
    pub prompt_merged: usize,
    /// Model inputs on which every solution crashed (only a note).
    pub invalid: usize,
    /// Tests dropped as a suspected integer overflow: yellow.
    pub overflow: usize,
    /// The task reads input, but most surviving solutions printed the same
    /// for different inputs (they ignore the input, see
    /// [`ignoring_input`]), also after the repair: never green.
    pub input_ignored: bool,
    /// The task text or a sheet example clearly asks for input: with
    /// [`Evidence::input_ignored`] red, else yellow.
    pub input_required: bool,
    /// The solutions ignored the input at first and were repaired: yellow.
    pub input_repaired: bool,
    /// The program reads input (not confirmed as a task without input):
    /// then a single test is too little for green.
    pub reads_input: bool,
    /// Model inputs dropped as outputs ([`looks_like_output`]); without
    /// any test the red reason says so.
    pub inputs_like_output: usize,
}

/// German yellow reason: a task that reads input got only one test (e.g.
/// only the sheet's example because no model input was usable).
pub const SINGLE_TEST_REASON: &str = "Nur ein einziger Testfall – zu wenig, um sich auf die \
Lösungen zu verlassen (für Grün sind mindestens zwei nötig). Bitte weitere Testfälle mit \
anderen Eingaben ergänzen.";

/// German red reason when the solutions ignore the input.
pub const INPUT_IGNORED_REASON: &str = "Die Lösungen lesen die Eingabe nicht: Für verschiedene \
Eingaben gaben sie immer dieselbe Ausgabe aus (z. B. nur das Ergebnis für das Beispiel aus dem \
Text), auch nach einer Reparatur. Solche Testfälle wären falsch, deshalb werden keine erzeugt. \
Vermutlich sagt der Aufgabentext nicht genau, was das Programm einlesen und ausgeben soll – \
Testfälle bitte von Hand anlegen.";

/// German yellow reason when the solutions ignore the input, but the task
/// text does not clearly ask for input.
pub const INPUT_IGNORED_NOTE: &str = "Die Lösungen gaben für alle Eingaben dieselbe Ausgabe aus – \
liest das Programm überhaupt eine Eingabe? Bitte prüfen, ob die Testfälle sinnvoll sind.";

/// German yellow reason when the solutions were repaired to read the input.
pub const INPUT_REPAIRED_REASON: &str = "Die Lösungen lasen die Eingabe zunächst nicht (gleiche \
Ausgabe für verschiedene Eingaben) und wurden repariert. Wie das Programm einliest, steht nicht \
eindeutig im Text – bitte das Ein-/Ausgabeformat der Testfälle prüfen.";

/// German confidence reason for tests dropped as suspected overflow.
pub fn overflow_reason(n: usize) -> String {
    format!(
        "{n} KI-Testfall/-fälle verworfen: Die Lösungen gaben bei großen Eingaben große negative \
         Zahlen aus – vermutlich ein Ganzzahl-Überlauf (int). Ob die Aufgabe so große Eingaben \
         verlangt, bitte selbst prüfen."
    )
}

/// Integer tokens of a text („-1270505460“, also „Summe: -5.“).
fn integers(text: &str) -> impl Iterator<Item = f64> + '_ {
    text.split(|c: char| c.is_whitespace() || ",;:=()[]{}".contains(c))
        .filter_map(|w| {
            let w = w.trim_end_matches('.');
            let digits = w.strip_prefix('-').unwrap_or(w);
            (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()))
                .then(|| w.parse::<f64>().ok())
                .flatten()
        })
}

/// A generated Java test that looks like an `int` overflow: its expected
/// output has a negative number of at least [`OVERFLOW_MAGNITUDE`], while
/// neither its input nor any sheet output has a negative number. All
/// solutions overflow alike (regression „summe_java“, KI-Benchmark 1.1.1:
/// inputs 5000 and 65535, sum of squares negative, 100 % agreement). An
/// overflow that wraps to a positive number is not found this way. Pure.
pub fn overflow_suspect(input: &str, expected: &str, sheet_outputs: &[String]) -> bool {
    let negative = |t: &str| integers(t).any(|x| x < 0.0);
    !negative(input)
        && !sheet_outputs.iter().any(|o| negative(o))
        && integers(expected).any(|x| x <= -OVERFLOW_MAGNITUDE)
}

/// Note (no reason for yellow) when model inputs were invalid for the task.
fn invalid_note(n: usize) -> String {
    format!(
        "{n} KI-Eingabe(n) nicht übernommen: Alle Lösungen brachen damit ab oder überschritten \
         das Zeitlimit – die Eingabe passt wohl nicht zur Aufgabe."
    )
}

fn pct(x: f64) -> String {
    format!("{:.0} %", x * 100.0)
}

/// Green: the sheet's examples were passed, at least two solutions survived
/// and they all agree on every test (no suspected overflow). Red: no solution survived or
/// no test is left. Yellow otherwise (a hint, not a reliable expectation).
pub fn decide_confidence(e: &Evidence) -> Confidence {
    if e.survivors == 0 {
        let reason = if e.compiled == 0 {
            format!(
                "Keine der {} erzeugten Lösungen ließ sich kompilieren bzw. ausführen.",
                e.solutions
            )
        } else {
            format!(
                "Keine der {} erzeugten Lösungen hat die Beispiele des Aufgabenblatts bestanden.",
                e.solutions
            )
        };
        return Confidence {
            level: ConfidenceLevel::Red,
            reasons: vec![
                reason,
                "Es werden deshalb keine Testfälle erzeugt – die Aufgabe ist für das Modell zu \
                 schwer oder der Text ist unklar. Testfälle bitte von Hand anlegen."
                    .into(),
            ],
        };
    }
    if e.tests == 0 {
        let reason = if e.template_mismatch {
            TEMPLATE_MISMATCH_REASON.into()
        } else if e.inputs_like_output > 0 {
            INPUTS_LIKE_OUTPUT_REASON.into()
        } else {
            "Die Lösungen waren sich bei keiner Eingabe mehrheitlich einig; es werden keine \
             Testfälle erzeugt. Testfälle bitte von Hand anlegen."
                .into()
        };
        let mut reasons = vec![reason];
        if e.invalid > 0 {
            reasons.push(invalid_note(e.invalid));
        }
        return Confidence {
            level: ConfidenceLevel::Red,
            reasons,
        };
    }
    if e.input_ignored && e.input_required {
        return Confidence {
            level: ConfidenceLevel::Red,
            reasons: vec![INPUT_IGNORED_REASON.into()],
        };
    }
    let mut yellow: Vec<String> = Vec::new();
    if e.input_ignored {
        yellow.push(INPUT_IGNORED_NOTE.into());
    }
    if e.input_repaired {
        yellow.push(INPUT_REPAIRED_REASON.into());
    }
    if e.examples == 0 {
        yellow.push(
            "Im Aufgabentext wurden keine Beispiele (wörtlich) gefunden – die Lösungen konnten \
             nicht am Blatt geprüft werden."
                .into(),
        );
    }
    if e.survivors == 1 {
        yellow.push(
            "Nur eine Lösung hat die Prüfung bestanden – kein Mehrheitsvergleich möglich.".into(),
        );
    }
    let close = e.min_agreement.filter(|a| *a < GREEN_AGREEMENT);
    if let Some(a) = close {
        yellow.push(format!(
            "Bei mindestens einem Testfall waren sich die Lösungen nicht einig (gleiche Ausgabe \
             bei {}); die abweichenden Ausgaben stehen beim Testfall.",
            pct(a)
        ));
    }
    if e.overflow > 0 {
        yellow.push(overflow_reason(e.overflow));
    }
    if e.template_fallback {
        yellow.push(TEMPLATE_FALLBACK_REASON.into());
    }
    if e.dropped > 0 {
        yellow.push(format!(
            "{} Eingabe(n) verworfen, weil sich die Lösungen nicht einig waren.",
            e.dropped
        ));
    }
    if e.prompt_merged > 0 {
        yellow.push(PROMPT_MERGED_REASON.into());
    }
    if e.reads_input && e.tests == 1 {
        yellow.push(SINGLE_TEST_REASON.into());
    }
    if yellow.is_empty() {
        let agree = e.min_agreement.map_or("100 %".to_string(), pct);
        let mut reasons = vec![format!(
            "{} von {} Lösungen haben alle {} Beispiel(e) des Aufgabenblatts bestanden; \
             Übereinstimmung der Lösungen je Testfall: mindestens {agree}.",
            e.survivors, e.solutions, e.examples
        )];
        if e.invalid > 0 {
            reasons.push(invalid_note(e.invalid));
        }
        Confidence {
            level: ConfidenceLevel::Green,
            reasons,
        }
    } else {
        if e.invalid > 0 {
            yellow.push(invalid_note(e.invalid));
        }
        yellow.push(
            "Die erwarteten Ausgaben sind nur ein Hinweis – bitte prüfen, bevor danach bewertet \
             wird."
                .into(),
        );
        Confidence {
            level: ConfidenceLevel::Yellow,
            reasons: yellow,
        }
    }
}

// ---------------------------------------------------------------------------
// Flow

/// Expected answer lengths for the remaining-time estimate (tokens) until
/// real answers are known.
const STRUCTURE_EXPECTED_TOKENS: f64 = 250.0;
const SOLUTION_EXPECTED_TOKENS: f64 = 350.0;
/// Without input the solutions also label every output line and name
/// every value ([`prompts::STEPS_RULE`]): measured 219 instead of 142 tokens
/// on average (KI-Benchmark 1.1.1), so the prior grew by the same factor
/// (350 × 219 / 142 ≈ 540). With the short labels instead of the long
/// comments these answers were 7 % shorter (KI-Benchmark 1.1.2-e1b: 257
/// instead of 278 tokens on the same tasks): 540 × 0.93 ≈ 500.
const SOLUTION_EXPECTED_TOKENS_NO_INPUT: f64 = 500.0;
const INPUTS_EXPECTED_TOKENS: f64 = 250.0;
/// Characters per prompt token until the structure step measured it
/// (German task text, code: rather 3.5; fewer means more tokens).
const CHARS_PER_TOKEN: f64 = 3.0;
/// Chat template tokens per request.
const TEMPLATE_TOKENS: f64 = 30.0;
/// A repair request also carries the first answer and the error.
const REPAIR_EXTRA_CHARS: f64 = 2000.0;
/// Sandbox time of the solution check (compile, examples, probe) and of
/// the majority vote, for compiled languages (Java) and others.
const CHECK_SECONDS: (f64, f64) = (10.0, 4.0);
const MAJORITY_SECONDS: (f64, f64) = (10.0, 5.0);
/// Test programs of a class or method task: expected answer length (5
/// short programs) and the matrix in the sandbox (per solution in parallel:
/// every program compiled and run, Java ≈ 2 s each).
const TEST_PROGRAMS_EXPECTED_TOKENS: f64 = 700.0;
const MATRIX_SECONDS: (f64, f64) = (14.0, 4.0);
/// How often the progress line (and its remaining time) is refreshed
/// while nothing else happens.
const ETA_TICK: Duration = Duration::from_secs(5);

/// Step of a run, for the remaining-time estimate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Structure,
    /// All solutions at once (and the inputs, if requested alongside).
    Round,
    /// Repairs of this many solutions.
    Repairs(usize),
    /// Inputs requested after the solutions (no-input guess was wrong).
    Inputs,
    Majority,
}

/// What the remaining-time estimate knows about the run (see [`eta`]).
struct Plan {
    step: Step,
    step_started: Instant,
    chars_per_token: f64,
    structure_chars: f64,
    solution_chars: f64,
    inputs_chars: f64,
    /// Characters of the start every step's prompt shares
    /// ([`prompts::shared_prefix_chars`]): after the structure step it comes
    /// from llama-server's prompt cache and costs no prompt processing.
    shared_chars: f64,
    solutions: usize,
    /// The inputs are requested alongside the solutions.
    parallel_inputs: bool,
    /// The task reads no input: longer solution answers are expected.
    no_input: bool,
    /// Expected solution length relative to one file (several files:
    /// larger, see [`solution_scale`]).
    solution_scale: f64,
    /// Output tokens of the solution answers so far.
    solution_tokens: Vec<f64>,
    compiled: bool,
    prior: eta::Speeds,
    /// Expected output of the request alongside the solutions (inputs, or
    /// test programs for a class or method task).
    inputs_tokens: f64,
    /// Sandbox time of the majority vote (compiled, other languages); for
    /// test programs the matrix of solutions × programs.
    majority_seconds: (f64, f64),
}

fn chars(messages: &[super::llama::ChatMessage]) -> f64 {
    messages
        .iter()
        .map(|m| m.content.chars().count())
        .sum::<usize>() as f64
}

impl Plan {
    fn prompt(&self, chars: f64) -> f64 {
        chars / self.chars_per_token + TEMPLATE_TOKENS
    }

    /// Prompt tokens of a request that starts with the shared prefix, which
    /// the server takes from its prompt cache (only the rest is processed).
    fn uncached_prompt(&self, chars: f64) -> f64 {
        self.prompt((chars - self.shared_chars).max(0.0))
    }

    /// Realistic output of one solution: the mean of the answers so far.
    fn solution_gen(&self) -> f64 {
        if self.solution_tokens.is_empty() {
            self.solution_scale
                * if self.no_input {
                    SOLUTION_EXPECTED_TOKENS_NO_INPUT
                } else {
                    SOLUTION_EXPECTED_TOKENS
                }
        } else {
            self.solution_tokens.iter().sum::<f64>() / self.solution_tokens.len() as f64
        }
    }

    fn sandbox(&self, s: (f64, f64)) -> f64 {
        if self.compiled {
            s.0
        } else {
            s.1
        }
    }

    fn work(&self, step: Step) -> eta::Work {
        // A request after the structure step finds the shared prefix in
        // the prompt cache – except the inputs requested alongside the
        // solutions (see [`Step::Round`]).
        let solution = eta::Work {
            prompt_tokens: self.uncached_prompt(self.solution_chars),
            gen_tokens: self.solution_gen(),
            sandbox_seconds: 0.0,
        };
        let inputs = eta::Work {
            prompt_tokens: self.uncached_prompt(self.inputs_chars),
            gen_tokens: self.inputs_tokens,
            sandbox_seconds: 0.0,
        };
        let check = eta::Work {
            sandbox_seconds: self.sandbox(CHECK_SECONDS),
            ..eta::Work::default()
        };
        match step {
            Step::Structure => eta::Work {
                prompt_tokens: self.prompt(self.structure_chars),
                gen_tokens: STRUCTURE_EXPECTED_TOKENS,
                sandbox_seconds: 0.0,
            },
            Step::Round => {
                // One request for all solutions: the prompt is processed
                // once, the answers are generated together.
                let round = eta::Work {
                    gen_tokens: solution.gen_tokens * self.solutions as f64,
                    ..solution
                }
                .plus(check);
                if self.parallel_inputs {
                    // llama-server b11700 keeps a prompt in one slot only:
                    // the solutions take the slot of the structure step, the
                    // inputs alongside get an empty one and process the
                    // whole prompt again (measured with b11700).
                    round.plus(eta::Work {
                        prompt_tokens: self.prompt(self.inputs_chars),
                        ..inputs
                    })
                } else {
                    round
                }
            }
            Step::Repairs(k) => eta::Work {
                prompt_tokens: self.uncached_prompt(self.solution_chars + REPAIR_EXTRA_CHARS),
                ..solution
            }
            .times(k as f64)
            .plus(check),
            Step::Inputs => inputs,
            Step::Majority => eta::Work {
                sandbox_seconds: self.sandbox(self.majority_seconds),
                ..eta::Work::default()
            },
        }
    }

    /// Work of the steps after `step` (repairs are only counted once they
    /// start).
    fn later(&self, step: Step) -> eta::Work {
        let majority = self.work(Step::Majority);
        match step {
            Step::Structure => self.work(Step::Round).plus(majority),
            Step::Round | Step::Repairs(_) | Step::Inputs => majority,
            Step::Majority => eta::Work::default(),
        }
    }
}

/// Last progress line, repeated with a fresh remaining time.
#[derive(Clone)]
struct LastProgress {
    phase: Phase,
    message: String,
    step: Option<(usize, usize)>,
}

/// Repair rounds are skipped once a clear majority of the solutions passed
/// already (more than half, at least two): another passing solution would
/// not change the vote much, but costs a full generation. Pure.
pub fn repairs_needed(solutions: usize, passed: usize) -> bool {
    !(passed >= 2 && passed * 2 > solutions)
}

struct Shared<P> {
    stats: Stats,
    tps_sum: f64,
    tps_n: usize,
    on_progress: P,
    plan: Plan,
    meter: eta::Meter,
    /// Start of the run (time base of the meter).
    clock: Instant,
    /// Prompt processing per request on the clock (start, end) in seconds;
    /// concurrent requests overlap (see [`eta::covered_seconds`]).
    prompt_spans: Vec<(f64, f64)>,
    last: Option<LastProgress>,
}

/// Ends a request on the meter also when it is dropped (cancelled, early
/// end): the concurrency must not stay counted.
struct InFlight<'s, P> {
    shared: &'s Mutex<Shared<P>>,
    started: f64,
    sample: Option<eta::Sample>,
}

impl<P> Drop for InFlight<'_, P> {
    fn drop(&mut self) {
        let mut s = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        let now = s.clock.elapsed().as_secs_f64();
        let (started, sample) = (self.started, self.sample.take());
        s.meter.finish(now, started, sample);
    }
}

/// State of one test generation, shared by the concurrent solution tasks.
struct Run<'a, L, E, P> {
    llm: &'a L,
    exec: &'a E,
    lang: &'static languages::LanguageConfig,
    /// The task asks for several files (see [`multi_file::expected_files`]):
    /// solutions are written and checked as files. `None`: one file, as
    /// before 1.2.0.
    layout: Option<FileLayout>,
    /// A class task with a freely designed demo `main`
    /// (see [`super::api_task::free_demo_class_task`]).
    free_demo: bool,
    /// Cancelled by the user or after a fatal error in one of the tasks.
    cancel: CancellationToken,
    shared: Mutex<Shared<P>>,
}

/// A program ready to compile (see [`Run::prepare`]).
struct Prepared {
    /// The code (several files: the start file's).
    code: String,
    /// Several files; empty for one code block.
    files: Vec<SourceFile>,
}

/// One candidate solution while it is generated, checked and repaired.
struct Attempt<S> {
    messages: Vec<super::llama::ChatMessage>,
    answer: Option<String>,
    session: Option<S>,
    /// Why the program did not compile (missing code block, no class with `main`,
    /// compiler message): reason for a repair round.
    failure: Option<String>,
    /// The program (several files: the start file, see
    /// [`multi_file::ExtractedFiles::main_content`]).
    code: Option<String>,
    /// The program's files if the task asks for several (else empty).
    files: Vec<SourceFile>,
    compiled: bool,
    passes: bool,
    example_outputs: Vec<StepOutput>,
    /// The model failed for this solution (counts as failed).
    llm_error: Option<AiError>,
    /// The sandbox failed or the run was cancelled: aborts everything.
    fatal: Option<AiError>,
    /// The task reads no input, but the program read some (crashed, timed
    /// out or printed something else on the probe): reason for a repair
    /// round with [`prompts::NO_INPUT_REPAIR`].
    reads_input: bool,
    /// The answer was cut off at the token limit: not compiled, reason for
    /// a repair round with [`prompts::TRUNCATED_REPAIR`].
    truncated: bool,
    /// The program compiled but stopped on every example with an error that
    /// does not depend on the input ([`startup_error`], kept in
    /// `failure`): reason for a repair round with
    /// [`prompts::runtime_repair_messages_in`].
    crashed: bool,
}

impl<S> Attempt<S> {
    fn new(messages: Vec<super::llama::ChatMessage>) -> Self {
        Self {
            messages,
            answer: None,
            session: None,
            failure: None,
            code: None,
            files: Vec::new(),
            compiled: false,
            passes: false,
            example_outputs: Vec::new(),
            llm_error: None,
            fatal: None,
            reads_input: false,
            truncated: false,
            crashed: false,
        }
    }

    /// Takes a solution answer; `truncated`: cut off at the token limit
    /// (see [`Attempt::truncated`], [`Run::cut_off`]).
    fn set_answer(&mut self, r: ChatResponse, truncated: bool) {
        self.truncated = truncated;
        self.answer = Some(r.content);
    }
}

impl<L, E, P> Run<'_, L, E, P>
where
    L: Llm + Sync,
    E: Executor,
    P: FnMut(AiProgress) + Send,
{
    fn check(&self) -> Result<(), AiError> {
        if self.cancel.is_cancelled() {
            Err(AiError::Cancelled)
        } else {
            Ok(())
        }
    }

    fn shared(&self) -> std::sync::MutexGuard<'_, Shared<P>> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn tps(&self) -> Option<f64> {
        let s = self.shared();
        (s.tps_n > 0).then(|| s.tps_sum / s.tps_n as f64)
    }

    fn progress(&self, phase: Phase, message: String, step: Option<(usize, usize)>) {
        let tps = self.tps();
        let mut s = self.shared();
        s.last = Some(LastProgress {
            phase,
            message: message.clone(),
            step,
        });
        let eta = {
            let p = &s.plan;
            let speeds = s.meter.blended(p.prior);
            eta::eta_range(
                p.work(p.step),
                p.step_started.elapsed().as_secs_f64(),
                p.later(p.step),
                speeds,
            )
        };
        (s.on_progress)(AiProgress {
            phase,
            message,
            current: step.map(|s| s.0),
            total: step.map(|s| s.1),
            tokens_per_second: tps,
            eta_seconds: eta.map(|e| e.high),
            eta_low_seconds: eta.map(|e| e.low),
            eta_text: eta.map(eta::format_range),
        });
    }

    /// Enters the next step of the remaining-time estimate.
    fn step(&self, step: Step) {
        let mut s = self.shared();
        s.plan.step = step;
        s.plan.step_started = Instant::now();
    }

    /// Repeats the last progress line with a fresh remaining time.
    fn tick(&self) {
        let last = self.shared().last.clone();
        if let Some(l) = last {
            self.progress(l.phase, l.message, l.step);
        }
    }

    async fn chat(&self, req: ChatRequest) -> Result<ChatResponse, AiError> {
        let mut rs = self.chat_n(req, 1).await?;
        rs.pop()
            .ok_or_else(|| AiError::Http("Leere Antwort der KI-Laufzeit".into()))
    }

    /// `n` answers to one request (see [`Llm::chat_n`]); `n = 1` is a plain
    /// request.
    async fn chat_n(&self, req: ChatRequest, n: usize) -> Result<Vec<ChatResponse>, AiError> {
        self.check()?;
        let (started, wall) = {
            let mut s = self.shared();
            let now = s.clock.elapsed().as_secs_f64();
            (s.meter.start(now), now)
        };
        let mut flight = InFlight {
            shared: &self.shared,
            started,
            sample: None,
        };
        let r = tokio::select! {
            biased;
            _ = self.cancel.cancelled() => Err(AiError::Cancelled),
            r = self.llm.chat_n(&req, n) => r,
        };
        let samples: Vec<eta::Sample> = r
            .iter()
            .flatten()
            .map(|r| eta::Sample {
                prompt_tokens: r.prompt_tokens,
                prompt_ms: r.prompt_ms,
                gen_tokens: r.completion_tokens,
                gen_tps: r.tokens_per_second,
            })
            .collect();
        // One request: its prompt was processed once.
        let combined = eta::Sample::combine(&samples);
        flight.sample = combined;
        drop(flight);
        let rs = r?;
        {
            let mut s = self.shared();
            for r in &rs {
                if let Some(t) = r.completion_tokens.filter(|_| req.prefill.is_some()) {
                    // A solution answer: realistic length for the estimate.
                    s.plan.solution_tokens.push(t as f64);
                    s.stats.solution_tokens.push(t);
                }
                if req.prefill.is_some() && r.finish_reason.as_deref() == Some("length") {
                    s.stats.solutions_truncated += 1;
                }
                if let Some(t) = r.tokens_per_second {
                    s.tps_sum += t;
                    s.tps_n += 1;
                }
                s.stats.completion_tokens += r.completion_tokens.unwrap_or(0);
            }
            let prompt_tokens = combined.and_then(|c| c.prompt_tokens);
            // Like the prompt: every answer of one request reports the
            // shared prompt's cache hit, counted once.
            let cached_tokens = rs.iter().filter_map(|r| r.cached_tokens).max().unwrap_or(0);
            if s.plan.step == Step::Structure {
                // The whole prompt, also when part of it came from the cache
                // (the same task again).
                let total = prompt_tokens.map(|t| t + cached_tokens);
                if let Some(t) = total.filter(|t| *t > 50) {
                    let cpt = s.plan.structure_chars / t as f64;
                    s.plan.chars_per_token = cpt.clamp(1.5, 4.5);
                }
            }
            s.stats.llm_calls += 1;
            s.stats.prompt_tokens += prompt_tokens.unwrap_or(0);
            s.stats.cached_tokens += cached_tokens;
            if let Some(ms) = combined.and_then(|c| c.prompt_ms).filter(|m| *m > 0.0) {
                // The prompt is processed right at the start of the request
                // (the template comes from the cache or takes milliseconds).
                s.prompt_spans.push((wall, wall + ms / 1000.0));
            }
        }
        self.check()?;
        Ok(rs)
    }

    /// JSON step with one retry on unparsable answers.
    async fn json_step<T: serde::de::DeserializeOwned>(
        &self,
        messages: Vec<super::llama::ChatMessage>,
        schema: serde_json::Value,
        temperature: f32,
        max_tokens: u32,
    ) -> Result<Option<T>, AiError> {
        for t in [temperature, RETRY_TEMPERATURE] {
            let r = self
                .chat(ChatRequest {
                    messages: messages.clone(),
                    temperature: t,
                    max_tokens,
                    json_schema: Some(schema.clone()),
                    seed: None,
                    prefill: None,
                    stop: Vec::new(),
                })
                .await?;
            if let Some(v) = parse_json(&r.content) {
                return Ok(Some(v));
            }
        }
        Ok(None)
    }

    /// The inputs step: like [`Self::json_step`], but an answer cut off at
    /// the token limit is not requested again – its complete inputs are
    /// kept ([`salvage_inputs`]). Only if nothing can be kept, the second
    /// request follows.
    async fn inputs_step(
        &self,
        messages: Vec<super::llama::ChatMessage>,
    ) -> Result<Option<InputsAnswer>, AiError> {
        for t in [INPUTS_TEMPERATURE, RETRY_TEMPERATURE] {
            let r = self
                .chat(ChatRequest {
                    messages: messages.clone(),
                    temperature: t,
                    max_tokens: INPUTS_MAX_TOKENS,
                    json_schema: Some(prompts::inputs_schema()),
                    seed: None,
                    prefill: None,
                    stop: Vec::new(),
                })
                .await?;
            if let Some(v) = parse_json(&r.content) {
                return Ok(Some(v));
            }
            if r.finish_reason.as_deref() == Some("length") {
                if let Some(v) = salvage_inputs(&r.content) {
                    self.shared().stats.inputs_salvaged = true;
                    return Ok(Some(v));
                }
            }
        }
        Ok(None)
    }

    /// A solution request: the answer starts inside the code block and
    /// ends at its closing fence (no explanations).
    ///
    /// Several files: the answer starts with the first file's path and runs
    /// to its end (one block per file), with a larger token limit.
    fn solution_request(&self, messages: Vec<super::llama::ChatMessage>) -> ChatRequest {
        let (prefill, stop) = match self.layout {
            None => (
                prompts::code_prefill(self.lang.id),
                vec![prompts::CODE_STOP.to_string()],
            ),
            Some(_) => (prompts::files_prefill(self.lang.id), Vec::new()),
        };
        ChatRequest {
            messages,
            temperature: SOLUTION_TEMPERATURE,
            max_tokens: SOLUTION_MAX_TOKENS,
            json_schema: None,
            seed: None,
            prefill: Some(prefill),
            stop,
        }
    }

    /// The solution answer was cut off at the token limit before its code
    /// was complete. Several files run without a stop string: an answer cut
    /// off in prose after its last closed code block is complete – if its
    /// files can be read and (`api`: not needed) have a start; else the
    /// rest of the files is probably missing.
    fn cut_off(&self, r: &ChatResponse, api: bool) -> bool {
        r.finish_reason.as_deref() == Some("length")
            && !(self.layout.is_some()
                && multi_file::blocks_closed(&r.content)
                && multi_file::extract_files(&r.content, self.lang)
                    .is_ok_and(|x| api || x.start_hint.is_none()))
    }

    /// Format of the solution answers.
    fn format(&self) -> SolutionFormat {
        if self.layout.is_some() {
            SolutionFormat::Files
        } else {
            SolutionFormat::Single
        }
    }

    /// The program in a solution answer, ready to compile: one code block
    /// (`api`: no main needed), or the files of a multi-file answer (see
    /// [`multi_file::extract_files`]). `Err`: English reason for a repair.
    fn prepare(&self, answer: &str, api: bool) -> Result<Prepared, String> {
        if self.layout.is_none() {
            return match prompts::extract_code(answer, self.lang.id) {
                None => Err("No code block found in the answer.".into()),
                Some(c) if !api && languages::precheck(self.lang, &c).is_some() => {
                    Err("The program needs exactly one top-level class with \
                     `public static void main(String[] args)`."
                        .into())
                }
                Some(c) => Ok(Prepared {
                    code: c,
                    files: Vec::new(),
                }),
            };
        }
        let x = multi_file::extract_files(answer, self.lang)?;
        if let Some(layout) = self.layout.as_ref() {
            let missing = multi_file::missing_files(layout, &x.files);
            if !missing.is_empty() {
                return Err(multi_file::missing_files_reason(&missing));
            }
        }
        if let Some(hint) = x.start_hint.as_ref().filter(|_| !api) {
            let rule = match self.lang.id {
                "java" => "Exactly one class must have `public static void main(String[] args)`."
                    .to_string(),
                _ => format!(
                    "The program must start with `{}` in the top folder.",
                    self.layout
                        .as_ref()
                        .map(FileLayout::python_start)
                        .unwrap_or_else(|| runner::python::DEFAULT_START.to_string())
                ),
            };
            return Err(format!("{} {rule} ({hint})", multi_file::NO_SINGLE_START));
        }
        Ok(Prepared {
            code: x.main_content(),
            files: x.files,
        })
    }

    /// Compiles a prepared program in `session`.
    async fn compile_prepared(
        &self,
        session: &E::Session,
        p: &Prepared,
        api: bool,
    ) -> Result<CompileOutcome, AiError> {
        match (p.files.is_empty(), api) {
            (true, false) => session.compile(&p.code).await,
            (true, true) => session.compile_api(&p.code).await,
            (false, api) => session.compile_files(&p.files, api).await,
        }
    }

    /// Compiles the answer in the attempt's sandbox and runs the examples.
    async fn check_answer(
        &self,
        a: &mut Attempt<E::Session>,
        examples: &[Example],
        example_mode: &CompareMode,
        example_inputs: &[String],
        templates: &[OutputTemplate],
        no_input: Option<NoInputCheck>,
    ) -> Result<(), AiError> {
        let answer = a.answer.clone().unwrap_or_default();
        a.failure = None;
        a.passes = false;
        a.reads_input = false;
        a.crashed = false;
        if a.truncated {
            // An incomplete program: compiling it only wastes time, the
            // repair asks for a shorter one.
            a.failure = Some(prompts::TRUNCATED_REPAIR.into());
            return Ok(());
        }
        let program = match self.prepare(&answer, false) {
            Ok(p) => p,
            Err(reason) => {
                a.failure = Some(reason);
                return Ok(());
            }
        };
        let Some(session) = a.session.as_ref() else {
            return Ok(());
        };
        self.check()?;
        let compiled = self.compile_prepared(session, &program, false).await?;
        if !compiled.ok {
            a.failure = Some(compiler_text(compiled.output.as_ref()));
            return Ok(());
        }
        a.compiled = true;
        a.code = Some(program.code);
        a.files = program.files;
        a.example_outputs = if example_inputs.is_empty() {
            Vec::new()
        } else {
            self.check()?;
            session.run(example_inputs).await?
        };
        // `example_inputs` are the sheet's examples, possibly followed by the
        // forced empty input (output template, see `generate`). The examples'
        // outputs must be valid, fit the template and match; the forced
        // empty input never disqualifies a solution (if it fails, the test
        // is only dropped in the majority vote).
        a.passes = a.example_outputs.len() == example_inputs.len()
            && examples.iter().zip(&a.example_outputs).all(|(ex, o)| {
                valid(o)
                    && fits_templates(templates, o)
                    && example_mode.matches(&ex.output, &o.stdout)
            });
        // Stopped on every example (sheet examples; without them the empty
        // input and the probe of a task without input) with an error that no
        // input avoids (missing import, unknown name, class not found): the
        // solution fails, the error message is the reason for a repair. The
        // repaired program has to pass the same checks again.
        let checked: Vec<usize> = if !examples.is_empty() {
            (0..examples.len()).collect()
        } else {
            no_input.map(|c| vec![c.empty, c.probe]).unwrap_or_default()
        };
        let errors: Vec<Option<String>> = checked
            .iter()
            .map(|&i| {
                a.example_outputs
                    .get(i)
                    .and_then(|o| startup_error(self.lang.id, o))
            })
            .collect();
        if !errors.is_empty() && errors.iter().all(Option::is_some) {
            a.passes = false;
            a.crashed = true;
            a.failure = errors.into_iter().next().flatten();
            self.shared().stats.solutions_crashed += 1;
            return Ok(());
        }
        // A task without input (recognised from the text): reading input
        // disqualifies the solution, the empty input and the probe must give
        // the same valid output.
        if let Some(c) = no_input.filter(|_| a.passes) {
            let ok = match (
                a.example_outputs.get(c.empty),
                a.example_outputs.get(c.probe),
            ) {
                (Some(e), Some(p)) => {
                    valid(e) && valid(p) && example_mode.matches(&e.stdout, &p.stdout)
                }
                _ => false,
            };
            if !ok {
                a.passes = false;
                a.reads_input = true;
                a.failure = Some(prompts::NO_INPUT_REPAIR.into());
            }
        }
        Ok(())
    }

    /// Records an error: the model failed for this solution, or (sandbox,
    /// cancel) everything stops.
    fn record_error(&self, a: &mut Attempt<E::Session>, e: AiError, from_llm: bool) {
        // A runtime failure (already repeated once after a restart) ends
        // the whole run, like a sandbox error.
        if from_llm && !e.ends_run() {
            a.llm_error = Some(e);
        } else {
            if !matches!(e, AiError::Cancelled) {
                // Stop the other tasks quickly.
                self.cancel.cancel();
            }
            a.fatal = Some(e);
        }
    }
}

// ---------------------------------------------------------------------------
// Class and method tasks: test programs (issue #59)

/// Longest answer of the test program step (5 short programs).
const TEST_PROGRAMS_MAX_TOKENS: u32 = 1536;
const TEST_PROGRAMS_TEMPERATURE: f32 = 0.4;

impl<L, E, P> Run<'_, L, E, P>
where
    L: Llm + Sync,
    E: Executor,
    P: FnMut(AiProgress) + Send,
{
    /// Compiles a class or method solution (no main needed).
    async fn check_api_answer(&self, a: &mut Attempt<E::Session>) -> Result<(), AiError> {
        let answer = a.answer.clone().unwrap_or_default();
        a.failure = None;
        a.passes = false;
        if a.truncated {
            a.failure = Some(prompts::TRUNCATED_REPAIR.into());
            return Ok(());
        }
        let program = match self.prepare(&answer, true) {
            Ok(mut p) => {
                if self.free_demo && self.lang.id == "java" && p.files.is_empty() {
                    p.code = super::api_tests::complete_free_demo(&p.code);
                }
                p
            }
            Err(reason) => {
                a.failure = Some(reason);
                return Ok(());
            }
        };
        let Some(session) = a.session.as_ref() else {
            return Ok(());
        };
        self.check()?;
        let compiled = self.compile_prepared(session, &program, true).await?;
        if !compiled.ok {
            a.failure = Some(compiler_text(compiled.output.as_ref()));
            return Ok(());
        }
        a.compiled = true;
        a.passes = true;
        a.code = Some(program.code);
        a.files = program.files;
        Ok(())
    }

    /// A test program request (several code blocks, no prefill).
    fn programs_request(&self, messages: Vec<super::llama::ChatMessage>) -> ChatRequest {
        ChatRequest {
            messages,
            temperature: TEST_PROGRAMS_TEMPERATURE,
            max_tokens: TEST_PROGRAMS_MAX_TOKENS,
            json_schema: None,
            seed: None,
            prefill: None,
            stop: Vec::new(),
        }
    }

    /// Runs `programs` against every survivor (in parallel, one container
    /// each). A failed run aborts (sandbox error, cancelled).
    async fn program_matrix(
        &self,
        sessions: &[E::Session],
        programs: &[String],
    ) -> Result<Vec<Vec<runner::ProgramOutcome>>, AiError> {
        let s = sessions.len();
        let done = AtomicUsize::new(0);
        let runs = sessions.iter().map(|session| {
            let done = &done;
            async move {
                self.check()?;
                let r = tokio::select! {
                    biased;
                    _ = self.cancel.cancelled() => Err(AiError::Cancelled),
                    r = session.run_programs(programs) => r,
                };
                if r.is_err() {
                    self.cancel.cancel();
                }
                let d = done.fetch_add(1, AtomicOrdering::SeqCst) + 1;
                self.progress(
                    Phase::Majority,
                    format!(
                        "Mehrheitsentscheid: Testprogramme mit Lösung {d} von {s} ausgeführt …"
                    ),
                    Some((d, s)),
                );
                r
            }
        });
        let mut out = Vec::with_capacity(s);
        let mut error: Option<AiError> = None;
        for r in futures_util::future::join_all(runs).await {
            match r {
                Ok(o) => out.push(o),
                Err(e) => {
                    if error.as_ref().is_none_or(|old| e.outranks(old)) {
                        error = Some(e);
                    }
                }
            }
        }
        match error {
            Some(e) => Err(e),
            None => Ok(out),
        }
    }

    /// Test generation for a class or method task (see
    /// [`super::api_tests`]): 3 solutions (classes/methods, no main) and test
    /// programs in parallel; the solutions are compiled (one repair round),
    /// every test program runs against every compiled solution, the
    /// majority per program gives the expected output. Too few usable
    /// programs: once more programs are requested.
    async fn generate_api(
        &self,
        req: &GenerateRequest,
        settings: Settings,
        kind: super::api_task::ApiKind,
        started: Instant,
    ) -> Result<GenerateResult, AiError> {
        use super::api_tests;
        let lang = self.lang;
        let n = settings.solutions;
        let mode = req.compare_mode.unwrap_or_default();
        let class_name = super::api_task::api_class_name(&req.task_text);
        let signatures = super::api_task::signature_hints(&req.task_text);
        let free_demo = self.free_demo;
        // Test programs of a free demo task are normalised, see
        // `api_tests::demo_program`.
        let blocks = |answer: &str| {
            let programs = prompts::extract_blocks(answer, lang.id);
            if free_demo && lang.id == "java" {
                programs
                    .iter()
                    .map(|p| api_tests::demo_program(p))
                    .collect()
            } else {
                programs
            }
        };
        let ctx = prompts::ApiContext {
            // A free demo task has several classes, none of them the one.
            class_name: class_name.as_deref().filter(|_| !free_demo),
            signatures: &signatures,
            free_demo,
        };
        let base_messages = match &self.layout {
            None => prompts::api_solution_messages(&req.task_text, lang.id, &ctx),
            Some(l) => prompts::api_multi_solution_messages(&req.task_text, lang.id, &ctx, l),
        };
        let program_messages = prompts::test_program_messages(&req.task_text, lang.id, &ctx);
        {
            let mut s = self.shared();
            // No structure step: the examples of such a task are method
            // calls, not stdin pairs.
            s.plan.solution_chars = chars(&base_messages);
            s.plan.inputs_chars = chars(&program_messages);
            s.plan.parallel_inputs = true;
            s.plan.inputs_tokens = TEST_PROGRAMS_EXPECTED_TOKENS;
            s.plan.majority_seconds = MATRIX_SECONDS;
        }
        self.step(Step::Round);
        self.progress(
            Phase::Solutions,
            format!(
                "{n} Lösungen und Testprogramme werden gleichzeitig geschrieben (sie kommen \
                 zusammen an) …"
            ),
            Some((0, n)),
        );

        // Solutions (one request, n answers) while the containers start.
        let done = AtomicUsize::new(0);
        let first_round = async {
            let sessions = futures_util::future::join_all((0..n).map(|_| async {
                self.check()?;
                let s = tokio::select! {
                    biased;
                    _ = self.cancel.cancelled() => Err(AiError::Cancelled),
                    s = self.exec.open(lang.id) => s,
                };
                if matches!(&s, Err(e) if !matches!(e, AiError::Cancelled)) {
                    self.cancel.cancel();
                }
                s
            }));
            let (answers, sessions) = futures_util::future::join(
                self.chat_n(self.solution_request(base_messages.clone()), n),
                sessions,
            )
            .await;
            let mut attempts: Vec<Attempt<E::Session>> = sessions
                .into_iter()
                .map(|session| {
                    let mut a = Attempt::new(base_messages.clone());
                    match session {
                        Ok(s) => a.session = Some(s),
                        Err(e) => self.record_error(&mut a, e, false),
                    }
                    a
                })
                .collect();
            let answers = match answers {
                Ok(rs) => rs,
                Err(e) => {
                    if let Some(a) = attempts.iter_mut().find(|a| a.fatal.is_none()) {
                        self.record_error(a, e, true);
                    }
                    return attempts;
                }
            };
            let done = &done;
            let checks = attempts.iter_mut().zip(answers).map(|(a, r)| async move {
                let cut = self.cut_off(&r, true);
                a.set_answer(r, cut);
                if a.fatal.is_none() {
                    if let Err(e) = self.check_api_answer(a).await {
                        self.record_error(a, e, false);
                    }
                }
                let d = done.fetch_add(1, AtomicOrdering::SeqCst) + 1;
                self.progress(
                    Phase::Solutions,
                    format!("Lösung {d} von {n} übersetzt …"),
                    Some((d, n)),
                );
            });
            futures_util::future::join_all(checks).await;
            attempts
        };
        let solutions_step = async {
            let phase = Instant::now();
            let mut attempts = first_round.await;
            self.shared().stats.phase_ms.solutions = ms(phase.elapsed());
            let phase = Instant::now();
            for _ in 0..settings.repair_rounds {
                let passed = attempts.iter().filter(|a| a.passes).count();
                if attempts.iter().any(|a| a.fatal.is_some())
                    || !api_tests::repairs_needed(n, passed)
                {
                    break;
                }
                let k = attempts
                    .iter()
                    .filter(|a| a.failure.is_some() && a.session.is_some())
                    .count();
                if k > 0 {
                    self.step(Step::Repairs(k));
                }
                let repairs = attempts
                    .iter_mut()
                    .enumerate()
                    .filter(|(_, a)| a.failure.is_some() && a.session.is_some())
                    .map(|(i, a)| async move {
                        self.progress(
                            Phase::Solutions,
                            format!("Lösung {} von {n} wird repariert …", i + 1),
                            Some((i + 1, n)),
                        );
                        let mut failure = a.failure.clone().unwrap_or_default();
                        let answer = a.answer.clone().unwrap_or_default();
                        if self.free_demo && failure.contains("cannot find symbol") {
                            failure.push_str(prompts::FREE_DEMO_REPAIR);
                        }
                        a.messages = if a.truncated {
                            prompts::truncated_repair_messages_in(
                                std::mem::take(&mut a.messages),
                                &answer,
                                lang.id,
                                self.format(),
                            )
                        } else {
                            prompts::repair_messages_in(
                                std::mem::take(&mut a.messages),
                                &answer,
                                &failure,
                                lang.id,
                                self.format(),
                            )
                        };
                        match self.chat(self.solution_request(a.messages.clone())).await {
                            Ok(r) => {
                                let cut = self.cut_off(&r, true);
                                a.set_answer(r, cut);
                                self.shared().stats.solutions_repaired += 1;
                                if let Err(e) = self.check_api_answer(a).await {
                                    self.record_error(a, e, false);
                                }
                            }
                            Err(e) => {
                                a.failure = None;
                                self.record_error(a, e, true);
                            }
                        }
                    });
                futures_util::future::join_all(repairs).await;
            }
            self.shared().stats.phase_ms.repairs = ms(phase.elapsed());
            attempts
        };
        // Test programs alongside (only the task is needed).
        let programs_step = async {
            let phase = Instant::now();
            let r = self
                .chat(self.programs_request(program_messages.clone()))
                .await;
            self.shared().stats.phase_ms.inputs = ms(phase.elapsed());
            r
        };
        let (mut attempts, programs_answer) =
            futures_util::future::join(solutions_step, programs_step).await;

        let all_sessions = |attempts: &mut Vec<Attempt<E::Session>>| -> Vec<E::Session> {
            attempts
                .iter_mut()
                .filter_map(|a| a.session.take())
                .collect()
        };
        if let Some(e) = first_fatal(&mut attempts) {
            close_all(all_sessions(&mut attempts)).await;
            return Err(e);
        }
        if attempts
            .iter()
            .all(|a| a.llm_error.is_some() || a.answer.is_none())
        {
            close_all(all_sessions(&mut attempts)).await;
            if let Some(e) = attempts.iter_mut().find_map(|a| a.llm_error.take()) {
                return Err(e);
            }
        }
        let programs_answer = match programs_answer {
            Ok(r) => r,
            Err(e) => {
                close_all(all_sessions(&mut attempts)).await;
                return Err(e);
            }
        };
        // Failed solutions need no container any more.
        close_all(
            attempts
                .iter_mut()
                .filter(|a| !a.passes)
                .filter_map(|a| a.session.take())
                .collect::<Vec<_>>(),
        )
        .await;
        let compiled = attempts.iter().filter(|a| a.passes).count();
        let mut codes: Vec<(String, Vec<SourceFile>)> = Vec::new();
        let mut sessions: Vec<E::Session> = Vec::new();
        for a in attempts.into_iter().filter(|a| a.passes) {
            if let (Some(code), Some(session)) = (a.code, a.session) {
                codes.push((code, a.files));
                sessions.push(session);
            }
        }
        {
            let mut s = self.shared();
            s.stats.solutions_compiled = compiled;
            s.stats.solutions_passed = sessions.len();
        }

        let mut programs: Vec<String> = blocks(&programs_answer.content);
        let mut vote = api_tests::ProgramVote::default();
        let mut results: Vec<Vec<runner::ProgramOutcome>> = vec![Vec::new(); sessions.len()];
        // Sandbox time of the matrix only (a follow-up request counts as
        // writing programs, `phase_ms.inputs`).
        let mut matrix_ms = 0u64;
        if !sessions.is_empty() {
            // Matrix, and once more programs if too few are usable.
            let mut conversation = (program_messages.clone(), programs_answer.content.clone());
            let mut asked_more = false;
            let mut ran = 0;
            loop {
                if programs.len() > ran {
                    self.step(Step::Majority);
                    self.progress(
                        Phase::Majority,
                        format!(
                            "Mehrheitsentscheid: {} Testprogramme laufen gegen {} Lösungen …",
                            programs.len() - ran,
                            sessions.len()
                        ),
                        Some((0, sessions.len())),
                    );
                    let matrix = Instant::now();
                    let new = match self.program_matrix(&sessions, &programs[ran..]).await {
                        Ok(r) => r,
                        Err(e) => {
                            close_all(sessions).await;
                            return Err(e);
                        }
                    };
                    matrix_ms += ms(matrix.elapsed());
                    for (all, more) in results.iter_mut().zip(new) {
                        all.extend(more);
                    }
                    ran = programs.len();
                    let complete: Vec<Option<Vec<runner::ProgramOutcome>>> =
                        results.iter().map(|r| Some(r.clone())).collect();
                    vote = api_tests::vote_programs(&mode, &programs, &complete);
                }
                if asked_more
                    || vote.tests.len() >= api_tests::GREEN_MIN_TESTS
                    || programs.len() >= prompts::MAX_TEST_PROGRAMS
                {
                    break;
                }
                asked_more = true;
                self.step(Step::Inputs);
                self.progress(
                    Phase::Inputs,
                    "Zu wenige brauchbare Testprogramme – weitere werden geschrieben …".into(),
                    None,
                );
                let more_phase = Instant::now();
                let messages = prompts::more_programs_messages(
                    conversation.0.clone(),
                    &conversation.1,
                    lang.id,
                );
                let r = self.chat(self.programs_request(messages.clone())).await;
                self.shared().stats.phase_ms.inputs += ms(more_phase.elapsed());
                let answer = match r {
                    Ok(r) => r.content,
                    // Cancel or a failed runtime: the run ends.
                    Err(e) if e.ends_run() => {
                        close_all(sessions).await;
                        return Err(e);
                    }
                    // The model failed for the follow-up: keep what there is.
                    Err(_) => break,
                };
                for p in blocks(&answer) {
                    let key: String = p.split_whitespace().collect();
                    if programs.len() < prompts::MAX_TEST_PROGRAMS
                        && !programs
                            .iter()
                            .any(|o| o.split_whitespace().collect::<String>() == key)
                    {
                        programs.push(p);
                    }
                }
                conversation = (messages, answer);
            }
        }
        // Free demo task: a program without a test is cut before the first
        // disagreement (`api_tests::shorter_programs`).
        if self.free_demo && lang.id == "java" && !sessions.is_empty() {
            let cuts: Vec<(usize, String)> = programs
                .iter()
                .enumerate()
                .filter(|(_, p)| !vote.tests.iter().any(|t| t.program.as_ref() == Some(*p)))
                .flat_map(|(j, p)| {
                    api_tests::shorter_programs(p)
                        .into_iter()
                        .map(move |c| (j, c))
                })
                .collect();
            if !cuts.is_empty() {
                self.progress(
                    Phase::Majority,
                    "Mehrheitsentscheid: gekürzte Testprogramme werden geprüft …".into(),
                    None,
                );
                let texts: Vec<String> = cuts.iter().map(|(_, c)| c.clone()).collect();
                let matrix = Instant::now();
                let runs = match self.program_matrix(&sessions, &texts).await {
                    Ok(r) => r,
                    Err(e) => {
                        close_all(sessions).await;
                        return Err(e);
                    }
                };
                matrix_ms += ms(matrix.elapsed());
                let mut shortened: Vec<usize> = Vec::new();
                // Longest first: the first cut with a test wins.
                for (k, (j, cut)) in cuts.into_iter().enumerate() {
                    if shortened.contains(&j) {
                        continue;
                    }
                    let outcomes: Vec<runner::ProgramOutcome> =
                        runs.iter().filter_map(|r| r.get(k).cloned()).collect();
                    let alone: Vec<_> = outcomes.iter().map(|o| Some(vec![o.clone()])).collect();
                    let cut = vec![cut];
                    if outcomes.len() < sessions.len()
                        || api_tests::vote_programs(&mode, &cut, &alone)
                            .tests
                            .is_empty()
                    {
                        continue;
                    }
                    shortened.push(j);
                    programs[j] = cut.into_iter().next().unwrap_or_default();
                    for (all, o) in results.iter_mut().zip(outcomes) {
                        all[j] = o;
                    }
                }
                let complete: Vec<Option<Vec<runner::ProgramOutcome>>> =
                    results.iter().map(|r| Some(r.clone())).collect();
                vote = api_tests::vote_programs(&mode, &programs, &complete);
                vote.shortened = shortened.len();
            }
        }
        close_all(sessions).await;
        let reference = vote
            .wins
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0)))
            .map(|(i, _)| codes[i].clone());
        let evidence = api_tests::ApiEvidence {
            solutions: n,
            compiled,
            programs: programs.len(),
            vote,
        };
        let method = super::api_task::method_name(&req.task_text);
        let note = api_tests::kind_note(
            kind,
            method
                .as_deref()
                .filter(|_| kind == super::api_task::ApiKind::MethodDemo),
        );
        let mut confidence = api_tests::decide_api_confidence(&evidence, &note);
        let red = confidence.level == ConfidenceLevel::Red;
        let (reference, reference_files) = split_reference(reference);
        if let Some(files) = reference_files.as_ref().filter(|_| !red) {
            confidence.reasons.push(multi_file_reason(files));
        }

        let mut shared = self.shared();
        let mut stats = std::mem::take(&mut shared.stats);
        stats.phase_ms.majority = matrix_ms;
        stats.programs_generated = evidence.programs;
        stats.programs_discarded = evidence.programs - evidence.vote.tests.len();
        // Without a clear majority or with a split (not unanimous).
        stats.tests_dropped = evidence.vote.dropped + evidence.vote.split;
        stats.tests_redundant = evidence.vote.redundant;
        stats.tokens_per_second = (shared.tps_n > 0).then(|| shared.tps_sum / shared.tps_n as f64);
        stats.duration_ms = ms(started.elapsed());
        stats.measured_speeds = shared.meter.measured(shared.plan.prior);
        stats.prompt_ms = (eta::covered_seconds(&shared.prompt_spans) * 1000.0).round() as u64;
        drop(shared);
        Ok(GenerateResult {
            tests: if red { Vec::new() } else { evidence.vote.tests },
            reference_solution: if red { None } else { reference },
            reference_files: if red { None } else { reference_files },
            confidence,
            suggested_compare_mode: None,
            compare_mode: mode,
            output_templates: Vec::new(),
            input_format: String::new(),
            input_constraints: String::new(),
            stats,
            // Test programs bring their own values: nothing to vary.
            variation_suggested: false,
            unsupported: None,
            io_assumption_note: None,
            task_kind: TaskKind::Api,
        })
    }
}

/// The reference solution as single-file field and, if it has several
/// files, as files.
fn split_reference(
    r: Option<(String, Vec<SourceFile>)>,
) -> (Option<String>, Option<Vec<SourceFile>>) {
    match r {
        None => (None, None),
        Some((code, files)) => (Some(code), (files.len() > 1).then_some(files)),
    }
}

/// German note for a reference solution of several files.
pub fn multi_file_reason(files: &[SourceFile]) -> String {
    let paths = files
        .iter()
        .map(|f| f.path.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Mehrere Dateien: Die Musterlösung besteht aus {} Dateien ({paths}). Der \
         Variationstest ist bei mehreren Dateien noch nicht möglich.",
        files.len()
    )
}

/// Indices of the empty input and the probe in the check inputs, for a
/// task recognised as reading no input (see [`no_input::task_without_input`]).
#[derive(Debug, Clone, Copy)]
struct NoInputCheck {
    empty: usize,
    probe: usize,
}

/// German note when the text gave fixed values and no input.
pub const FIXED_VALUES_REASON: &str = "Laut Aufgabentext gibt es feste Werte und keine Eingabe: \
Es wurden keine Testeingaben erzeugt, und Lösungen, die trotzdem etwas einlesen, zählen als \
fehlgeschlagen.";

/// Compile output as text for the repair prompt.
fn compiler_text(c: Option<&StepOutput>) -> String {
    c.map(|o| {
        if o.timed_out {
            "Compilation timed out.".to_string()
        } else {
            format!("{}\n{}", o.stderr, o.stdout).trim().to_string()
        }
    })
    .unwrap_or_default()
}

/// The error that ends the run: a real failure wins over the
/// cancellations it caused in the other tasks.
fn first_fatal<S>(attempts: &mut [Attempt<S>]) -> Option<AiError> {
    let pos = attempts
        .iter()
        .position(|a| matches!(&a.fatal, Some(e) if !matches!(e, AiError::Cancelled)))
        .or_else(|| attempts.iter().position(|a| a.fatal.is_some()))?;
    attempts[pos].fatal.take()
}

async fn close_all<S: Session>(sessions: impl IntoIterator<Item = S>) {
    futures_util::future::join_all(sessions.into_iter().map(|s| s.close())).await;
}

/// A survivor's conversation with the model (messages and last answer).
type Conversation = (Vec<super::llama::ChatMessage>, String);

/// A solution counts as ignoring its input once it printed the same valid
/// output for at least this many different non-empty inputs.
pub const MIN_IGNORED_INPUTS: usize = 3;

/// Per solution (`results[i]`, see [`vote`]): whether its output does not
/// depend on the input – on at least [`MIN_IGNORED_INPUTS`] different
/// non-empty inputs every output was valid and the same (`mode`). An
/// incomplete result (`None`) never counts. Pure.
pub fn ignoring_input(
    mode: &CompareMode,
    results: &[Option<Vec<StepOutput>>],
    inputs: &[String],
) -> Vec<bool> {
    results
        .iter()
        .map(|r| {
            let Some(outs) = r else { return false };
            let mut seen: Vec<String> = Vec::new();
            let mut first: Option<&StepOutput> = None;
            for (input, o) in inputs.iter().zip(outs) {
                let key = normalize_for_match(input);
                if key.is_empty() {
                    continue;
                }
                if !valid(o) {
                    return false;
                }
                match first {
                    None => first = Some(o),
                    Some(f) if !mode.matches(&f.stdout, &o.stdout) => return false,
                    Some(_) => {}
                }
                if !seen.contains(&key) {
                    seen.push(key);
                }
            }
            seen.len() >= MIN_IGNORED_INPUTS
        })
        .collect()
}

/// A strict majority of the surviving solutions ignores the input. Pure.
pub fn most_ignore_input(ignoring: &[bool]) -> bool {
    ignoring.iter().filter(|x| **x).count() * 2 > ignoring.len()
}

/// Up to two different non-empty inputs with the program's output, for the
/// repair prompt of a solution that ignores its input.
fn ignored_samples(outs: Option<&[StepOutput]>, inputs: &[String]) -> Vec<(String, String)> {
    let mut samples: Vec<(String, String)> = Vec::new();
    for (input, o) in inputs.iter().zip(outs.unwrap_or_default()) {
        let key = normalize_for_match(input);
        if key.is_empty() || samples.iter().any(|(i, _)| normalize_for_match(i) == key) {
            continue;
        }
        samples.push((input.clone(), o.stdout.clone()));
        if samples.len() == 2 {
            break;
        }
    }
    samples
}

/// Result of [`vote`].
#[derive(Debug, Clone, Default)]
pub struct Vote {
    pub tests: Vec<GeneratedTest>,
    /// Per solution: how often it was in the majority.
    pub wins: Vec<usize>,
    pub min_agreement: Option<f64>,
    pub dropped: usize,
    /// Valid outputs over all inputs, and the ones fitting the templates.
    pub valid: usize,
    pub fitting: usize,
    /// Tests whose majority needed merging outputs with input prompts.
    pub prompt_merged: usize,
    /// Model inputs on which every solution crashed or timed out.
    pub invalid: usize,
    /// Model tests left out because of [`MAX_TESTS_PER_OUTPUT`].
    pub redundant: usize,
}

/// At most this many model tests with the same expected output are kept
/// (the first ones); the others add nothing (e.g. ten inputs all giving
/// „Ungültige Eingabe“). Sheet examples are never left out.
pub const MAX_TESTS_PER_OUTPUT: usize = 3;

/// Majority vote over all inputs. `results[i]`: the outputs of surviving
/// solution `i` on `inputs` (`None`: incomplete). The first `sheet` inputs
/// are the sheet's examples, up to `check` the forced empty input (dropped
/// silently without a majority). `voters`: surviving plus cancelled
/// solutions – a cancelled one counts as disagreeing. Outputs that do not
/// fit the templates count as no output. A model input on which every
/// solution crashed or timed out is invalid for the task (counted in
/// `invalid`, not in `dropped`); of the model tests with the same expected
/// output at most [`MAX_TESTS_PER_OUTPUT`] are kept. Pure.
pub fn vote(
    mode: &CompareMode,
    templates: &[OutputTemplate],
    results: &[Option<Vec<StepOutput>>],
    inputs: &[String],
    sheet: usize,
    check: usize,
    voters: usize,
) -> Vote {
    let mut v = Vote {
        wins: vec![0; results.len()],
        ..Vote::default()
    };
    for (j, input) in inputs.iter().enumerate() {
        let raw: Vec<Option<&StepOutput>> = results
            .iter()
            .map(|r| r.as_ref().and_then(|o| o.get(j)))
            .collect();
        let outputs: Vec<Option<&StepOutput>> = raw
            .iter()
            .map(|o| o.filter(|o| fits_templates(templates, o)))
            .collect();
        v.valid += raw.iter().filter(|o| o.is_some_and(valid)).count();
        v.fitting += outputs.iter().filter(|o| o.is_some_and(valid)).count();
        let from_sheet = j < sheet;
        // The forced empty input is only a helper: without a majority it is
        // dropped silently (not counted as a dropped input).
        let forced = !from_sheet && j < check;
        let from_model = j >= check;
        // Every solution crashed or timed out: the input is probably not
        // one the task requires (outside the limits, malformed). Crashes of
        // only some solutions stay disagreement.
        let ran: Vec<&StepOutput> = raw.iter().flatten().copied().collect();
        if from_model && !ran.is_empty() && ran.iter().all(|o| !valid(o)) {
            v.invalid += 1;
            continue;
        }
        let Some(maj) = majority_ignoring_prompts(mode, &outputs, input) else {
            v.dropped += usize::from(!forced);
            continue;
        };
        let (rep, members) = (maj.rep, &maj.exact_members);
        // Strict majority of all solutions that could vote.
        if maj.members.len() * 2 <= voters {
            v.dropped += usize::from(!forced);
            continue;
        }
        for &m in members {
            v.wins[m] += 1;
        }
        let expected = outputs[rep].map(|o| o.stdout.clone()).unwrap_or_default();
        if from_model
            && v.tests
                .iter()
                .filter(|t| {
                    t.source == TestSource::Generated && mode.matches(&t.expected, &expected)
                })
                .count()
                >= MAX_TESTS_PER_OUTPUT
        {
            v.redundant += 1;
            continue;
        }
        v.prompt_merged += usize::from(maj.merged());
        // Agreement of the largest group of equal outputs: merging can save
        // a test, but not make it green.
        let agreement = maj.exact as f64 / voters as f64;
        if !from_sheet {
            v.min_agreement = Some(v.min_agreement.map_or(agreement, |m: f64| m.min(agreement)));
        }
        let name = if from_sheet {
            format!("Beispiel {} (Blatt)", j + 1)
        } else if forced {
            EMPTY_INPUT_TEST.to_string()
        } else {
            format!("KI-Test {}", j + 1 - check)
        };
        v.tests.push(GeneratedTest {
            name,
            input: input.clone(),
            expected,
            source: if from_sheet {
                TestSource::Sheet
            } else {
                TestSource::Generated
            },
            agreement,
            // From all valid outputs, also those that missed the templates
            // (e.g. „441.0“ for an integer placeholder).
            alternatives: alternatives(mode, &raw, &maj.members),
            program: None,
        });
    }
    v
}

pub async fn generate<L: Llm + Sync, E: Executor>(
    llm: &L,
    exec: &E,
    req: &GenerateRequest,
    settings: Settings,
    cancel: &CancellationToken,
    on_progress: impl FnMut(AiProgress) + Send,
) -> Result<GenerateResult, AiError> {
    let started = Instant::now();
    let lang = req.validate()?;
    // A class without a main program, or a method plus a program without
    // console input/output: an invented main would become the "truth".
    // Test programs call the methods directly instead (issue #59).
    let api_kind = super::api_task::api_task_kind(&req.task_text);
    if api_kind.is_some() && !runner::test_program::supported(lang) {
        return Ok(api_task_result(req, &settings, started));
    }
    // Method tasks take the test program branch above, so this is `None`
    // on the stdin path since 1.2.0; the cap of 1.1.2 stays for safety.
    let method_demo = super::api_task::method_demo_task(&req.task_text);
    // Several files (1.2.0): only if the text asks for them; every other
    // task keeps the single-file prompts and checks.
    let layout =
        Some(multi_file::expected_files(&req.task_text, lang.id)).filter(FileLayout::is_multi);
    let multi = layout.is_some();
    let solution_scale = solution_scale(layout.as_ref());
    let run = Run {
        llm,
        exec,
        lang,
        free_demo: super::api_task::free_demo_class_task(&req.task_text),
        layout,
        cancel: cancel.child_token(),
        shared: Mutex::new(Shared {
            stats: Stats {
                solutions_requested: settings.solutions,
                multi_file: multi,
                ..Stats::default()
            },
            tps_sum: 0.0,
            tps_n: 0,
            on_progress,
            plan: {
                let structure_chars = chars(&prompts::structure_messages(&req.task_text));
                Plan {
                    shared_chars: prompts::shared_prefix_chars(&req.task_text) as f64,
                    step: Step::Structure,
                    step_started: Instant::now(),
                    chars_per_token: CHARS_PER_TOKEN,
                    structure_chars,
                    // Until the prompts are known: about the same size.
                    solution_chars: structure_chars,
                    inputs_chars: structure_chars,
                    solutions: settings.solutions,
                    parallel_inputs: true,
                    no_input: false,
                    solution_scale,
                    solution_tokens: Vec::new(),
                    compiled: lang.id == "java",
                    prior: settings.speeds.unwrap_or_else(eta::default_speeds),
                    inputs_tokens: INPUTS_EXPECTED_TOKENS,
                    majority_seconds: MAJORITY_SECONDS,
                }
            },
            meter: eta::Meter::default(),
            clock: Instant::now(),
            prompt_spans: Vec::new(),
            last: None,
        }),
    };
    // The progress line (and its remaining time) is refreshed while the
    // steps run; the ticker ends with the body.
    let ticker = async {
        loop {
            tokio::time::sleep(ETA_TICK).await;
            run.tick();
        }
    };
    let body = async {
        if let Some(kind) = api_kind {
            return run.generate_api(req, settings, kind, started).await;
        }
        // 1. Structure.
        run.progress(
            Phase::Structure,
            "Aufgabe wird analysiert (Ein-/Ausgabe, Beispiele) …".into(),
            None,
        );
        let phase = Instant::now();
        let structure: Structure = run
            .json_step(
                prompts::structure_messages(&req.task_text),
                prompts::structure_schema(),
                STRUCTURE_TEMPERATURE,
                STRUCTURE_MAX_TOKENS,
            )
            .await?
            .unwrap_or_default();
        let (examples, discarded) = verify_examples(&req.task_text, &structure.examples);
        // Templates of the model plus the ones found without it, joined and
        // checked the same way.
        let detected = template::detect_templates(&req.task_text);
        let report =
            template::verify_templates_with(&req.task_text, &structure.output_templates, &detected);
        let declared = template::declared_placeholder_tokens(&req.task_text);
        let (templates, contradicted) =
            drop_contradicted_templates(report.templates, &report.from_model, &declared, &examples);
        // Templates never become examples or tests.
        let (examples, template_examples) = drop_template_examples(examples, &templates);
        let (templates, incomplete) = drop_incomplete_templates(templates, &examples);
        {
            let mut s = run.shared();
            s.stats.examples_found = examples.len();
            s.stats.examples_discarded = discarded + template_examples;
            s.stats.templates_found = templates.len();
            s.stats.templates_discarded = report.discarded + contradicted + incomplete;
            s.stats.templates_merged = report.merged;
            s.stats.phase_ms.structure = ms(phase.elapsed());
        }
        let suggested = suggested_mode(&structure);
        let mode = req.compare_mode.or(suggested).unwrap_or_default();
        // Sheet text cannot show trailing spaces: examples are checked leniently.
        let example_mode = match mode {
            CompareMode::Lines { .. } => CompareMode::Lines { trim: true },
            m => m,
        };
        let example_inputs: Vec<String> = examples.iter().map(|e| as_stdin(&e.input)).collect();
        // Without input the model writes no inputs; this is confirmed by
        // running the solutions on a probe input (see below).
        // Fixed values and no input hint in the text: this wins over the
        // model's `readsInput` (regression „Aufgabe 2.2 Time“, 1.5B model: the
        // solutions read the given time from stdin and the probe run only
        // confirmed that). A verified example with an input still means input.
        let fixed_values = examples
            .iter()
            .all(|e| normalize_for_match(&e.input).is_empty())
            && no_input::task_without_input(&req.task_text);
        let no_input = fixed_values || input_need(&structure, &examples) == InputNeed::NoInput;
        let empty_example = example_inputs
            .iter()
            .position(|i| normalize_for_match(i).is_empty());
        // With an output template (or without input) but no example without
        // input, a test with empty input is forced: the solutions run it right
        // away, its expectation comes from the majority.
        let force_empty = (no_input || (!templates.is_empty() && !reads_input(&structure)))
            && empty_example.is_none();
        let check_inputs: Vec<String> = example_inputs
            .iter()
            .cloned()
            .chain(force_empty.then(String::new))
            .collect();
        let empty_index = empty_example.unwrap_or(example_inputs.len());
        let probe_index = check_inputs.len();
        let strict = fixed_values.then_some(NoInputCheck {
            empty: empty_index,
            probe: probe_index,
        });
        // The probe runs with the check inputs, but is never a test.
        let run_inputs: Vec<String> = check_inputs
            .iter()
            .cloned()
            .chain(no_input.then(|| PROBE_INPUT.to_string()))
            .collect();
        let example_pairs: Vec<(String, String)> = examples
            .iter()
            .map(|e| (e.input.clone(), e.output.clone()))
            .collect();
        // The inputs prompt sees the verified sheet pairs (never model outputs).
        let input_format = usable_input_format(&structure, no_input);
        let inputs_ctx = prompts::InputsContext {
            input_format,
            output_format: &structure.output_format,
            constraints: &structure.input_constraints,
            examples: &example_pairs,
            known_inputs: &[],
        };

        // 2.–4. Solutions, all in one request (llama-server has a slot per
        // solution): generate while the containers start, then check them
        // all at once. The test inputs (5.) only need the task, so
        // they are generated alongside – unless the task reads no input.
        // Java: the class named by the task sheet (e.g. „Klasse Time“), else Main.
        let class_name = (lang.id == "java")
            .then(|| prompts::class_name_from_task(&req.task_text))
            .flatten();
        let ctx = SolutionContext {
            input_format,
            output_format: &structure.output_format,
            examples: &example_pairs,
            output_templates: &templates,
            class_name: class_name.as_deref(),
            no_input,
        };
        let base_messages = match &run.layout {
            None => prompts::solution_messages(&req.task_text, lang.id, &ctx),
            Some(l) => prompts::multi_solution_messages(&req.task_text, lang.id, &ctx, l),
        };
        let n = settings.solutions;
        {
            let mut s = run.shared();
            s.plan.solution_chars = chars(&base_messages);
            s.plan.inputs_chars = chars(&prompts::inputs_messages(&req.task_text, &inputs_ctx));
            s.plan.parallel_inputs = !no_input;
            s.plan.no_input = no_input;
        }
        run.step(Step::Round);
        run.progress(
            Phase::Solutions,
            // One request: the answers arrive together, so there is no
            // count per solution until then (the remaining time runs on).
            format!("{n} Lösungen werden gleichzeitig geschrieben (sie kommen zusammen an) …"),
            Some((0, n)),
        );
        let done = AtomicUsize::new(0);
        // One request for all solutions: llama-server processes the prompt
        // once and copies it into n slots (separate requests share no
        // prompt prefix between slots). The answers arrive together, so
        // there is no early end in this round. The containers start
        // meanwhile.
        let first_round = async {
            let run = &run;
            let sessions = futures_util::future::join_all((0..n).map(|_| async {
                run.check()?;
                let s = tokio::select! {
                    biased;
                    _ = run.cancel.cancelled() => Err(AiError::Cancelled),
                    s = run.exec.open(lang.id) => s,
                };
                if matches!(&s, Err(e) if !matches!(e, AiError::Cancelled)) {
                    // Stops the request for the solutions right away.
                    run.cancel.cancel();
                }
                s
            }));
            let (answers, sessions) = futures_util::future::join(
                run.chat_n(run.solution_request(base_messages.clone()), n),
                sessions,
            )
            .await;
            let mut attempts: Vec<Attempt<E::Session>> = sessions
                .into_iter()
                .map(|session| {
                    let mut a = Attempt::new(base_messages.clone());
                    match session {
                        Ok(s) => a.session = Some(s),
                        Err(e) => run.record_error(&mut a, e, false),
                    }
                    a
                })
                .collect();
            let answers = match answers {
                Ok(rs) => rs,
                Err(e) => {
                    // The model failed for every solution at once. A sandbox
                    // error (which cancelled the request) is kept.
                    if let Some(a) = attempts.iter_mut().find(|a| a.fatal.is_none()) {
                        run.record_error(a, e, true);
                    }
                    return attempts;
                }
            };
            run.progress(
                Phase::Solutions,
                format!("{n} Lösungen geschrieben, sie werden geprüft …"),
                Some((0, n)),
            );
            let (examples, example_mode, run_inputs, templates, done) =
                (&examples, &example_mode, &run_inputs, &templates, &done);
            let checks = attempts.iter_mut().zip(answers).map(|(a, r)| async move {
                let cut = run.cut_off(&r, false);
                a.set_answer(r, cut);
                if a.fatal.is_none() {
                    if let Err(e) = run
                        .check_answer(a, examples, example_mode, run_inputs, templates, strict)
                        .await
                    {
                        run.record_error(a, e, false);
                    }
                }
                let d = done.fetch_add(1, AtomicOrdering::SeqCst) + 1;
                run.progress(
                    Phase::Solutions,
                    format!("Lösung {d} von {n} geprüft …"),
                    Some((d, n)),
                );
            });
            futures_util::future::join_all(checks).await;
            attempts
        };
        let inputs_step = async {
            if no_input {
                return Ok(Some(InputsAnswer::default()));
            }
            let phase = Instant::now();
            let r = run
                .inputs_step(prompts::inputs_messages(&req.task_text, &inputs_ctx))
                .await;
            run.shared().stats.phase_ms.inputs = ms(phase.elapsed());
            r
        };
        let solutions_step = async {
            let phase = Instant::now();
            let mut attempts = first_round.await;
            run.shared().stats.phase_ms.solutions = ms(phase.elapsed());
            let phase = Instant::now();
            // Repair rounds only for programs that did not compile, read input
            // although the task has none or stopped on every example with an
            // error independent of the input, and only if no clear majority
            // passed already.
            for _ in 0..settings.repair_rounds {
                let passed = attempts.iter().filter(|a| a.passes).count();
                if attempts.iter().any(|a| a.fatal.is_some()) || !repairs_needed(n, passed) {
                    break;
                }
                let k = attempts
                    .iter()
                    .filter(|a| a.failure.is_some() && a.session.is_some())
                    .count();
                if k > 0 {
                    run.step(Step::Repairs(k));
                }
                let repairs = attempts
                    .iter_mut()
                    .enumerate()
                    .filter(|(_, a)| a.failure.is_some() && a.session.is_some())
                    .map(|(i, a)| {
                        let run = &run;
                        let (examples, example_mode, run_inputs, templates) =
                            (&examples, &example_mode, &run_inputs, &templates);
                        async move {
                            run.progress(
                                Phase::Solutions,
                                format!("Lösung {} von {n} wird repariert …", i + 1),
                                Some((i + 1, n)),
                            );
                            let failure = a.failure.clone().unwrap_or_default();
                            let answer = a.answer.clone().unwrap_or_default();
                            let format = run.format();
                            a.messages = if a.truncated {
                                prompts::truncated_repair_messages_in(
                                    std::mem::take(&mut a.messages),
                                    &answer,
                                    lang.id,
                                    format,
                                )
                            } else if a.reads_input {
                                prompts::no_input_repair_messages_in(
                                    std::mem::take(&mut a.messages),
                                    &answer,
                                    lang.id,
                                    format,
                                )
                            } else if a.crashed {
                                prompts::runtime_repair_messages_in(
                                    std::mem::take(&mut a.messages),
                                    &answer,
                                    &failure,
                                    lang.id,
                                    format,
                                )
                            } else {
                                prompts::repair_messages_in(
                                    std::mem::take(&mut a.messages),
                                    &answer,
                                    &failure,
                                    lang.id,
                                    format,
                                )
                            };
                            match run.chat(run.solution_request(a.messages.clone())).await {
                                Ok(r) => {
                                    let cut = run.cut_off(&r, false);
                                    a.set_answer(r, cut);
                                    run.shared().stats.solutions_repaired += 1;
                                    if let Err(e) = run
                                        .check_answer(
                                            a,
                                            examples,
                                            example_mode,
                                            run_inputs,
                                            templates,
                                            strict,
                                        )
                                        .await
                                    {
                                        run.record_error(a, e, false);
                                    }
                                }
                                Err(e) => {
                                    a.failure = None;
                                    run.record_error(a, e, true);
                                }
                            }
                        }
                    });
                futures_util::future::join_all(repairs).await;
            }
            run.shared().stats.phase_ms.repairs = ms(phase.elapsed());
            attempts
        };
        let (mut attempts, inputs_answer) =
            futures_util::future::join(solutions_step, inputs_step).await;

        let sessions_of =
            |attempts: &mut Vec<Attempt<E::Session>>, keep: bool| -> Vec<E::Session> {
                attempts
                    .iter_mut()
                    .filter(|a| keep || !a.passes)
                    .filter_map(|a| a.session.take())
                    .collect()
            };
        if let Some(e) = first_fatal(&mut attempts) {
            close_all(sessions_of(&mut attempts, true)).await;
            return Err(e);
        }
        if attempts
            .iter()
            .all(|a| a.llm_error.is_some() || a.answer.is_none())
        {
            close_all(sessions_of(&mut attempts, true)).await;
            if let Some(e) = attempts.iter_mut().find_map(|a| a.llm_error.take()) {
                return Err(e);
            }
        }
        let compiled = attempts.iter().filter(|a| a.compiled).count();
        let reading = attempts.iter().filter(|a| a.reads_input).count();
        // "No input" is confirmed if a strict majority of the compiled
        // solutions prints the same on the empty input and on the probe.
        // With fixed values every surviving solution ignored its input already.
        let no_input_confirmed = no_input
            && (fixed_values || {
                let ran: Vec<&[StepOutput]> = attempts
                    .iter()
                    .filter(|a| a.compiled && a.example_outputs.len() == run_inputs.len())
                    .map(|a| a.example_outputs.as_slice())
                    .collect();
                let independent = ran
                    .iter()
                    .filter(|o| {
                        let (e, p) = (&o[empty_index], &o[probe_index]);
                        valid(e) && valid(p) && mode.matches(&e.stdout, &p.stdout)
                    })
                    .count();
                independent * 2 > ran.len()
            });
        if no_input {
            // The probe is no test.
            for a in &mut attempts {
                a.example_outputs.truncate(check_inputs.len());
            }
        }
        // Containers of failed solutions are no longer needed.
        close_all(sessions_of(&mut attempts, false)).await;
        // Per survivor: code, outputs on the check inputs, sandbox and the
        // conversation (for a repair after the vote, see `ignoring_input`).
        #[allow(clippy::type_complexity)]
        let survivors: Vec<(
            (String, Vec<SourceFile>),
            Vec<StepOutput>,
            E::Session,
            Conversation,
        )> = attempts
            .into_iter()
            .filter(|a| a.passes)
            .filter_map(|a| {
                let conv = (a.messages, a.answer.unwrap_or_default());
                Some(((a.code?, a.files), a.example_outputs, a.session?, conv))
            })
            .collect();
        {
            let mut s = run.shared();
            s.stats.solutions_compiled = compiled;
            s.stats.solutions_passed = survivors.len();
            s.stats.no_input = no_input_confirmed;
            s.stats.fixed_values = fixed_values;
            s.stats.solutions_read_input = reading;
        }

        let finish = |run: &Run<'_, L, E, _>,
                      tests: Vec<GeneratedTest>,
                      reference: Option<(String, Vec<SourceFile>)>,
                      ev: Evidence| {
            let mut shared = run.shared();
            let mut stats = std::mem::take(&mut shared.stats);
            stats.tokens_per_second =
                (shared.tps_n > 0).then(|| shared.tps_sum / shared.tps_n as f64);
            stats.duration_ms = ms(started.elapsed());
            stats.measured_speeds = shared.meter.measured(shared.plan.prior);
            stats.prompt_ms = (eta::covered_seconds(&shared.prompt_spans) * 1000.0).round() as u64;
            drop(shared);
            let mut confidence = decide_confidence(&ev);
            if !templates.is_empty() && !ev.template_fallback {
                confidence.reasons.push(TEMPLATE_REASON.into());
            }
            if fixed_values {
                confidence.reasons.push(FIXED_VALUES_REASON.into());
            }
            // Red: no tests, no reference solution – only the honest message.
            let io_assumption_note = method_demo.as_ref().map(|name| {
                let has_tests = confidence.level != ConfidenceLevel::Red && !tests.is_empty();
                let note = method_demo_note(name.as_deref(), has_tests, !stats.no_input);
                cap_for_method_demo(&mut confidence, &note);
                note
            });
            let red = confidence.level == ConfidenceLevel::Red;
            let (reference, reference_files) = split_reference(reference);
            if let Some(files) = reference_files.as_ref().filter(|_| !red) {
                confidence.reasons.push(multi_file_reason(files));
            }
            // Method tasks: the variation check would vary an assumed main;
            // several files: not possible yet.
            let variation_suggested = (fixed_values || stats.no_input)
                && method_demo.is_none()
                && reference_files.is_none();
            GenerateResult {
                tests: if red { Vec::new() } else { tests },
                reference_solution: if red { None } else { reference },
                reference_files: if red { None } else { reference_files },
                confidence,
                suggested_compare_mode: suggested,
                compare_mode: mode,
                output_templates: if ev.template_fallback {
                    Vec::new()
                } else {
                    templates.clone()
                },
                input_format: input_format.to_string(),
                input_constraints: structure.input_constraints.clone(),
                stats,
                variation_suggested,
                unsupported: None,
                io_assumption_note,
                task_kind: TaskKind::Program,
            }
        };
        let mut evidence = Evidence {
            solutions: n,
            compiled,
            survivors: survivors.len(),
            examples: examples.len(),
            reads_input: !no_input_confirmed,
            ..Evidence::default()
        };
        if survivors.is_empty() {
            return Ok(finish(&run, Vec::new(), None, evidence));
        }

        // 5. Test inputs (the model writes inputs only). If the task was
        // wrongly taken for one without input, they are requested now.
        let inputs_answer = if no_input && !no_input_confirmed {
            run.step(Step::Inputs);
            run.progress(
                Phase::Inputs,
                "Die Aufgabe liest doch eine Eingabe – Testeingaben werden erzeugt …".into(),
                None,
            );
            let phase = Instant::now();
            let r = run
                .inputs_step(prompts::inputs_messages(&req.task_text, &inputs_ctx))
                .await;
            run.shared().stats.phase_ms.inputs = ms(phase.elapsed());
            r
        } else {
            inputs_answer
        };
        let raw_inputs = match inputs_answer {
            Ok(answer) => answer.map(|a| a.inputs).unwrap_or_default(),
            Err(e) => {
                close_all(survivors.into_iter().map(|s| s.2)).await;
                return Err(e);
            }
        };
        // Inputs that are really outputs (see `looks_like_output`) are
        // dropped; if nothing is left, the model is told so once and asked
        // again.
        let output_texts: Vec<&str> = std::iter::once(structure.output_format.as_str())
            .chain(templates.iter().map(|t| t.text.as_str()))
            .filter(|t| !t.trim().is_empty())
            .collect();
        let (mut generated, mut like_output) =
            keep_inputs(&raw_inputs, &check_inputs, &output_texts);
        let retry_line = if generated.is_empty() {
            raw_inputs
                .iter()
                .find_map(|i| output_line(i, &output_texts))
        } else {
            None
        };
        if let Some(line) = retry_line {
            run.step(Step::Inputs);
            run.progress(
                Phase::Inputs,
                "Die KI schrieb Ausgaben statt Testeingaben – neue Testeingaben werden erzeugt …"
                    .into(),
                None,
            );
            let phase = Instant::now();
            let previous = serde_json::json!({ "inputs": raw_inputs }).to_string();
            let r = run
                .inputs_step(prompts::inputs_retry_messages(
                    prompts::inputs_messages(&req.task_text, &inputs_ctx),
                    &previous,
                    &line,
                ))
                .await;
            run.shared().stats.phase_ms.inputs += ms(phase.elapsed());
            match r {
                Ok(answer) => {
                    let raw = answer.map(|a| a.inputs).unwrap_or_default();
                    let (kept, dropped) = keep_inputs(&raw, &check_inputs, &output_texts);
                    generated = kept;
                    like_output += dropped;
                }
                Err(e) => {
                    close_all(survivors.into_iter().map(|s| s.2)).await;
                    return Err(e);
                }
            }
        }
        // Inputs outside the limits the task states are dropped. Limits
        // the sheet's own examples break were misread: not used.
        let limits = super::limits::parse(&structure.input_constraints, &req.task_text)
            .filter(|l| example_inputs.iter().all(|e| super::limits::fits(e, l)));
        let before = generated.len();
        let generated: Vec<String> = match &limits {
            Some(l) => generated
                .into_iter()
                .filter(|i| super::limits::fits(i, l))
                .collect(),
            None => generated,
        };
        {
            let mut st = run.shared();
            st.stats.inputs_generated = generated.len();
            st.stats.inputs_out_of_range = before - generated.len();
            st.stats.inputs_like_output = like_output;
        }

        // 6. Majority vote: every surviving solution runs the new inputs in its
        // container (compiled once; the example outputs are reused).
        let phase = Instant::now();
        let s = survivors.len();
        run.step(Step::Majority);
        run.progress(
            Phase::Majority,
            format!(
                "Mehrheitsentscheid: {s} Lösungen laufen auf {} Eingaben …",
                generated.len()
            ),
            Some((0, s)),
        );
        let majority_done = AtomicUsize::new(0);
        let runs = survivors.iter().map(|(_, _, session, _)| {
            let (run, generated, majority_done) = (&run, &generated, &majority_done);
            async move {
                let r = if generated.is_empty() {
                    Ok(Vec::new())
                } else {
                    run.check()?;
                    tokio::select! {
                        biased;
                        _ = run.cancel.cancelled() => Err(AiError::Cancelled),
                        r = session.run(generated) => r,
                    }
                };
                if r.is_err() {
                    run.cancel.cancel();
                }
                let d = majority_done.fetch_add(1, AtomicOrdering::SeqCst) + 1;
                run.progress(
                    Phase::Majority,
                    format!("Mehrheitsentscheid: Lösung {d} von {s} ausgeführt …"),
                    Some((d, s)),
                );
                r
            }
        });
        let outputs = futures_util::future::join_all(runs).await;
        // The sandboxes stay open for a repair of solutions that ignore the
        // input; they are closed before every return below.
        let mut codes = Vec::with_capacity(s);
        let mut example_outputs = Vec::with_capacity(s);
        let mut sessions = Vec::with_capacity(s);
        let mut convs = Vec::with_capacity(s);
        for (c, e, session, conv) in survivors {
            codes.push(c);
            example_outputs.push(e);
            sessions.push(session);
            convs.push(conv);
        }
        let mut generated_outputs = Vec::with_capacity(s);
        let mut error: Option<AiError> = None;
        for r in outputs {
            match r {
                Ok(o) => generated_outputs.push(o),
                Err(e) => {
                    if error.as_ref().is_none_or(|old| e.outranks(old)) {
                        error = Some(e);
                    }
                    generated_outputs.push(Vec::new());
                }
            }
        }
        if let Some(e) = error {
            close_all(sessions).await;
            return Err(e);
        }

        let all_inputs: Vec<String> = check_inputs
            .iter()
            .cloned()
            .chain(generated.iter().cloned())
            .collect();
        let mut results: Vec<Option<Vec<StepOutput>>> = example_outputs
            .into_iter()
            .zip(generated_outputs)
            .map(|(mut e, g)| {
                e.extend(g);
                (e.len() == all_inputs.len()).then_some(e)
            })
            .collect();

        // 6b. The task reads input, but most solutions print the same for
        // every input (regression 1.1.2, „backwards“: every solution printed
        // `reverseString("Uni")`, every test expected „inU“ – green). Those
        // solutions get one repair; whatever ignores the input afterwards is
        // never green (see `decide_confidence`).
        let reads = !no_input_confirmed;
        // A method task's examples are method calls („reverseString(“Uni”)
        // würde “inU” zurückliefern“), not console input.
        let input_required = method_demo.is_none()
            && (no_input::has_input_hint(&req.task_text)
                || examples
                    .iter()
                    .any(|e| !normalize_for_match(&e.input).is_empty()));
        let mut ignoring = if reads {
            ignoring_input(&mode, &results, &all_inputs)
        } else {
            vec![false; s]
        };
        let mut input_repaired = false;
        if most_ignore_input(&ignoring) {
            let todo: Vec<usize> = (0..s).filter(|&i| ignoring[i]).collect();
            run.step(Step::Repairs(todo.len()));
            run.progress(
                Phase::Solutions,
                format!(
                    "Die Lösungen lesen die Eingabe nicht – {} Lösung(en) werden repariert …",
                    todo.len()
                ),
                None,
            );
            let phase = Instant::now();
            let repairs = todo.iter().map(|&i| {
                let (run, sessions, convs, results, all_inputs) =
                    (&run, &sessions, &convs, &results, &all_inputs);
                let (examples, example_mode, templates) = (&examples, &example_mode, &templates);
                async move {
                    let r = async {
                        let (messages, answer) = &convs[i];
                        let samples = ignored_samples(results[i].as_deref(), all_inputs);
                        let messages = prompts::input_ignored_repair_messages_in(
                            messages.clone(),
                            answer,
                            lang.id,
                            &samples,
                            run.format(),
                        );
                        let r = match run.chat(run.solution_request(messages)).await {
                            Ok(r) => r,
                            // Cancel or a failed runtime: the run ends.
                            Err(e) if e.ends_run() => return Err(e),
                            // The model failed for this repair: the old solution stays.
                            Err(_) => return Ok(None),
                        };
                        run.shared().stats.solutions_repaired += 1;
                        if run.cut_off(&r, false) {
                            return Ok(None);
                        }
                        let Ok(program) = run.prepare(&r.content, false) else {
                            return Ok(None);
                        };
                        run.check()?;
                        if !run
                            .compile_prepared(&sessions[i], &program, false)
                            .await?
                            .ok
                        {
                            return Ok(None);
                        }
                        let code = (program.code, program.files);
                        run.check()?;
                        let outs = sessions[i].run(all_inputs).await?;
                        let passes = outs.len() == all_inputs.len()
                            && examples.iter().zip(&outs).all(|(ex, o)| {
                                valid(o)
                                    && fits_templates(templates, o)
                                    && example_mode.matches(&ex.output, &o.stdout)
                            });
                        Ok(passes.then_some((code, outs)))
                    }
                    .await;
                    // A failed runtime or sandbox ends the run: stop the
                    // other repairs quickly (like `record_error`).
                    if matches!(&r, Err(e) if !matches!(e, AiError::Cancelled)) {
                        run.cancel.cancel();
                    }
                    r
                }
            });
            let repaired = futures_util::future::join_all(repairs).await;
            let mut fatal: Option<AiError> = None;
            for (&i, r) in todo.iter().zip(repaired) {
                match r {
                    Ok(Some((code, outs))) => {
                        codes[i] = code;
                        results[i] = Some(outs);
                    }
                    // A failed repair keeps the old solution (it still
                    // ignores the input and counts as such).
                    Ok(None) => {}
                    Err(e) => {
                        if fatal.as_ref().is_none_or(|old| e.outranks(old)) {
                            fatal = Some(e);
                        }
                    }
                }
            }
            if let Some(e) = fatal {
                close_all(sessions).await;
                return Err(e);
            }
            ignoring = ignoring_input(&mode, &results, &all_inputs);
            input_repaired = !most_ignore_input(&ignoring);
            run.shared().stats.phase_ms.repairs += ms(phase.elapsed());
            run.step(Step::Majority);
        }
        close_all(sessions).await;
        evidence.input_ignored = reads && most_ignore_input(&ignoring);
        evidence.input_required = input_required;
        evidence.input_repaired = input_repaired;
        run.shared().stats.solutions_ignoring_input = ignoring.iter().filter(|x| **x).count();

        let voters = s;
        let (sheet, check) = (example_inputs.len(), check_inputs.len());
        let mut v = vote(
            &mode,
            &templates,
            &results,
            &all_inputs,
            sheet,
            check,
            voters,
        );
        // No output at all fitted the templates: the templates are probably
        // wrong (not the solutions). Without them, the vote is repeated; it
        // only counts if every surviving solution agrees on every input.
        if !templates.is_empty() && v.tests.is_empty() && v.fitting == 0 && v.valid > 0 {
            let free = vote(&mode, &[], &results, &all_inputs, sheet, check, voters);
            let unanimous = free.dropped == 0
                && !free.tests.is_empty()
                && free
                    .tests
                    .iter()
                    .all(|t| t.agreement * voters as f64 >= s as f64 - 1e-9);
            if unanimous {
                v = free;
                evidence.template_fallback = true;
            } else {
                evidence.template_mismatch = true;
            }
        }
        // Java: tests that look like an int overflow are dropped (the
        // solutions agree on the wrong number).
        let overflow = if lang.id == "java" {
            let sheet_outputs: Vec<String> = examples.iter().map(|e| e.output.clone()).collect();
            let before = v.tests.len();
            v.tests.retain(|t| {
                t.source != TestSource::Generated
                    || !overflow_suspect(&t.input, &t.expected, &sheet_outputs)
            });
            before - v.tests.len()
        } else {
            0
        };
        {
            let mut st = run.shared();
            st.stats.tests_overflow = overflow;
            st.stats.tests_dropped = v.dropped;
            st.stats.inputs_invalid = v.invalid;
            st.stats.tests_redundant = v.redundant;
            st.stats.phase_ms.majority = ms(phase.elapsed());
        }
        let reference = v
            .wins
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0)))
            .map(|(i, _)| codes[i].clone());

        // 7. Confidence.
        evidence.tests = v.tests.len();
        evidence.dropped = v.dropped;
        evidence.min_agreement = v.min_agreement;
        evidence.prompt_merged = v.prompt_merged;
        evidence.invalid = v.invalid;
        evidence.overflow = overflow;
        evidence.inputs_like_output = like_output;
        Ok(finish(&run, v.tests, reference, evidence))
    };
    tokio::select! {
        biased;
        r = body => r,
        _ = ticker => unreachable!("the ticker never ends"),
    }
}

/// The AI gate: test generation and the variation check use the model
/// and the sandbox heavily, so only one of them runs at a time.
static GENERATING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Holds the AI gate; releases it when dropped.
pub struct AiGate(());

impl AiGate {
    /// `None` if test generation or a variation check is running.
    pub fn try_acquire() -> Option<AiGate> {
        // `then`, not `then_some`: a gate value built eagerly and dropped on
        // failure would release the gate held by someone else.
        (!GENERATING.swap(true, AtomicOrdering::SeqCst)).then(|| AiGate(()))
    }

    /// Like [`AiGate::try_acquire`], but waits up to `wait` for the gate to
    /// be released (e.g. by a variation check that was just cancelled).
    pub async fn acquire_within(wait: Duration) -> Option<AiGate> {
        let started = Instant::now();
        loop {
            if let Some(g) = Self::try_acquire() {
                return Some(g);
            }
            if started.elapsed() >= wait {
                return None;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

impl Drop for AiGate {
    fn drop(&mut self) {
        GENERATING.store(false, AtomicOrdering::SeqCst);
    }
}

/// `generate_tests`: checks the request, makes sure the container engine
/// runs (before the model is loaded – minutes of model work must not end
/// in "no engine"), starts llama-server with the selected model and runs
/// the pipeline against the real sandbox.
pub async fn run(
    req: GenerateRequest,
    cancel: &CancellationToken,
    on_progress: impl Fn(AiProgress) + Send + Sync + 'static,
) -> Result<GenerateResult, AiError> {
    let lang = req.validate()?;
    let Some(_gate) = AiGate::try_acquire() else {
        return Err(AiError::Other(
            "Die KI ist gerade beschäftigt (Testfälle werden erzeugt oder der Code wird mit \
             veränderten Werten geprüft). Bitte kurz warten."
                .into(),
        ));
    };

    let model = super::models::selected_model()?;
    let on_progress = Arc::new(on_progress);
    on_progress(AiProgress::new(
        Phase::Engine,
        "Container-Engine wird geprüft …",
    ));
    let p = on_progress.clone();
    let exec = SandboxExecutor::connect(cancel.clone(), move |m| {
        p(AiProgress::new(Phase::Engine, m))
    })
    .await?;
    exec.prepare(lang.id).await?;

    on_progress(AiProgress::new(Phase::Model, "KI-Modell wird geladen …"));
    let spec = super::llama::ServerSpec {
        model: model.path.clone(),
        parallel: model.server_slots().max(1),
        template: model.chat_template(),
    };
    let instance =
        super::llama::ensure_running(&spec.model, spec.parallel, spec.template, cancel, |m| {
            on_progress(AiProgress::new(Phase::Model, m))
        })
        .await?;
    let notice = on_progress.clone();
    let llm = super::llama::LlamaClient::supervised(instance, spec, cancel.clone(), move |m| {
        notice(AiProgress::new(Phase::Model, m))
    })?;
    // Start value of the remaining time: the speeds of the last run of this
    // model, else conservative defaults.
    let settings = Settings {
        solutions: super::llama::server_slots(model.solutions as usize),
        repair_rounds: 1,
        speeds: Some(super::models::load_speeds(&model.id).unwrap_or_else(eta::default_speeds)),
    };
    let r = generate(&llm, &exec, &req, settings, cancel, |p| on_progress(p)).await;
    if let Some(speeds) = r.as_ref().ok().and_then(|r| r.stats.measured_speeds) {
        // After a restart the measured times include the restart: not a
        // sound start value for the next run.
        if llm.restarts() > 0 {
            crate::applog::event(
                "lauf",
                "Geschwindigkeiten nach Neustart der KI-Laufzeit nicht gespeichert",
            );
        } else if let Err(e) = super::models::save_speeds(&model.id, speeds) {
            eprintln!("{e}");
        }
    }
    if let Err(e @ (AiError::Runtime(_) | AiError::Start(_))) = &r {
        crate::applog::event(
            "lauf",
            &format!(
                "Testfall-Erzeugung beendet: {}",
                e.to_string().replace('\n', " | ")
            ),
        );
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::llama::Role;

    // --- Mocks --------------------------------------------------------------

    /// Scripted model: the answer is computed from the request and the
    /// number of earlier calls.
    struct MockLlm<F> {
        answer: F,
        /// One entry per answer (a request with `n` answers adds `n`).
        calls: Mutex<Vec<ChatRequest>>,
        /// Answers per request, in order.
        batches: Mutex<Vec<usize>>,
    }

    impl<F: Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync> MockLlm<F> {
        fn new(answer: F) -> Self {
            Self {
                answer,
                calls: Mutex::new(Vec::new()),
                batches: Mutex::new(Vec::new()),
            }
        }
        fn calls(&self) -> Vec<ChatRequest> {
            self.calls.lock().unwrap().clone()
        }
        fn batches(&self) -> Vec<usize> {
            self.batches.lock().unwrap().clone()
        }
        fn answer(&self, req: &ChatRequest) -> Result<ChatResponse, AiError> {
            let n = {
                let mut c = self.calls.lock().unwrap();
                c.push(req.clone());
                c.len() - 1
            };
            (self.answer)(req, n).map(|content| ChatResponse {
                // `CUT_AT_LIMIT` in an answer: cut off at the token limit.
                finish_reason: Some(
                    if content.contains("CUT_AT_LIMIT") {
                        "length"
                    } else {
                        "stop"
                    }
                    .into(),
                ),
                content,
                completion_tokens: Some(10),
                tokens_per_second: Some(20.0),
                stopping_word: None,
                ..ChatResponse::default()
            })
        }
    }

    impl<F: Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync> Llm for MockLlm<F> {
        async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, AiError> {
            self.batches.lock().unwrap().push(1);
            self.answer(req)
        }

        /// Like llama-server with `"n"`: one request, `n` answers, all
        /// together; one failing answer fails the request.
        async fn chat_n(&self, req: &ChatRequest, n: usize) -> Result<Vec<ChatResponse>, AiError> {
            self.batches.lock().unwrap().push(n);
            (0..n).map(|_| self.answer(req)).collect()
        }
    }

    fn step(stdout: &str, exit: i64) -> StepOutput {
        StepOutput {
            stdout: stdout.into(),
            stderr: String::new(),
            stdout_truncated: false,
            stderr_truncated: false,
            exit_code: Some(exit),
            timed_out: false,
            duration_ms: 1,
        }
    }

    /// Fake sandbox: the "program" is a keyword in the code.
    /// `double`/`triple`/`plus1` compute on the first integer of the input,
    /// `float` prints n/3 with 4 or 6 decimals, `crash` exits with 1,
    /// `SYNTAX` does not compile. Counts containers, compiles and runs.
    #[derive(Default)]
    struct Counters {
        opened: usize,
        closed: usize,
        compiles: usize,
        runs: usize,
        /// Paths of every program of several files compiled (with `api`).
        file_sets: Vec<(Vec<String>, bool)>,
    }

    struct MockExec {
        counters: Arc<Mutex<Counters>>,
        /// Sandbox error on the n-th compile (1-based).
        fail_compile: Option<usize>,
        /// Sandbox error on the n-th container start (1-based).
        fail_open: Option<usize>,
    }

    impl MockExec {
        fn new() -> Self {
            Self {
                counters: Arc::new(Mutex::new(Counters::default())),
                fail_compile: None,
                fail_open: None,
            }
        }
        fn get(&self) -> std::sync::MutexGuard<'_, Counters> {
            self.counters.lock().unwrap()
        }
    }

    struct MockSession {
        counters: Arc<Mutex<Counters>>,
        code: Mutex<String>,
        fail_compile: Option<usize>,
    }

    fn output_for(code: &str, input: &str) -> StepOutput {
        let n: i64 = input
            .split_whitespace()
            .next()
            .and_then(|t| t.parse().ok())
            .unwrap_or(0);
        if code.contains("nameerror") {
            // main.py forgot an import: stops at every input.
            StepOutput {
                stderr: "Traceback (most recent call last):\n  File \"/work/main.py\", line 4, \
                         in <module>\nNameError: name 'Punkt' is not defined\n"
                    .into(),
                ..step("", 1)
            }
        } else if code.contains("crash") {
            step("", 1)
        } else if code.contains("constant") {
            // Prints the result of the sheet example for every input.
            step("42\n", 0)
        } else if code.contains("double") {
            step(&format!("{}\n", n * 2), 0)
        } else if code.contains("triple") {
            step(&format!("{}\n", n * 3), 0)
        } else if code.contains("plus1") {
            step(&format!("{}\n", n + 1), 0)
        } else if code.contains("ergebnis") {
            // Reads a number: crashes without input (EOFError).
            if input.trim().is_empty() {
                step("", 1)
            } else {
                step(&format!("Ergebnis: {}\n", n * 2), 0)
            }
        } else if code.contains("prompt") {
            // input("Zahl eingeben: ") before reading; crashes without input.
            if input.trim().is_empty() {
                step("Zahl eingeben: ", 1)
            } else {
                step(&format!("Zahl eingeben: {}\n", n * 2), 0)
            }
        } else if code.contains("readstime") {
            // Reads „hour minute second“ (Scanner): crashes without input.
            if input.trim().is_empty() {
                step("", 1)
            } else {
                step(QAS_WRONG_OUTPUT, 0)
            }
        } else if code.contains("readsdefault") {
            // Reads input if there is some, else uses the given values.
            if input.trim().is_empty() {
                step(QAS_OUTPUT, 0)
            } else {
                step(QAS_WRONG_OUTPUT, 0)
            }
        } else if code.contains("wrongdiff") {
            step(QAS_WRONG_OUTPUT, 0)
        } else if code.contains("qasfloat") {
            step(QAS_FLOAT_OUTPUT, 0)
        } else if code.contains("qas") {
            step(QAS_OUTPUT, 0)
        } else if code.contains("secs") {
            step(SECS_OUTPUT, 0)
        } else if code.contains("badfmt") {
            step("54630\n31770\n", 0)
        } else if code.contains("summe") {
            // Java int arithmetic: overflows like the regression case.
            let mut sum: i32 = 0;
            let mut squares: i32 = 0;
            for i in 1..=(n as i32) {
                sum = sum.wrapping_add(i);
                squares = squares.wrapping_add(i.wrapping_mul(i));
            }
            step(&format!("Summe: {sum}\nQuadratsumme: {squares}\n"), 0)
        } else if code.contains("float4") {
            step(&format!("{:.4}\n", n as f64 / 3.0), 0)
        } else if code.contains("float6") {
            step(&format!("{:.6}\n", n as f64 / 3.0), 0)
        } else {
            step("?\n", 0)
        }
    }

    impl Session for MockSession {
        async fn compile(&self, code: &str) -> Result<CompileOutcome, AiError> {
            let n = {
                let mut c = self.counters.lock().unwrap();
                c.compiles += 1;
                c.compiles
            };
            if self.fail_compile == Some(n) {
                return Err(AiError::Other("Fehler der Container-Engine: weg".into()));
            }
            *self.code.lock().unwrap() = code.to_string();
            if code.contains("SYNTAX") {
                return Ok(CompileOutcome {
                    output: Some(StepOutput {
                        stderr: "SyntaxError: invalid syntax".into(),
                        ..step("", 1)
                    }),
                    ok: false,
                });
            }
            Ok(CompileOutcome {
                output: Some(step("", 0)),
                ok: true,
            })
        }

        async fn run(&self, inputs: &[String]) -> Result<Vec<StepOutput>, AiError> {
            self.counters.lock().unwrap().runs += inputs.len();
            let code = self.code.lock().unwrap().clone();
            Ok(inputs.iter().map(|i| output_for(&code, i)).collect())
        }

        async fn compile_api(&self, code: &str) -> Result<CompileOutcome, AiError> {
            self.compile(code).await
        }

        /// The files' contents joined: the keywords work as for one file.
        async fn compile_files(
            &self,
            files: &[SourceFile],
            api: bool,
        ) -> Result<CompileOutcome, AiError> {
            self.counters
                .lock()
                .unwrap()
                .file_sets
                .push((files.iter().map(|f| f.path.clone()).collect(), api));
            let joined: String = files.iter().map(|f| f.content.as_str()).collect();
            self.compile(&joined).await
        }

        /// Test programs `call:<text>`: the solution's keyword decides the
        /// output (`rev` reversed, `upper` upper case, `crashp` exit 1);
        /// `nocompile` never compiles, `needx` only with a solution
        /// containing `withx`.
        async fn run_programs(
            &self,
            programs: &[String],
        ) -> Result<Vec<runner::ProgramOutcome>, AiError> {
            self.counters.lock().unwrap().runs += programs.len();
            let code = self.code.lock().unwrap().clone();
            Ok(programs
                .iter()
                .map(|p| {
                    let compiles = !p.contains("nocompile")
                        && (!p.contains("needx") || code.contains("withx"));
                    if !compiles {
                        return runner::ProgramOutcome {
                            compiled: false,
                            compile: Some(step("error: cannot find symbol", 1)),
                            output: None,
                        };
                    }
                    let arg = p
                        .lines()
                        .find_map(|l| l.trim().strip_prefix("call:"))
                        .unwrap_or("")
                        .trim();
                    let out = if code.contains("crashp") {
                        step("", 1)
                    } else if code.contains("upper") {
                        step(&format!("{}\n", arg.to_uppercase()), 0)
                    } else if code.contains("rev") {
                        step(&format!("{}\n", arg.chars().rev().collect::<String>()), 0)
                    } else {
                        step("?\n", 0)
                    };
                    runner::ProgramOutcome {
                        compiled: true,
                        compile: Some(step("", 0)),
                        output: Some(out),
                    }
                })
                .collect())
        }

        async fn close(self) {
            self.counters.lock().unwrap().closed += 1;
        }
    }

    impl Executor for MockExec {
        type Session = MockSession;

        async fn open(&self, _language: &str) -> Result<MockSession, AiError> {
            let n = {
                let mut c = self.counters.lock().unwrap();
                c.opened += 1;
                c.opened
            };
            if self.fail_open == Some(n) {
                // A container that failed to start needs no removal.
                self.counters.lock().unwrap().closed += 1;
                return Err(AiError::Other("Fehler der Container-Engine: Start".into()));
            }
            Ok(MockSession {
                counters: self.counters.clone(),
                code: Mutex::new(String::new()),
                fail_compile: self.fail_compile,
            })
        }
    }

    const TASK: &str = "Lies eine ganze Zahl n und gib 2·n aus.\n\nBeispiel:\nEingabe:\n  21\nAusgabe:\n  42\n\nEingabe: 5\nAusgabe: 10\n";

    fn structure_json(examples: &[(&str, &str)], mode: &str) -> String {
        let ex: Vec<serde_json::Value> = examples
            .iter()
            .map(|(i, o)| serde_json::json!({"input": i, "output": o}))
            .collect();
        serde_json::json!({
            "inputFormat": "eine Zahl n",
            "outputFormat": "2n",
            "examples": ex,
            "compareMode": mode
        })
        .to_string()
    }

    fn is_structure(r: &ChatRequest) -> bool {
        prompts::is_step(&r.messages, prompts::STRUCTURE_RULES)
    }
    fn is_inputs(r: &ChatRequest) -> bool {
        prompts::is_step(&r.messages, prompts::INPUTS_RULES)
    }
    fn is_repair(r: &ChatRequest) -> bool {
        r.messages.len() > 2 && r.messages[2].role == Role::Assistant
    }

    fn program(word: &str) -> String {
        format!("```python\n# {word}\nprint(int(input()) * 2)\n```")
    }

    /// Model answering with `solutions[i]` for the i-th solution request.
    fn scripted(
        structure: String,
        solutions: Vec<&'static str>,
        inputs: &'static str,
    ) -> impl Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync {
        let counter = Mutex::new(0usize);
        move |r, _| {
            if is_structure(r) {
                Ok(structure.clone())
            } else if is_inputs(r) {
                Ok(inputs.to_string())
            } else {
                let mut c = counter.lock().unwrap();
                let s = solutions[*c % solutions.len()];
                *c += 1;
                Ok(program(s))
            }
        }
    }

    fn req(mode: Option<CompareMode>) -> GenerateRequest {
        GenerateRequest {
            task_text: TASK.into(),
            language: "python".into(),
            compare_mode: mode,
        }
    }

    fn req_with_text(text: &str) -> GenerateRequest {
        GenerateRequest {
            task_text: text.into(),
            language: "python".into(),
            compare_mode: None,
        }
    }

    fn settings(n: usize) -> Settings {
        Settings {
            solutions: n,
            repair_rounds: 1,
            speeds: None,
        }
    }

    fn block_on<F: Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    fn generate_with<F: Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync>(
        llm: &MockLlm<F>,
        r: GenerateRequest,
        n: usize,
    ) -> Result<GenerateResult, AiError> {
        generate_with_llm(llm, r, n)
    }

    fn generate_with_llm(
        llm: &(impl Llm + Sync),
        r: GenerateRequest,
        n: usize,
    ) -> Result<GenerateResult, AiError> {
        let exec = MockExec::new();
        let token = CancellationToken::new();
        block_on(generate(llm, &exec, &r, settings(n), &token, |_| {}))
    }

    // --- Pure parts ------------------------------------------------------------

    #[test]
    fn examples_must_be_verbatim() {
        let ex = |i: &str, o: &str| Example {
            input: i.into(),
            output: o.into(),
        };
        let (kept, discarded) = verify_examples(
            TASK,
            &[
                ex("21", "42"),
                ex("5\r\n", "10\n"),
                // Invented by the model:
                ex("7", "14"),
                // Duplicate:
                ex("21\n", " 42 "),
                // Empty output never counts:
                ex("5", ""),
            ],
        );
        assert_eq!(kept.len(), 2);
        assert_eq!(discarded, 2);
        // Multi-line examples with indentation in the sheet.
        let text = "Beispiel\n    3\n    1 2 3\nAusgabe\n    6\n";
        let (kept, _) = verify_examples(text, &[ex("3\n1 2 3\n", "6")]);
        assert_eq!(kept.len(), 1);
        let (kept, _) = verify_examples(text, &[ex("3\n1 2 4\n", "6")]);
        assert!(kept.is_empty());
    }

    #[test]
    fn example_pairs_must_be_close() {
        let ex = |i: &str, o: &str| Example {
            input: i.into(),
            output: o.into(),
        };
        let far = format!(
            "Eingabe: 17\n{}\nIn einer anderen Aufgabe steht 34.\n",
            "Fülltext ohne Zahlen. ".repeat(100)
        );
        let text = normalize_for_match(&far);
        // Input at the start, the same output only ~2000 characters later.
        assert!(!example_in_text(&text, &ex("17", "34")));
        // The output before the input does not count either.
        let text = normalize_for_match("Ausgabe: 34\nEingabe: 17\n");
        assert!(!example_in_text(&text, &ex("17", "34")));
        // Close pairs, also in a table row and with the output overlapping.
        let text = normalize_for_match("Eingabe: 17\nAusgabe: 34\n");
        assert!(example_in_text(&text, &ex("17", "34")));
        let text = normalize_for_match("| 17 | 34 |\n| 5 | 10 |\n");
        assert!(example_in_text(&text, &ex("5", "10")));
        assert!(example_in_text(
            &normalize_for_match("17 ergibt 1734"),
            &ex("17", "1734")
        ));
        // One occurrence of the input close to the output is enough.
        let text = normalize_for_match(&format!("17 Äpfel. {far}Eingabe: 17\nAusgabe: 34"));
        assert!(example_in_text(&text, &ex("17", "34")));
        // All inputs first, then all outputs: line breaks within the window.
        let inputs: String = (1..=10)
            .map(|i| format!("Eingabe {i}: {}\n", i * 100))
            .collect();
        let outputs: String = (1..=10)
            .map(|i| format!("Ausgabe {i}: {}\n", i * 200 + 7))
            .collect();
        let text = normalize_for_match(&format!("{inputs}{outputs}"));
        assert!(example_in_text(&text, &ex("100", "207")));
        // Without input only the output is checked.
        assert!(example_in_text(&normalize_for_match(&far), &ex("", "34")));
    }

    /// KI-Benchmark task „java-note“: no example, but the numbers of the
    /// grade limits scattered in one sentence.
    const NOTE_TASK: &str = "Note aus Punktzahl\n\nLies eine ganze Punktzahl zwischen 0 und \
        100 und gib die Note als Zahl aus: 90 bis 100 Punkte ergeben 1, 75 bis 89 Punkte 2, 60 \
        bis 74 Punkte 3, 50 bis 59 Punkte 4 und 0 bis 49 Punkte 5.";

    #[test]
    fn scattered_numbers_are_no_examples() {
        let ex = |i: &str, o: &str| Example {
            input: i.into(),
            output: o.into(),
        };
        // Regression 1.1.1 (baseline): the structure step invented these
        // five; „75 → 3“ survived because both numbers occur close together.
        let invented = [
            ex("95", "1"),
            ex("85", "2"),
            ex("75", "3"),
            ex("65", "4"),
            ex("55", "5"),
        ];
        let (kept, discarded) = verify_examples(NOTE_TASK, &invented);
        assert!(kept.is_empty(), "{kept:?}");
        assert_eq!(discarded, 5);
        // Other numbers of the sentence do not pair up either.
        for (i, o) in [
            ("75", "2"),
            ("60", "4"),
            ("90", "5"),
            ("0", "5"),
            ("100", "2"),
        ] {
            let (kept, _) = verify_examples(NOTE_TASK, &[ex(i, o)]);
            assert!(kept.is_empty(), "{i} -> {o}");
        }
        // Numbers only count as whole tokens: „3“ is not in „30“ or „3.5“.
        let text = normalize_for_match("Eingabe: 7 ergibt 30");
        assert!(!example_in_text(&text, &ex("7", "3")));
        let text = normalize_for_match("Eingabe: 7 ergibt 3.5");
        assert!(!example_in_text(&text, &ex("7", "3")));
        assert!(example_in_text(&text, &ex("7", "3.5")));
        // A real example in the same text still counts …
        let text = format!("{NOTE_TASK}\n\nBeispiel:\nEingabe: 75\nAusgabe: 2\n");
        let (kept, _) = verify_examples(&text, &[ex("75", "2"), ex("75", "3")]);
        assert_eq!(kept, vec![ex("75", "2")]);
        // … also with numbers in between and an output marker, or an arrow.
        let text = normalize_for_match("Eingabe 1: 75\nEingabe 2: 95\nAusgabe 1: 2\nAusgabe 2: 1");
        assert!(example_in_text(&text, &ex("95", "1")));
        let text = normalize_for_match("75 → 2, 95 → 1");
        assert!(example_in_text(&text, &ex("95", "1")));
        assert!(example_in_text(&text, &ex("75", "2")));
    }

    #[test]
    fn json_parsing_is_tolerant_but_not_inventive() {
        let s: Structure = parse_json(&structure_json(&[("1", "2")], "tokens")).unwrap();
        assert_eq!(s.examples.len(), 1);
        assert_eq!(
            suggested_mode(&s),
            Some(CompareMode::Tokens {
                case_sensitive: true
            })
        );
        let s: Structure = parse_json("Antwort: {\"examples\": []} Ende").unwrap();
        assert_eq!(s, Structure::default());
        assert!(parse_json::<Structure>("kein json").is_none());
        assert!(parse_json::<Structure>("{\"examples\": 5}").is_none());
        let s: Structure = parse_json("{\"compareMode\": \"exotisch\"}").unwrap();
        assert_eq!(suggested_mode(&s), None);
    }

    #[test]
    fn inputs_are_cleaned() {
        let raw: Vec<String> = ["1", "1\n", "2\r\n3", "21", ""]
            .iter()
            .map(|s| s.to_string())
            .chain(std::iter::once("x".repeat(MAX_GENERATED_INPUT_BYTES + 1)))
            .chain((10..30).map(|i| i.to_string()))
            .collect();
        let out = clean_inputs(&raw, &["21\n".into()]);
        assert_eq!(out[0], "1\n");
        assert_eq!(out[1], "2\n3\n");
        assert_eq!(out[2], "");
        assert_eq!(out.len(), MAX_INPUTS);
        assert!(!out.contains(&"21\n".to_string()));
    }

    #[test]
    fn majority_counts_crashes_as_disagreement() {
        let mode = CompareMode::default();
        let a = step("4\n", 0);
        let b = step("4", 0);
        let c = step("5\n", 0);
        let crash = step("4\n", 1);
        let (rep, members) =
            majority(&mode, &[Some(&a), Some(&c), Some(&b), Some(&crash), None]).unwrap();
        assert_eq!(rep, 0);
        assert_eq!(members, vec![0, 2]);
        assert!(majority(&mode, &[Some(&crash), None]).is_none());
        // Numbers within tolerance form one group.
        let float = CompareMode::Float {
            abs_tol: 1e-3,
            rel_tol: 0.0,
        };
        let x = step("0.3333\n", 0);
        let y = step("0.333333\n", 0);
        assert_eq!(
            majority(&float, &[Some(&x), Some(&y)]).unwrap().1,
            vec![0, 1]
        );
    }

    #[test]
    fn confidence_levels() {
        let base = Evidence {
            solutions: 5,
            compiled: 5,
            survivors: 4,
            examples: 2,
            tests: 8,
            dropped: 0,
            min_agreement: Some(1.0),
            ..Evidence::default()
        };
        assert_eq!(decide_confidence(&base).level, ConfidenceLevel::Green);
        // A task that reads input with a single test: at most yellow, with
        // the reason; without input one test is all there is (green).
        let one = Evidence {
            tests: 1,
            reads_input: true,
            ..base.clone()
        };
        let c = decide_confidence(&one);
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert!(c.reasons.iter().any(|r| r == SINGLE_TEST_REASON), "{c:?}");
        let c = decide_confidence(&Evidence {
            tests: 2,
            ..one.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Green);
        let c = decide_confidence(&Evidence {
            reads_input: false,
            ..one
        });
        assert_eq!(c.level, ConfidenceLevel::Green);
        // 2 of 3 agree, no examples: yellow, the disagreement is named.
        let c = decide_confidence(&Evidence {
            solutions: 3,
            compiled: 3,
            survivors: 3,
            examples: 0,
            tests: 1,
            min_agreement: Some(2.0 / 3.0),
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert!(c.reasons.iter().any(|r| r.contains("keine Beispiele")));
        assert!(
            c.reasons
                .iter()
                .any(|r| r.contains("nicht einig (gleiche Ausgabe bei 67 %)")),
            "{c:?}"
        );
        // 4 of 5 agree with examples: a clear majority, but not all agree:
        // yellow (green needs every solution on every test).
        let c = decide_confidence(&Evidence {
            min_agreement: Some(0.8),
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert!(c.reasons[0].contains("80 %"), "{:?}", c.reasons);
        // Tests dropped as overflow: yellow with the reason.
        let c = decide_confidence(&Evidence {
            overflow: 2,
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert_eq!(c.reasons[0], overflow_reason(2));
        // Template fallback: yellow; template mismatch without tests: red.
        let c = decide_confidence(&Evidence {
            template_fallback: true,
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert!(c.reasons.iter().any(|r| r == TEMPLATE_FALLBACK_REASON));
        let c = decide_confidence(&Evidence {
            tests: 0,
            template_mismatch: true,
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Red);
        assert_eq!(c.reasons, vec![TEMPLATE_MISMATCH_REASON.to_string()]);
        let c = decide_confidence(&Evidence {
            min_agreement: Some(0.75),
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert!(c.reasons[0].contains("75 %"), "{:?}", c.reasons);
        let c = decide_confidence(&Evidence {
            examples: 0,
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert!(c.reasons[0].contains("keine Beispiele"));
        assert_eq!(
            decide_confidence(&Evidence {
                survivors: 1,
                ..base.clone()
            })
            .level,
            ConfidenceLevel::Yellow
        );
        assert_eq!(
            decide_confidence(&Evidence {
                dropped: 1,
                ..base.clone()
            })
            .level,
            ConfidenceLevel::Yellow
        );
        let c = decide_confidence(&Evidence {
            survivors: 0,
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Red);
        assert!(c.reasons[0].contains("Beispiele des Aufgabenblatts"));
        let c = decide_confidence(&Evidence {
            survivors: 0,
            compiled: 0,
            ..base.clone()
        });
        assert!(c.reasons[0].contains("kompilieren"));
        assert_eq!(
            decide_confidence(&Evidence { tests: 0, ..base }).level,
            ConfidenceLevel::Red
        );
    }

    #[test]
    fn request_validation() {
        let mut r = req(None);
        assert!(r.validate().is_ok());
        r.task_text = "  \n".into();
        assert!(r.validate().unwrap_err().to_string().contains("leer"));
        r.task_text = "x".repeat(MAX_TASK_CHARS + 1);
        assert!(r.validate().unwrap_err().to_string().contains("zu lang"));
        r.task_text = "x".into();
        r.language = "cobol".into();
        assert!(r
            .validate()
            .unwrap_err()
            .to_string()
            .contains("Unbekannte Sprache"));
        let r: GenerateRequest = serde_json::from_str(
            r#"{"taskText":"t","language":"java","compareMode":{"kind":"float","absTol":-1,"relTol":0}}"#,
        )
        .unwrap();
        assert!(r.validate().is_err());
    }

    // --- Flow with mocks -------------------------------------------------------

    #[test]
    fn ignoring_input_needs_three_different_inputs_with_the_same_output() {
        let mode = CompareMode::default();
        let ins = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let outs = |v: &[&str]| Some(v.iter().map(|o| step(o, 0)).collect::<Vec<_>>());
        let inputs = ins(&["21\n", "", "1\n", "2\n"]);
        let results = vec![
            // Constant: ignores the input (the empty input does not count).
            outs(&["42\n", "7\n", "42\n", "42\n"]),
            // Depends on the input.
            outs(&["42\n", "0\n", "2\n", "4\n"]),
            // Incomplete.
            None,
        ];
        assert_eq!(
            ignoring_input(&mode, &results, &inputs),
            vec![true, false, false]
        );
        assert!(!most_ignore_input(&[true, false, false]));
        assert!(most_ignore_input(&[true, true, false]));
        assert!(most_ignore_input(&[true]));
        // Only two different inputs (a duplicate does not count): too few.
        let inputs = ins(&["21\n", "1\n", "1\n"]);
        let results = vec![outs(&["42\n", "42\n", "42\n"])];
        assert_eq!(ignoring_input(&mode, &results, &inputs), vec![false]);
        // A crash is no constant output.
        let inputs = ins(&["21\n", "1\n", "2\n"]);
        let results = vec![Some(vec![step("42\n", 0), step("42\n", 0), step("", 1)])];
        assert_eq!(ignoring_input(&mode, &results, &inputs), vec![false]);
        assert_eq!(
            ignored_samples(results[0].as_deref(), &inputs),
            vec![
                ("21\n".into(), "42\n".into()),
                ("1\n".into(), "42\n".into())
            ]
        );
    }

    #[test]
    fn inputs_that_are_outputs_are_recognized() {
        // KI-Benchmark py-temperaturrechner: the model wrote whole output
        // transcripts as inputs.
        let format =
            "Temperaturrechner\nGeben Sie eine Temperatur in Grad Celsius ein: <celsius> °C \
                      entspricht <kelvin> K und <fahrenheit> °F.";
        let texts = [format];
        assert!(looks_like_output(
            "Temperaturrechner\nGeben Sie eine Temperatur in Grad Celsius ein: 100 °C entspricht \
             373.15 K und 212.0 °F.\n",
            &texts
        ));
        // Real inputs stay.
        for input in ["25\n", "-40\n", "36.6\n", "abc\n", "25,5\n", "\n", "Grad\n"] {
            assert!(!looks_like_output(input, &texts), "{input:?}");
        }
        // Short or number-only lines never count (they can be real inputs).
        assert!(!looks_like_output("1 1 4 5\n", &["Fläche: 1 1 4 5"]));
        assert!(!looks_like_output("Anna\n", &["Hallo Anna!"]));
        // Without output texts nothing is dropped.
        assert!(!looks_like_output("Temperaturrechner\n", &[]));
    }

    #[test]
    fn outputs_written_as_inputs_are_dropped_and_asked_again() {
        // KI-Benchmark py-temperaturrechner: readsInput true, but the input
        // format says "no input" and the model wrote whole outputs as inputs.
        let structure = serde_json::json!({
            "inputFormat": "no input",
            "readsInput": true,
            "outputFormat": "Verdoppler-Programm\nDas Doppelte ist <n>",
            "examples": [{"input": "21", "output": "42"}],
            "compareMode": "lines"
        })
        .to_string();
        let inputs_calls = Mutex::new(0usize);
        let llm = MockLlm::new(|r: &ChatRequest, _| {
            if is_structure(r) {
                Ok(structure.clone())
            } else if is_inputs(r) {
                let mut c = inputs_calls.lock().unwrap();
                *c += 1;
                Ok(if *c == 1 {
                    r#"{"inputs": ["Verdoppler-Programm\nDas Doppelte ist 8", "Verdoppler-Programm\n7"]}"#
                } else {
                    r#"{"inputs": ["3", "-4", "100"]}"#
                }
                .to_string())
            } else {
                Ok(program("double"))
            }
        });
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_ne!(
            r.confidence.level,
            ConfidenceLevel::Red,
            "{:?}",
            r.confidence
        );
        let inputs: Vec<&str> = r.tests.iter().map(|t| t.input.as_str()).collect();
        assert_eq!(inputs, ["21\n", "3\n", "-4\n", "100\n"]);
        assert_eq!(r.stats.inputs_like_output, 2);
        let calls = llm.calls();
        // No "Input format: no input" in any prompt.
        assert!(calls.iter().all(|c| c
            .messages
            .iter()
            .all(|m| !m.content.contains("Input format: no input"))));
        // The second inputs request shows the first answer and says why.
        let retry: Vec<&ChatRequest> = calls.iter().filter(|c| is_inputs(c)).collect();
        assert_eq!(retry.len(), 2);
        assert_eq!(retry[1].messages.len(), 4);
        assert!(retry[1].messages[2].content.contains("Verdoppler-Programm"));
        assert!(retry[1].messages[3]
            .content
            .contains("These are not inputs: they contain text that the program prints (\"Verdoppler-Programm\")"));
    }

    #[test]
    fn outputs_as_inputs_twice_give_an_honest_red() {
        let structure = serde_json::json!({
            "inputFormat": "eine Zahl",
            "readsInput": true,
            "outputFormat": "Verdoppler-Programm\nDas Doppelte ist <n>",
            "examples": [],
            "compareMode": "lines"
        })
        .to_string();
        let llm = MockLlm::new(scripted(
            structure,
            vec!["double"],
            r#"{"inputs": ["Verdoppler-Programm\nDas Doppelte ist 8"]}"#,
        ));
        let r = generate_with(
            &llm,
            req_with_text("Lies eine Zahl und gib das Doppelte aus."),
            3,
        )
        .unwrap();
        assert_eq!(r.confidence.level, ConfidenceLevel::Red);
        assert_eq!(r.confidence.reasons[0], INPUTS_LIKE_OUTPUT_REASON);
        assert_eq!(r.stats.inputs_like_output, 2);
        assert_eq!(llm.calls().iter().filter(|c| is_inputs(c)).count(), 2);
    }

    #[test]
    fn keep_inputs_counts_the_outputs() {
        // A line with a value is no literal part of the format; the
        // heading line is.
        let texts = ["Summe der Zahlen\nErgebnis: <s>"];
        let raw: Vec<String> = ["1 2", "Summe der Zahlen\nErgebnis: 3", "1 2", "4 5"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let (kept, dropped) = keep_inputs(&raw, &["4 5\n".to_string()], &texts);
        assert_eq!(kept, ["1 2\n"]);
        assert_eq!(dropped, 1);
        assert_eq!(
            output_line("x\nSumme der Zahlen: 3", &["Summe der Zahlen: 3"]).as_deref(),
            Some("Summe der Zahlen: 3")
        );
        assert_eq!(output_line("Ergebnis: 3", &texts), None);
    }

    #[test]
    fn contradictory_no_input_format_is_not_shown() {
        let s = Structure {
            input_format: "no input".into(),
            reads_input: Some(true),
            ..Structure::default()
        };
        assert_eq!(usable_input_format(&s, false), "");
        // Without input the format is kept (it is not shown anyway).
        assert_eq!(usable_input_format(&s, true), "no input");
        let s = Structure {
            input_format: "eine Zahl n".into(),
            reads_input: Some(true),
            ..Structure::default()
        };
        assert_eq!(usable_input_format(&s, false), "eine Zahl n");
        let s = Structure {
            input_format: "keine Eingabe".into(),
            reads_input: Some(true),
            ..Structure::default()
        };
        assert_eq!(usable_input_format(&s, false), "");
        assert_eq!(usable_input_format(&Structure::default(), false), "");
    }

    #[test]
    fn ignored_input_is_never_green() {
        let base = Evidence {
            solutions: 3,
            compiled: 3,
            survivors: 3,
            examples: 1,
            tests: 4,
            min_agreement: Some(1.0),
            ..Evidence::default()
        };
        assert_eq!(decide_confidence(&base).level, ConfidenceLevel::Green);
        let c = decide_confidence(&Evidence {
            input_ignored: true,
            input_required: true,
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Red);
        assert_eq!(c.reasons, vec![INPUT_IGNORED_REASON.to_string()]);
        let c = decide_confidence(&Evidence {
            input_ignored: true,
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert_eq!(c.reasons[0], INPUT_IGNORED_NOTE);
        let c = decide_confidence(&Evidence {
            input_repaired: true,
            ..base
        });
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert_eq!(c.reasons[0], INPUT_REPAIRED_REASON);
    }

    fn input_ignored_repairs(r: &[ChatRequest]) -> usize {
        r.iter()
            .filter(|c| {
                is_repair(c)
                    && c.messages
                        .last()
                        .is_some_and(|m| m.content.starts_with(prompts::INPUT_IGNORED_REPAIR))
            })
            .count()
    }

    #[test]
    fn solutions_ignoring_the_input_give_red_not_green() {
        // Regression 1.1.2 („backwards“): the solutions print the result of
        // the sheet example for every input; every test expected it – green.
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["constant"],
            r#"{"inputs": ["1", "2", "3"]}"#,
        ));
        let exec = MockExec::new();
        let token = CancellationToken::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(3),
            &token,
            |_| {},
        ))
        .unwrap();
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Red,
            "{:?}",
            r.confidence
        );
        assert_eq!(r.confidence.reasons, vec![INPUT_IGNORED_REASON.to_string()]);
        assert!(r.tests.is_empty());
        assert!(r.reference_solution.is_none());
        assert_eq!(r.stats.solutions_ignoring_input, 3);
        // One repair per solution, with the inputs and the same output shown.
        let calls = llm.calls();
        assert_eq!(input_ignored_repairs(&calls), 3);
        let repair = calls.iter().find(|c| is_repair(c)).unwrap();
        assert!(repair.messages[3].content.contains("```\n21\n```"));
        assert!(repair.messages[3].content.contains("```\n42\n```"));
        assert_eq!(r.stats.solutions_repaired, 3);
        let c = exec.get();
        assert_eq!(c.opened, c.closed);
        assert!(!r.variation_suggested);
    }

    #[test]
    fn solutions_ignoring_the_input_are_repaired() {
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec![
                "constant", "constant", "constant", "double", "double", "double",
            ],
            r#"{"inputs": ["1", "2", "3"]}"#,
        ));
        let exec = MockExec::new();
        let token = CancellationToken::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(3),
            &token,
            |_| {},
        ))
        .unwrap();
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Yellow,
            "{:?}",
            r.confidence
        );
        assert!(r
            .confidence
            .reasons
            .contains(&INPUT_REPAIRED_REASON.to_string()));
        let expected: Vec<&str> = r.tests.iter().map(|t| t.expected.as_str()).collect();
        assert_eq!(expected, vec!["42\n", "2\n", "4\n", "6\n"]);
        assert!(r.reference_solution.unwrap().contains("double"));
        assert_eq!(r.stats.solutions_ignoring_input, 0);
        assert_eq!(input_ignored_repairs(&llm.calls()), 3);
        let c = exec.get();
        assert_eq!(c.opened, c.closed);
    }

    #[test]
    fn constant_output_without_input_hint_is_only_yellow() {
        // No input hint in the text and no sheet example with input: the
        // model said the task reads input, but maybe it does not.
        let structure = serde_json::json!({
            "inputFormat": "eine Zahl",
            "outputFormat": "",
            "readsInput": true,
            "examples": [],
        })
        .to_string();
        let llm = MockLlm::new(scripted(
            structure,
            vec!["constant"],
            r#"{"inputs": ["1", "2", "3"]}"#,
        ));
        let r = generate_with(
            &llm,
            req_with_text("Berechne die Antwort und gib sie aus."),
            3,
        )
        .unwrap();
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Yellow,
            "{:?}",
            r.confidence
        );
        assert_eq!(r.confidence.reasons[0], INPUT_IGNORED_NOTE);
        assert_eq!(r.stats.solutions_ignoring_input, 3);
    }

    fn is_programs(r: &ChatRequest) -> bool {
        prompts::is_step(&r.messages, prompts::TEST_PROGRAM_RULES)
    }
    fn is_api_solution(r: &ChatRequest) -> bool {
        prompts::is_step(&r.messages, prompts::API_SOLUTION_RULES)
    }
    fn blocks(lang: &str, programs: &[&str]) -> String {
        programs
            .iter()
            .map(|p| format!("```{lang}\n{p}\n```\n"))
            .collect()
    }

    /// Model for a class or method task: solutions in order (repairs
    /// included), test programs, follow-up programs.
    fn api_model(
        solutions: Vec<&'static str>,
        programs: String,
        more: String,
    ) -> impl Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync {
        let counter = Mutex::new(0usize);
        move |r, _| {
            if is_structure(r) || is_inputs(r) {
                panic!("no structure or inputs step for a class or method task");
            }
            if is_programs(r) {
                return Ok(if r.messages.len() > 2 {
                    more.clone()
                } else {
                    programs.clone()
                });
            }
            assert!(is_api_solution(r), "unexpected request");
            let mut c = counter.lock().unwrap();
            let s = solutions[*c % solutions.len()];
            *c += 1;
            Ok(if r.messages[1].content.contains("Write Java") {
                format!("```java\n// {s}\npublic class BankAccount {{ }}\n```")
            } else {
                format!("```python\n# {s}\ndef doppelt(n):\n    return 2 * n\n```")
            })
        }
    }

    fn java_req(text: &str) -> GenerateRequest {
        GenerateRequest {
            task_text: text.into(),
            language: "java".into(),
            compare_mode: None,
        }
    }

    #[test]
    fn class_task_gets_test_programs() {
        let llm = MockLlm::new(api_model(
            vec!["rev"],
            blocks(
                "java",
                &["call:Uni", "call:abc", "call:Hallo Welt", "call:x"],
            ),
            String::new(),
        ));
        let exec = MockExec::new();
        let token = CancellationToken::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &java_req(no_input::tests::BANK_ACCOUNT),
            settings(3),
            &token,
            |_| {},
        ))
        .unwrap();
        assert_eq!(r.task_kind, TaskKind::Api);
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Green,
            "{:?}",
            r.confidence
        );
        assert!(r.confidence.reasons[0].starts_with("Klassen-Aufgabe"));
        assert_eq!(r.tests.len(), 4);
        assert_eq!(r.tests[0].expected, "inU\n");
        assert_eq!(r.tests[0].input, "");
        assert_eq!(r.tests[0].program.as_deref(), Some("call:Uni\n"));
        assert_eq!(r.tests[2].expected, "tleW ollaH\n");
        assert!(r.unsupported.is_none());
        assert!(r.io_assumption_note.is_none());
        assert!(!r.variation_suggested);
        assert!(r.reference_solution.as_ref().unwrap().contains("rev"));
        assert_eq!(r.stats.solutions_requested, 3);
        assert_eq!(r.stats.solutions_passed, 3);
        assert_eq!(r.stats.programs_generated, 4);
        assert_eq!(r.stats.programs_discarded, 0);
        // One request for the 3 solutions, one for the programs; no repair.
        let mut b = llm.batches();
        b.sort();
        assert_eq!(b, vec![1, 3]);
        // The solution prompt names class and signatures from the task.
        let sol = llm.calls().into_iter().find(is_api_solution).unwrap();
        assert!(sol.messages[1]
            .content
            .contains("Class named by the task: BankAccount"));
        assert!(sol.messages[1].content.contains("`deposit(double amount)`"));
        let c = exec.get();
        assert_eq!((c.opened, c.closed), (3, 3));
        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(v["taskKind"], "api");
        assert_eq!(v["tests"][0]["program"], "call:Uni\n");
        assert_eq!(v["tests"][0]["input"], "");
    }

    #[test]
    fn disagreeing_solution_makes_test_programs_yellow() {
        // „Uni“: 2 × „inU“, 1 × „UNI“ – dropped since 1.2.0-e5 instead of
        // taking the 2:1 majority; upper-case palindromes agree.
        let llm = MockLlm::new(api_model(
            vec!["rev", "rev", "upper"],
            blocks("java", &["call:Uni", "call:ABA", "call:XYX", "call:OTTO"]),
            String::new(),
        ));
        let r = generate_with(&llm, java_req(no_input::tests::BANK_ACCOUNT), 3).unwrap();
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Yellow,
            "{:?}",
            r.confidence
        );
        assert_eq!(r.tests.len(), 3);
        assert!(r.tests.iter().all(|t| t.agreement == 1.0));
        assert!(r.tests.iter().all(|t| !t.expected.contains("inU")));
        assert!(
            r.confidence
                .reasons
                .iter()
                .any(|x| x.starts_with("1 Testprogramm(e) verworfen, weil")),
            "{:?}",
            r.confidence
        );
    }

    #[test]
    fn too_few_programs_are_requested_once_more() {
        // Two programs do not compile against the solutions: discarded;
        // one more request brings the tests to three.
        let llm = MockLlm::new(api_model(
            vec!["rev"],
            blocks(
                "java",
                &["call:Uni", "nocompile", "needx call:a", "call:ab"],
            ),
            blocks("java", &["call:Uni", "call:abc"]),
        ));
        let r = generate_with(&llm, java_req(no_input::tests::BANK_ACCOUNT), 3).unwrap();
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Green,
            "{:?}",
            r.confidence
        );
        assert_eq!(
            r.tests
                .iter()
                .map(|t| t.expected.as_str())
                .collect::<Vec<_>>(),
            vec!["inU\n", "ba\n", "cba\n"]
        );
        assert_eq!(r.stats.programs_generated, 5);
        assert_eq!(r.stats.programs_discarded, 2);
        assert!(
            r.confidence
                .reasons
                .iter()
                .any(|x| x.contains("2 Testprogramm(e) verworfen")),
            "{:?}",
            r.confidence
        );
        let more: Vec<ChatRequest> = llm
            .calls()
            .into_iter()
            .filter(|c| is_programs(c) && c.messages.len() > 2)
            .collect();
        assert_eq!(more.len(), 1);
        assert!(more[0].messages[3]
            .content
            .starts_with(prompts::MORE_PROGRAMS));
    }

    #[test]
    fn method_task_gets_test_programs_instead_of_stdin_tests() {
        // Decision 9: Backwards only gets test programs.
        let llm = MockLlm::new(api_model(
            vec!["rev"],
            blocks("python", &["call:Uni", "call:Rentner", "call:ab"]),
            String::new(),
        ));
        let r = generate_with(&llm, req_with_text(METHOD_DEMO), 3).unwrap();
        assert_eq!(r.task_kind, TaskKind::Api);
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Green,
            "{:?}",
            r.confidence
        );
        assert!(
            r.confidence.reasons[0].starts_with("Methoden-Aufgabe")
                && r.confidence.reasons[0].contains("die Methode doppelt direkt"),
            "{:?}",
            r.confidence
        );
        assert!(r.io_assumption_note.is_none());
        assert!(r
            .tests
            .iter()
            .all(|t| t.input.is_empty() && t.program.is_some()));
        assert!(!r.variation_suggested);
        // The same task asking for console input and output stays a program.
        let text = format!("{METHOD_DEMO} Das Programm liest n ein und gibt doppelt(n) aus.");
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42"), ("5", "10")], "lines"),
            vec!["double"],
            r#"{"inputs": ["0", "-3", "7"]}"#,
        ));
        let r = generate_with(&llm, req_with_text(&text), 3).unwrap();
        assert_eq!(r.task_kind, TaskKind::Program);
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Green,
            "{:?}",
            r.confidence
        );
        assert!(r.tests.iter().all(|t| t.program.is_none()));
    }

    /// 1.2.0-e5 (java-klassen-mehrdatei, seed 2): a class task repairs a
    /// solution that did not compile also when the two others compiled, and
    /// is green only when every solution voted.
    #[test]
    fn class_task_repairs_every_failed_solution() {
        let programs = blocks(
            "java",
            &["call:Uni", "call:abc", "call:Hallo Welt", "call:x"],
        );
        // The repair (4th solution answer) compiles: all 3 vote, green.
        let llm = MockLlm::new(api_model(
            vec!["rev", "SYNTAX", "rev"],
            programs.clone(),
            String::new(),
        ));
        let r = generate_with(&llm, java_req(no_input::tests::BANK_ACCOUNT), 3).unwrap();
        assert_eq!(r.stats.solutions_repaired, 1);
        assert_eq!(r.stats.solutions_compiled, 3);
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Green,
            "{:?}",
            r.confidence
        );
        // The repair fails as well: 2 of 3 voted, at most yellow.
        let llm = MockLlm::new(api_model(
            vec!["rev", "SYNTAX", "rev", "SYNTAX"],
            programs,
            String::new(),
        ));
        let r = generate_with(&llm, java_req(no_input::tests::BANK_ACCOUNT), 3).unwrap();
        assert_eq!(r.stats.solutions_repaired, 1);
        assert_eq!(r.stats.solutions_compiled, 2);
        assert!(!r.tests.is_empty());
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Yellow,
            "{:?}",
            r.confidence
        );
        assert!(r
            .confidence
            .reasons
            .iter()
            .any(|x| x.starts_with("1 von 3 Lösungen") && x.contains("höchstens Gelb")));
    }

    #[test]
    fn class_task_without_compiling_solution_or_programs_is_red() {
        // Every solution fails to compile, also after the repair.
        let llm = MockLlm::new(api_model(
            vec!["SYNTAX"],
            blocks("java", &["call:Uni"]),
            String::new(),
        ));
        let exec = MockExec::new();
        let token = CancellationToken::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &java_req(no_input::tests::BANK_ACCOUNT),
            settings(3),
            &token,
            |_| {},
        ))
        .unwrap();
        assert_eq!(r.confidence.level, ConfidenceLevel::Red);
        assert!(r.tests.is_empty() && r.reference_solution.is_none());
        assert!(
            r.confidence.reasons[1].contains("Keine der 3 Lösungen"),
            "{:?}",
            r.confidence
        );
        assert_eq!(r.stats.solutions_repaired, 3);
        let c = exec.get();
        assert_eq!(c.runs, 0);
        assert_eq!((c.opened, c.closed), (3, 3));

        // No usable test program, also not after asking once more.
        let llm = MockLlm::new(api_model(
            vec!["rev"],
            "Keine Programme.".into(),
            blocks("java", &["nocompile"]),
        ));
        let r = generate_with(&llm, java_req(no_input::tests::BANK_ACCOUNT), 3).unwrap();
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Red,
            "{:?}",
            r.confidence
        );
        assert!(r.tests.is_empty());
        assert_eq!(r.stats.programs_generated, 1);
    }

    #[test]
    fn class_task_in_a_language_without_test_programs_is_reported() {
        // Fallback only: every supported language has test programs.
        let mut req = java_req(no_input::tests::BANK_ACCOUNT);
        req.language = "java".into();
        let lang = languages::get("java").unwrap();
        assert!(runner::test_program::supported(lang));
        let r = api_task_result(&req, &settings(3), Instant::now());
        assert_eq!(r.unsupported, Some(Unsupported::ApiTask));
        assert_eq!(r.confidence.reasons, vec![API_TASK_REASON.to_string()]);
        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(v["unsupported"], "API_TASK");
    }

    /// Method task with a demo program: the text asks for the method
    /// `doppelt`, speaks of a program, but asks for no console input/output.
    const METHOD_DEMO: &str = "Schreiben Sie das Programm Doppelt. Dieses Programm enthält die \
        Methode public static int doppelt(int n), die eine Zahl als Eingabeparameter erhält und \
        das Doppelte zurückgibt. Der Aufruf doppelt(21) würde z.B. 42 zurückliefern, doppelt(5) \
        würde 10 zurückliefern.";

    #[test]
    fn method_demo_cap_keeps_red_and_yellow() {
        let note = method_demo_note(Some("reverseString"), false, true);
        assert!(note.starts_with("Die Aufgabe verlangt vor allem die Methode reverseString;"));
        assert!(!note.contains("Testfälle nehmen an"));
        let mut red = Confidence {
            level: ConfidenceLevel::Red,
            reasons: vec!["keine Mehrheit".into()],
        };
        cap_for_method_demo(&mut red, &note);
        assert_eq!(red.level, ConfidenceLevel::Red);
        assert_eq!(red.reasons, vec![note.clone(), "keine Mehrheit".into()]);
        let mut yellow = Confidence {
            level: ConfidenceLevel::Yellow,
            reasons: vec!["x".into()],
        };
        cap_for_method_demo(&mut yellow, &note);
        assert_eq!(yellow.level, ConfidenceLevel::Yellow);
        assert_eq!(yellow.reasons.len(), 2);
        let mut green = Confidence {
            level: ConfidenceLevel::Green,
            reasons: vec!["alles gut".into()],
        };
        cap_for_method_demo(&mut green, &note);
        assert_eq!(green.level, ConfidenceLevel::Yellow);
        assert_eq!(green.reasons[0], note);
        assert!(method_demo_note(None, true, false).contains("eine Methode;"));
    }

    #[test]
    fn green_with_examples_and_clear_majority() {
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42"), ("5", "10"), ("7", "14")], "lines"),
            vec!["double", "double", "plus1", "double", "double"],
            r#"{"inputs": ["0", "-3", "1000000", "21", "0"]}"#,
        ));
        let r = generate_with(&llm, req(None), 5).unwrap();
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Green,
            "{:?}",
            r.confidence
        );
        assert_eq!(r.stats.examples_found, 2);
        assert_eq!(r.stats.examples_discarded, 1);
        assert_eq!(r.stats.solutions_passed, 4);
        // 2 sheet examples + 3 new inputs ("21" and the 2nd "0" are duplicates).
        let names: Vec<&str> = r.tests.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "Beispiel 1 (Blatt)",
                "Beispiel 2 (Blatt)",
                "KI-Test 1",
                "KI-Test 2",
                "KI-Test 3"
            ]
        );
        assert_eq!(r.tests[0].input, "21\n");
        assert_eq!(r.tests[0].expected, "42\n");
        assert_eq!(r.tests[3].expected, "-6\n");
        assert_eq!(r.tests[4].expected, "2000000\n");
        assert!(r.tests.iter().all(|t| t.agreement == 1.0));
        assert!(r.reference_solution.unwrap().contains("double"));
        // A task with input: no variation check suggested.
        assert!(!r.variation_suggested);
        // Structure, the five solutions in one request, the inputs.
        assert_eq!(r.stats.llm_calls, 3);
        assert_eq!(r.stats.tokens_per_second, Some(20.0));
        // Solution prompts use temperature 0.7 and carry the examples.
        let calls = llm.calls();
        let sol = calls
            .iter()
            .find(|c| !is_structure(c) && !is_inputs(c))
            .unwrap();
        assert_eq!(sol.temperature, SOLUTION_TEMPERATURE);
        assert!(sol.messages[1].content.contains("Example 2"));
        assert!(calls
            .iter()
            .filter(|c| is_structure(c) || is_inputs(c))
            .all(|c| c.json_schema.is_some()));
    }

    #[test]
    fn repair_round_uses_compiler_message() {
        let llm = MockLlm::new({
            let s = structure_json(&[("21", "42")], "lines");
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(s.clone())
                } else if is_inputs(r) {
                    Ok(r#"{"inputs": ["3"]}"#.into())
                } else if is_repair(r) {
                    assert!(r.messages[3]
                        .content
                        .contains("SyntaxError: invalid syntax"));
                    Ok(program("double"))
                } else {
                    Ok(program("SYNTAX"))
                }
            }
        });
        let r = generate_with(&llm, req(None), 2).unwrap();
        assert_eq!(r.stats.solutions_repaired, 2);
        assert_eq!(r.stats.solutions_compiled, 2);
        assert_eq!(r.stats.solutions_passed, 2);
        assert_eq!(r.confidence.level, ConfidenceLevel::Green);
    }

    /// 1.2.0 (py-package): a program that compiles but stops on every
    /// example with an error no input avoids (`NameError`) is repaired with
    /// the error message; an ordinary crash or a wrong output is not.
    #[test]
    fn startup_error_on_every_example_is_repaired() {
        let llm = MockLlm::new({
            let s = structure_json(&[("21", "42")], "lines");
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(s.clone())
                } else if is_inputs(r) {
                    Ok(r#"{"inputs": ["3"]}"#.into())
                } else if is_repair(r) {
                    let c = &r.messages[3].content;
                    assert!(c.starts_with("The program compiles, but it stops"), "{c}");
                    assert!(c.contains("NameError: name 'Punkt' is not defined"), "{c}");
                    Ok(program("double"))
                } else {
                    Ok(program("nameerror"))
                }
            }
        });
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_eq!(r.stats.solutions_crashed, 3);
        assert_eq!(r.stats.solutions_repaired, 3);
        assert_eq!(r.stats.solutions_passed, 3);
        assert_eq!(r.confidence.level, ConfidenceLevel::Green);
        // Still broken after the one repair round: red, no second round.
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["nameerror"],
            r#"{"inputs": ["3"]}"#,
        ));
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_eq!(r.stats.solutions_repaired, 3);
        assert_eq!(r.stats.solutions_crashed, 6);
        assert_eq!(r.stats.llm_calls, 6);
        assert_eq!(r.confidence.level, ConfidenceLevel::Red);
        // A clear majority passed: no repair (as for compile errors).
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double", "nameerror", "double"],
            r#"{"inputs": ["3"]}"#,
        ));
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_eq!(r.stats.solutions_repaired, 0);
        assert_eq!(r.stats.solutions_crashed, 1);
    }

    #[test]
    fn startup_errors_are_recognised() {
        let err = |stderr: &str, code: i64| StepOutput {
            stderr: stderr.into(),
            ..step("", code)
        };
        let py = "Traceback (most recent call last):\n  File \"main.py\", line 1\n\
                  ModuleNotFoundError: No module named 'geometrie.punk'\n";
        assert!(startup_error("python", &err(py, 1))
            .unwrap()
            .ends_with("No module named 'geometrie.punk'"));
        assert!(startup_error("python", &err("NameError: name 'x' is not defined", 1)).is_some());
        assert!(startup_error("python", &err("ImportError: cannot import name 'A'", 1)).is_some());
        // Errors that can depend on the input, a valid run, a time-out.
        assert!(startup_error("python", &err("ValueError: invalid literal", 1)).is_none());
        assert!(startup_error("python", &err("EOFError: EOF when reading a line", 1)).is_none());
        assert!(startup_error("python", &err("NameError: x", 0)).is_none());
        let mut slow = err("NameError: x", 1);
        slow.timed_out = true;
        assert!(startup_error("python", &slow).is_none());
        // A line that only mentions the error inside other text.
        assert!(startup_error("python", &err("print: NameError: x", 1)).is_none());
        let java = "Exception in thread \"main\" java.lang.NoClassDefFoundError: bank/Konto\n";
        assert!(startup_error("java", &err(java, 1)).is_some());
        assert!(startup_error(
            "java",
            &err("Error: Could not find or load main class Main", 1)
        )
        .is_some());
        let npe = "Exception in thread \"main\" java.lang.NullPointerException\n";
        assert!(startup_error("java", &err(npe, 1)).is_none());
        assert!(startup_error("java", &err(java, 0)).is_none());
    }

    #[test]
    fn only_one_repair_round() {
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["SYNTAX"],
            r#"{"inputs": ["3"]}"#,
        ));
        let r = generate_with(&llm, req(None), 3).unwrap();
        // 1 structure + 1 request for the 3 solutions + 3 repairs + the input
        // step, which runs alongside the solutions.
        assert_eq!(r.stats.llm_calls, 6);
        assert_eq!(r.stats.solutions_compiled, 0);
        assert_eq!(r.confidence.level, ConfidenceLevel::Red);
        assert!(r.confidence.reasons[0].contains("kompilieren"));
        assert!(r.tests.is_empty());
        assert!(r.reference_solution.is_none());
    }

    #[test]
    fn red_when_no_solution_passes_the_examples() {
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["triple", "plus1", "crash"],
            r#"{"inputs": ["3"]}"#,
        ));
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_eq!(r.confidence.level, ConfidenceLevel::Red);
        assert!(r.tests.is_empty());
        assert_eq!(r.stats.solutions_compiled, 3);
        assert_eq!(r.stats.solutions_passed, 0);
        // Wrong outputs and a crash without a startup error: no repair.
        assert_eq!(r.stats.solutions_repaired, 0);
        assert_eq!(r.stats.solutions_crashed, 0);
    }

    #[test]
    fn yellow_without_examples_and_close_majority() {
        let llm = MockLlm::new(scripted(
            // The model invents an example that is not in the text.
            structure_json(&[("8", "16")], "lines"),
            vec!["double", "triple", "double"],
            r#"{"inputs": ["1", "2"]}"#,
        ));
        let mut r0 = req(None);
        r0.task_text = "Lies n und gib das Doppelte aus.".into();
        let r = generate_with(&llm, r0, 3).unwrap();
        assert_eq!(r.stats.examples_found, 0);
        assert_eq!(r.stats.examples_discarded, 1);
        assert_eq!(r.confidence.level, ConfidenceLevel::Yellow);
        assert_eq!(r.tests.len(), 2);
        assert_eq!(r.tests[0].expected, "2\n");
        assert!((r.tests[0].agreement - 2.0 / 3.0).abs() < 1e-9);
        assert!(r.confidence.reasons.iter().any(|x| x.contains("67 %")));
    }

    #[test]
    fn ties_are_dropped_and_all_dropped_is_red() {
        let llm = MockLlm::new(scripted(
            structure_json(&[], "lines"),
            vec!["double", "triple"],
            r#"{"inputs": ["1", "0"]}"#,
        ));
        let mut r0 = req(None);
        r0.task_text = "Irgendeine Aufgabe.".into();
        let r = generate_with(&llm, r0, 2).unwrap();
        // "0" -> both print 0 (agree); "1" -> 2 vs 3 (tie, dropped).
        assert_eq!(r.stats.tests_dropped, 1);
        assert_eq!(r.confidence.level, ConfidenceLevel::Yellow);
        let llm = MockLlm::new(scripted(
            structure_json(&[], "lines"),
            vec!["double", "triple"],
            r#"{"inputs": ["1", "2"]}"#,
        ));
        let mut r0 = req(None);
        r0.task_text = "Irgendeine Aufgabe.".into();
        let r = generate_with(&llm, r0, 2).unwrap();
        assert_eq!(r.confidence.level, ConfidenceLevel::Red);
        assert!(r.tests.is_empty());
    }

    #[test]
    fn unparsable_structure_is_retried_then_ignored() {
        let llm = MockLlm::new({
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok("das ist kein JSON".into())
                } else if is_inputs(r) {
                    Ok("auch kein JSON".into())
                } else {
                    Ok(program("double"))
                }
            }
        });
        let r = generate_with(&llm, req(None), 2).unwrap();
        let calls = llm.calls();
        assert_eq!(calls.iter().filter(|c| is_structure(c)).count(), 2);
        assert_eq!(calls.iter().filter(|c| is_inputs(c)).count(), 2);
        assert_eq!(
            calls
                .iter()
                .filter(|c| is_structure(c))
                .nth(1)
                .unwrap()
                .temperature,
            RETRY_TEMPERATURE
        );
        // No examples, no inputs: no tests -> red.
        assert_eq!(r.stats.examples_found, 0);
        assert_eq!(r.confidence.level, ConfidenceLevel::Red);
        assert_eq!(r.suggested_compare_mode, None);
    }

    #[test]
    fn user_mode_wins_over_suggestion() {
        let structure = structure_json(&[], "float");
        let make = || {
            MockLlm::new(scripted(
                structure.clone(),
                vec!["float4", "float6", "float4"],
                r#"{"inputs": ["1"]}"#,
            ))
        };
        let mut r0 = req(None);
        r0.task_text = "Gib n/3 aus.".into();
        // Suggested float mode: 0.3333 and 0.333333 agree within 1e-6? No:
        // the difference is 3.3e-5 > 1e-6 -> majority 2/3.
        let r = generate_with(&make(), r0.clone(), 3).unwrap();
        assert_eq!(
            r.suggested_compare_mode,
            Some(CompareMode::Float {
                abs_tol: 1e-6,
                rel_tol: 1e-6
            })
        );
        assert_eq!(r.compare_mode, r.suggested_compare_mode.unwrap());
        assert!((r.tests[0].agreement - 2.0 / 3.0).abs() < 1e-9);
        // The user's tolerant mode: all three agree.
        r0.compare_mode = Some(CompareMode::Float {
            abs_tol: 1e-3,
            rel_tol: 0.0,
        });
        let r = generate_with(&make(), r0, 3).unwrap();
        assert_eq!(
            r.compare_mode,
            CompareMode::Float {
                abs_tol: 1e-3,
                rel_tol: 0.0
            }
        );
        assert_eq!(r.tests[0].agreement, 1.0);
        assert!(r.suggested_compare_mode.is_some());
    }

    #[test]
    fn missing_code_block_counts_as_failure() {
        let llm = MockLlm::new({
            let s = structure_json(&[("21", "42")], "lines");
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(s.clone())
                } else if is_repair(r) {
                    assert!(r.messages[3].content.contains("No code block"));
                    Ok("Leider weiß ich es nicht.".into())
                } else {
                    Ok("Ich kann das nicht lösen.".into())
                }
            }
        });
        let r = generate_with(&llm, req(None), 1).unwrap();
        assert_eq!(r.confidence.level, ConfidenceLevel::Red);
    }

    #[test]
    fn java_without_main_class_gets_repaired() {
        let llm = MockLlm::new({
            let s = structure_json(&[("21", "42")], "lines");
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(s.clone())
                } else if is_inputs(r) {
                    Ok(r#"{"inputs": []}"#.into())
                } else if is_repair(r) {
                    assert!(r.messages[3]
                        .content
                        .contains("public static void main(String[] args)"));
                    // Any class name is fine once it has a main method.
                    Ok("```java\npublic class Solution { /* double */ \
                        public static void main(String[] a) {} }\n```"
                        .into())
                } else {
                    Ok("```java\npublic class Solution { /* double */ }\n```".into())
                }
            }
        });
        let mut r0 = req(None);
        r0.language = "java".into();
        let r = generate_with(&llm, r0, 1).unwrap();
        assert_eq!(r.stats.solutions_repaired, 1);
        assert_eq!(r.stats.solutions_passed, 1);
        // Only the sheet example, one solution: yellow.
        assert_eq!(r.tests.len(), 1);
        assert_eq!(r.confidence.level, ConfidenceLevel::Yellow);
    }

    #[test]
    fn cancellation_stops_the_flow() {
        let token = CancellationToken::new();
        let llm = MockLlm::new({
            let token = token.clone();
            let s = structure_json(&[("21", "42")], "lines");
            move |r: &ChatRequest, n| {
                if n == 1 {
                    token.cancel();
                }
                if is_structure(r) {
                    Ok(s.clone())
                } else {
                    Ok(program("double"))
                }
            }
        });
        let exec = MockExec::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(5),
            &token,
            |_| {},
        ));
        assert!(matches!(r, Err(AiError::Cancelled)));
        // The structure and the one request for all five solutions.
        assert_eq!(llm.batches(), vec![1, 5]);
        assert_eq!(exec.get().opened, 0);
    }

    #[test]
    fn llm_errors_abort() {
        let llm = MockLlm::new(|_: &ChatRequest, _| Err(AiError::Http("weg".into())));
        let e = generate_with(&llm, req(None), 2).unwrap_err();
        assert!(e.to_string().contains("weg"));
    }

    #[test]
    fn progress_reports_phases() {
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double"],
            r#"{"inputs": ["1"]}"#,
        ));
        let exec = MockExec::new();
        let token = CancellationToken::new();
        let mut phases = Vec::new();
        let mut etas = Vec::new();
        block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(2),
            &token,
            |p| {
                phases.push((p.phase, p.current, p.total));
                etas.push((p.phase, p.eta_seconds, p.eta_low_seconds, p.eta_text));
            },
        ))
        .unwrap();
        assert_eq!(phases[0].0, Phase::Structure);
        // "Lösung i/N": 0 of 2 at the start, then each finished one.
        assert!(phases.contains(&(Phase::Solutions, Some(0), Some(2))));
        assert!(phases.contains(&(Phase::Solutions, Some(1), Some(2))));
        assert!(phases.contains(&(Phase::Solutions, Some(2), Some(2))));
        assert!(
            phases.contains(&(Phase::Majority, Some(2), Some(2))),
            "{phases:?}"
        );
        // Every step has a remaining time (from the conservative defaults:
        // the mock answers too fast to measure), a range low ≤ high.
        for (phase, eta, low, text) in &etas {
            let (Some(high), Some(low), Some(text)) = (eta, low, text) else {
                panic!("{phase:?} without estimate");
            };
            assert!(low <= high && *low >= 1, "{phase:?} {low} {high}");
            assert!(text.starts_with("ca. "), "{text}");
        }
        // The estimate shrinks from the start to the majority vote.
        assert!(etas[0].1 > etas.last().unwrap().1);
    }

    #[test]
    fn alternatives_list_the_minority_outputs() {
        let mode = CompareMode::default();
        let (a, b, c, crash) = (step("1\n", 0), step("2\n", 0), step("3\n", 0), step("", 1));
        let long = step(&"x".repeat(MAX_ALTERNATIVE_CHARS + 5), 0);
        let outs = [
            Some(&a),
            Some(&a),
            Some(&b),
            Some(&c),
            Some(&b),
            Some(&crash),
            None,
        ];
        let alt = alternatives(&mode, &outs, &[0, 1]);
        assert_eq!(
            alt,
            vec![
                Alternative {
                    output: "2\n".into(),
                    truncated: false,
                    count: 2
                },
                Alternative {
                    output: "3\n".into(),
                    truncated: false,
                    count: 1
                },
            ]
        );
        // Unanimous: nothing to show.
        assert!(alternatives(&mode, &[Some(&a), Some(&a)], &[0, 1]).is_empty());
        let alt = alternatives(&mode, &[Some(&a), Some(&long)], &[0]);
        assert!(alt[0].truncated);
        assert_eq!(alt[0].output.chars().count(), MAX_ALTERNATIVE_CHARS);
        let many: Vec<StepOutput> = (0..6).map(|i| step(&format!("{i}\n"), 0)).collect();
        let refs: Vec<Option<&StepOutput>> = many.iter().map(Some).collect();
        assert_eq!(alternatives(&mode, &refs, &[0]).len(), MAX_ALTERNATIVES);
    }

    fn plan(step: Step) -> Plan {
        Plan {
            step,
            step_started: Instant::now(),
            chars_per_token: 3.0,
            structure_chars: 2910.0,
            solution_chars: 2910.0,
            inputs_chars: 2910.0,
            shared_chars: 1410.0,
            solutions: 3,
            parallel_inputs: true,
            no_input: false,
            solution_scale: 1.0,
            solution_tokens: Vec::new(),
            compiled: true,
            prior: eta::default_speeds(),
            inputs_tokens: INPUTS_EXPECTED_TOKENS,
            majority_seconds: MAJORITY_SECONDS,
        }
    }

    #[test]
    fn remaining_work_of_test_programs() {
        let mut p = plan(Step::Round);
        let before = p.work(Step::Round);
        p.inputs_tokens = TEST_PROGRAMS_EXPECTED_TOKENS;
        p.majority_seconds = MATRIX_SECONDS;
        let after = p.work(Step::Round);
        assert!(
            (after.gen_tokens
                - before.gen_tokens
                - (TEST_PROGRAMS_EXPECTED_TOKENS - INPUTS_EXPECTED_TOKENS))
                .abs()
                < 1e-9
        );
        assert_eq!(p.work(Step::Majority).sandbox_seconds, MATRIX_SECONDS.0);
    }

    #[test]
    fn remaining_work_per_step() {
        // 2910 characters: 970 + 30 prompt tokens per request.
        let p = plan(Step::Structure);
        let w = p.work(Step::Structure);
        assert_eq!((w.prompt_tokens, w.gen_tokens), (1000.0, 250.0));
        // The round: one request for three solutions (prompt once, without
        // the shared prefix from the cache: 1500 characters, 500 + 30
        // tokens) and the inputs together (whole prompt: no cache in a
        // second slot), plus the sandbox check.
        let r = p.work(Step::Round);
        assert_eq!(r.prompt_tokens, 530.0 + 1000.0);
        assert_eq!(r.gen_tokens, 3.0 * 350.0 + 250.0);
        assert_eq!(r.sandbox_seconds, 10.0);
        // Without inputs alongside, and with real answer lengths.
        let mut p = plan(Step::Round);
        p.parallel_inputs = false;
        p.solution_tokens = vec![200.0, 400.0];
        assert_eq!(p.work(Step::Round).gen_tokens, 900.0);
        // Without input the answers are longer (labels and named values).
        let mut p = plan(Step::Round);
        p.parallel_inputs = false;
        p.no_input = true;
        assert_eq!(p.work(Step::Round).gen_tokens, 3.0 * 500.0);
        p.solution_tokens = vec![219.0];
        assert_eq!(p.work(Step::Round).gen_tokens, 3.0 * 219.0);
        assert_eq!(p.later(Step::Round).sandbox_seconds, 10.0);
        assert_eq!(p.later(Step::Majority), eta::Work::default());
        // Structure: the round and the majority vote are still to come.
        let p = plan(Step::Structure);
        let later = p.later(Step::Structure);
        assert_eq!(later.gen_tokens, 1300.0);
        assert_eq!(later.sandbox_seconds, 20.0);
        // 7B defaults (6 / 1.5 tokens/s): 1000/6 + 250/1.5 ≈ 333 s for the
        // structure, then 1530/6 + 1300/1.5 + 20 ≈ 1142 s.
        let e = eta::eta_range(p.work(Step::Structure), 0.0, later, p.prior).unwrap();
        assert!(e.low > 1400 && e.low < 1550, "{e:?}");
        assert!(e.high as f64 >= e.low as f64 * 1.29);
        // Repairs carry the longer conversation; the shared prefix comes
        // from the cache: 2 × ((2910 + 2000 − 1410) / 3 + 30) tokens.
        let p = plan(Step::Repairs(2));
        let w = p.work(Step::Repairs(2));
        assert!(
            (w.prompt_tokens - 2.0 * (3500.0 / 3.0 + 30.0)).abs() < 1e-9,
            "{w:?}"
        );
        // Inputs after the solutions: their slot has the prefix.
        assert_eq!(p.work(Step::Inputs).prompt_tokens, 530.0);
    }

    #[test]
    fn remaining_time_counts_only_uncached_prompt_tokens() {
        let mut p = plan(Step::Round);
        p.parallel_inputs = false;
        let cached = p.work(Step::Round).prompt_tokens;
        p.shared_chars = 0.0;
        let uncached = p.work(Step::Round).prompt_tokens;
        // 1410 cached characters: 470 tokens less to process.
        assert!((uncached - cached - 470.0).abs() < 1e-9);
        // The structure step pays for the whole prompt (nothing cached yet).
        let mut q = plan(Step::Structure);
        let before = q.work(Step::Structure).prompt_tokens;
        q.shared_chars = 0.0;
        assert_eq!(q.work(Step::Structure).prompt_tokens, before);
        // A prefix longer than the prompt never makes it negative.
        p.shared_chars = 10_000.0;
        assert_eq!(p.work(Step::Round).prompt_tokens, TEMPLATE_TOKENS);
        // The real prefix: system prompt and task text are shared.
        let task = "Lies n ein.";
        let shared = prompts::shared_prefix_chars(task);
        assert!(shared > task.len() + prompts::COMMON_SYSTEM.len());
        for m in [
            prompts::structure_messages(task),
            prompts::inputs_messages(task, &prompts::InputsContext::default()),
        ] {
            assert!(chars(&m) > shared as f64);
        }
    }

    #[test]
    fn gate_waits_for_release() {
        block_on(async {
            let held = AiGate::try_acquire().expect("gate free");
            assert!(AiGate::try_acquire().is_none());
            assert!(AiGate::acquire_within(Duration::from_millis(50))
                .await
                .is_none());
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(150)).await;
                drop(held);
            });
            assert!(AiGate::acquire_within(Duration::from_secs(3))
                .await
                .is_some());
        });
    }

    #[test]
    fn repairs_only_without_clear_majority() {
        assert!(!repairs_needed(3, 2));
        assert!(!repairs_needed(5, 3));
        assert!(repairs_needed(5, 2));
        assert!(repairs_needed(3, 1));
        assert!(repairs_needed(2, 1));
        assert!(repairs_needed(1, 1));
        assert!(repairs_needed(3, 0));
    }

    // --- Output templates ------------------------------------------------------

    const SECS_OUTPUT: &str =
        "54630 seconds have passed since midnight.\n31770 seconds are left until midnight.\n";
    const TEMPLATE_TEXT: &str =
        "12345678 seconds have passed since midnight.\n12345678 seconds are left until midnight.";
    const TEMPLATE_TASK: &str = "Es ist 15:10:30. Gib aus, wie viele Sekunden seit Mitternacht \
        vergangen sind und bis Mitternacht fehlen. Ausgabe (12345678 ist nur ein \
        Platzhalter):\n\n    12345678 seconds have passed since midnight.\n    12345678 seconds \
        are left until midnight.\n";

    fn template_structure() -> String {
        serde_json::json!({
            "inputFormat": "keine Eingabe",
            "outputFormat": "zwei Zeilen",
            // The model also puts the template into the examples.
            "examples": [{"input": "", "output": TEMPLATE_TEXT}],
            "outputTemplates": [{"text": TEMPLATE_TEXT, "placeholders": ["12345678"]}],
            "compareMode": "lines"
        })
        .to_string()
    }

    fn template_req() -> GenerateRequest {
        GenerateRequest {
            task_text: TEMPLATE_TASK.into(),
            language: "python".into(),
            compare_mode: None,
        }
    }

    // --- QAS scenario (task 2.2): template split into three one-line ones -----

    const QAS_OUTPUT: &str = "54630 seconds have passed since midnight.\n31770 seconds are left \
        until midnight.\nSince I started with the task 441 seconds have passed.\n";
    const QAS_FLOAT_OUTPUT: &str = "54630.0 seconds have passed since midnight.\n31770.0 seconds \
        are left until midnight.\nSince I started with the task 441.0 seconds have passed.\n";
    /// Wrong third line of regression case A (7B model): 15:10:30 minus
    /// 12:30:00 instead of 15:17:51 minus 15:10:30.
    const QAS_WRONG_OUTPUT: &str = "54630 seconds have passed since midnight.\n31770 seconds \
        are left until midnight.\nSince I started with the task 9630 seconds have passed.\n";
    const QAS_LINES: [&str; 3] = [
        "12345678 seconds have passed since midnight.",
        "12345678 seconds are left until midnight.",
        "Since I started with the task 12345678 seconds have passed.",
    ];
    const QAS_TASK: &str = "Aufgabe 2.2\nDie Uhrzeit ist 15:10:30, mit der Aufgabe begonnen um \
        15:03:09. Speichern Sie die Werte in Variablen hour, minute, second.\nGeben Sie aus \
        (12345678 ist nur ein Platzhalter):\n\n12345678 seconds have passed since midnight.\n\
        12345678 seconds are left until midnight.\nSince I started with the task 12345678 \
        seconds have passed.\n";

    fn qas_structure() -> String {
        serde_json::json!({
            "inputFormat": "no input",
            "readsInput": false,
            "outputFormat": "three lines",
            "examples": [{"input": "", "output": QAS_LINES.join("\n")}],
            "outputTemplates": QAS_LINES
                .iter()
                .map(|l| serde_json::json!({"text": l, "placeholders": ["12345678"]}))
                .collect::<Vec<_>>(),
            "compareMode": "lines"
        })
        .to_string()
    }

    fn qas_req() -> GenerateRequest {
        GenerateRequest {
            task_text: QAS_TASK.into(),
            language: "java".into(),
            compare_mode: None,
        }
    }

    fn java_program(word: &str) -> String {
        format!(
            "```java\npublic class Main {{ /* {word} */ \
             public static void main(String[] a) {{}} }}\n```"
        )
    }

    #[test]
    fn qas_split_template_yields_real_values() {
        let llm = MockLlm::new({
            let s = qas_structure();
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(s.clone())
                } else if is_inputs(r) {
                    Ok(r#"{"inputs": []}"#.into())
                } else {
                    Ok(java_program("qas"))
                }
            }
        });
        let r = generate_with(&llm, qas_req(), 3).unwrap();
        assert_ne!(
            r.confidence.level,
            ConfidenceLevel::Red,
            "{:?}",
            r.confidence
        );
        assert_eq!(r.stats.solutions_passed, 3);
        assert_eq!(r.stats.examples_found, 0);
        assert_eq!(r.stats.examples_discarded, 1);
        // The three lines are one template again.
        assert_eq!(r.output_templates.len(), 1, "{:?}", r.output_templates);
        assert_eq!(r.output_templates[0].text, QAS_LINES.join("\n"));
        assert_eq!(r.tests.len(), 1);
        assert_eq!(r.tests[0].name, EMPTY_INPUT_TEST);
        assert_eq!(r.tests[0].expected, QAS_OUTPUT);
        assert!(r.reference_solution.is_some());
    }

    #[test]
    fn qas_decimal_output_fails_integer_placeholder() {
        let llm = MockLlm::new({
            let s = qas_structure();
            let n = Mutex::new(0usize);
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(s.clone())
                } else if is_inputs(r) {
                    Ok(r#"{"inputs": []}"#.into())
                } else {
                    let mut c = n.lock().unwrap();
                    *c += 1;
                    Ok(java_program(if *c == 2 { "qasfloat" } else { "qas" }))
                }
            }
        });
        let r = generate_with(&llm, qas_req(), 3).unwrap();
        assert_eq!(r.tests[0].expected, QAS_OUTPUT);
        assert!((r.tests[0].agreement - 2.0 / 3.0).abs() < 1e-9);
        assert!(!r.reference_solution.unwrap().contains("qasfloat"));
        // The output missing the template is still shown as an alternative.
        assert_eq!(r.tests[0].alternatives.len(), 1);
        assert_eq!(r.tests[0].alternatives[0].output, QAS_FLOAT_OUTPUT);
        let msg = template::check_output(&r.output_templates, QAS_FLOAT_OUTPUT).unwrap();
        assert!(msg.contains("Ganzzahl ohne Nachkommastellen"), "{msg}");
    }

    #[test]
    fn placeholder_template_is_no_sheet_example() {
        let llm = MockLlm::new(scripted(
            template_structure(),
            vec!["secs", "secs", "secs"],
            r#"{"inputs": []}"#,
        ));
        let r = generate_with(&llm, template_req(), 3).unwrap();
        assert_eq!(r.stats.templates_found, 1);
        assert_eq!(r.stats.examples_found, 0);
        assert_eq!(r.stats.examples_discarded, 1);
        // The solutions survive (with the template as example they would fail).
        assert_eq!(r.stats.solutions_passed, 3);
        assert_eq!(r.output_templates.len(), 1);
        assert_eq!(r.output_templates[0].placeholders, vec!["12345678"]);
        // The empty input is forced; its expectation comes from the majority.
        assert_eq!(r.tests.len(), 1);
        assert_eq!(r.tests[0].name, EMPTY_INPUT_TEST);
        assert_eq!(r.tests[0].input, "");
        assert_eq!(r.tests[0].expected, SECS_OUTPUT);
        assert_eq!(r.tests[0].source, TestSource::Generated);
        assert!(r.tests.iter().all(|t| t.source != TestSource::Sheet));
        assert!(r.confidence.reasons.iter().any(|x| x == TEMPLATE_REASON));
        // No examples from the sheet: the level stays yellow as before.
        assert_eq!(r.confidence.level, ConfidenceLevel::Yellow);
        // The solution prompt carries the template, not as an example.
        let calls = llm.calls();
        let sol = calls
            .iter()
            .find(|c| !is_structure(c) && !is_inputs(c))
            .unwrap();
        assert!(sol.messages[1].content.contains("Output format template"));
        assert!(!sol.messages[1].content.contains("Example 1"));
    }

    #[test]
    fn solution_with_wrong_format_is_excluded() {
        let llm = MockLlm::new(scripted(
            template_structure(),
            vec!["secs", "badfmt", "secs"],
            r#"{"inputs": ["", "1"]}"#,
        ));
        let r = generate_with(&llm, template_req(), 3).unwrap();
        // The forced empty input never disqualifies a solution, but the
        // wrong format does not count in the majority vote.
        assert_eq!(r.stats.solutions_passed, 3);
        assert!(!r.reference_solution.unwrap().contains("badfmt"));
        assert!((r.tests[0].agreement - 2.0 / 3.0).abs() < 1e-9);
        // "keine Eingabe": the model is not asked for inputs, only the
        // forced empty test remains.
        let names: Vec<&str> = r.tests.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, vec![EMPTY_INPUT_TEST]);
        assert!(r.tests.iter().all(|t| t.expected == SECS_OUTPUT));
        assert!(r.stats.no_input);
        assert!(!llm.calls().iter().any(is_inputs));
    }

    const INPUT_TEMPLATE_TASK: &str =
        "Lies eine Zahl n und gib das Doppelte aus.\nAusgabe: Ergebnis: 0 (0 ist ein Platzhalter)\n\
         Beispiel: Eingabe 21, Ausgabe Ergebnis: 42\n";

    fn input_template_structure(reads_input: Option<bool>) -> String {
        let mut v = serde_json::json!({
            "inputFormat": "eine Zahl n",
            "outputFormat": "Ergebnis: 2n",
            "examples": [{"input": "21", "output": "Ergebnis: 42"}],
            "outputTemplates": [{"text": "Ergebnis: 0", "placeholders": ["0"]}],
            "compareMode": "lines"
        });
        if let Some(r) = reads_input {
            v["readsInput"] = serde_json::json!(r);
        }
        v.to_string()
    }

    #[test]
    fn task_with_input_and_template_forces_no_empty_test() {
        for reads in [Some(true), None] {
            let llm = MockLlm::new(scripted(
                input_template_structure(reads),
                vec!["ergebnis"],
                r#"{"inputs": ["3"]}"#,
            ));
            let mut r0 = req(None);
            r0.task_text = INPUT_TEMPLATE_TASK.into();
            let r = generate_with(&llm, r0, 3).unwrap();
            assert_eq!(r.stats.templates_found, 1);
            assert_eq!(r.stats.solutions_passed, 3, "{reads:?}");
            assert!(r.tests.iter().all(|t| t.name != EMPTY_INPUT_TEST));
            assert_eq!(r.tests.len(), 2);
            assert_eq!(r.confidence.level, ConfidenceLevel::Green);
        }
    }

    #[test]
    fn failing_forced_empty_input_is_only_dropped() {
        // The model wrongly says "reads no input": the empty test is forced,
        // every solution crashes on it – they still pass, the test is dropped.
        let llm = MockLlm::new(scripted(
            input_template_structure(Some(false)),
            vec!["ergebnis"],
            r#"{"inputs": ["3"]}"#,
        ));
        let mut r0 = req(None);
        r0.task_text = INPUT_TEMPLATE_TASK.into();
        let r = generate_with(&llm, r0, 3).unwrap();
        assert_eq!(r.stats.solutions_passed, 3);
        assert!(r.tests.iter().all(|t| t.name != EMPTY_INPUT_TEST));
        assert_eq!(r.stats.tests_dropped, 0);
        assert_eq!(r.confidence.level, ConfidenceLevel::Green);
        // The verified example has an input, so the task reads input: the
        // inputs are requested as usual (once).
        assert_eq!(llm.calls().iter().filter(|c| is_inputs(c)).count(), 1);
        assert!(!r.stats.no_input);
    }

    #[test]
    fn input_need_rules() {
        assert_eq!(
            input_need(&Structure::default(), &[]),
            InputNeed::Unknown,
            "a failed structure step must not skip the inputs"
        );
        let ex = Example {
            input: "5".into(),
            output: "25".into(),
        };
        let st = |f: &str, r: Option<bool>| Structure {
            input_format: f.into(),
            reads_input: r,
            ..Structure::default()
        };
        assert_eq!(input_need(&st("", Some(false)), &[ex]), InputNeed::Reads);
        assert_eq!(
            input_need(&st("keine Eingabe", None), &[]),
            InputNeed::NoInput
        );
        assert_eq!(input_need(&st("eine Zahl", None), &[]), InputNeed::Reads);
        assert_eq!(input_need(&st("", Some(false)), &[]), InputNeed::NoInput);
    }

    /// Sheet of the regression case "Aufgabe 2.2 Time": c), d), e) each with
    /// one format line on its own line, then the three-line block.
    const TIME_TASK: &str = "Aufgabe 2.2 Time\n\
        Schreiben Sie eine Klasse Time. Die aktuelle Uhrzeit ist 15:17:51, begonnen haben Sie um 15:10:30.\n\
        a) Speichern Sie Stunde, Minute und Sekunde in Variablen.\n\
        b) Berechnen Sie die Sekunden seit Mitternacht.\n\
        c) Geben Sie die Sekunden seit Mitternacht in folgendem Format aus:\n\
        12345678 seconds have passed since midnight.\n\
        d) Berechnen Sie die Sekunden bis Mitternacht und geben Sie sie so aus:\n\
        12345678 seconds are left until midnight.\n\
        e) Berechnen Sie, wie viele Sekunden seit Beginn der Aufgabe vergangen sind:\n\
        Since I started with the task 12345678 seconds have passed.\n\
        Die Ausgabe sollte folgendermaßen aussehen (12345678 ist ein Platzhalter):\n\
        12345678 seconds have passed since midnight.\n\
        12345678 seconds are left until midnight.\n\
        Since I started with the task 12345678 seconds have passed.\n";

    fn time_req() -> GenerateRequest {
        GenerateRequest {
            task_text: TIME_TASK.into(),
            language: "java".into(),
            compare_mode: None,
        }
    }

    /// The model of the regression case: three one-line templates,
    /// `readsInput: false`, and (if asked) three inputs.
    fn time_llm(
        structure: String,
        program: &'static str,
    ) -> MockLlm<impl Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync> {
        MockLlm::new(move |r: &ChatRequest, _| {
            if is_structure(r) {
                Ok(structure.clone())
            } else if is_inputs(r) {
                Ok(r#"{"inputs": ["", "1", "15 10 30"]}"#.into())
            } else {
                Ok(java_program(program))
            }
        })
    }

    #[test]
    fn time_task_with_repeated_template_lines_is_not_red() {
        let llm = time_llm(qas_structure(), "qas");
        let r = generate_with(&llm, time_req(), 3).unwrap();
        assert_ne!(
            r.confidence.level,
            ConfidenceLevel::Red,
            "{:?}",
            r.confidence
        );
        assert_eq!(r.output_templates.len(), 1, "{:?}", r.output_templates);
        assert_eq!(r.output_templates[0].text, QAS_LINES.join("\n"));
        assert_eq!(r.stats.templates_found, 1);
        assert_eq!(r.stats.templates_merged, 2);
        assert_eq!(r.stats.solutions_passed, 3);
        assert_eq!(r.tests.len(), 1, "{:?}", r.tests);
        assert_eq!(r.tests[0].name, EMPTY_INPUT_TEST);
        assert_eq!(r.tests[0].input, "");
        assert_eq!(r.tests[0].expected, QAS_OUTPUT);
        // No inputs from the model for a task without input.
        assert!(!llm.calls().iter().any(is_inputs));
        assert_eq!(r.stats.inputs_generated, 0);
        assert!(r.stats.no_input);
    }

    #[test]
    fn time_task_with_shortened_model_line_is_not_red() {
        // The model copies one line only in part; the detected block wins.
        let structure = serde_json::json!({
            "inputFormat": "no input",
            "readsInput": false,
            "outputFormat": "three lines",
            "examples": [],
            "outputTemplates": [
                {"text": QAS_LINES[0], "placeholders": ["12345678"]},
                {"text": "12345678 seconds are left", "placeholders": ["12345678"]},
                {"text": QAS_LINES[2], "placeholders": ["12345678"]}
            ],
            "compareMode": "lines"
        })
        .to_string();
        let llm = time_llm(structure, "qas");
        let r = generate_with(&llm, time_req(), 3).unwrap();
        assert_ne!(
            r.confidence.level,
            ConfidenceLevel::Red,
            "{:?}",
            r.confidence
        );
        assert_eq!(r.output_templates.len(), 1, "{:?}", r.output_templates);
        assert_eq!(r.output_templates[0].text, QAS_LINES.join("\n"));
        assert_eq!(r.tests.len(), 1);
        assert_eq!(r.tests[0].expected, QAS_OUTPUT);
    }

    #[test]
    fn template_fallback_when_no_output_fits() {
        // The two-line template does not fit the three-line output of all
        // solutions, which agree: the template is dropped, yellow.
        let llm = MockLlm::new(scripted(
            template_structure(),
            vec!["qas"],
            r#"{"inputs": []}"#,
        ));
        let r = generate_with(&llm, template_req(), 3).unwrap();
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Yellow,
            "{:?}",
            r.confidence
        );
        assert!(r
            .confidence
            .reasons
            .iter()
            .any(|x| x == TEMPLATE_FALLBACK_REASON));
        assert!(!r.confidence.reasons.iter().any(|x| x == TEMPLATE_REASON));
        assert!(r.output_templates.is_empty());
        assert_eq!(r.tests.len(), 1);
        assert_eq!(r.tests[0].expected, QAS_OUTPUT);
        // Disagreeing solutions that all miss the template: red, and the
        // reason names the template.
        let llm = MockLlm::new(scripted(
            template_structure(),
            vec!["qas", "qasfloat", "badfmt"],
            r#"{"inputs": []}"#,
        ));
        let r = generate_with(&llm, template_req(), 3).unwrap();
        assert_eq!(r.confidence.level, ConfidenceLevel::Red);
        assert_eq!(
            r.confidence.reasons[0], TEMPLATE_MISMATCH_REASON,
            "{:?}",
            r.confidence
        );
    }

    /// Regression 1.2.0-e2 (`java-warenkorb-mehrdatei`): the template of the
    /// third output line („Zu zahlen: <Betrag nach dem Gutschein>“) was
    /// discarded (placeholder with spaces), the other two stayed – every
    /// correct solution then failed the sheet's example. A verified example
    /// that does not fit the templates drops them all.
    #[test]
    fn templates_contradicting_an_example_are_dropped() {
        let t = |text: &str, p: &str| OutputTemplate {
            text: text.into(),
            placeholders: vec![p.into()],
        };
        let templates = vec![
            t("Artikel: <Anzahl>", "<Anzahl>"),
            t("Summe: <Summe>", "<Summe>"),
        ];
        let ex = |output: &str| Example {
            input: "2\nBrot 250 2\nMilch 119 3\n300".into(),
            output: output.into(),
        };
        let (kept, dropped) = drop_incomplete_templates(
            templates.clone(),
            &[ex("Artikel: 5\nSumme: 857\nZu zahlen: 557")],
        );
        assert!(kept.is_empty());
        assert_eq!(dropped, 2);
        // An example the templates describe keeps them; so does no example.
        let (kept, dropped) =
            drop_incomplete_templates(templates.clone(), &[ex("Artikel: 5\nSumme: 857")]);
        assert_eq!((kept.len(), dropped), (2, 0));
        let (kept, dropped) = drop_incomplete_templates(templates, &[]);
        assert_eq!((kept.len(), dropped), (2, 0));
    }

    fn no_input_structure() -> String {
        serde_json::json!({
            "inputFormat": "no input",
            "readsInput": false,
            "outputFormat": "eine Zahl",
            "examples": [],
            "outputTemplates": [],
            "compareMode": "lines"
        })
        .to_string()
    }

    #[test]
    fn no_input_task_skips_inputs_call() {
        let llm = MockLlm::new(scripted(
            template_structure(),
            vec!["secs"],
            r#"{"inputs": ["1", "2"]}"#,
        ));
        let exec = MockExec::new();
        let token = CancellationToken::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &template_req(),
            settings(3),
            &token,
            |_| {},
        ))
        .unwrap();
        assert!(!llm.calls().iter().any(is_inputs));
        assert_eq!(
            r.stats.llm_calls, 2,
            "structure + 1 request for 3 solutions"
        );
        assert_eq!(r.tests.len(), 1);
        // Per solution: the empty input and the probe, nothing else.
        assert_eq!(exec.get().runs, 3 * 2);
        assert!(r.stats.no_input);
        // Without input the variation check is suggested.
        assert!(r.variation_suggested);
    }

    #[test]
    fn wrong_no_input_guess_falls_back_to_inputs() {
        // "double" prints 0 on the empty input and 2 on the probe: it does
        // read input, so the inputs are requested afterwards (once).
        let llm = MockLlm::new(scripted(
            no_input_structure(),
            vec!["double"],
            r#"{"inputs": ["1"]}"#,
        ));
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_eq!(llm.calls().iter().filter(|c| is_inputs(c)).count(), 1);
        assert!(!r.stats.no_input);
        let names: Vec<&str> = r.tests.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, vec![EMPTY_INPUT_TEST, "KI-Test 1"]);
        assert_eq!(r.tests[1].expected, "2\n");
        // No probe output becomes a test.
        assert!(r.tests.iter().all(|t| t.input != PROBE_INPUT));
        // Crashing on the empty input is no confirmation either.
        let llm = MockLlm::new(scripted(
            no_input_structure(),
            vec!["ergebnis"],
            r#"{"inputs": ["4"]}"#,
        ));
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_eq!(llm.calls().iter().filter(|c| is_inputs(c)).count(), 1);
        assert_eq!(r.tests.len(), 1);
        assert_eq!(r.tests[0].expected, "Ergebnis: 8\n");
    }

    #[test]
    fn failed_structure_step_still_requests_inputs() {
        let llm = MockLlm::new(scripted(
            "kein JSON".into(),
            vec!["double"],
            r#"{"inputs": ["3"]}"#,
        ));
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_eq!(llm.calls().iter().filter(|c| is_inputs(c)).count(), 1);
        assert!(r.tests.iter().any(|t| t.expected == "6\n"));
    }

    #[test]
    fn slow_solution_without_input_is_waited_for() {
        // The answers of the first round arrive together: there is no early
        // end, the slow fifth solution is part of the vote.
        let structure = template_structure();
        let llm = slow(
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(structure.clone())
                } else if is_inputs(r) {
                    Ok(r#"{"inputs": ["1"]}"#.into())
                } else {
                    Ok(program("secs"))
                }
            },
            vec![1, 1, 1, 1, 150],
        );
        let exec = MockExec::new();
        let started = std::time::Instant::now();
        let r = block_on(generate(
            &llm,
            &exec,
            &template_req(),
            settings(5),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap();
        assert!(started.elapsed() >= std::time::Duration::from_millis(150));
        assert_eq!(r.stats.solutions_passed, 5);
        assert!(!llm.inner.calls().iter().any(is_inputs));
        assert_eq!(r.tests.len(), 1);
        assert!((r.tests[0].agreement - 1.0).abs() < 1e-9);
        assert!(!r
            .confidence
            .reasons
            .iter()
            .any(|x| x.contains("vorzeitig beendet")));
        let c = exec.get();
        assert_eq!(c.opened, c.closed, "every container is removed");
    }

    #[test]
    fn first_round_is_one_request_with_n_answers() {
        // The third solution misses its code block: it is repaired alone.
        let llm = MockLlm::new({
            let counter = Mutex::new(0usize);
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(structure_json(&[("21", "42")], "lines"))
                } else if is_inputs(r) {
                    Ok(r#"{"inputs": ["1", "2"]}"#.into())
                } else {
                    let mut c = counter.lock().unwrap();
                    *c += 1;
                    Ok(if *c == 3 {
                        "no code".to_string()
                    } else {
                        program("double")
                    })
                }
            }
        });
        let mut texts = Vec::new();
        let r = block_on(generate(
            &llm,
            &MockExec::new(),
            &req(None),
            Settings {
                solutions: 3,
                repair_rounds: 1,
                speeds: None,
            },
            &CancellationToken::new(),
            |p| texts.push(p.message),
        ))
        .unwrap();
        // Structure, then the solutions (3 at once) and the inputs.
        let b = llm.batches();
        assert_eq!(b.iter().filter(|n| **n == 3).count(), 1, "{b:?}");
        assert!(b.iter().all(|n| *n == 1 || *n == 3), "{b:?}");
        assert_eq!(r.stats.llm_calls, b.len());
        // The solution request of the first round is no repair request.
        let calls = llm.calls();
        assert_eq!(
            calls
                .iter()
                .filter(|c| !is_structure(c) && !is_inputs(c) && !is_repair(c))
                .count(),
            3
        );
        // Honest progress: written together, checked one by one.
        assert!(texts.iter().any(|t| t.contains("3 Lösungen geschrieben")));
        assert!(texts.iter().any(|t| t.contains("Lösung 3 von 3 geprüft")));
        assert_eq!(r.stats.solutions_requested, 3);
    }

    /// Reports prompt timings like llama-server: every answer of a request
    /// with `n` carries the timings of the one shared prompt.
    struct TimedLlm<F>(MockLlm<F>);

    impl<F: Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync> Llm for TimedLlm<F> {
        async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, AiError> {
            Ok(self.chat_n(req, 1).await?.remove(0))
        }
        async fn chat_n(&self, req: &ChatRequest, n: usize) -> Result<Vec<ChatResponse>, AiError> {
            let mut rs = self.0.chat_n(req, n).await?;
            for r in &mut rs {
                r.prompt_tokens = Some(100);
                r.prompt_ms = Some(60.0);
            }
            Ok(rs)
        }
    }

    #[test]
    fn prompt_statistics_count_shared_and_concurrent_prompts_once() {
        let llm = TimedLlm(MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double"],
            r#"{"inputs": ["1"]}"#,
        )));
        let r = generate_with_llm(&llm, req(None), 3).unwrap();
        assert_eq!(llm.0.batches(), vec![1, 3, 1]);
        // Structure, solutions (prompt once), inputs.
        assert_eq!(r.stats.prompt_tokens, 300);
        // The mock answers at once: the three prompt intervals of 60 ms
        // overlap, so the wall time is far below the sum (5 × 60 ms when
        // every answer was added up).
        assert!(
            (60..150).contains(&r.stats.prompt_ms),
            "{}",
            r.stats.prompt_ms
        );
    }

    /// Reports cache hits, per-answer lengths and cut-off answers like
    /// llama-server: the second answer of every solution request hits the
    /// token limit.
    struct MeteredLlm<F>(MockLlm<F>);

    impl<F: Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync> Llm for MeteredLlm<F> {
        async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, AiError> {
            Ok(self.chat_n(req, 1).await?.remove(0))
        }
        async fn chat_n(&self, req: &ChatRequest, n: usize) -> Result<Vec<ChatResponse>, AiError> {
            let mut rs = self.0.chat_n(req, n).await?;
            for (i, r) in rs.iter_mut().enumerate() {
                r.cached_tokens = Some(40);
                if req.prefill.is_some() {
                    r.completion_tokens = Some(100 + i as u64);
                    if i == 1 {
                        r.finish_reason = Some("length".into());
                    }
                }
            }
            Ok(rs)
        }
    }

    #[test]
    fn cut_off_inputs_keep_their_complete_strings() {
        let a = salvage_inputs(r#"{"inputs": ["1 2", "a\"b\\", "1000\nE 1\nA"#).unwrap();
        assert_eq!(a.inputs, vec!["1 2", "a\"b\\"]);
        // Escapes and non-ASCII characters are decoded like JSON.
        let a = salvage_inputs("{\"inputs\":[\"\\u00e4\\n\", \"ü\",").unwrap();
        assert_eq!(a.inputs, vec!["ä\n", "ü"]);
        // Nothing complete, no array, or not the inputs key.
        assert!(salvage_inputs(r#"{"inputs": ["1000\nE 1"#).is_none());
        assert!(salvage_inputs(r#"{"inputs": "#).is_none());
        assert!(salvage_inputs(r#"{"other": ["1", "2"#).is_none());
        assert!(salvage_inputs("").is_none());
    }

    /// The inputs answer is cut off at the token limit like llama-server
    /// reports it (`finish_reason` "length", JSON not closed).
    struct CutInputsLlm<F>(MockLlm<F>);

    impl<F: Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync> Llm for CutInputsLlm<F> {
        async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, AiError> {
            Ok(self.chat_n(req, 1).await?.remove(0))
        }
        async fn chat_n(&self, req: &ChatRequest, n: usize) -> Result<Vec<ChatResponse>, AiError> {
            let mut rs = self.0.chat_n(req, n).await?;
            if is_inputs(req) {
                for r in &mut rs {
                    r.finish_reason = Some("length".into());
                }
            }
            Ok(rs)
        }
    }

    #[test]
    fn cut_off_inputs_answer_is_salvaged_without_second_request() {
        let llm = CutInputsLlm(MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double"],
            r#"{"inputs": ["5", "7", "1000\n1\n2\n3"#,
        )));
        let r = generate_with_llm(&llm, req(None), 3).unwrap();
        assert_eq!(llm.0.calls().iter().filter(|c| is_inputs(c)).count(), 1);
        assert!(r.stats.inputs_salvaged);
        assert_eq!(r.stats.inputs_generated, 2);

        // Nothing to keep: the second request follows as before.
        let llm = CutInputsLlm(MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double"],
            r#"{"inputs": ["1000\n1\n2"#,
        )));
        let r = generate_with_llm(&llm, req(None), 3).unwrap();
        assert_eq!(llm.0.calls().iter().filter(|c| is_inputs(c)).count(), 2);
        assert!(!r.stats.inputs_salvaged);
        assert_eq!(r.stats.inputs_generated, 0);
    }

    #[test]
    fn stats_measure_cache_solution_lengths_and_truncation() {
        let llm = MeteredLlm(MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double"],
            r#"{"inputs": ["1"]}"#,
        )));
        let r = generate_with_llm(&llm, req(None), 3).unwrap();
        assert_eq!(llm.0.batches(), vec![1, 3, 1]);
        // Structure, solutions (shared prompt once), inputs.
        assert_eq!(r.stats.cached_tokens, 120);
        assert_eq!(r.stats.solution_tokens, vec![100, 101, 102]);
        assert_eq!(r.stats.solutions_truncated, 1);
        // The cut-off answer fails without a compile; two of three passed,
        // so no repair.
        assert_eq!(r.stats.solutions_passed, 2);
        assert_eq!(r.stats.solutions_repaired, 0);
        let json = serde_json::to_value(&r.stats).unwrap();
        assert_eq!(json["cachedTokens"], 120);
        assert_eq!(json["solutionTokens"], serde_json::json!([100, 101, 102]));
        assert_eq!(json["solutionsTruncated"], 1);
    }

    /// Cuts the solution answers `cut` of the first round off at the token
    /// limit, and every repair answer too if `cut_repairs`.
    struct CuttingLlm<F> {
        inner: MockLlm<F>,
        cut: Vec<usize>,
        cut_repairs: bool,
    }

    impl<F: Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync> Llm for CuttingLlm<F> {
        async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, AiError> {
            Ok(self.chat_n(req, 1).await?.remove(0))
        }
        async fn chat_n(&self, req: &ChatRequest, n: usize) -> Result<Vec<ChatResponse>, AiError> {
            let mut rs = self.inner.chat_n(req, n).await?;
            if req.prefill.is_some() {
                for (i, r) in rs.iter_mut().enumerate() {
                    let cut = if is_repair(req) {
                        self.cut_repairs
                    } else {
                        self.cut.contains(&i)
                    };
                    if cut {
                        r.finish_reason = Some("length".into());
                        // Cut off: no closing fence.
                        r.content = r.content.trim_end_matches("```").to_string();
                    }
                }
            }
            Ok(rs)
        }
    }

    /// Result, containers opened, compiles, model requests.
    fn cutting_run(cut_repairs: bool) -> (GenerateResult, usize, usize, Vec<ChatRequest>) {
        let llm = CuttingLlm {
            inner: MockLlm::new(scripted(
                structure_json(&[("21", "42")], "lines"),
                vec!["double"],
                r#"{"inputs": ["1"]}"#,
            )),
            cut: vec![1, 2],
            cut_repairs,
        };
        let exec = MockExec::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(3),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap();
        let c = exec.get();
        (r, c.opened, c.compiles, llm.inner.calls())
    }

    /// Issue #46: an answer cut off at the token limit is not compiled but
    /// repaired with the hint to write shorter; three solutions stay.
    #[test]
    fn truncated_solutions_are_repaired_without_compiling() {
        let (r, opened, compiles, calls) = cutting_run(false);
        assert_eq!(opened, 3, "still three solutions");
        // One compile in the first round (the two cut-off answers are
        // skipped), two after the repairs.
        assert_eq!(compiles, 3);
        let repairs: Vec<&ChatRequest> = calls.iter().filter(|c| is_repair(c)).collect();
        assert_eq!(repairs.len(), 2);
        for rq in &repairs {
            assert!(rq.messages[3]
                .content
                .starts_with(prompts::TRUNCATED_REPAIR));
            assert!(!rq.messages[3].content.contains("does not compile"));
            assert_eq!(rq.max_tokens, SOLUTION_MAX_TOKENS);
        }
        assert_eq!(r.stats.solutions_truncated, 2);
        assert_eq!(r.stats.solutions_repaired, 2);
        assert_eq!(r.stats.solutions_passed, 3);
        assert_eq!(r.confidence.level, ConfidenceLevel::Green);
        // Cut off again: counted again, still not compiled.
        let (r, _, compiles, _) = cutting_run(true);
        assert_eq!(compiles, 1);
        assert_eq!(r.stats.solutions_truncated, 4);
        assert_eq!(r.stats.solutions_repaired, 2);
        assert_eq!(r.stats.solutions_passed, 1);
    }

    /// Regression case A (release 1.1.0, 7B model, three solutions): two
    /// fast solutions agree on a wrong third line, the slow third one is
    /// right. Every solution is waited for now; the majority stays a hint
    /// (yellow) and the disagreement is reported.
    #[test]
    fn time_task_two_of_three_wrong_is_no_early_end() {
        let structure = qas_structure();
        let llm = slow(
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(structure.clone())
                } else if is_inputs(r) {
                    Ok(r#"{"inputs": []}"#.into())
                } else {
                    Ok(String::new())
                }
            },
            vec![1, 1, 150],
        );
        // The answers by request index: 0 and 1 wrong, 2 right.
        let llm = Indexed {
            inner: llm,
            programs: ["wrongdiff", "wrongdiff", "qas"],
        };
        let exec = MockExec::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &time_req(),
            settings(3),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap();
        assert_eq!(r.stats.solutions_passed, 3);
        assert_eq!(r.tests.len(), 1);
        assert!((r.tests[0].agreement - 2.0 / 3.0).abs() < 1e-9);
        assert_eq!(r.confidence.level, ConfidenceLevel::Yellow);
        assert!(!r
            .confidence
            .reasons
            .iter()
            .any(|x| x.contains("vorzeitig beendet")));
        assert!(
            r.confidence
                .reasons
                .iter()
                .any(|x| x.contains("nicht einig")),
            "{:?}",
            r.confidence.reasons
        );
        // The right answer of the minority is shown with the test.
        assert_eq!(r.tests[0].expected, QAS_WRONG_OUTPUT);
        assert_eq!(
            r.tests[0].alternatives,
            vec![Alternative {
                output: QAS_OUTPUT.into(),
                truncated: false,
                count: 1
            }]
        );
    }

    /// Regression „Aufgabe 2.2 – Time“ (KI-Benchmark 1.1.1, 7B model): the
    /// model read „15 Uhr, 17 Minuten und 51 Sekunden“ as 17:51:00 in every
    /// solution alike (third line 9630 instead of 441), which no majority
    /// can correct. Without input the solution prompt now names the values
    /// found by rules and asks for one named variable per output line; the mock
    /// model gets the time right only with them.
    #[test]
    fn time_sheet_gets_fixed_values_in_the_solution_prompt() {
        let structure = serde_json::json!({
            "inputFormat": "no input",
            "readsInput": false,
            "inputConstraints": "",
            "outputFormat": "three lines",
            "examples": [],
            "outputTemplates": [{"text": QAS_LINES.join("\n"), "placeholders": ["12345678"]}],
            "compareMode": "lines"
        })
        .to_string();
        let llm = MockLlm::new(move |r: &ChatRequest, _| {
            if is_structure(r) {
                Ok(structure.clone())
            } else if is_inputs(r) {
                Ok(r#"{"inputs": ["15 10 30"]}"#.into())
            } else if r.messages[1].content.contains("(clock time 15:17:51)")
                && r.messages[1].content.contains(prompts::STEPS_RULE)
            {
                Ok(java_program("qas"))
            } else {
                Ok(java_program("wrongdiff"))
            }
        });
        let req = GenerateRequest {
            task_text: prompts::TIME_SHEET.into(),
            language: "java".into(),
            compare_mode: None,
        };
        let r = generate_with(&llm, req, 3).unwrap();
        let calls = llm.calls();
        let solution = calls
            .iter()
            .find(|c| !is_structure(c) && !is_inputs(c))
            .unwrap();
        let user = &solution.messages[1].content;
        assert!(user.contains(
            "- \"15 Uhr, 10 Minuten und 30 Sekunden\": hours = 15, minutes = 10, seconds = 30 \
             (clock time 15:10:30)\n- \"15 Uhr, 17 Minuten und 51 Sekunden\": hours = 15, \
             minutes = 17, seconds = 51 (clock time 15:17:51)"
        ));
        assert!(r.stats.no_input);
        assert_eq!(r.tests.len(), 1, "{:?}", r.tests);
        assert_eq!(r.tests[0].input, "");
        assert_eq!(r.tests[0].expected, QAS_OUTPUT);
        assert_eq!(r.tests[0].agreement, 1.0);
        // A task with input keeps the old prompt.
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42"), ("5", "10")], "lines"),
            vec!["a"],
            r#"{"inputs": ["7"]}"#,
        ));
        let r = generate_with(&llm, req_with_text("Lies 15 Minuten ein.\n\nBeispiel:\nEingabe:\n  21\nAusgabe:\n  42\n\nEingabe: 5\nAusgabe: 10\n"), 3).unwrap();
        assert!(!r.stats.no_input);
        let calls = llm.calls();
        let solution = calls
            .iter()
            .find(|c| !is_structure(c) && !is_inputs(c))
            .unwrap();
        assert!(!solution.messages[1].content.contains(prompts::STEPS_RULE));
        assert!(!solution.messages[1]
            .content
            .contains(prompts::FIXED_VALUES_HEADING));
    }

    /// Regression case B (release 1.1.0, 1.5B model, five solutions): the
    /// model says the task reads „hour minute second“, the solutions read
    /// them from stdin. The text gives fixed values and asks for no input:
    /// no inputs are generated, reading solutions fail and are repaired
    /// with the no-input hint.
    #[test]
    fn time_task_with_fixed_values_reads_no_input() {
        let structure = serde_json::json!({
            "inputFormat": "hour minute second",
            "readsInput": true,
            "outputFormat": "three lines",
            "examples": [],
            "outputTemplates": QAS_LINES
                .iter()
                .map(|l| serde_json::json!({"text": l, "placeholders": ["12345678"]}))
                .collect::<Vec<_>>(),
            "compareMode": "lines"
        })
        .to_string();
        let first = ["readstime", "readsdefault", "qas", "readstime", "qas"];
        let counter = Mutex::new(0usize);
        let llm = MockLlm::new(move |r: &ChatRequest, _| {
            if is_structure(r) {
                Ok(structure.clone())
            } else if is_inputs(r) {
                Ok(r#"{"inputs": ["15 10 30", "12 0 0"]}"#.into())
            } else if is_repair(r) {
                Ok(java_program("qas"))
            } else {
                let mut c = counter.lock().unwrap();
                *c += 1;
                Ok(java_program(first[(*c - 1) % first.len()]))
            }
        });
        let r = generate_with(&llm, time_req(), 5).unwrap();
        let calls = llm.calls();
        assert!(!calls.iter().any(is_inputs), "no inputs for fixed values");
        assert!(r.stats.fixed_values);
        assert!(r.variation_suggested);
        assert!(r.stats.no_input);
        assert_eq!(r.stats.inputs_generated, 0);
        // The three reading solutions were repaired with the no-input hint.
        let repairs: Vec<&ChatRequest> = calls.iter().filter(|c| is_repair(c)).collect();
        assert_eq!(repairs.len(), 3);
        assert!(repairs
            .iter()
            .all(|c| c.messages[3].content.contains(prompts::NO_INPUT_REPAIR)
                && !c.messages[3].content.contains("does not compile")));
        assert_eq!(r.stats.solutions_passed, 5);
        assert_eq!(r.stats.solutions_read_input, 0);
        assert_eq!(r.tests.len(), 1, "{:?}", r.tests);
        assert_eq!(r.tests[0].input, "");
        assert_eq!(r.tests[0].expected, QAS_OUTPUT);
        assert!(r.tests[0].alternatives.is_empty());
        assert!(r
            .confidence
            .reasons
            .iter()
            .any(|x| x == FIXED_VALUES_REASON));
        // The solution prompt forbids reading input.
        let sol = calls
            .iter()
            .find(|c| !is_structure(c) && !is_inputs(c))
            .unwrap();
        assert!(sol.messages[1].content.contains(prompts::NO_INPUT_NOTE));
        assert!(!sol.messages[1].content.contains("hour minute second"));
    }

    #[test]
    fn reading_solutions_fail_without_repair_round() {
        // Without a repair round a reading solution stays failed: red, no
        // test from stdin-reading programs.
        let llm = time_llm(qas_structure(), "readstime");
        let exec = MockExec::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &time_req(),
            Settings {
                solutions: 3,
                repair_rounds: 0,
                speeds: None,
            },
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap();
        assert_eq!(r.stats.solutions_passed, 0);
        assert_eq!(r.stats.solutions_read_input, 3);
        assert_eq!(r.confidence.level, ConfidenceLevel::Red);
        assert!(r.tests.is_empty());
        assert!(!llm.calls().iter().any(is_inputs));
    }

    /// Wraps a [`SlowLlm`]: the i-th solution request gets `programs[i]`.
    struct Indexed {
        inner: SlowLlm,
        programs: [&'static str; 3],
    }

    impl Llm for Indexed {
        async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, AiError> {
            let solution = !is_structure(req) && !is_inputs(req);
            let i = *self.inner.solution_calls.lock().unwrap();
            let mut r = self.inner.chat(req).await?;
            if solution && !is_repair(req) {
                r.content = java_program(self.programs[i % self.programs.len()]);
            }
            Ok(r)
        }
    }

    #[test]
    fn slow_solution_with_input_is_waited_for() {
        // With an input (and examples) every solution is waited for, too.
        let structure = structure_json(&[("21", "42")], "lines");
        let llm = slow(
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(structure.clone())
                } else if is_inputs(r) {
                    Ok(r#"{"inputs": ["1"]}"#.into())
                } else {
                    Ok(program("double"))
                }
            },
            vec![1, 1, 80],
        );
        let r = block_on(generate(
            &llm,
            &MockExec::new(),
            &req(None),
            settings(3),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap();
        assert_eq!(r.stats.solutions_passed, 3);
        assert_eq!(r.confidence.level, ConfidenceLevel::Green);
    }

    #[test]
    fn phase_times_and_prompt_tokens_are_reported() {
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double"],
            r#"{"inputs": ["1"]}"#,
        ));
        let r = generate_with(&llm, req(None), 2).unwrap();
        let p = &r.stats.phase_ms;
        let sum = p.structure + p.solutions + p.repairs + p.majority;
        assert!(
            sum <= r.stats.duration_ms + 1,
            "{p:?} {}",
            r.stats.duration_ms
        );
        // The mock reports no prompt timings.
        assert_eq!((r.stats.prompt_tokens, r.stats.prompt_ms), (0, 0));
        let v = serde_json::to_value(&r.stats).unwrap();
        assert!(v["phaseMs"]["structure"].is_u64());
        assert!(v["noInput"].is_boolean());
        assert!(v["templatesMerged"].is_u64());
    }

    #[test]
    fn reads_input_from_flag_or_format() {
        let st = |f: &str, r: Option<bool>| Structure {
            input_format: f.into(),
            reads_input: r,
            ..Structure::default()
        };
        assert!(reads_input(&st("eine Zahl n", None)));
        assert!(!reads_input(&st("", None)));
        assert!(!reads_input(&st("Keine Eingabe.", None)));
        assert!(!reads_input(&st("None", None)));
        assert!(!reads_input(&st("The program reads no input.", None)));
        assert!(!reads_input(&st("eine Zahl n", Some(false))));
        assert!(reads_input(&st("", Some(true))));
    }

    #[test]
    fn no_forced_empty_test_without_templates_or_with_empty_example() {
        let ex = |i: &str, o: &str| Example {
            input: i.into(),
            output: o.into(),
        };
        let tpl = OutputTemplate {
            text: TEMPLATE_TEXT.into(),
            placeholders: vec!["12345678".into()],
        };
        // Only examples without input that fit the template are dropped.
        let (kept, dropped) = drop_template_examples(
            vec![ex("", TEMPLATE_TEXT), ex("", "42"), ex("5", SECS_OUTPUT)],
            std::slice::from_ref(&tpl),
        );
        assert_eq!(dropped, 1);
        assert_eq!(kept.len(), 2);
        let (kept, dropped) = drop_template_examples(vec![ex("", TEMPLATE_TEXT)], &[]);
        assert_eq!((kept.len(), dropped), (1, 0));
        // Without templates, the classic flow has no forced test.
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double"],
            r#"{"inputs": ["1"]}"#,
        ));
        let r = generate_with(&llm, req(None), 2).unwrap();
        assert!(r.tests.iter().all(|t| t.name != EMPTY_INPUT_TEST));
        assert!(r.output_templates.is_empty());
        assert_eq!(r.stats.templates_found, 0);
    }

    // --- Concurrency, sessions, cancellation ----------------------------------

    type AnswerFn = Box<dyn Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync + Send>;

    /// Model with a delay per solution request: the i-th request (0-based)
    /// waits `delays[i]` ms, so they finish out of order.
    struct SlowLlm {
        inner: MockLlm<AnswerFn>,
        delays: Vec<u64>,
        solution_calls: Mutex<usize>,
        active: Mutex<(usize, usize)>,
    }

    impl Llm for SlowLlm {
        async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, AiError> {
            let mut index = None;
            if !is_structure(req) && !is_inputs(req) {
                let i = {
                    let mut c = self.solution_calls.lock().unwrap();
                    *c += 1;
                    *c - 1
                };
                {
                    let mut a = self.active.lock().unwrap();
                    a.0 += 1;
                    a.1 = a.1.max(a.0);
                }
                let ms = self.delays.get(i).copied().unwrap_or(0);
                tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
                self.active.lock().unwrap().0 -= 1;
                index = Some(i);
            }
            let mut r = self.inner.chat(req).await?;
            if let Some(i) = index {
                // Marks the answer with the index of its request.
                r.content =
                    r.content
                        .replacen("```python\n", &format!("```python\n# request {i}\n"), 1);
            }
            Ok(r)
        }
    }

    fn slow(
        answer: impl Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync + Send + 'static,
        delays: Vec<u64>,
    ) -> SlowLlm {
        SlowLlm {
            inner: MockLlm::new(Box::new(answer)),
            delays,
            solution_calls: Mutex::new(0),
            active: Mutex::new((0, 0)),
        }
    }

    #[test]
    fn solutions_are_generated_concurrently_in_stable_order() {
        // Request 0 is the slowest; results still follow the request order.
        let structure = structure_json(&[("21", "42")], "lines");
        let llm = slow(
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(structure.clone())
                } else if is_inputs(r) {
                    Ok(r#"{"inputs": ["1", "2"]}"#.into())
                } else {
                    Ok(program("double"))
                }
            },
            vec![60, 20, 1],
        );
        let exec = MockExec::new();
        let started = std::time::Instant::now();
        let r = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(3),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap();
        // All three requests were in flight at once: ~60 ms, not 81 ms.
        assert_eq!(llm.active.lock().unwrap().1, 3);
        assert!(started.elapsed() < std::time::Duration::from_millis(78));
        assert_eq!(r.confidence.level, ConfidenceLevel::Green);
        // Tie in wins: the first solution (request order) is the reference.
        assert!(r.reference_solution.unwrap().contains("# request 0"));
        // Solution requests start inside the code block and stop after it.
        let sol = llm
            .inner
            .calls()
            .into_iter()
            .find(|c| !is_structure(c) && !is_inputs(c))
            .unwrap();
        assert_eq!(sol.prefill.as_deref(), Some("```python\n"));
        assert_eq!(sol.stop, vec!["\n```".to_string()]);
        assert_eq!(sol.max_tokens, SOLUTION_MAX_TOKENS);
        assert_eq!(SOLUTION_MAX_TOKENS, 2500);
    }

    #[test]
    fn one_container_and_one_compile_per_solution() {
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42"), ("5", "10")], "lines"),
            vec!["double", "double", "plus1"],
            r#"{"inputs": ["1", "2", "3"]}"#,
        ));
        let exec = MockExec::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(3),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap();
        assert_eq!(r.stats.solutions_passed, 2);
        let c = exec.get();
        assert_eq!(c.opened, 3, "one container per solution");
        assert_eq!(c.compiles, 3, "examples and majority share the compile");
        assert_eq!(c.closed, 3, "every container is removed");
        // 3 × 2 examples + 2 survivors × 3 new inputs (examples not rerun).
        assert_eq!(c.runs, 3 * 2 + 2 * 3);
    }

    #[test]
    fn clear_majority_skips_repairs() {
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double", "SYNTAX", "double"],
            r#"{"inputs": ["1"]}"#,
        ));
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_eq!(r.stats.solutions_repaired, 0);
        assert_eq!(r.stats.solutions_passed, 2);
        // structure + 1 request for 3 solutions + inputs, no repair request.
        assert_eq!(r.stats.llm_calls, 3);
        assert!(!llm.calls().iter().any(is_repair));
        // Without a clear majority the broken one is repaired.
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double", "SYNTAX", "triple"],
            r#"{"inputs": ["1"]}"#,
        ));
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_eq!(r.stats.solutions_repaired, 1);
    }

    fn runtime_failure() -> AiError {
        AiError::Runtime(crate::ai::RuntimeFailure {
            fault: crate::ai::RuntimeFault::Unreachable,
            retried: true,
        })
    }

    #[test]
    fn runtime_failure_in_a_repair_ends_the_run() {
        // Like a failed repair in `model_errors_in_solution_requests`, but
        // the runtime is gone (already restarted once): not "one solution
        // failed", the whole run stops with the runtime's message.
        let structure = structure_json(&[("21", "42")], "lines");
        let llm = MockLlm::new({
            let counter = Mutex::new(0usize);
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    return Ok(structure.clone());
                }
                if is_inputs(r) {
                    return Ok(r#"{"inputs": ["1"]}"#.into());
                }
                if is_repair(r) {
                    return Err(runtime_failure());
                }
                let mut c = counter.lock().unwrap();
                *c += 1;
                Ok(if *c == 1 {
                    program("double")
                } else {
                    "no code".into()
                })
            }
        });
        let exec = MockExec::new();
        let e = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(3),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap_err();
        assert!(matches!(e, AiError::Runtime(_)), "{e:?}");
        assert!(e.to_string().contains("ohne Erfolg"), "{e}");
        let c = exec.get();
        assert_eq!(c.opened, c.closed);
        // In the inputs step, too.
        let s = structure_json(&[("21", "42")], "lines");
        let e = generate_with(
            &MockLlm::new(move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(s.clone())
                } else if is_inputs(r) {
                    Err(runtime_failure())
                } else {
                    Ok(program("double"))
                }
            }),
            req(None),
            3,
        )
        .unwrap_err();
        assert!(matches!(e, AiError::Runtime(_)), "{e:?}");
    }

    #[test]
    fn runtime_failure_in_an_input_repair_stops_the_other_repairs() {
        // All three solutions ignore the input; the first repair request
        // finds the runtime gone: the run ends, and the other repairs do
        // not ask the model any more.
        let structure = structure_json(&[("21", "42")], "lines");
        let llm = MockLlm::new({
            let solutions = scripted(
                structure,
                vec!["constant"],
                r#"{"inputs": ["1", "2", "3"]}"#,
            );
            move |r: &ChatRequest, n| {
                if is_repair(r) {
                    Err(runtime_failure())
                } else {
                    solutions(r, n)
                }
            }
        });
        let exec = MockExec::new();
        let e = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(3),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap_err();
        assert!(matches!(e, AiError::Runtime(_)), "{e:?}");
        assert_eq!(input_ignored_repairs(&llm.calls()), 1);
        let c = exec.get();
        assert_eq!(c.opened, c.closed);
    }

    #[test]
    fn model_errors_in_solution_requests() {
        // A failed repair request counts as a failed solution.
        let structure = structure_json(&[("21", "42")], "lines");
        let llm = MockLlm::new({
            let counter = Mutex::new(0usize);
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    return Ok(structure.clone());
                }
                if is_inputs(r) {
                    return Ok(r#"{"inputs": ["1"]}"#.into());
                }
                if is_repair(r) {
                    return Err(AiError::Http("Zeitüberschreitung".into()));
                }
                let mut c = counter.lock().unwrap();
                *c += 1;
                // Only one passes: no clear majority, the two others are
                // repaired (and the repair requests fail).
                Ok(if *c == 1 {
                    program("double")
                } else {
                    "no code".into()
                })
            }
        });
        let exec = MockExec::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(3),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap();
        assert!(llm.calls().iter().any(is_repair));
        assert_eq!(r.stats.solutions_repaired, 0);
        assert_eq!(r.stats.solutions_passed, 1);
        let c = exec.get();
        assert_eq!(c.opened, c.closed);
        // The first round is one request: if it fails, every solution
        // failed, which is an error (not "red"), and no container is left.
        let exec = MockExec::new();
        let e = block_on(generate(
            &MockLlm::new({
                let s = structure_json(&[("21", "42")], "lines");
                move |r: &ChatRequest, n| {
                    if is_structure(r) {
                        Ok(s.clone())
                    } else if is_inputs(r) {
                        Ok(r#"{"inputs": ["1"]}"#.into())
                    } else if n == 2 {
                        Err(AiError::Http("Zeitüberschreitung".into()))
                    } else {
                        Ok(program("double"))
                    }
                }
            }),
            &exec,
            &req(None),
            settings(3),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap_err();
        assert!(e.to_string().contains("Zeitüberschreitung"), "{e}");
        let c = exec.get();
        assert_eq!(c.opened, c.closed);
        // Every solution request failing is an error, not "red".
        let e = generate_with(
            &MockLlm::new({
                let s = structure_json(&[("21", "42")], "lines");
                move |r: &ChatRequest, _| {
                    if is_structure(r) {
                        Ok(s.clone())
                    } else {
                        Err(AiError::Http("weg".into()))
                    }
                }
            }),
            req(None),
            3,
        )
        .unwrap_err();
        assert!(e.to_string().contains("weg"), "{e}");
    }

    #[test]
    fn sandbox_error_aborts_and_removes_all_containers() {
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double"],
            r#"{"inputs": ["1"]}"#,
        ));
        let mut exec = MockExec::new();
        exec.fail_compile = Some(2);
        let e = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(3),
            &CancellationToken::new(),
            |_| {},
        ))
        .unwrap_err();
        assert!(e.to_string().contains("Container-Engine"), "{e}");
        let c = exec.get();
        // Tasks not started yet stop before opening a container.
        assert!(c.opened >= 2);
        assert_eq!(c.closed, c.opened, "every container is removed");
    }

    #[test]
    fn container_error_while_solutions_are_written_is_reported() {
        // The container error cancels the running request for all
        // solutions; the error shown is the container error.
        for failing in 1..=3 {
            let structure = structure_json(&[("21", "42")], "lines");
            let llm = slow(
                move |r: &ChatRequest, _| {
                    if is_structure(r) {
                        Ok(structure.clone())
                    } else if is_inputs(r) {
                        Ok(r#"{"inputs": ["1"]}"#.into())
                    } else {
                        Ok(program("double"))
                    }
                },
                vec![2000, 2000, 2000],
            );
            let mut exec = MockExec::new();
            exec.fail_open = Some(failing);
            let started = std::time::Instant::now();
            let e = block_on(generate(
                &llm,
                &exec,
                &req(None),
                settings(3),
                &CancellationToken::new(),
                |_| {},
            ))
            .unwrap_err();
            assert!(e.to_string().contains("Container-Engine: Start"), "{e}");
            assert!(started.elapsed() < std::time::Duration::from_millis(1500));
            let c = exec.get();
            assert_eq!(c.closed, c.opened, "every container is removed");
        }
    }

    #[test]
    fn cancel_while_solutions_are_written() {
        let token = CancellationToken::new();
        let structure = structure_json(&[("21", "42")], "lines");
        let llm = slow(
            move |r: &ChatRequest, _| {
                if is_structure(r) {
                    Ok(structure.clone())
                } else {
                    Ok(program("double"))
                }
            },
            vec![500, 500, 500],
        );
        let exec = MockExec::new();
        let t = token.clone();
        let started = std::time::Instant::now();
        let r = block_on(async {
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(30)).await;
                t.cancel();
            });
            generate(&llm, &exec, &req(None), settings(3), &token, |_| {}).await
        });
        assert!(matches!(r, Err(AiError::Cancelled)), "{r:?}");
        assert!(started.elapsed() < std::time::Duration::from_millis(400));
        let c = exec.get();
        assert_eq!(c.opened, 3);
        assert_eq!(c.closed, 3, "containers are removed after a cancel");
        assert_eq!(c.compiles, 0);
    }

    #[test]
    fn prompt_outputs_merge_into_the_prompt_free_group() {
        let mode = CompareMode::lines(true);
        let vote = |outs: &[&str]| {
            let steps: Vec<StepOutput> = outs.iter().map(|o| step(o, 0)).collect();
            let refs: Vec<Option<&StepOutput>> = steps.iter().map(Some).collect();
            majority_ignoring_prompts(&mode, &refs, "5\n").unwrap()
        };
        // Expected "25" (written by solution 2), majority 3/3, exact 2/3.
        let v = vote(&["Zahl: 25\n", "Zahl: 25\n", "25\n"]);
        assert_eq!((v.rep, v.members.clone(), v.exact), (2, vec![0, 1, 2], 2));
        assert!(v.merged());
        // Different prompts: exact subgroup 1/3.
        let v = vote(&["Zahl: 25\n", "Enter: 25\n", "25\n"]);
        assert_eq!((v.rep, v.members.len(), v.exact), (2, 3, 1));
        // A wrong value does not merge.
        let v = vote(&["Zahl: 25\n", "Zahl: 26\n", "25\n"]);
        assert_eq!((v.rep, v.members.clone()), (2, vec![0, 2]));
        // Result labels do not merge.
        let v = vote(&["Ergebnis: 25\n", "Ergebnis: 25\n", "25\n"]);
        assert_eq!(
            (v.rep, v.members.clone(), v.merged()),
            (0, vec![0, 1], false)
        );
        // Without input: no merging, same as `majority`.
        let steps = [
            step("Zahl: 25\n", 0),
            step("25\n", 0),
            step("Zahl: 25\n", 0),
        ];
        let refs: Vec<Option<&StepOutput>> = steps.iter().map(Some).collect();
        let v = majority_ignoring_prompts(&mode, &refs, "").unwrap();
        assert_eq!(Some((v.rep, v.members)), majority(&mode, &refs));
    }

    #[test]
    fn solutions_with_prompts_give_prompt_free_expectations() {
        let llm = MockLlm::new(scripted(
            structure_json(&[], "lines"),
            vec!["prompt", "prompt", "double"],
            r#"{"inputs": ["5", "7"]}"#,
        ));
        let mut r0 = req(None);
        r0.task_text = "Lies n und gib das Doppelte aus.".into();
        let r = generate_with(&llm, r0, 3).unwrap();
        assert_eq!(r.tests.len(), 2, "{:?}", r.confidence);
        assert_eq!(r.tests[0].expected, "10\n");
        assert_eq!(r.tests[1].expected, "14\n");
        // Agreement of the largest group of equal outputs (2 of 3).
        assert!((r.tests[0].agreement - 2.0 / 3.0).abs() < 1e-9);
        assert_eq!(r.confidence.level, ConfidenceLevel::Yellow);
        assert!(r
            .confidence
            .reasons
            .iter()
            .any(|x| x == PROMPT_MERGED_REASON));
        // The prompt-free solution is the reference.
        assert!(r.reference_solution.unwrap().contains("double"));
        // Merging never makes a test green on its own.
        let c = decide_confidence(&Evidence {
            solutions: 3,
            compiled: 3,
            survivors: 3,
            examples: 2,
            tests: 2,
            dropped: 0,
            min_agreement: Some(1.0),
            prompt_merged: 1,
            ..Evidence::default()
        });
        assert_eq!(c.level, ConfidenceLevel::Yellow);
    }

    fn timeout() -> StepOutput {
        StepOutput {
            timed_out: true,
            exit_code: None,
            ..step("", 0)
        }
    }

    #[test]
    fn all_crash_input_is_invalid_not_dropped() {
        let mode = CompareMode::lines(true);
        let inputs: Vec<String> = ["21\n", "7\n", "-1\n", "x\n"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        // Sheet example 21 (all agree), 7 (all agree), -1 (all crash or time
        // out: invalid), x (only some crash: disagreement, dropped).
        let results = vec![
            Some(vec![
                step("42\n", 0),
                step("14\n", 0),
                step("", 1),
                step("", 1),
            ]),
            Some(vec![
                step("42\n", 0),
                step("14\n", 0),
                timeout(),
                step("", 1),
            ]),
            Some(vec![
                step("42\n", 0),
                step("14\n", 0),
                step("", 1),
                step("0\n", 0),
            ]),
        ];
        let v = vote(&mode, &[], &results, &inputs, 1, 1, 3);
        assert_eq!(v.invalid, 1);
        assert_eq!(v.dropped, 1);
        assert_eq!(
            v.tests.iter().map(|t| t.input.as_str()).collect::<Vec<_>>(),
            vec!["21\n", "7\n"]
        );
        // A sheet example on which all crash is no "invalid input".
        let v = vote(
            &mode,
            &[],
            &[Some(vec![step("", 1)]), Some(vec![step("", 1)])],
            &inputs[..1],
            1,
            1,
            2,
        );
        assert_eq!((v.invalid, v.dropped), (0, 1));
        // The note does not make the result yellow.
        let base = Evidence {
            solutions: 3,
            compiled: 3,
            survivors: 3,
            examples: 1,
            tests: 2,
            min_agreement: Some(1.0),
            ..Evidence::default()
        };
        let c = decide_confidence(&Evidence {
            invalid: 1,
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Green);
        assert!(c
            .reasons
            .iter()
            .any(|r| r.contains("1 KI-Eingabe(n) nicht übernommen")));
        let c = decide_confidence(&Evidence {
            invalid: 2,
            dropped: 1,
            ..base.clone()
        });
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert!(c
            .reasons
            .iter()
            .any(|r| r.contains("2 KI-Eingabe(n) nicht übernommen")));
        assert!(c
            .reasons
            .iter()
            .any(|r| r == "1 Eingabe(n) verworfen, weil sich die Lösungen nicht einig waren."));
        // Red without tests names the invalid inputs as well.
        let c = decide_confidence(&Evidence {
            tests: 0,
            invalid: 3,
            ..base
        });
        assert_eq!(c.level, ConfidenceLevel::Red);
        assert!(c
            .reasons
            .iter()
            .any(|r| r.contains("3 KI-Eingabe(n) nicht übernommen")));
    }

    #[test]
    fn redundant_outputs_are_capped() {
        let mode = CompareMode::lines(true);
        // Sheet example "0" gives "Ungültige Eingabe" too: never left out
        // and not counted for the cap.
        let inputs: Vec<String> = ["0\n", "-1\n", "-2\n", "-3\n", "-4\n", "-5\n", "4\n"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let outs: Vec<StepOutput> = inputs
            .iter()
            .map(|i| {
                let n: i64 = i.trim().parse().unwrap();
                if n <= 0 {
                    step("Ungültige Eingabe\n", 0)
                } else {
                    step(&format!("{}\n", n * 2), 0)
                }
            })
            .collect();
        let results = vec![Some(outs.clone()), Some(outs)];
        let v = vote(&mode, &[], &results, &inputs, 1, 1, 2);
        assert_eq!(v.redundant, 5 - MAX_TESTS_PER_OUTPUT);
        assert_eq!(v.dropped, 0);
        let names: Vec<&str> = v.tests.iter().map(|t| t.input.as_str()).collect();
        assert_eq!(names, vec!["0\n", "-1\n", "-2\n", "-3\n", "4\n"]);
        // Wins still count all agreeing inputs.
        assert_eq!(v.wins, vec![7, 7]);
    }

    #[test]
    fn inputs_prompt_gets_format_examples_and_limits() {
        let structure = serde_json::json!({
            "inputFormat": "eine Zahl n",
            "inputConstraints": "1 <= n <= 100",
            "outputFormat": "2n",
            "examples": [{"input": "21", "output": "42"}],
            "compareMode": "lines"
        })
        .to_string();
        let llm = MockLlm::new(scripted(
            structure,
            vec!["double"],
            r#"{"inputs": ["3", "100"]}"#,
        ));
        let r = generate_with(&llm, req(None), 2).unwrap();
        assert_eq!(r.input_constraints, "1 <= n <= 100");
        let calls = llm.calls();
        let inputs = calls.iter().find(|c| is_inputs(c)).unwrap();
        let u = &inputs.messages[1].content;
        assert!(u.contains("Output format: 2n"), "{u}");
        assert!(u.contains("Input limits (every input must respect them): 1 <= n <= 100"));
        assert!(u.contains("Example 1\nInput:\n```\n21\n```\nExpected output:\n```\n42\n```"));
    }

    #[test]
    fn inputs_outside_the_stated_limits_are_dropped() {
        let task = "Lies eine ganze Zahl n (1 <= n <= 100) und gib 2·n aus.\n\nBeispiel:\nEingabe:\n  21\nAusgabe:\n  42\n";
        let structure = serde_json::json!({
            "inputFormat": "eine Zahl n",
            "inputConstraints": "1 <= n <= 100",
            "outputFormat": "2n",
            "examples": [{"input": "21", "output": "42"}],
            "compareMode": "lines"
        })
        .to_string();
        let inputs = r#"{"inputs": ["3", "100", "101", "5000", "0", "-7"]}"#;
        let llm = MockLlm::new(scripted(structure.clone(), vec!["double"], inputs));
        let r = generate_with(&llm, req_with_text(task), 3).unwrap();
        let got: Vec<&str> = r.tests.iter().map(|t| t.input.as_str()).collect();
        assert_eq!(got, vec!["21\n", "3\n", "100\n"]);
        assert_eq!(r.stats.inputs_out_of_range, 4);
        assert_eq!(r.stats.inputs_generated, 2);
        assert_eq!(r.confidence.level, ConfidenceLevel::Green);
        // A limit the task text does not state (invented): nothing dropped.
        let llm = MockLlm::new(scripted(structure, vec!["double"], inputs));
        let r = generate_with(&llm, req(None), 3).unwrap();
        assert_eq!(r.stats.inputs_out_of_range, 0);
        assert!(r.tests.iter().any(|t| t.input == "5000\n"));
        assert!(r.tests.iter().any(|t| t.input == "101\n"));
    }

    /// Regression „summe_java“ (KI-Benchmark 1.1.1, seed 3): the model
    /// wrote the inputs 5000 and 65535, every solution summed the squares
    /// in an `int` and overflowed alike (100 % agreement), and the result
    /// was green with wrong expectations.
    #[test]
    fn suspected_int_overflow_is_dropped_and_yellow() {
        let task = "Aufgabe 3.2 - Summen\nLesen Sie eine positive ganze Zahl n ein. Berechnen Sie \
                    mit einer Schleife die Summe 1 + 2 + ... + n und die Summe der Quadrate \
                    1*1 + 2*2 + ... + n*n.\nBeispiel\nEingabe:\n4\nAusgabe:\nSumme: 10\nQuadratsumme: 30";
        let structure = serde_json::json!({
            "inputFormat": "one line with a positive whole number",
            "readsInput": true,
            "inputConstraints": "positive whole number",
            "outputFormat": "two lines",
            "examples": [{"input": "4", "output": "Summe: 10\nQuadratsumme: 30"}],
            "outputTemplates": [],
            "compareMode": "tokens"
        })
        .to_string();
        let llm = MockLlm::new(move |r: &ChatRequest, _| {
            if is_structure(r) {
                Ok(structure.clone())
            } else if is_inputs(r) {
                Ok(r#"{"inputs": ["0", "1", "100", "1000", "5000", "65535"]}"#.into())
            } else {
                Ok(java_program("summe"))
            }
        });
        let req = GenerateRequest {
            task_text: task.into(),
            language: "java".into(),
            compare_mode: None,
        };
        let r = generate_with(&llm, req, 3).unwrap();
        let got: Vec<&str> = r.tests.iter().map(|t| t.input.as_str()).collect();
        // 0 is not positive (limit), 5000 and 65535 overflow.
        assert_eq!(got, vec!["4\n", "1\n", "100\n", "1000\n"]);
        assert_eq!(
            r.tests[3].expected,
            "Summe: 500500\nQuadratsumme: 333833500\n"
        );
        assert_eq!(r.stats.inputs_out_of_range, 1);
        assert_eq!(r.stats.tests_overflow, 2);
        assert_eq!(r.confidence.level, ConfidenceLevel::Yellow);
        assert!(r.confidence.reasons.contains(&overflow_reason(2)));
    }

    #[test]
    fn overflow_suspects() {
        let sheet = ["Summe: 10\nQuadratsumme: 30\n".to_string()];
        assert!(overflow_suspect(
            "5000\n",
            "Summe: 12502500\nQuadratsumme: -1270505460\n",
            &sheet
        ));
        assert!(!overflow_suspect(
            "1000\n",
            "Summe: 500500\nQuadratsumme: 333833500\n",
            &sheet
        ));
        // Small negative results are normal (e.g. a difference).
        assert!(!overflow_suspect("3 5\n", "Differenz: -2\n", &sheet));
        // Negative inputs or negative sheet outputs: negative is expected.
        assert!(!overflow_suspect("-5000\n", "-1270505460\n", &sheet));
        assert!(!overflow_suspect(
            "7\n",
            "-1270505460\n",
            &["Ergebnis: -3000000".to_string()]
        ));
        assert!(overflow_suspect("", "Ergebnis: -2147483648.\n", &[]));
    }

    // --- Several files (1.2.0, P4) ---------------------------------------------

    const MULTI_TASK: &str = "Lies eine ganze Zahl n und gib 2·n aus. Die Klassen Rechner und \
        Main stehen jeweils in einer eigenen Datei.\n\nBeispiel:\nEingabe:\n  21\nAusgabe:\n  42\n";

    /// A Java answer of two files; `main` goes into `Main.java`.
    fn two_files(rechner: &str, main: &str) -> String {
        format!(
            "```java\n// File: {rechner}\npublic class Rechner {{ int f(int n) {{ return n; }} }}\n```\n\n\
             ```java\n// File: Main.java\npublic class Main {{\n    // {main}\n    public static void \
             main(String[] a) {{ }}\n}}\n```"
        )
    }

    fn multi_model(
        answers: Vec<String>,
    ) -> impl Fn(&ChatRequest, usize) -> Result<String, AiError> + Sync {
        let counter = Mutex::new(0usize);
        move |r, _| {
            if is_structure(r) {
                Ok(structure_json(&[("21", "42")], "lines"))
            } else if is_inputs(r) {
                Ok(r#"{"inputs": ["1", "2", "3", "7"]}"#.into())
            } else {
                let mut c = counter.lock().unwrap();
                let a = answers[*c % answers.len()].clone();
                *c += 1;
                Ok(a)
            }
        }
    }

    #[test]
    fn multi_file_task_gets_tests_from_files() {
        let llm = MockLlm::new(multi_model(vec![two_files("Rechner.java", "double")]));
        let exec = MockExec::new();
        let token = CancellationToken::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &java_req(MULTI_TASK),
            settings(3),
            &token,
            |_| {},
        ))
        .unwrap();
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Green,
            "{:?}",
            r.confidence
        );
        assert!(!r.tests.is_empty());
        assert!(r.stats.multi_file);
        let files = r.reference_files.as_ref().expect("Mehrere Dateien");
        let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["Rechner.java", "Main.java"]);
        // The single-file field holds the start file.
        assert!(r
            .reference_solution
            .as_ref()
            .unwrap()
            .contains("class Main"));
        assert!(r
            .confidence
            .reasons
            .iter()
            .any(|x| x.starts_with("Mehrere Dateien: Die Musterlösung besteht aus 2 Dateien")));
        assert!(!r.variation_suggested);
        // Compiled as files, not as one program.
        let c = exec.get();
        assert_eq!(c.file_sets.len(), 3);
        assert!(c.file_sets.iter().all(|(p, api)| p.len() == 2 && !api));
        drop(c);
        // Solution requests: multi-file prefill, no stop.
        let solution = llm
            .calls()
            .into_iter()
            .find(|c| prompts::is_step(&c.messages, "one ```java code block per file"))
            .expect("Mehrdatei-Lösung");
        assert_eq!(solution.prefill.as_deref(), Some("```java\n// File: "));
        assert!(solution.stop.is_empty());
        assert_eq!(solution.max_tokens, SOLUTION_MAX_TOKENS);
        assert!(solution.messages[1]
            .content
            .contains("Classes that go into files of their own: `Rechner`, `Main`"));
        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(v["referenceFiles"][1]["path"], "Main.java");
    }

    #[test]
    fn single_file_tasks_keep_their_requests_and_results() {
        let llm = MockLlm::new(scripted(
            structure_json(&[("21", "42")], "lines"),
            vec!["double"],
            r#"{"inputs": ["1", "2", "3"]}"#,
        ));
        let exec = MockExec::new();
        let token = CancellationToken::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &req(None),
            settings(3),
            &token,
            |_| {},
        ))
        .unwrap();
        assert!(!r.stats.multi_file);
        assert!(r.reference_files.is_none());
        assert!(exec.get().file_sets.is_empty());
        let v = serde_json::to_value(&r).unwrap();
        assert!(v.get("referenceFiles").is_none());
        for c in llm.calls().iter().filter(|c| c.prefill.is_some()) {
            assert_eq!(c.prefill.as_deref(), Some("```python\n"));
            assert_eq!(c.stop, vec![prompts::CODE_STOP.to_string()]);
            assert_eq!(c.max_tokens, SOLUTION_MAX_TOKENS);
        }
    }

    #[test]
    fn invalid_paths_and_two_mains_are_repaired() {
        // First round: an invalid path, two classes with main, a good one;
        // the repairs bring good answers.
        let two_mains = "```java\n// File: A.java\npublic class A { public static void main(String[] x) {} }\n```\n```java\n// File: B.java\npublic class B { public static void main(String[] x) {} }\n```".to_string();
        let llm = MockLlm::new(multi_model(vec![
            two_files("../Rechner.java", "double"),
            two_mains,
            two_files("Rechner.java", "double"),
            two_files("Rechner.java", "double"),
            two_files("Rechner.java", "double"),
        ]));
        let r = generate_with(&llm, java_req(MULTI_TASK), 3).unwrap();
        assert_eq!(r.stats.solutions_passed, 3, "{:?}", r.confidence);
        assert_eq!(r.stats.solutions_repaired, 2);
        let repairs: Vec<String> = llm
            .calls()
            .into_iter()
            .filter(|c| c.prefill.is_some() && c.messages.len() > 2)
            .map(|c| c.messages[3].content.clone())
            .collect();
        assert_eq!(repairs.len(), 2);
        assert!(repairs
            .iter()
            .any(|m| m.contains("Invalid file path `../Rechner.java`")));
        assert!(repairs
            .iter()
            .any(|m| m.contains(multi_file::NO_SINGLE_START)
                && m.contains("public static void main")));
        assert!(repairs
            .iter()
            .all(|m| m.ends_with("each starting with its `// File:` line.")));
    }

    #[test]
    fn multi_file_class_task_gets_test_programs() {
        let text = "Erstellen Sie die Klassen Student und Kurs jeweils in einer eigenen Datei. \
                    Die Klasse Kurs hat die Methode anzahl(), die die Zahl der Studenten \
                    zurückgibt.";
        let answer = "```java\n// File: Student.java\npublic class Student { }\n```\n```java\n// File: Kurs.java\n// rev\npublic class Kurs { }\n```".to_string();
        let programs = blocks("java", &["call:Uni", "call:abc", "call:xy"]);
        let counter = Mutex::new(0usize);
        let llm = MockLlm::new(move |r: &ChatRequest, _| {
            if is_programs(r) {
                return Ok(programs.clone());
            }
            assert!(is_api_solution(r), "unexpected request");
            *counter.lock().unwrap() += 1;
            Ok(answer.clone())
        });
        let exec = MockExec::new();
        let token = CancellationToken::new();
        let r = block_on(generate(
            &llm,
            &exec,
            &java_req(text),
            settings(3),
            &token,
            |_| {},
        ))
        .unwrap();
        assert_eq!(r.task_kind, TaskKind::Api);
        assert_eq!(
            r.confidence.level,
            ConfidenceLevel::Green,
            "{:?}",
            r.confidence
        );
        assert_eq!(r.tests[0].expected, "inU\n");
        assert_eq!(r.reference_files.as_ref().map(Vec::len), Some(2));
        let c = exec.get();
        assert_eq!(c.file_sets.len(), 3);
        assert!(c.file_sets.iter().all(|(_, api)| *api));
    }

    #[test]
    fn solution_scale_grows_with_the_files() {
        let l = |n: usize| FileLayout {
            units: (0..n).map(|i| format!("K{i}")).collect(),
            own_files: true,
            ..FileLayout::default()
        };
        assert_eq!(solution_scale(None), 1.0);
        assert_eq!(solution_scale(Some(&l(2))), 1.6);
        assert_eq!(solution_scale(Some(&l(3))), 2.2);
        assert_eq!(solution_scale(Some(&l(8))), 2.5);
    }

    #[test]
    fn multi_file_answer_cut_off_in_prose_is_complete() {
        // Complete files, then an explanation up to the token limit: used
        // as it is. Cut off inside a file: repaired as too long.
        let complete = format!(
            "{}\n\nErklärung: Die Klasse Rechner … CUT_AT_LIMIT",
            two_files("Rechner.java", "double")
        );
        let cut = "```java\n// File: Rechner.java\npublic class Rechner { CUT_AT_LIMIT".to_string();
        let llm = MockLlm::new(multi_model(vec![
            complete.clone(),
            cut.clone(),
            cut,
            two_files("Rechner.java", "double"),
            two_files("Rechner.java", "double"),
        ]));
        let r = generate_with(&llm, java_req(MULTI_TASK), 3).unwrap();
        assert_eq!(r.stats.solutions_passed, 3, "{:?}", r.confidence);
        assert_eq!(r.stats.solutions_repaired, 2);
        let repairs: Vec<String> = llm
            .calls()
            .into_iter()
            .filter(|c| c.prefill.is_some() && c.messages.len() > 2)
            .map(|c| c.messages[3].content.clone())
            .collect();
        assert_eq!(repairs.len(), 2);
        assert!(repairs
            .iter()
            .all(|m| m.starts_with(prompts::TRUNCATED_REPAIR)));
    }

    #[test]
    fn multi_file_answer_cut_off_between_files_is_truncated() {
        // One closed file, then prose up to the limit: Main is missing, so
        // the answer counts as cut off (repaired as too long).
        let half = "```java\n// File: Rechner.java\npublic class Rechner { }\n```\nNun die Klasse Main: CUT_AT_LIMIT".to_string();
        let llm = MockLlm::new(multi_model(vec![
            half.clone(),
            half,
            two_files("Rechner.java", "double"),
        ]));
        let r = generate_with(&llm, java_req(MULTI_TASK), 3).unwrap();
        let repairs: Vec<String> = llm
            .calls()
            .into_iter()
            .filter(|c| c.prefill.is_some() && c.messages.len() > 2)
            .map(|c| c.messages[3].content.clone())
            .collect();
        assert_eq!(repairs.len(), 2, "{:?}", r.confidence);
        assert!(repairs
            .iter()
            .all(|m| m.starts_with(prompts::TRUNCATED_REPAIR)));
    }
}
