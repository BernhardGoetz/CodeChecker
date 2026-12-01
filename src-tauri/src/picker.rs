//! File selection in the backend (audit 2, I5).
//!
//! The webview never passes file paths: the backend opens the system file
//! dialog itself (`tauri-plugin-dialog` from Rust; the webview has no
//! dialog permission) and returns only an opaque token plus the chosen file
//! names (for display). The import commands take the token, which maps to
//! the paths and to what they were picked for. A script in the webview
//! (e.g. after an XSS) can therefore only import files the user chose in
//! the dialog for exactly that purpose.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// What the files are picked for (determines dialog filter and which
/// import command accepts the token).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PickKind {
    /// One task sheet (image, PDF, DOCX).
    TaskDocument,
    /// One `.gguf` file ("Anderes Modell importieren").
    Model,
    /// One or more `.gguf` files for a catalog entry (all parts).
    ModelParts,
    /// One or more source files of a submission (`.java`, `.py`).
    SourceFiles,
    /// The folder of a submission (read recursively, see `sources_import`).
    SourceFolder,
    /// A ZIP file with a submission (read in memory only).
    SourceZip,
    /// Files, folders or a ZIP dropped onto the window. Only the backend
    /// creates such selections (from the window's drag-and-drop event).
    Dropped,
}

impl PickKind {
    /// Selections of these kinds are submissions (`import_sources`).
    pub const SOURCES: [PickKind; 4] = [
        PickKind::SourceFiles,
        PickKind::SourceFolder,
        PickKind::SourceZip,
        PickKind::Dropped,
    ];
}

/// Answer of the dialog command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Picked {
    pub token: String,
    pub file_names: Vec<String>,
}

/// A selection: paths, purpose, catalog entry (for [`PickKind::ModelParts`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    pub kind: PickKind,
    pub catalog_id: Option<String>,
    pub paths: Vec<PathBuf>,
}

struct Entry {
    token: String,
    created: Instant,
    selection: Selection,
}

/// Selections are kept for a while (an unknown model needs a second call
/// after "Trotzdem importieren"), at most [`MAX_ENTRIES`].
pub const TTL: Duration = Duration::from_secs(60 * 60);
pub const MAX_ENTRIES: usize = 8;
/// Source selections (dialog or drag and drop) are imported right away;
/// at most this many are kept, so repeated drops never push out a model
/// import waiting for „Trotzdem importieren“.
pub const MAX_SOURCE_ENTRIES: usize = 2;

/// Token → selection; pure apart from the clock, unit-tested.
#[derive(Default)]
pub struct Store {
    entries: VecDeque<Entry>,
}

impl Store {
    pub const fn new() -> Self {
        Store {
            entries: VecDeque::new(),
        }
    }

    pub fn insert(&mut self, token: String, selection: Selection, now: Instant) -> Picked {
        self.entries
            .retain(|e| now.saturating_duration_since(e.created) < TTL);
        if PickKind::SOURCES.contains(&selection.kind) {
            let is_source = |e: &Entry| PickKind::SOURCES.contains(&e.selection.kind);
            while self.entries.iter().filter(|e| is_source(e)).count() >= MAX_SOURCE_ENTRIES {
                let oldest = self
                    .entries
                    .iter()
                    .position(is_source)
                    .expect("counted above");
                self.entries.remove(oldest);
            }
        }
        while self.entries.len() >= MAX_ENTRIES {
            self.entries.pop_front();
        }
        let file_names = selection
            .paths
            .iter()
            .map(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            })
            .collect();
        self.entries.push_back(Entry {
            token: token.clone(),
            created: now,
            selection,
        });
        Picked { token, file_names }
    }

    /// The selection behind `token` if it was made for one of `kinds`.
    pub fn get(&self, token: &str, kinds: &[PickKind], now: Instant) -> Result<Selection, String> {
        let entry = self
            .entries
            .iter()
            .find(|e| e.token == token && now.saturating_duration_since(e.created) < TTL)
            .ok_or_else(|| {
                "Die Dateiauswahl ist abgelaufen. Bitte die Datei erneut auswählen.".to_string()
            })?;
        if !kinds.contains(&entry.selection.kind) {
            return Err("Die Dateiauswahl passt nicht zu dieser Aktion.".into());
        }
        Ok(entry.selection.clone())
    }
}

static STORE: Mutex<Store> = Mutex::new(Store::new());

fn token() -> Result<String, String> {
    let mut buf = [0u8; 16];
    getrandom::fill(&mut buf).map_err(|e| format!("Zufallszahlen nicht verfügbar: {e}"))?;
    Ok(crate::ai::hex(&buf))
}

/// Remembers a selection and returns its token.
pub fn remember(selection: Selection) -> Result<Picked, String> {
    let token = token()?;
    let mut store = STORE.lock().map_err(|e| e.to_string())?;
    Ok(store.insert(token, selection, Instant::now()))
}

/// The selection behind `token` (made for one of `kinds`).
pub fn selection(token: &str, kinds: &[PickKind]) -> Result<Selection, String> {
    STORE
        .lock()
        .map_err(|e| e.to_string())?
        .get(token, kinds, Instant::now())
}

/// Dialog title and filter for `kind`; `model_name` for model parts. A
/// folder dialog has no filter (empty list).
pub fn dialog_spec(
    kind: PickKind,
    model_name: Option<&str>,
) -> (String, &'static str, Vec<&'static str>) {
    match kind {
        PickKind::TaskDocument => (
            "Aufgabenblatt öffnen".into(),
            "Aufgabenblatt (Bild, PDF, Word)",
            crate::docs::EXTENSIONS.to_vec(),
        ),
        PickKind::Model => (
            "KI-Modell importieren".into(),
            "KI-Modell (GGUF)",
            vec!["gguf"],
        ),
        PickKind::ModelParts => (
            format!(
                "{} importieren (alle Teile auswählen)",
                model_name.unwrap_or("KI-Modell")
            ),
            "KI-Modell (GGUF)",
            vec!["gguf"],
        ),
        PickKind::SourceFiles => (
            "Quelltext-Dateien öffnen".into(),
            "Quelltext (Java, Python)",
            crate::runner::languages::LANGUAGES
                .iter()
                .flat_map(|l| l.extensions.iter().copied())
                .collect(),
        ),
        PickKind::SourceFolder => ("Ordner der Abgabe öffnen".into(), "", Vec::new()),
        PickKind::SourceZip => ("ZIP-Datei öffnen".into(), "ZIP-Archiv", vec!["zip"]),
        PickKind::Dropped => ("Abgabe öffnen".into(), "", Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sel(kind: PickKind, paths: &[&str]) -> Selection {
        Selection {
            kind,
            catalog_id: None,
            paths: paths.iter().map(PathBuf::from).collect(),
        }
    }

    #[test]
    fn tokens_map_to_their_selection_and_purpose() {
        let mut store = Store::new();
        let t0 = Instant::now();
        let picked = store.insert(
            "a".into(),
            sel(PickKind::TaskDocument, &["/x/Blatt 3.pdf"]),
            t0,
        );
        assert_eq!(picked.file_names, vec!["Blatt 3.pdf"]);
        let json = serde_json::to_value(&picked).unwrap();
        assert_eq!(json["fileNames"][0], "Blatt 3.pdf");
        assert_eq!(
            store.get("a", &[PickKind::TaskDocument], t0).unwrap().paths,
            vec![PathBuf::from("/x/Blatt 3.pdf")]
        );
        // Wrong purpose, unknown token, expired.
        let e = store.get("a", &[PickKind::Model], t0).unwrap_err();
        assert!(e.contains("passt nicht"), "{e}");
        assert!(store.get("b", &[PickKind::TaskDocument], t0).is_err());
        let e = store
            .get("a", &[PickKind::TaskDocument], t0 + TTL)
            .unwrap_err();
        assert!(e.contains("abgelaufen"), "{e}");
        // Reusable within the TTL (second call after "Trotzdem importieren").
        assert!(store.get("a", &[PickKind::TaskDocument], t0).is_ok());
    }

    #[test]
    fn store_is_bounded() {
        let mut store = Store::new();
        let t0 = Instant::now();
        for i in 0..MAX_ENTRIES + 3 {
            store.insert(format!("t{i}"), sel(PickKind::Model, &["/m.gguf"]), t0);
        }
        assert_eq!(store.entries.len(), MAX_ENTRIES);
        assert!(store.get("t0", &[PickKind::Model], t0).is_err());
        assert!(store
            .get(&format!("t{}", MAX_ENTRIES + 2), &[PickKind::Model], t0)
            .is_ok());
    }

    #[test]
    fn dialog_filters() {
        let (title, _, ext) = dialog_spec(PickKind::TaskDocument, None);
        assert_eq!(title, "Aufgabenblatt öffnen");
        assert_eq!(ext, crate::docs::EXTENSIONS);
        let (title, _, ext) = dialog_spec(PickKind::ModelParts, Some("Qwen 7B"));
        assert_eq!(title, "Qwen 7B importieren (alle Teile auswählen)");
        assert_eq!(ext, ["gguf"]);
        let json = serde_json::to_string(&PickKind::ModelParts).unwrap();
        assert_eq!(json, "\"modelParts\"");
    }

    #[test]
    fn source_dialogs() {
        let (title, _, ext) = dialog_spec(PickKind::SourceFiles, None);
        assert_eq!(title, "Quelltext-Dateien öffnen");
        assert_eq!(ext, ["py", "java"]);
        let (_, _, ext) = dialog_spec(PickKind::SourceFolder, None);
        assert!(ext.is_empty());
        let (_, _, ext) = dialog_spec(PickKind::SourceZip, None);
        assert_eq!(ext, ["zip"]);
        for (kind, name) in [
            (PickKind::SourceFiles, "\"sourceFiles\""),
            (PickKind::SourceFolder, "\"sourceFolder\""),
            (PickKind::SourceZip, "\"sourceZip\""),
        ] {
            assert_eq!(serde_json::to_string(&kind).unwrap(), name);
        }
        // A source token is not accepted by other imports and vice versa.
        let mut store = Store::new();
        let t0 = Instant::now();
        store.insert("s".into(), sel(PickKind::SourceZip, &["/a.zip"]), t0);
        assert!(store.get("s", &PickKind::SOURCES, t0).is_ok());
        assert!(store.get("s", &[PickKind::TaskDocument], t0).is_err());
        store.insert("d".into(), sel(PickKind::TaskDocument, &["/a.pdf"]), t0);
        assert!(store.get("d", &PickKind::SOURCES, t0).is_err());
    }

    #[test]
    fn drops_never_push_out_other_selections() {
        let mut store = Store::new();
        let t0 = Instant::now();
        store.insert("model".into(), sel(PickKind::Model, &["/m.gguf"]), t0);
        for i in 0..MAX_ENTRIES * 2 {
            store.insert(format!("drop{i}"), sel(PickKind::Dropped, &["/x"]), t0);
        }
        assert!(store.get("model", &[PickKind::Model], t0).is_ok());
        let last = format!("drop{}", MAX_ENTRIES * 2 - 1);
        assert!(store.get(&last, &PickKind::SOURCES, t0).is_ok());
        assert!(store.get("drop0", &PickKind::SOURCES, t0).is_err());
        assert_eq!(store.entries.len(), 1 + MAX_SOURCE_ENTRIES);
    }
}
