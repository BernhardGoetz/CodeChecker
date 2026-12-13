//! Code-Prüfer: Tauri backend.

pub mod ai;
pub mod app_update;
pub mod applog;
pub mod docker_detect;
pub mod docs;
pub mod engine;
pub mod picker;
pub mod podman_setup;
pub mod proc_guard;
pub mod runner;
pub mod sources_import;

use tauri::{ipc::Channel, AppHandle, Emitter, Manager, RunEvent, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use runner::{docker, images, languages, RunReport, RunRequest, RunnerError};

/// Event name for progress updates during a run (image pull, phases).
pub const PROGRESS_EVENT: &str = "run-progress";
/// Event name for status messages while the container engine starts.
pub const ENGINE_EVENT: &str = "engine-progress";
/// Event name for progress while images are prepared or updated.
pub const IMAGES_EVENT: &str = "images-progress";
/// Event name for progress while a task document is imported.
pub const DOCS_EVENT: &str = "docs-progress";
/// Event name for test generation progress.
pub const AI_EVENT: &str = "ai-progress";
/// Event name for OCR correction progress.
pub const OCR_FIX_EVENT: &str = "ocr-fix-progress";
/// Event name for variation check progress.
pub const VARIATION_EVENT: &str = "variation-progress";
/// Event name for model download/import progress.
pub const MODELS_EVENT: &str = "models-progress";
/// Event name for files, folders or a ZIP dropped onto the window (payload:
/// [`picker::Picked`], the token is for `import_sources`).
pub const SOURCES_DROPPED_EVENT: &str = "sources-dropped";
/// Event name while something is dragged over the window (payload: `true`
/// on enter, `false` on leave or drop).
pub const SOURCES_DRAG_EVENT: &str = "sources-drag";

#[tauri::command]
async fn docker_status() -> docker_detect::DockerStatus {
    docker_detect::detect().await
}

#[tauri::command]
fn get_engine() -> engine::EngineChoice {
    engine::current()
}

/// Confirms the one-time notice „Ab 1.2.0 nutzt der Code-Prüfer Podman“.
#[tauri::command]
fn acknowledge_engine_notice() -> Result<engine::EngineChoice, String> {
    engine::acknowledge_migration()
}

/// Windows: installs Podman from the bundled MSI (per user, no
/// administrator rights) and returns a German result message.
#[tauri::command]
async fn install_podman() -> Result<String, String> {
    let dir = engine::config_dir()
        .ok_or_else(|| "Konfigurationsordner ist nicht bekannt.".to_string())?;
    match podman_setup::install(dir).await? {
        podman_setup::Installed::Done => Ok(
            "Podman wurde installiert. Die Podman-Maschine wird beim ersten Prüfen eingerichtet \
             (einmalig, kann einige Minuten dauern)."
                .to_string(),
        ),
        podman_setup::Installed::RestartRequired => Ok(
            "Podman wurde installiert. Windows verlangt einen Neustart; bitte den Computer neu \
             starten."
                .to_string(),
        ),
    }
}

/// Updates an installed Podman older than 6.2 from the bundled MSI where it
/// is installed (per user, or for all users after a UAC prompt) and checks
/// that the `podman` the app uses now is new enough. `Ok(Some(text))`:
/// Windows wants a restart first.
async fn upgrade_podman_inner() -> Result<Option<String>, String> {
    let dir = engine::config_dir()
        .ok_or_else(|| "Konfigurationsordner ist nicht bekannt.".to_string())?;
    engine::stop_machine().await;
    if podman_setup::upgrade_installed(dir).await? == podman_setup::Installed::RestartRequired {
        return Ok(Some(
            "Podman wurde aktualisiert. Windows verlangt einen Neustart; bitte den Computer neu \
             starten."
                .to_string(),
        ));
    }
    let path = engine::podman_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "podman".into());
    match engine::podman_version().await {
        Some(v) if v >= podman_setup::MIN_PODMAN => Ok(None),
        Some(v) => Err(format!(
            "Nach der Aktualisierung meldet {path} noch Podman {}. Bitte ältere \
             Podman-Installationen unter „Einstellungen → Apps“ entfernen.",
            podman_setup::version_text(v)
        )),
        None => Err(format!(
            "Nach der Aktualisierung antwortet {path} nicht auf „--version“."
        )),
    }
}

/// „Podman auf 6.2.1 aktualisieren“ (after the user confirmed): see
/// [`upgrade_podman_inner`]. Returns a German result message.
#[tauri::command]
async fn upgrade_podman() -> Result<String, String> {
    if let Some(restart) = upgrade_podman_inner().await? {
        return Ok(restart);
    }
    let v = engine::podman_version()
        .await
        .map(podman_setup::version_text)
        .unwrap_or_default();
    Ok(format!(
        "Podman wurde auf Version {v} aktualisiert. Funktionieren danach die Grenzen der \
         Prüf-Container nicht (Podman-Maschine aus der alten Version), bitte „Podman-Umgebung \
         reparieren“ wählen."
    ))
}

/// „Podman-Umgebung reparieren“ (after the user confirmed that the Podman
/// machine is re-created): on Windows first upgrades an older Podman from
/// the bundled installer, then re-creates the machine (rootful as last
/// resort), reloads the bundled images and probes the limits. Returns a
/// German result message.
#[tauri::command]
async fn repair_podman(app: AppHandle) -> Result<String, String> {
    let emit = {
        let app = app.clone();
        move |m: String| {
            let _ = app.emit(ENGINE_EVENT, m);
        }
    };
    // Podman < 6.2 (e.g. 5.8 from an earlier test build or winget) is first
    // updated from the bundled MSI where it is installed: per user without,
    // for all users with an administrator prompt (never a second Podman next
    // to it). A failed update is reported, the repair still runs.
    let mut note = String::new();
    if let Some(old) = podman_setup::outdated()
        .await
        .filter(|o| o.upgrade_available)
    {
        emit(format!(
            "Podman {} wird auf Version {} aktualisiert …",
            old.found, old.target
        ));
        match upgrade_podman_inner().await {
            Ok(Some(restart)) => return Ok(restart),
            Ok(None) => {}
            Err(e) => {
                note = format!(
                    "Podman {} konnte nicht auf {} aktualisiert werden ({e}). ",
                    old.found, old.target
                )
            }
        }
    }
    let done = match engine::repair(emit)
        .await
        .map_err(|e| format!("{note}{e}"))?
    {
        engine::Repaired::Recreated => "Die Podman-Umgebung wurde neu angelegt. Die Grenzen der \
             Prüf-Container funktionieren."
            .to_string(),
        engine::Repaired::Rootful => "Die Podman-Umgebung wurde neu angelegt und läuft jetzt \
             „rootful“; die Grenzen der Prüf-Container funktionieren. Die Programme laufen \
             weiterhin als eingeschränkter Benutzer ohne Netzwerk."
            .to_string(),
    };
    Ok(format!("{note}{done}"))
}

/// Starts Podman (if it is not reachable yet), waits for its API and
/// returns the resulting status.
#[tauri::command]
async fn start_engine(app: AppHandle) -> Result<docker_detect::DockerStatus, String> {
    engine::start(|message| {
        let _ = app.emit(ENGINE_EVENT, message);
    })
    .await?;
    Ok(docker_detect::detect().await)
}

#[tauri::command]
fn list_languages() -> Vec<languages::LanguageInfo> {
    languages::infos()
}

/// Checks and plans source files like a run would (paths, limits, start
/// class/file, warnings), without the engine; for the editor. Async, so
/// up to 1 MB of code is analysed off the main thread.
#[tauri::command]
async fn inspect_sources(
    language: String,
    files: Vec<runner::sources::SourceFile>,
    entry: Option<String>,
) -> runner::project::SourcesInfo {
    runner::project::inspect(&language, &files, entry.as_deref())
}

/// "Prüfen": starts the chosen engine first if it does not answer (the
/// frontend's engine status may be stale), then runs the tests.
#[tauri::command]
async fn run_tests(app: AppHandle, request: RunRequest) -> Result<RunReport, RunnerError> {
    let emit = |p: runner::Progress| {
        let _ = app.emit(PROGRESS_EVENT, p);
    };
    let docker = engine::ensure_running(|message| emit(runner::Progress::Phase { message }))
        .await
        .map_err(RunnerError::Other)?;
    runner::run_submission_with(&docker, request, emit).await
}

/// Loads bundled image archives into the active engine if the images are
/// missing (called once the engine is up, i.e. at app start). Also removes
/// sandbox containers left over from a crash and, afterwards in the
/// background, outdated runner images.
#[tauri::command]
async fn prepare_images(app: AppHandle) -> Result<images::ImagesReport, RunnerError> {
    let docker = docker::connect().await?;
    let _ = docker::remove_orphans(&docker, docker::ORPHAN_AGE).await;
    let mut report = images::prepare_all(&docker, |p| {
        let _ = app.emit(IMAGES_EVENT, p);
    })
    .await;
    // Probe container with the sandbox's limits (see runner::probe_limits).
    match runner::probe_present_image(&docker).await {
        Err(RunnerError::Limits(msg)) => report.limits_error = Some(msg),
        Err(e) => report.errors.push(format!("Probe-Container: {e}")),
        Ok(_) => {}
    }
    spawn_cleanup(&docker, &report);
    Ok(report)
}

/// Removes outdated runner images in the background (see
/// `runner/cleanup.rs`) once the current images were prepared without
/// errors; never blocks a run, errors are only logged.
fn spawn_cleanup(docker: &bollard::Docker, report: &images::ImagesReport) {
    if !report.errors.is_empty() {
        return;
    }
    let docker = docker.clone();
    tauri::async_runtime::spawn(async move {
        runner::cleanup::remove_outdated(&docker).await;
    });
}

/// "Images aktualisieren": pulls the pinned images from GHCR, then removes
/// outdated runner images in the background.
#[tauri::command]
async fn update_images(app: AppHandle) -> Result<images::ImagesReport, RunnerError> {
    let docker = docker::connect().await?;
    let report = images::update_all(&docker, |p| {
        let _ = app.emit(IMAGES_EVENT, p);
    })
    .await;
    spawn_cleanup(&docker, &report);
    Ok(report)
}

/// Opens the system file dialog (from the backend; the webview has no
/// dialog permission) and returns a token for the chosen files plus their
/// names, `None` if cancelled. `catalog_id` names the catalog entry for
/// [`picker::PickKind::ModelParts`]. See `picker.rs`.
#[tauri::command]
async fn pick_files(
    app: AppHandle,
    window: WebviewWindow,
    kind: picker::PickKind,
    catalog_id: Option<String>,
) -> Result<Option<picker::Picked>, String> {
    let catalog_id = match kind {
        picker::PickKind::ModelParts => {
            let id = catalog_id.ok_or("Kein Katalogeintrag angegeben.")?;
            Some(
                ai::models::catalog()
                    .iter()
                    .find(|m| m.id == id)
                    .ok_or_else(|| format!("Unbekanntes Modell: {id}"))?
                    .clone(),
            )
        }
        _ => None,
    };
    if kind == picker::PickKind::Dropped {
        return Err("Diese Auswahl entsteht nur durch Ziehen ins Fenster.".into());
    }
    let (title, filter, extensions) =
        picker::dialog_spec(kind, catalog_id.as_ref().map(|m| m.name.as_str()));
    let mut dialog = app.dialog().file().set_parent(&window).set_title(title);
    if !extensions.is_empty() {
        dialog = dialog.add_filter(filter, &extensions);
    }
    let (tx, rx) = tokio::sync::oneshot::channel();
    match kind {
        picker::PickKind::ModelParts | picker::PickKind::SourceFiles => {
            dialog.pick_files(move |files| {
                let _ = tx.send(files);
            })
        }
        picker::PickKind::SourceFolder => dialog.pick_folder(move |dir| {
            let _ = tx.send(dir.map(|d| vec![d]));
        }),
        _ => dialog.pick_file(move |file| {
            let _ = tx.send(file.map(|f| vec![f]));
        }),
    }
    let Some(files) = rx.await.map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    let paths = files
        .into_iter()
        .map(|f| f.into_path().map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    if paths.is_empty() {
        return Ok(None);
    }
    picker::remember(picker::Selection {
        kind,
        catalog_id: catalog_id.map(|m| m.id),
        paths,
    })
    .map(Some)
}

/// Imports the task sheet (image, PDF, DOCX) chosen with `pick_files` and
/// returns its text for review. Parsing and OCR run in a limited worker
/// process (docs/worker.rs); waiting for it blocks, so on a blocking thread.
#[tauri::command]
async fn import_task_document(
    app: AppHandle,
    token: String,
) -> Result<docs::ImportResult, docs::DocsError> {
    let selection = picker::selection(&token, &[picker::PickKind::TaskDocument])
        .map_err(docs::DocsError::Invalid)?;
    let [path] = selection.paths.as_slice() else {
        return Err(docs::DocsError::Invalid(
            "Bitte genau eine Datei wählen.".into(),
        ));
    };
    let path = path.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let worker = docs::worker::WorkerConfig::current_exe()?;
        docs::import_file_isolated(&worker, &path, |p| {
            let _ = app.emit(DOCS_EVENT, p);
        })
    })
    .await
    .map_err(|e| docs::DocsError::Invalid(format!("Interner Fehler beim Import: {e}")))?
}

/// Imports a submission (files, folder, ZIP or dropped items) chosen with
/// `pick_files` or dropped onto the window; `language` is the language
/// selected in the app (the files' language wins). Reads files, so on a
/// blocking thread. See `sources_import.rs`.
#[tauri::command]
async fn import_sources(
    token: String,
    language: String,
) -> Result<sources_import::ImportedSources, String> {
    let selection = picker::selection(&token, &picker::PickKind::SOURCES)?;
    tauri::async_runtime::spawn_blocking(move || {
        sources_import::import(selection.kind, &selection.paths, &language)
    })
    .await
    .map_err(|e| format!("Interner Fehler beim Import: {e}"))?
}

/// Files, folders or a ZIP dropped onto the window: the paths come from
/// the operating system (not from the webview) and are kept behind a
/// token like a dialog selection; the webview gets the token and the names.
fn on_drag_drop(window: &tauri::Window, event: &tauri::DragDropEvent) {
    match event {
        tauri::DragDropEvent::Enter { .. } => {
            let _ = window.emit(SOURCES_DRAG_EVENT, true);
        }
        tauri::DragDropEvent::Leave => {
            let _ = window.emit(SOURCES_DRAG_EVENT, false);
        }
        tauri::DragDropEvent::Drop { paths, .. } => {
            let _ = window.emit(SOURCES_DRAG_EVENT, false);
            if paths.is_empty() {
                return;
            }
            if let Ok(picked) = picker::remember(picker::Selection {
                kind: picker::PickKind::Dropped,
                catalog_id: None,
                paths: paths.clone(),
            }) {
                let _ = window.emit(SOURCES_DROPPED_EVENT, picked);
            }
        }
        _ => {}
    }
}

/// Hardware, models (catalog and imported), selection and whether the AI
/// runtime (llama-server) is available.
#[tauri::command]
async fn ai_status() -> ai::models::AiStatus {
    tauri::async_runtime::spawn_blocking(ai::models::status)
        .await
        .expect("ai_status")
}

/// Downloads a catalog model from huggingface.co (the only network access
/// of the AI feature); resumable, cancellable via `cancel_ai`.
#[tauri::command]
async fn download_model(app: AppHandle, id: String) -> Result<ai::models::AiStatus, ai::AiError> {
    let op = ai::Operation::start();
    ai::models::download(&id, &op.token, |p| {
        let _ = app.emit(MODELS_EVENT, p);
    })
    .await
}

/// Imports local .gguf files (offline PCs) chosen with `pick_files`.
/// [`picker::PickKind::Model`]: one file, unknown files (no catalog hash)
/// are only taken with `confirm`. [`picker::PickKind::ModelParts`]: the
/// file(s) for the catalog entry they were picked for (all parts of a
/// split model); without catalog hashes only with `confirm` and marked
/// unverified.
#[tauri::command]
async fn import_model(
    app: AppHandle,
    token: String,
    confirm: bool,
) -> Result<ai::models::ImportOutcome, ai::AiError> {
    let selection = picker::selection(
        &token,
        &[picker::PickKind::Model, picker::PickKind::ModelParts],
    )
    .map_err(ai::AiError::Other)?;
    let op = ai::Operation::start();
    let emit = |p| {
        let _ = app.emit(MODELS_EVENT, p);
    };
    match (
        selection.kind,
        selection.catalog_id,
        selection.paths.as_slice(),
    ) {
        (picker::PickKind::ModelParts, Some(id), paths) => {
            ai::models::import_for(&id, paths, confirm, &op.token, emit).await
        }
        (picker::PickKind::Model, None, [path]) => {
            ai::models::import(path, confirm, &op.token, emit).await
        }
        _ => Err(ai::AiError::Other(
            "Bitte genau eine .gguf-Datei wählen.".into(),
        )),
    }
}

#[tauri::command]
async fn delete_model(id: String) -> Result<ai::models::AiStatus, ai::AiError> {
    ai::models::delete(&id).await
}

#[tauri::command]
async fn select_model(id: String) -> Result<ai::models::AiStatus, ai::AiError> {
    tauri::async_runtime::spawn_blocking(move || ai::models::select(&id))
        .await
        .map_err(|e| ai::AiError::Other(e.to_string()))?
}

/// Generates test cases for the (confirmed) task text with the local
/// model; expected outputs come from executing verified solutions.
#[tauri::command]
async fn generate_tests(
    app: AppHandle,
    request: ai::pipeline::GenerateRequest,
) -> Result<ai::pipeline::GenerateResult, ai::AiError> {
    let op = ai::Operation::start();
    ai::pipeline::run(request, &op.token, move |p| {
        let _ = app.emit(AI_EVENT, p);
    })
    .await
}

/// Loads the selected model into llama-server in the background (called
/// when the task text is confirmed). Cancellable via `cancel_ai`; errors
/// are only returned for logging, the frontend shows none.
#[tauri::command]
async fn warm_up_ai() -> Result<bool, ai::AiError> {
    let op = ai::Operation::start();
    ai::llama::warm_up(&op.token).await
}

/// "Erkennungsfehler mit KI korrigieren": character-level corrections of
/// OCR text as suggestions (nothing is applied here).
#[tauri::command]
async fn suggest_ocr_fixes(
    app: AppHandle,
    text: String,
) -> Result<ai::ocr_fix::OcrFixResult, ai::AiError> {
    let op = ai::Operation::start();
    ai::ocr_fix::run(text, &op.token, move |p| {
        let _ = app.emit(OCR_FIX_EVENT, p);
    })
    .await
}

/// Variation check after „Prüfen“: runs the student's code and the
/// reference solution with changed values (inputs or start values) to find
/// programs that are only right by chance. Problems are a „skipped“ result,
/// only a cancel is an error. Cancellable via `cancel_ai`.
#[tauri::command]
async fn check_variations(
    app: AppHandle,
    request: ai::variation::VariationRequest,
) -> Result<ai::variation::VariationResult, ai::AiError> {
    let op = ai::Operation::start_kind(ai::OperationKind::Variation);
    ai::variation::run(request, &op.token, move |p| {
        let _ = app.emit(VARIATION_EVENT, p);
    })
    .await
}

/// Cancels only running variation checks (a new „Prüfen“, or „Abbrechen“
/// in the result); llama-server and other AI operations keep running.
#[tauri::command]
fn cancel_variations() -> usize {
    ai::cancel_kind(ai::OperationKind::Variation)
}

/// "Abbrechen" for AI operations: cancels test generation, OCR correction
/// and model downloads and stops llama-server (frees its memory immediately).
#[tauri::command]
async fn cancel_ai() {
    let n = ai::cancel_all();
    applog::event(
        "abbrechen",
        &format!("KI abgebrochen ({n} laufende Vorgänge)"),
    );
    ai::llama::shutdown().await;
}

/// „Log-Ordner öffnen“: opens the folder with the AI runtime's log file
/// (applog.rs) in the file manager, from the backend (the webview's opener
/// permission stays limited to the two web pages). Returns the folder.
#[tauri::command]
fn open_log_dir(app: AppHandle) -> Result<String, String> {
    use tauri_plugin_opener::OpenerExt;
    let dir = applog::log_dir().ok_or_else(|| "Der Log-Ordner ist nicht bekannt.".to_string())?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Der Log-Ordner konnte nicht angelegt werden: {e}"))?;
    let path = dir.display().to_string();
    app.opener()
        .open_path(path.clone(), None::<&str>)
        .map_err(|e| format!("Der Log-Ordner konnte nicht geöffnet werden: {e}"))?;
    Ok(path)
}

#[tauri::command]
fn update_info(app: AppHandle) -> app_update::UpdateInfo {
    app_update::info(&app)
}

#[tauri::command]
fn set_update_interval(
    app: AppHandle,
    interval: app_update::Interval,
) -> Result<app_update::UpdateInfo, String> {
    app_update::set_interval(&app, interval)
}

/// `manual`: „Jetzt nach Updates suchen“ (German error message); otherwise
/// the automatic check, which only asks GitHub when it is due and never
/// reports errors (they are only logged).
#[tauri::command]
async fn check_for_update(
    app: AppHandle,
    manual: bool,
) -> Result<Option<app_update::UpdateOffer>, String> {
    match app_update::check(&app, manual).await {
        Err(e) if !manual => {
            eprintln!("updater: automatische Suche fehlgeschlagen: {e}");
            Ok(None)
        }
        other => other,
    }
}

/// „Jetzt aktualisieren“: download (progress), verify, install, restart.
#[tauri::command]
async fn install_update(
    app: AppHandle,
    on_progress: Channel<app_update::InstallProgress>,
) -> Result<(), String> {
    app_update::download_and_install(&app, &on_progress, shutdown_background).await
}

/// Stops the AI (llama-server) and removes own containers: on exit and
/// before an update (the installer replaces llama-server.exe).
async fn shutdown_background() {
    applog::event("app", "Code-Prüfer wird beendet");
    ai::cancel_all();
    let cleanup = async {
        ai::llama::shutdown().await;
        if let Ok(docker) = docker::connect_quick().await {
            let _ = docker::remove_own_sandboxes(&docker).await;
        }
    };
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), cleanup).await;
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = tauri::generate_context!();
    // Only builds with an updater public key (release overlay
    // tauri.updater.conf.json) register the plugin; without one its
    // configuration is invalid and the app would not start.
    let updater = app_update::configured(context.config());
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init());
    if updater {
        builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    }
    builder
        .setup(move |app| {
            // Log file of the AI runtime (applog.rs).
            if let Ok(dir) = app.path().app_log_dir() {
                applog::init(dir);
                applog::event(
                    "app",
                    &format!("Code-Prüfer {} gestartet", env!("CARGO_PKG_VERSION")),
                );
            }
            if let Ok(dir) = app.path().app_config_dir() {
                app_update::init(dir.clone(), updater);
                engine::init(dir.clone());
                if let Ok(data) = app.path().app_data_dir() {
                    ai::models::init(dir, data);
                }
            }
            // Release builds ship the runner images as archives in
            // <resource_dir>/images (next to the .exe on Windows,
            // Contents/Resources on macOS).
            if let Ok(dir) = app.path().resource_dir() {
                images::init_bundle_dir(dir.join(images::BUNDLE_SUBDIR));
                // llama-server and its libraries: <resource_dir>/llama.
                podman_setup::init(dir.clone());
                ai::llama::init_resource_dir(dir);
            }
            // Pid file of llama-server; ends a server left over from a
            // crash (macOS/Linux; Windows uses a job object).
            if let Ok(data) = app.path().app_data_dir() {
                ai::llama::init_state_dir(data);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::DragDrop(drop) = event {
                on_drag_drop(window, drop);
            }
        })
        .invoke_handler(tauri::generate_handler![
            docker_status,
            get_engine,
            acknowledge_engine_notice,
            install_podman,
            repair_podman,
            upgrade_podman,
            start_engine,
            list_languages,
            inspect_sources,
            run_tests,
            prepare_images,
            update_images,
            pick_files,
            import_task_document,
            import_sources,
            ai_status,
            download_model,
            import_model,
            delete_model,
            select_model,
            generate_tests,
            warm_up_ai,
            suggest_ocr_fixes,
            check_variations,
            cancel_variations,
            cancel_ai,
            open_log_dir,
            update_info,
            set_update_interval,
            check_for_update,
            install_update
        ])
        .build(context)
        .expect("Fehler beim Starten der Anwendung")
        .run(|_app, event| {
            // Closing the app during a run must not leave its container (or
            // llama-server) behind.
            if let RunEvent::Exit = event {
                tauri::async_runtime::block_on(shutdown_background());
            }
        });
}

#[cfg(test)]
mod tests {
    /// The frontend may only open the URLs the capability allows
    /// (`opener:allow-open-url` instead of `opener:default`).
    #[test]
    fn opener_capability_allows_exactly_the_download_and_release_pages() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let raw = std::fs::read_to_string(root.join("capabilities/default.json")).unwrap();
        let cap: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let perms = cap["permissions"].as_array().unwrap();
        assert!(!perms.iter().any(|p| p == "opener:default"));
        let opener = perms
            .iter()
            .find(|p| p["identifier"] == "opener:allow-open-url")
            .expect("opener:allow-open-url");
        let mut allowed: Vec<&str> = opener["allow"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["url"].as_str().unwrap())
            .collect();
        allowed.sort();

        let banner =
            std::fs::read_to_string(root.join("../src/components/DockerBanner.tsx")).unwrap();
        let mut used: Vec<&str> = banner
            .split('"')
            .filter(|s| s.starts_with("https://"))
            .collect();
        // The settings link the releases page (portable version, updates).
        used.push(crate::app_update::RELEASES_URL);
        used.sort();
        assert_eq!(allowed, used);
    }

    /// CSP: scripts only from the app, no plugins/objects, no <base>, no
    /// form submissions, not embeddable.
    #[test]
    fn content_security_policy_is_strict() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let raw = std::fs::read_to_string(root.join("tauri.conf.json")).unwrap();
        let conf: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let csp = conf["app"]["security"]["csp"].as_str().unwrap();
        for directive in [
            "default-src 'self'",
            "script-src 'self'",
            "base-uri 'none'",
            "form-action 'none'",
            "object-src 'none'",
            "frame-ancestors 'none'",
        ] {
            assert!(
                csp.split(';').any(|d| d.trim() == directive),
                "{directive}: {csp}"
            );
        }
        assert!(!csp.contains("unsafe-eval"), "{csp}");
    }

    /// The webview has no dialog permission and no dialog plugin import:
    /// files are chosen in the backend (`pick_files`, picker.rs), the
    /// webview only gets tokens.
    #[test]
    fn webview_has_no_dialog_permission() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let raw = std::fs::read_to_string(root.join("capabilities/default.json")).unwrap();
        let cap: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let perms = cap["permissions"].as_array().unwrap();
        assert!(
            !perms.iter().any(|p| {
                let id = p
                    .as_str()
                    .or_else(|| p["identifier"].as_str())
                    .unwrap_or("");
                id.starts_with("dialog:") || id.starts_with("fs:")
            }),
            "{perms:?}"
        );
        for file in [
            "../src/api.ts",
            "../src/App.tsx",
            "../src/components/TaskStatement.tsx",
            "../src/components/ModelSetup.tsx",
            "../src/components/CodeEditor.tsx",
            "../src/components/FileTabs.tsx",
        ] {
            let src = std::fs::read_to_string(root.join(file)).unwrap();
            assert!(!src.contains("plugin-dialog"), "{file}");
        }
        let api = std::fs::read_to_string(root.join("../src/api.ts")).unwrap();
        assert!(api.contains("\"import_task_document\", { token }"));
        assert!(api.contains("\"import_sources\", { token, language }"));
        // Opening a submission uses the backend dialog, never a webview
        // file input (which would hand file contents to scripts).
        for file in ["../src/App.tsx", "../src/components/CodeEditor.tsx"] {
            let src = std::fs::read_to_string(root.join(file)).unwrap();
            assert!(!src.contains("type=\"file\""), "{file}");
        }
    }
}
