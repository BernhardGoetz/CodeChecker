//! Local AI: llama.cpp sidecar (`llama`), model management (`models`), the
//! test generation pipeline (`pipeline`, `prompts`) and corrections of
//! OCR text (`ocr_fix`).
//!
//! Everything runs on this machine; the only network access is the model
//! download from huggingface.co (`models`).

pub mod api_task;
pub mod api_tests;
pub mod eta;
pub mod gguf;
pub mod limits;
pub mod llama;
pub mod models;
pub mod multi_file;
pub mod no_input;
pub mod ocr_fix;
pub mod pipeline;
pub mod prompts;
pub mod variation;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use serde::Serialize;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, thiserror::Error)]
pub enum AiError {
    #[error(
        "KI-Laufzeit nicht gefunden ({0}). Bitte den Code-Prüfer neu installieren; in \
         Entwickler-Builds llama-server mit „scripts/fetch-llama-server.sh“ holen oder \
         CODE_PRUEFER_LLAMA_SERVER setzen."
    )]
    RuntimeMissing(String),
    #[error("Die KI-Laufzeit konnte nicht gestartet werden: {0}")]
    Start(String),
    #[error("Fehler bei der Anfrage an die KI-Laufzeit: {0}")]
    Http(String),
    #[error("Abgebrochen.")]
    Cancelled,
    /// The AI runtime crashed, hung or became unreachable during a request
    /// (see [`RuntimeFault`]).
    #[error("{0}")]
    Runtime(RuntimeFailure),
    #[error("{0}")]
    Other(String),
}

impl AiError {
    /// Errors after which a run cannot continue: cancel, a failed start of
    /// the runtime and a runtime failure (the runtime is gone; the step
    /// was already repeated once after a restart, or it was stopped on
    /// purpose). Every other error only affects one solution or step.
    pub fn ends_run(&self) -> bool {
        matches!(
            self,
            AiError::Cancelled | AiError::Runtime(_) | AiError::Start(_)
        )
    }

    /// Priority when several errors of one run compete for the message:
    /// runtime failures first, then other errors, cancel last.
    pub fn priority(&self) -> u8 {
        match self {
            AiError::Runtime(_) => 2,
            AiError::Cancelled => 0,
            _ => 1,
        }
    }

    /// Whether `self` should replace `old` as the run's error (see
    /// [`AiError::priority`]; on a tie the first error stays).
    pub fn outranks(&self, old: &AiError) -> bool {
        self.priority() > old.priority()
    }
}

/// What went wrong with the AI runtime (llama-server).
#[derive(Debug, Clone, PartialEq)]
pub enum RuntimeFault {
    /// The process ended by itself (or was killed by the system).
    Crashed {
        /// Exit code (Windows: NTSTATUS as i32), if any.
        code: Option<i32>,
        /// Unix signal that ended it, if any.
        signal: Option<i32>,
        /// German explanation (may be empty).
        explanation: String,
        /// Last lines of its log (at most 5 of at most 200 characters,
        /// redacted).
        log_tail: Vec<String>,
    },
    /// It did not answer for `silent_secs` and was killed.
    Hung { silent_secs: u64, what: HangKind },
    /// The connection was refused (nothing listens on the port).
    Unreachable,
    /// The connection broke during the request.
    ConnectionLost(String),
    /// The app stopped it on purpose (model deleted or imported, app
    /// exit): no restart.
    Stopped,
}

/// Which check found a hang.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HangKind {
    /// `/health` did not answer.
    Http,
    /// Requests ran, but `/slots` showed no progress (or did not answer).
    Inference,
}

impl RuntimeFault {
    /// Whether a restart and one repetition of the step may help.
    pub fn retriable(&self) -> bool {
        !matches!(self, RuntimeFault::Stopped)
    }

    /// Short kind for the log file.
    pub fn kind(&self) -> &'static str {
        match self {
            RuntimeFault::Crashed { .. } => "abgestürzt",
            RuntimeFault::Hung {
                what: HangKind::Http,
                ..
            } => "hängt (HTTP)",
            RuntimeFault::Hung {
                what: HangKind::Inference,
                ..
            } => "hängt (Inferenz)",
            RuntimeFault::Unreachable => "nicht erreichbar",
            RuntimeFault::ConnectionLost(_) => "Verbindung unterbrochen",
            RuntimeFault::Stopped => "beendet",
        }
    }
}

impl std::fmt::Display for RuntimeFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuntimeFault::Crashed {
                code,
                signal,
                explanation,
                log_tail,
            } => {
                let how = match (code, signal) {
                    (Some(c), _) if *c < 0 => format!("Exit-Code 0x{:08X}", *c as u32),
                    (Some(c), _) => format!("Exit-Code {c}"),
                    (None, Some(s)) => format!("Signal {s}"),
                    (None, None) => "Exit-Code unbekannt".into(),
                };
                let mut text = format!("Die KI-Laufzeit ist abgestürzt ({how}).");
                if !explanation.is_empty() {
                    text.push(' ');
                    text.push_str(explanation);
                }
                if !log_tail.is_empty() {
                    text.push('\n');
                    text.push_str(&log_tail.join("\n"));
                }
                f.write_str(&text)
            }
            RuntimeFault::Hung { silent_secs, .. } => write!(
                f,
                "Die KI-Laufzeit antwortet seit {silent_secs} s nicht mehr und wurde beendet."
            ),
            RuntimeFault::Unreachable => {
                f.write_str("Die KI-Laufzeit ist nicht erreichbar (Verbindung abgelehnt).")
            }
            RuntimeFault::ConnectionLost(_) => {
                f.write_str("Die Verbindung zur KI-Laufzeit wurde unterbrochen.")
            }
            RuntimeFault::Stopped => f.write_str("Die KI-Laufzeit wurde beendet."),
        }
    }
}

/// A runtime fault of one step, and whether the step was already repeated
/// after a restart.
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeFailure {
    pub fault: RuntimeFault,
    pub retried: bool,
}

/// Appended when the repetition after a restart failed, too.
pub const RETRIED_NOTE: &str = "Die KI-Laufzeit wurde neu gestartet und der Schritt einmal \
     wiederholt – ohne Erfolg. Bitte erneut starten; Details in der Logdatei (KI-Modell → \
     Log-Ordner öffnen).";

impl std::fmt::Display for RuntimeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.retried {
            write!(f, "{}\n{RETRIED_NOTE}", self.fault)
        } else {
            write!(f, "{}", self.fault)
        }
    }
}

impl Serialize for AiError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

/// Kind of an AI operation: `cancel_variations` cancels only variation
/// checks, `cancel_ai` everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationKind {
    General,
    Variation,
}

/// Cancellation tokens of the AI operations in flight (test generation,
/// OCR correction, model download, variation check); `cancel_ai` cancels
/// all of them.
static OPERATIONS: Mutex<Vec<(u64, OperationKind, CancellationToken)>> = Mutex::new(Vec::new());
static NEXT_OP: AtomicU64 = AtomicU64::new(1);

/// A registered operation; deregisters itself when dropped.
pub struct Operation {
    id: u64,
    pub token: CancellationToken,
}

impl Operation {
    pub fn start() -> Self {
        Self::start_kind(OperationKind::General)
    }

    pub fn start_kind(kind: OperationKind) -> Self {
        let id = NEXT_OP.fetch_add(1, Ordering::Relaxed);
        let token = CancellationToken::new();
        if let Ok(mut ops) = OPERATIONS.lock() {
            ops.push((id, kind, token.clone()));
        }
        Operation { id, token }
    }
}

impl Drop for Operation {
    fn drop(&mut self) {
        if let Ok(mut ops) = OPERATIONS.lock() {
            ops.retain(|(id, _, _)| *id != self.id);
        }
    }
}

/// Cancels every running AI operation. Returns how many were running.
pub fn cancel_all() -> usize {
    cancel_where(|_| true)
}

/// Cancels the running operations of one kind (e.g. only variation checks,
/// llama-server keeps running). Returns how many were running.
pub fn cancel_kind(kind: OperationKind) -> usize {
    cancel_where(|k| k == kind)
}

fn cancel_where(pred: impl Fn(OperationKind) -> bool) -> usize {
    OPERATIONS
        .lock()
        .map(|ops| {
            let mut n = 0;
            for (_, _, t) in ops.iter().filter(|(_, k, _)| pred(*k)) {
                t.cancel();
                n += 1;
            }
            n
        })
        .unwrap_or(0)
}

/// Lower-case hex encoding.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The operation tests cancel globally; they must not overlap.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn operations_register_and_cancel() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let a = Operation::start();
        let b = Operation::start();
        assert!(cancel_all() >= 2);
        assert!(a.token.is_cancelled() && b.token.is_cancelled());
        let id = a.id;
        drop(a);
        assert!(!OPERATIONS.lock().unwrap().iter().any(|(i, _, _)| *i == id));
    }

    #[test]
    fn cancel_kind_only_hits_that_kind() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let general = Operation::start();
        let variation = Operation::start_kind(OperationKind::Variation);
        assert!(cancel_kind(OperationKind::Variation) >= 1);
        assert!(variation.token.is_cancelled());
        assert!(!general.token.is_cancelled());
    }

    #[test]
    fn hex_is_lowercase() {
        assert_eq!(hex(&[0, 0xab, 0x10]), "00ab10");
    }

    #[test]
    fn runtime_errors_end_the_run_and_win_over_others() {
        let crash = AiError::Runtime(RuntimeFailure {
            fault: RuntimeFault::Crashed {
                code: Some(0xC000_0005_u32 as i32),
                signal: None,
                explanation: "Speicherzugriffsfehler.".into(),
                log_tail: vec!["zeile".into()],
            },
            retried: false,
        });
        assert!(crash.ends_run());
        assert!(AiError::Cancelled.ends_run());
        assert!(AiError::Start("x".into()).ends_run());
        assert!(!AiError::Http("x".into()).ends_run());
        assert!(!AiError::Other("x".into()).ends_run());
        assert!(crash.outranks(&AiError::Http("x".into())));
        assert!(crash.outranks(&AiError::Cancelled));
        assert!(AiError::Http("x".into()).outranks(&AiError::Cancelled));
        assert!(!AiError::Http("y".into()).outranks(&AiError::Http("x".into())));
        assert!(!AiError::Http("y".into()).outranks(&crash));
        assert_eq!(
            crash.to_string(),
            "Die KI-Laufzeit ist abgestürzt (Exit-Code 0xC0000005). Speicherzugriffsfehler.\nzeile"
        );
    }

    #[test]
    fn runtime_fault_texts() {
        let t = |fault: RuntimeFault| {
            RuntimeFailure {
                fault,
                retried: false,
            }
            .to_string()
        };
        assert_eq!(
            t(RuntimeFault::Crashed {
                code: None,
                signal: Some(9),
                explanation: String::new(),
                log_tail: vec![],
            }),
            "Die KI-Laufzeit ist abgestürzt (Signal 9)."
        );
        assert_eq!(
            t(RuntimeFault::Crashed {
                code: Some(3),
                signal: None,
                explanation: String::new(),
                log_tail: vec![],
            }),
            "Die KI-Laufzeit ist abgestürzt (Exit-Code 3)."
        );
        assert_eq!(
            t(RuntimeFault::Hung {
                silent_secs: 120,
                what: HangKind::Http
            }),
            "Die KI-Laufzeit antwortet seit 120 s nicht mehr und wurde beendet."
        );
        assert_eq!(
            t(RuntimeFault::Unreachable),
            "Die KI-Laufzeit ist nicht erreichbar (Verbindung abgelehnt)."
        );
        assert_eq!(
            t(RuntimeFault::ConnectionLost("reset".into())),
            "Die Verbindung zur KI-Laufzeit wurde unterbrochen."
        );
        let retried = RuntimeFailure {
            fault: RuntimeFault::Unreachable,
            retried: true,
        }
        .to_string();
        assert!(retried.starts_with("Die KI-Laufzeit ist nicht erreichbar"));
        assert!(retried.contains("neu gestartet und der Schritt einmal wiederholt – ohne Erfolg"));
        assert!(retried.contains("KI-Modell → Log-Ordner öffnen"));
        assert!(!RuntimeFault::Stopped.retriable());
        assert!(RuntimeFault::Unreachable.retriable());
    }

    #[test]
    fn errors_are_german_strings() {
        let v = serde_json::to_value(AiError::Cancelled).unwrap();
        assert_eq!(v, "Abgebrochen.");
        assert!(AiError::RuntimeMissing("x".into())
            .to_string()
            .starts_with("KI-Laufzeit nicht gefunden"));
    }
}
