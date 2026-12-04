import { useCallback, useEffect, useRef, useState } from "react";
import {
  CANCELLED,
  ENGINE_NAME,
  acknowledgeEngineNotice,
  installPodman,
  aiStatus,
  applyVariation,
  cancelVariations,
  checkVariations,
  onVariationProgress,
  skippedVariation,
  checkForUpdate,
  dockerStatus,
  getEngine,
  importSources,
  inspectSources,
  listLanguages,
  onSourcesDrag,
  onSourcesDropped,
  pickSources,
  onEngineProgress,
  onImagesProgress,
  onProgress,
  prepareImages,
  repairPodman,
  upgradePodman,
  isLimitsError,
  progressText,
  runTests,
  setUpdateInterval,
  updateInfo,
  warmUpAi,
  startEngine,
  updateImages,
  type AiStatus,
  type DockerStatus,
  type GenerateResult,
  type CompareMode,
  type EngineChoice,
  type ImagesReport,
  type ImportResult,
  type ImportedSources,
  type LanguageInfo,
  type OutputTemplate,
  type Progress,
  type RunReport,
  type SourcePickKind,
  type SourceFile,
  type SourcesInfo,
  type TestCase,
  type UpdateInfo,
  type UpdateInterval,
  type UpdateOffer,
  type VariationResult,
} from "./api";
import { CodeEditor } from "./components/CodeEditor";
import { DropOverlay } from "./components/DropOverlay";
import { Modal } from "./components/Modal";
import { EngineNotices, EngineStatus, type EngineState } from "./components/DockerBanner";
import { LanguageSelect } from "./components/LanguageSelect";
import { ResultsPanel } from "./components/ResultsPanel";
import { TaskStatement } from "./components/TaskStatement";
import { AiPanel } from "./components/AiPanel";
import { ModelSetup } from "./components/ModelSetup";
import { MAX_TESTS, TestCaseEditor, newTestCase } from "./components/TestCaseEditor";
import { TabBar, TabPanel, type TabDef } from "./components/Tabs";
import { SettingsDialog } from "./components/SettingsDialog";
import { UpdateDialog } from "./components/UpdateDialog";
import type { CheckNote } from "./components/UpdateSettings";
import { readStored, useTheme, writeStored } from "./theme";
import { fromFiles, hasCode, isPristine, runPayload, templateWorkspace, type Workspace } from "./workspace";

/** Delay before the files are checked again after an edit (inspect_sources). */
const INSPECT_DELAY_MS = 300;

function reportText(r: ImagesReport, what: string): string | null {
  const parts: string[] = [];
  if (r.done.length > 0) parts.push(`${what}: ${r.done.join(", ")}.`);
  if (r.errors.length > 0) parts.push(r.errors.join(" "));
  return parts.length > 0 ? parts.join(" ") : null;
}

type TabKey = "task" | "tests" | "result";
const TAB_KEY = "code-pruefer.tab";
const isTab = (v: string | null): v is TabKey => v === "task" || v === "tests" || v === "result";
// „Auf zufällig richtige Ergebnisse prüfen“ (stored; default on).
const VARIATION_KEY = "code-pruefer.variation";

// Automatic update check: shortly after the start, then hourly while the app
// runs; the backend only asks GitHub when the chosen interval is due.
const UPDATE_FIRST_CHECK_MS = 5_000;
const UPDATE_RECHECK_MS = 60 * 60 * 1000;

export default function App() {
  const { pref: themePref, setPref: setThemePref, theme } = useTheme();
  const [tab, setTab] = useState<TabKey>(() => {
    const v = readStored(TAB_KEY);
    return isTab(v) ? v : "task";
  });
  const selectTab = useCallback((t: TabKey) => {
    setTab(t);
    writeStored(TAB_KEY, t);
  }, []);
  const [docker, setDocker] = useState<DockerStatus | null>(null);
  const [engine, setEngineChoice] = useState<EngineChoice | null>(null);
  const [starting, setStarting] = useState<string | null>(null);
  const [startError, setStartError] = useState<string | null>(null);
  const [installing, setInstalling] = useState(false);
  const [upgrading, setUpgrading] = useState(false);
  const [installNote, setInstallNote] = useState<{ text: string; error: boolean } | null>(null);
  // Sandbox limits cannot be applied (probe container or a run): offer the repair.
  const [limitsError, setLimitsError] = useState<string | null>(null);
  const [repairing, setRepairing] = useState(false);
  const [repairNote, setRepairNote] = useState<{ text: string; error: boolean } | null>(null);
  const noteLimits = useCallback((text: string) => {
    if (isLimitsError(text)) setLimitsError(text);
  }, []);
  // Podman is started automatically once per app start (only if it is installed).
  const autoStartTried = useRef(false);
  const [languages, setLanguages] = useState<LanguageInfo[]>([]);
  const [languageId, setLanguageId] = useState("python");
  // Open files per language (in memory only, like the code before; nothing is stored).
  const [workspaces, setWorkspaces] = useState<Record<string, Workspace>>({});
  // inspect_sources for several files: start candidates, hints, container paths.
  const [sourcesInfo, setSourcesInfo] = useState<SourcesInfo | null>(null);
  // Opening a submission: running, result notes, import waiting for „Ersetzen?“, drag over the window.
  const [importing, setImporting] = useState(false);
  const [importNote, setImportNote] = useState<{ result: ImportedSources | null; switched: string | null; error: string | null } | null>(null);
  const [pendingImport, setPendingImport] = useState<ImportedSources | null>(null);
  const [dragOver, setDragOver] = useState(false);
  const [task, setTask] = useState("");
  // "Text geprüft und korrigiert": reset by an import, kept on manual edits.
  // Required before test cases are generated from the task text.
  const [taskConfirmed, setTaskConfirmed] = useState(false);
  const [imported, setImported] = useState<ImportResult | null>(null);
  const [tests, setTests] = useState<TestCase[]>([
    { ...newTestCase(1), input: "Welt\n", expected: "Hallo, Welt!\n" },
  ]);
  const [compareMode, setCompareMode] = useState<CompareMode | null>({ kind: "lines", trim: true });
  // „Zeilenumbruch am Ende verbieten“: independent of the compare mode.
  const [forbidTrailingNewline, setForbidTrailingNewline] = useState(false);
  // Remounts the mode select when the mode is set from the AI suggestion.
  const [compareModeKey, setCompareModeKey] = useState(0);
  // Local AI: model status, setup dialog, generation running.
  const [ai, setAi] = useState<AiStatus | null>(null);
  const [setupOpen, setSetupOpen] = useState(false);
  // „Einstellungen“ (gear): theme, container engine, AI model.
  const [settingsOpen, setSettingsOpen] = useState(false);
  const gearRef = useRef<HTMLButtonElement>(null);
  const [generating, setGenerating] = useState(false);
  // "Erkennungsfehler mit KI korrigieren" is running (same model).
  const [fixing, setFixing] = useState(false);
  const [aiNote, setAiNote] = useState<string | null>(null);
  // Results of the last test generation that belong to the task text it was
  // made for: output templates (format check in „Prüfen“), reference solution
  // and input format (variation check). Any change of the task text makes
  // them inactive (they no longer fit).
  const [aiData, setAiData] = useState<{
    taskText: string;
    templates: OutputTemplate[];
    reference: { code: string; language: string; files: SourceFile[] } | null;
    inputFormat: string;
    inputConstraints: string;
    /** Method task: the tests' input/output is an assumption (shown with failed checks). */
    ioAssumptionNote: string | null;
  } | null>(null);
  const activeAi = aiData !== null && aiData.taskText === task ? aiData : null;
  const outputTemplates = activeAi?.templates ?? [];
  const reference = activeAi?.reference ?? null;
  const ioAssumptionNote = activeAi?.ioAssumptionNote ?? null;
  // Variation check after „Prüfen“: switch, result, progress line (null = not running).
  const [variationEnabled, setVariationEnabled] = useState(() => readStored(VARIATION_KEY) !== "off");
  // Set by the last AI generation (variationSuggested) instead of by hand:
  // shown as a hint at the switch until the user changes it.
  const [variationByAi, setVariationByAi] = useState(false);
  const [variation, setVariation] = useState<VariationResult | null>(null);
  const [variationBusy, setVariationBusy] = useState<string | null>(null);
  // Run counters: results of outdated runs (a newer „Prüfen“) and of
  // outdated variation checks (new run, switch turned off) are ignored.
  const runCounter = useRef(0);
  const variationRun = useRef(0);
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [report, setReport] = useState<RunReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  // Runner images: background preparation and "Images aktualisieren".
  const [imagesBusy, setImagesBusy] = useState<string | null>(null);
  const [imagesNote, setImagesNote] = useState<{ text: string; error: boolean } | null>(null);
  const imagesPrepared = useRef(false);
  // App updates: settings info, an offer waiting to be shown, the dialog.
  const [update, setUpdate] = useState<UpdateInfo | null>(null);
  const [updateOffer, setUpdateOffer] = useState<UpdateOffer | null>(null);
  const [updateOpen, setUpdateOpen] = useState(false);
  const [updateChecking, setUpdateChecking] = useState(false);
  const [updateNote, setUpdateNote] = useState<CheckNote | null>(null);

  const runImageTask = useCallback(
    async (task: () => Promise<ImagesReport>, busyText: string, doneText: string, failText: string) => {
      setImagesBusy(busyText);
      setImagesNote(null);
      try {
        const r = await task();
        if (r.limitsError) setLimitsError(r.limitsError);
        const text = reportText(r, doneText);
        if (text) setImagesNote({ text, error: r.errors.length > 0 });
      } catch (e) {
        setImagesNote({ text: `${failText} ${String(e)}`, error: true });
      } finally {
        setImagesBusy(null);
      }
    },
    [],
  );

  // Once the engine runs: load bundled images that are missing (once per engine).
  useEffect(() => {
    if (docker?.state !== "ok" || imagesPrepared.current) return;
    imagesPrepared.current = true;
    void runImageTask(
      prepareImages,
      "Prüfe Runner-Images …",
      "Images aus dem Installationspaket geladen",
      "Images konnten nicht vorbereitet werden:",
    );
  }, [docker, runImageTask]);

  const onUpdateImages = () =>
    void runImageTask(
      updateImages,
      "Images werden aktualisiert …",
      "Images aktualisiert",
      "Aktualisierung fehlgeschlagen (nicht schlimm – die vorhandenen Images bleiben nutzbar):",
    );

  const doStart = useCallback(async () => {
    setStartError(null);
    setStarting(`${ENGINE_NAME} wird gestartet …`);
    try {
      setDocker(await startEngine());
    } catch (e) {
      setStartError(String(e));
      setDocker(
        await dockerStatus().catch((): DockerStatus => ({ state: "notInstalled", installAvailable: false })),
      );
    } finally {
      setStarting(null);
    }
  }, []);

  const refreshDocker = useCallback(() => {
    setDocker(null);
    dockerStatus()
      .then((s) => {
        setDocker(s);
        if (s.state === "notRunning" && !autoStartTried.current) {
          autoStartTried.current = true;
          void doStart();
        }
      })
      .catch(() => setDocker({ state: "notInstalled", installAvailable: false }));
  }, [doStart]);

  // „Podman installieren“ (Windows): runs the bundled installer, then checks
  // again and starts Podman (machine setup on first start).
  const doInstall = useCallback(async () => {
    setInstallNote(null);
    setStartError(null);
    setInstalling(true);
    try {
      const text = await installPodman();
      setInstallNote({ text, error: false });
      autoStartTried.current = false;
    } catch (e) {
      setInstallNote({ text: String(e), error: true });
    } finally {
      setInstalling(false);
    }
    refreshDocker();
  }, [refreshDocker]);

  // „Podman auf … aktualisieren“ (confirmed in the banner): updates an outdated
  // Podman where it is installed, then checks again.
  const doUpgrade = useCallback(async () => {
    setInstallNote(null);
    setStartError(null);
    setInstalling(true);
    setUpgrading(true);
    try {
      const text = await upgradePodman();
      setInstallNote({ text, error: false });
      autoStartTried.current = false;
      imagesPrepared.current = false;
    } catch (e) {
      setInstallNote({ text: String(e), error: true });
    } finally {
      setInstalling(false);
      setUpgrading(false);
    }
    refreshDocker();
  }, [refreshDocker]);

  // „Podman-Umgebung reparieren“ (confirmed in the banner): re-create the
  // machine, then check again; the images are prepared anew afterwards.
  const doRepair = useCallback(async () => {
    setRepairNote(null);
    setStartError(null);
    setRepairing(true);
    try {
      const text = await repairPodman();
      setRepairNote({ text, error: false });
      setLimitsError(null);
      imagesPrepared.current = false;
    } catch (e) {
      setRepairNote({ text: String(e), error: true });
    } finally {
      setRepairing(false);
    }
    refreshDocker();
  }, [refreshDocker]);

  const onAcknowledgeNotice = () =>
    void acknowledgeEngineNotice()
      .then(setEngineChoice)
      .catch((e) => setStartError(String(e)));

  useEffect(() => {
    getEngine()
      .then(setEngineChoice)
      .catch(() => undefined)
      .finally(refreshDocker);
    listLanguages()
      .then((langs) => {
        setLanguages(langs);
        setWorkspaces(Object.fromEntries(langs.map((l) => [l.id, templateWorkspace(l)])));
      })
      .catch((e) => setError(String(e)));
    aiStatus()
      .then(setAi)
      .catch(() => undefined);
    const unlisten = onProgress(setProgress);
    const unlistenVariation = onVariationProgress((p) =>
      setVariationBusy((prev) => (prev === null ? null : p.message)),
    );
    const unlistenImages = onImagesProgress((p) =>
      setImagesBusy((prev) => (prev === null ? null : progressText(p))),
    );
    // Only show engine messages while a start is in progress.
    const unlistenEngine = onEngineProgress((m) => setStarting((prev) => (prev === null ? null : m)));
    return () => {
      void unlisten.then((f) => f());
      void unlistenVariation.then((f) => f());
      void unlistenEngine.then((f) => f());
      void unlistenImages.then((f) => f());
    };
  }, [refreshDocker]);

  useEffect(() => {
    updateInfo()
      .then(setUpdate)
      .catch(() => undefined);
    const auto = () =>
      checkForUpdate(false)
        .then((offer) => {
          if (offer) setUpdateOffer(offer);
          return updateInfo().then(setUpdate);
        })
        .catch(() => undefined);
    const first = window.setTimeout(auto, UPDATE_FIRST_CHECK_MS);
    const timer = window.setInterval(auto, UPDATE_RECHECK_MS);
    return () => {
      window.clearTimeout(first);
      window.clearInterval(timer);
    };
  }, []);

  const onUpdateIntervalChange = (interval: UpdateInterval) => {
    setUpdateNote(null);
    setUpdateInterval(interval)
      .then(setUpdate)
      .catch((e) => setUpdateNote({ text: String(e), tone: "error" }));
  };

  // „Jetzt nach Updates suchen“: a found update replaces the settings dialog.
  const onCheckUpdate = async () => {
    setUpdateChecking(true);
    setUpdateNote(null);
    try {
      const offer = await checkForUpdate(true);
      if (offer) {
        setUpdateOffer(offer);
        setSettingsOpen(false);
        setUpdateOpen(true);
      } else {
        setUpdateNote({ text: "Keine neue Version verfügbar – diese Version ist aktuell.", tone: "ok" });
      }
    } catch (e) {
      setUpdateNote({ text: String(e), tone: "error" });
    } finally {
      setUpdateChecking(false);
      updateInfo()
        .then(setUpdate)
        .catch(() => undefined);
    }
  };

  const language = languages.find((l) => l.id === languageId);
  const workspace = workspaces[languageId];
  const setWorkspace = (ws: Workspace) => setWorkspaces((m) => ({ ...m, [languageId]: ws }));
  // "Prüfen" starts the engine itself if it is installed but not running.
  const canRun =
    docker !== null &&
    docker.state !== "notInstalled" &&
    starting === null &&
    !installing &&
    !repairing &&
    imagesBusy === null &&
    !running &&
    !generating &&
    tests.length > 0 &&
    compareMode !== null &&
    !importing &&
    hasCode(workspace);

  // Several files: check them like a run would (start candidates, hints),
  // shortly after the last edit. One file stays exactly as before (no check).
  const inspectFiles = workspace && workspace.files.length > 1 ? workspace.files : null;
  useEffect(() => {
    if (!inspectFiles) {
      setSourcesInfo(null);
      return;
    }
    let current = true;
    const timer = window.setTimeout(() => {
      inspectSources(languageId, inspectFiles, null)
        .then((info) => current && setSourcesInfo(info))
        .catch(() => current && setSourcesInfo(null));
    }, INSPECT_DELAY_MS);
    return () => {
      current = false;
      window.clearTimeout(timer);
    };
  }, [languageId, inspectFiles]);
  // The chosen start, if it still exists (otherwise automatic).
  const chosenEntry =
    workspace?.entry && sourcesInfo?.entries.includes(workspace.entry) ? workspace.entry : null;

  // „Öffnen“ and drag & drop replace the open files and switch the language
  // if needed; not while a check or the AI runs.
  const openBlocked = running
    ? "Bitte warten, bis die Prüfung fertig ist."
    : generating
      ? "Bitte warten, bis die KI fertig ist."
      : importing
        ? "Wird geöffnet …"
        : pendingImport !== null
          ? "Bitte zuerst die Frage „Geöffnete Dateien ersetzen?“ beantworten."
          : null;
  // Current files for the „Ersetzen?“ decision after the (awaited) import:
  // edits made meanwhile count.
  const workspacesRef = useRef(workspaces);
  workspacesRef.current = workspaces;
  const applyImport = (r: ImportedSources) => {
    const target = languages.find((l) => l.id === r.language);
    setWorkspaces((m) => ({ ...m, [r.language]: fromFiles(r.files) }));
    const switched = r.language !== languageId ? (target?.name ?? r.language) : null;
    if (switched) setLanguageId(r.language);
    setImportNote({ result: r, switched, error: null });
  };
  const importToken = async (token: string) => {
    setImporting(true);
    setImportNote(null);
    try {
      const r = await importSources(token, languageId);
      const target = languages.find((l) => l.id === r.language);
      if (target && !isPristine(workspacesRef.current[r.language], target)) setPendingImport(r);
      else applyImport(r);
    } catch (e) {
      setImportNote({ result: null, switched: null, error: String(e) });
    } finally {
      setImporting(false);
    }
  };
  const onOpen = async (kind: SourcePickKind) => {
    setImportNote(null);
    try {
      const picked = await pickSources(kind);
      if (picked) await importToken(picked.token);
    } catch (e) {
      setImportNote({ result: null, switched: null, error: String(e) });
    }
  };
  // Drop events come from the backend (paths stay there, see picker.rs).
  const dropRef = useRef<(token: string) => void>(() => undefined);
  dropRef.current = (token: string) => {
    if (openBlocked !== null) {
      setImportNote({ result: null, switched: null, error: `Ablegen gerade nicht möglich: ${openBlocked}` });
      return;
    }
    void importToken(token);
  };
  useEffect(() => {
    const unDrop = onSourcesDropped((p) => dropRef.current(p.token));
    const unDrag = onSourcesDrag(setDragOver);
    return () => {
      void unDrop.then((f) => f());
      void unDrag.then((f) => f());
    };
  }, []);

  const onImported = (r: ImportResult) => {
    setImported(r);
    setTask(r.text);
    // A new task sheet: templates and reference solution of the old one no longer apply.
    setAiData(null);
    setTaskConfirmed(false);
  };

  // Why "Testfälle mit KI erzeugen" is not available (German), or null.
  const aiBlocked = (() => {
    if (task.trim() === "" || !taskConfirmed)
      return "Zuerst die Aufgabenstellung einfügen, prüfen und „Text geprüft und korrigiert“ anhaken.";
    // The backend starts the engine itself; only a start in progress blocks.
    if (starting !== null) return "Podman wird gerade gestartet …";
    if (installing) return "Podman wird gerade installiert …";
    if (imagesBusy !== null) return "Die Runner-Images werden noch vorbereitet …";
    if (ai === null) return "KI-Status wird geladen …";
    if (!ai.hardware.aiAvailable)
      return "Die KI-Funktion ist auf diesem Rechner nicht verfügbar (zu wenig Arbeitsspeicher). Code prüfen geht weiterhin ohne KI.";
    if (!ai.runtimeAvailable) return ai.runtimeError ?? "KI-Laufzeit nicht gefunden.";
    if (!ai.modelReady) return "Zuerst ein KI-Modell einrichten („KI-Modell einrichten …“).";
    if (running) return "Bitte warten, bis die Prüfung fertig ist.";
    if (variationBusy !== null) return "Bitte warten, bis der Variationstest fertig ist.";
    if (fixing) return "Bitte warten, bis die KI-Korrektur fertig ist.";
    if (compareMode === null) return "Bitte eine gültige Toleranz beim Vergleich eingeben.";
    return null;
  })();

  // Warm-up: once the task text is confirmed and a model is ready, load the
  // model in the background (cancellable with "Abbrechen", no error popups).
  const aiReady = ai !== null && ai.hardware.aiAvailable && ai.modelReady && ai.runtimeAvailable;
  useEffect(() => {
    if (!taskConfirmed || !aiReady) return;
    warmUpAi().catch(() => undefined);
  }, [taskConfirmed, aiReady, ai?.selected]);

  // Generated tests are appended (never replace existing ones), up to
  // MAX_TESTS. The ref holds the current list (edits during generation).
  const testsRef = useRef(tests);
  testsRef.current = tests;
  const onAiResult = (r: GenerateResult, taskText: string) => {
    setAiNote(null);
    // After every generation the switch follows the suggestion (fixed values
    // or no input: on; otherwise off). The stored value stays the manual
    // preference (it is only written when the user changes the switch).
    applyVariationSuggestion(r.variationSuggested ?? false);
    setAiData({
      taskText,
      templates: r.outputTemplates ?? [],
      reference: r.referenceSolution
        ? { code: r.referenceSolution, language: languageId, files: r.referenceFiles ?? [] }
        : null,
      inputFormat: r.inputFormat ?? "",
      inputConstraints: r.inputConstraints ?? "",
      ioAssumptionNote: r.ioAssumptionNote ?? null,
    });
    if (r.tests.length === 0) return;
    const prev = testsRef.current;
    const room = Math.max(0, MAX_TESTS - prev.length);
    const taken = r.tests.slice(0, room);
    if (taken.length < r.tests.length) {
      setAiNote(
        `${r.tests.length - taken.length} KI-Testfälle nicht übernommen – höchstens ${MAX_TESTS} Testfälle pro Prüfung.`,
      );
    }
    setTests([
      ...prev,
      ...taken.map((t, i) => ({
        ...newTestCase(prev.length + i + 1),
        name: t.name,
        input: t.input,
        expected: t.expected,
        origin: "ai" as const,
        aiExpected: t.expected,
        aiAgreement: t.agreement,
        aiAlternatives: t.alternatives ?? [],
        program: t.program ?? undefined,
      })),
    ]);
  };

  // Ends a running variation check: only that operation is cancelled (the
  // model stays loaded); its result is ignored.
  const stopVariation = () => {
    variationRun.current++;
    if (variationBusy !== null) void cancelVariations().catch(() => undefined);
    setVariationBusy(null);
  };

  const switchVariation = (on: boolean) => {
    setVariationEnabled(on);
    if (!on) {
      // Back to the plain report: no wrongLogic marks any more.
      stopVariation();
      setVariation(null);
    }
  };

  const onVariationToggle = (on: boolean) => {
    switchVariation(on);
    setVariationByAi(false);
    writeStored(VARIATION_KEY, on ? "on" : "off");
  };

  const applyVariationSuggestion = (on: boolean) => {
    switchVariation(on);
    setVariationByAi(true);
  };

  // Variation check after a run (separate from run_tests: the report is
  // shown right away). Only when compiled, at least one test passed, a
  // reference solution exists and the switch is on.
  const startVariation = (r: RunReport, request: Parameters<typeof checkVariations>[0]) => {
    if (!variationEnabled || !r.compileOk || r.passed < 1) return;
    // Several files: not supported yet (the backend says the same).
    if ((request.studentFiles?.length ?? 0) > 1 || (request.referenceFiles?.length ?? 0) > 1) {
      setVariation(skippedVariation("Der Variationstest ist bei mehreren Dateien noch nicht möglich."));
      return;
    }
    // Test programs call methods with values of their own: nothing to vary.
    if (request.tests.length === 0) {
      setVariation(skippedVariation("Bei Testprogrammen gibt es keinen Variationstest."));
      return;
    }
    if (!reference) {
      setVariation(
        skippedVariation(
          "Keine Musterlösung vorhanden – der Variationstest ist erst nach „Testfälle mit KI erzeugen“ möglich.",
        ),
      );
      return;
    }
    if (reference.language !== request.language) {
      setVariation(skippedVariation("Die Musterlösung ist in einer anderen Sprache geschrieben."));
      return;
    }
    const runId = ++variationRun.current;
    setVariationBusy("Prüfe mit veränderten Werten …");
    checkVariations(request)
      .then((v) => {
        if (runId === variationRun.current) setVariation(v);
      })
      .catch((e) => {
        if (runId !== variationRun.current || String(e) === CANCELLED) return;
        setVariation(skippedVariation(`Variationstest nicht möglich: ${String(e)}`));
      })
      .finally(() => {
        if (runId === variationRun.current) setVariationBusy(null);
      });
  };

  const onRun = async () => {
    if (compareMode === null || !workspace) return;
    const payload = runPayload({ ...workspace, entry: chosenEntry });
    const runId = ++runCounter.current;
    // A variation check of the previous run is outdated now.
    stopVariation();
    setVariation(null);
    setRunning(true);
    selectTab("result");
    setError(null);
    setReport(null);
    setProgress(null);
    const testData = tests.map(({ name, input, expected, origin, program }) => ({
      name,
      input,
      expected,
      origin,
      program,
    }));
    try {
      const r = await runTests({
        language: languageId,
        ...payload,
        tests: testData,
        // Old field kept for the default (lines) comparison.
        trimWhitespace: compareMode.kind === "lines" ? compareMode.trim : true,
        compareMode,
        forbidTrailingNewline,
        outputTemplates,
      });
      if (runId !== runCounter.current) return;
      setReport(r);
      startVariation(r, {
        taskText: task,
        language: languageId,
        studentCode: payload.code,
        studentFiles: payload.files,
        referenceSolution: reference?.code ?? null,
        referenceFiles: reference?.files ?? [],
        compareMode,
        outputTemplates,
        // Only stdin tests are varied (test programs bring their own values).
        tests: testData.filter((t) => t.program === undefined),
        inputFormat: activeAi?.inputFormat ?? "",
        inputConstraints: activeAi?.inputConstraints ?? "",
      });
      // The backend may have started the engine.
      if (docker?.state !== "ok") refreshDocker();
    } catch (e) {
      if (runId !== runCounter.current) return;
      setError(String(e));
      noteLimits(String(e));
      refreshDocker();
    } finally {
      if (runId === runCounter.current) setRunning(false);
    }
  };

  // The report as shown: a failed variation check marks passed tests.
  const shownReport = report ? applyVariation(report, variation) : null;

  // Tab badges: small counts/status next to the labels.
  const resultTab: Pick<TabDef<TabKey>, "badge" | "badgeText" | "tone"> = (() => {
    if (running) return { badge: "…", badgeText: "Prüfung läuft", tone: "busy" };
    if (error) return { badge: "!", badgeText: "Fehler", tone: "fail" };
    if (!shownReport) return {};
    if (!shownReport.compileOk) return { badge: "✗", badgeText: "Kompilierfehler", tone: "fail" };
    if (variationBusy !== null)
      return { badge: `${shownReport.passed}/${shownReport.total} …`, badgeText: "Variationstest läuft", tone: "busy" };
    const ok = shownReport.passed === shownReport.total && shownReport.total > 0;
    return {
      badge: `${ok ? "✓" : "✗"} ${shownReport.passed}/${shownReport.total}`,
      badgeText: `${shownReport.passed} von ${shownReport.total} bestanden`,
      tone: ok ? "ok" : "fail",
    };
  })();
  const tabs: TabDef<TabKey>[] = [
    {
      id: "task",
      label: "Aufgabe",
      ...(fixing
        ? { badge: "…", badgeText: "KI-Korrektur läuft", tone: "busy" as const }
        : task.trim() === ""
          ? {}
          : taskConfirmed
            ? { badge: "✓", badgeText: "Text geprüft", tone: "ok" as const }
            : { badge: "●", badgeText: "Text noch nicht als geprüft markiert", tone: "warn" as const }),
    },
    {
      id: "tests",
      label: "Testfälle",
      badge: generating ? `${tests.length} · KI …` : String(tests.length),
      badgeText: `${tests.length} ${tests.length === 1 ? "Testfall" : "Testfälle"}${generating ? ", KI arbeitet" : ""}`,
      tone: generating ? "busy" : "neutral",
    },
    { id: "result", label: "Ergebnis", ...resultTab },
  ];

  // Short status next to "Prüfen" (the full text is in the title).
  const runStatus = running
    ? progressText(progress)
    : imagesBusy !== null
      ? imagesBusy
      : docker?.state === "notInstalled"
        ? "Zum Prüfen wird Podman benötigt."
        : docker?.state === "notRunning"
          ? "Podman wird beim Prüfen automatisch gestartet."
          : null;

  // Updates never interrupt a check or an AI job: the offer waits until
  // nothing runs and no other dialog is open; installing waits as well.
  const updateBusy = running
    ? "Eine Prüfung läuft gerade."
    : variationBusy !== null
      ? "Der Variationstest läuft gerade."
    : generating
      ? "Die KI erzeugt gerade Testfälle."
      : fixing
        ? "Die KI korrigiert gerade den Aufgabentext."
        : imagesBusy !== null
          ? "Die Runner-Images werden gerade vorbereitet."
          : starting !== null
            ? "Podman wird gerade gestartet."
            : installing
              ? "Podman wird gerade installiert."
              : null;
  useEffect(() => {
    if (updateOffer !== null && !updateOpen && updateBusy === null && !settingsOpen && !setupOpen) setUpdateOpen(true);
  }, [updateOffer, updateOpen, updateBusy, settingsOpen, setupOpen]);

  const engineState: EngineState = {
    status: docker,
    engine,
    starting,
    startError,
    installing,
    upgrading,
    installNote,
    limitsError,
    repairing,
    repairNote,
    images: { busy: imagesBusy, note: imagesNote },
  };

  return (
    <div className="app">
      <header className="appbar">
        <div className="brand">
          <span className="brand-name">Code-Prüfer</span>
          <span className="brand-tag muted">Programmieraufgaben lokal und sicher testen</span>
        </div>
        <EngineStatus state={engineState} onStart={() => void doStart()} />
        <button
          ref={gearRef}
          className="icon-button"
          aria-label="Einstellungen"
          aria-haspopup="dialog"
          title="Einstellungen (Farbschema, Container-Engine, KI-Modell)"
          onClick={() => setSettingsOpen(true)}
        >
          <GearIcon />
        </button>
      </header>
      <EngineNotices
        state={engineState}
        onRetry={refreshDocker}
        onInstall={() => void doInstall()}
        onRepair={() => void doRepair()}
        onUpgrade={() => void doUpgrade()}
        onAcknowledge={onAcknowledgeNotice}
      />
      <main>
        <CodeEditor
          language={language}
          workspace={workspace}
          theme={theme}
          onChange={setWorkspace}
          onOpen={(kind) => void onOpen(kind)}
          openBlocked={openBlocked}
          info={sourcesInfo}
          notices={
            <ImportNotice
              importing={importing}
              note={importNote}
              onDismiss={() => setImportNote(null)}
            />
          }
          toolbarStart={
            <LanguageSelect
              languages={languages}
              value={languageId}
              onChange={setLanguageId}
              disabled={running || generating || importing}
            />
          }
          toolbarEnd={
            <>
              {runStatus !== null && (
                <span className={running ? "run-status busy" : "run-status"} title={runStatus} aria-live="polite">
                  {runStatus}
                </span>
              )}
              <label
                className="variation-toggle small"
                title="Nach dem Prüfen laufen Code und Musterlösung mit veränderten Werten – so fallen Lösungen auf, die nur für die gegebenen Werte stimmen."
              >
                <input
                  type="checkbox"
                  checked={variationEnabled}
                  onChange={(e) => onVariationToggle(e.target.checked)}
                />
                Auf zufällig richtige Ergebnisse prüfen (Variationstest)
                {variationByAi && (
                  <span
                    className="muted variation-hint"
                    title={
                      variationEnabled
                        ? "Die Aufgabe hat feste Werte bzw. liest keine Eingabe – dort fallen zufällig richtige Lösungen am ehesten auf. Das Häkchen lässt sich jederzeit ändern."
                        : "Die Aufgabe liest Eingaben (oder ist eine Klassen- bzw. Methoden-Aufgabe) – der Variationstest bringt dort wenig. Das Häkchen lässt sich jederzeit setzen."
                    }
                  >
                    (von der KI {variationEnabled ? "gesetzt" : "abgewählt"})
                  </span>
                )}
              </label>
              <button className="primary" onClick={() => void onRun()} disabled={!canRun}>
                {running ? "Prüfe …" : "Prüfen"}
              </button>
            </>
          }
        />
        <TabBar tabs={tabs} active={tab} onChange={selectTab} label="Bereiche" />
        <TabPanel id="task" active={tab === "task"}>
          <TaskStatement
            value={task}
            onChange={setTask}
            confirmed={taskConfirmed}
            onConfirmedChange={setTaskConfirmed}
            imported={imported}
            onImported={onImported}
            ai={ai}
            aiBusy={generating}
            onOpenSetup={() => setSetupOpen(true)}
            onFixingChange={setFixing}
          />
        </TabPanel>
        <TabPanel id="tests" active={tab === "tests"}>
          <div className="tests-layout">
            <TestCaseEditor
              language={languageId}
              tests={tests}
              onChange={setTests}
              compareMode={compareMode}
              onCompareModeChange={setCompareMode}
              compareModeKey={compareModeKey}
              forbidTrailingNewline={forbidTrailingNewline}
              onForbidTrailingNewlineChange={setForbidTrailingNewline}
            />
            <aside className="tests-aside">
              <AiPanel
                status={ai}
                blockedReason={aiBlocked}
                taskText={task}
                language={languageId}
                compareMode={compareMode}
                onResult={onAiResult}
                templates={outputTemplates}
                onDropTemplates={() => setAiData((d) => (d ? { ...d, templates: [] } : d))}
                onApplyMode={(m) => {
                  setCompareMode(m);
                  setCompareModeKey((k) => k + 1);
                }}
                onOpenSetup={() => setSetupOpen(true)}
                onRunningChange={setGenerating}
                onFinished={(failed, err) => {
                  selectTab("tests");
                  if (err) noteLimits(err);
                  // Engine errors, or the backend started the engine: show the real state.
                  if (failed || docker?.state !== "ok") refreshDocker();
                }}
              />
              {aiNote && <p className="note warn small">{aiNote}</p>}
            </aside>
          </div>
        </TabPanel>
        <TabPanel id="result" active={tab === "result"}>
          <section className="card" aria-labelledby="result-heading">
            <h2 id="result-heading" className="sr-only">
              Ergebnis
            </h2>
            {running && <p className="note busy">{progressText(progress)}</p>}
            {error && <div className="banner error">{error}</div>}
            {shownReport &&
              !running &&
              ioAssumptionNote &&
              tests.some((t) => t.origin === "ai") &&
              shownReport.passed < shownReport.total && (
                <p className="note warn small" role="note">
                  <strong>Hinweis zu den KI-Testfällen:</strong> {ioAssumptionNote}
                </p>
              )}
            {shownReport && !running && (
              <ResultsPanel
                report={shownReport}
                variation={variation}
                variationBusy={variationBusy}
                onCancelVariation={stopVariation}
              />
            )}
            {!report && !running && !error && (
              <p className="empty muted">
                Noch keine Prüfung. Code eingeben, Testfälle anlegen und „Prüfen“ drücken – das Ergebnis
                erscheint hier.
              </p>
            )}
          </section>
        </TabPanel>
      </main>
      {pendingImport && (
        <Modal title="Geöffnete Dateien ersetzen?" onClose={() => setPendingImport(null)}>
          <p>
            {pendingImport.files.length === 1 ? "Die Datei" : `Die ${pendingImport.files.length} Dateien`} ersetzen die
            geöffneten {languages.find((l) => l.id === pendingImport.language)?.name ?? ""}-Dateien im Editor. Änderungen,
            die nicht gespeichert sind, gehen verloren.
          </p>
          <div className="row">
            <button
              className="primary"
              onClick={() => {
                applyImport(pendingImport);
                setPendingImport(null);
              }}
            >
              Ersetzen
            </button>
            <button onClick={() => setPendingImport(null)}>Abbrechen</button>
          </div>
        </Modal>
      )}
      {dragOver && <DropOverlay />}
      {settingsOpen && (
        <SettingsDialog
          onClose={() => setSettingsOpen(false)}
          returnFocus={gearRef}
          themePref={themePref}
          onThemeChange={setThemePref}
          engine={engineState}
          busy={running || generating}
          onStart={() => void doStart()}
          onInstall={() => void doInstall()}
          onRepair={() => void doRepair()}
          onRetry={refreshDocker}
          onUpdateImages={onUpdateImages}
          ai={ai}
          aiBusy={generating}
          onOpenModelSetup={() => {
            // Replace the settings (no stacked dialogs); focus returns to the gear.
            setSettingsOpen(false);
            setSetupOpen(true);
          }}
          update={update}
          updateChecking={updateChecking}
          updateNote={updateNote}
          onUpdateIntervalChange={onUpdateIntervalChange}
          onCheckUpdate={() => void onCheckUpdate()}
        />
      )}
      {updateOpen && updateOffer && (
        <UpdateDialog
          offer={updateOffer}
          busyReason={updateBusy}
          returnFocus={gearRef}
          onLater={() => {
            // „Später“: asked again at the next due check.
            setUpdateOpen(false);
            setUpdateOffer(null);
          }}
        />
      )}
      {setupOpen && (
        <ModelSetup status={ai} onStatus={setAi} onClose={() => setSetupOpen(false)} returnFocus={gearRef} />
      )}
    </div>
  );
}

/** Gear icon (outline, 18 px, currentColor). */
function GearIcon() {
  return (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" focusable="false">
      <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" />
      <circle cx="12" cy="12" r="3" />
    </svg>
  );
}

/** Result of „Öffnen“ below the toolbar: opened files, notes, skipped files, or the error. */
function ImportNotice({
  importing,
  note,
  onDismiss,
}: {
  importing: boolean;
  note: { result: ImportedSources | null; switched: string | null; error: string | null } | null;
  onDismiss: () => void;
}) {
  if (importing) return <span className="note busy">Wird geöffnet …</span>;
  if (!note) return null;
  const dismiss = (
    <button type="button" className="link-button" onClick={onDismiss} title="Hinweis ausblenden">
      Ausblenden
    </button>
  );
  if (note.error)
    return (
      <span className="note error import-note" role="alert">
        {note.error} {dismiss}
      </span>
    );
  const r = note.result;
  if (!r) return null;
  const n = r.files.length;
  return (
    <div className="note ok import-note" role="status">
      <span>
        {n === 1 ? "1 Datei geöffnet" : `${n} Dateien geöffnet`}
        {note.switched && ` – Sprache auf ${note.switched} umgestellt`}. {dismiss}
      </span>
      {r.notes.map((t) => (
        <span key={t} className="import-detail">
          {t}
        </span>
      ))}
      {r.skipped.length > 0 && (
        <details>
          <summary>
            {r.skipped.length === 1 ? "1 Eintrag" : `${r.skipped.length} Einträge`} nicht übernommen
          </summary>
          <ul className="skipped-list">
            {r.skipped.map((x, i) => (
              <li key={i}>
                <code>{x.path}</code> – {x.reason}
              </li>
            ))}
          </ul>
        </details>
      )}
    </div>
  );
}
