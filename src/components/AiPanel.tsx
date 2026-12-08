import { useEffect, useId, useRef, useState } from "react";
import {
  CANCELLED,
  cancelAi,
  generateTests,
  onAiProgress,
  type AiProgress,
  type AiStatus,
  type CompareMode,
  type GenerateResult,
  type OutputTemplate,
} from "../api";

interface Props {
  status: AiStatus | null;
  /** German reason why generating is not possible now, or null. */
  blockedReason: string | null;
  taskText: string;
  language: string;
  compareMode: CompareMode | null;
  /** Generated tests are appended by the parent. */
  /** taskText: the text the tests were generated for. */
  onResult: (r: GenerateResult, taskText: string) => void;
  /** Output templates in use (held by the parent, used as format check). */
  templates: OutputTemplate[];
  /** „Vorlage nicht verwenden“. */
  onDropTemplates: () => void;
  onApplyMode: (mode: CompareMode) => void;
  onOpenSetup: () => void;
  onRunningChange: (running: boolean) => void;
  /** Called when a generation ended: the backend may have started the engine (or found it gone). */
  /** `error`: the German error text of a failed generation. */
  onFinished: (failed: boolean, error?: string) => void;
}

/** Same rule as placeholder_kind in src-tauri/src/runner/template.rs. */
function placeholderKind(token: string): "integer" | "decimal" | "text" {
  if (/^[+-]?\d+$/.test(token)) return "integer";
  if (/^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/.test(token)) return "decimal";
  return "text";
}

const PLACEHOLDER_KIND = {
  integer: "eine Ganzzahl (ohne Nachkommastellen)",
  decimal: "eine Zahl",
  text: "einen beliebigen Text",
} as const;

const LEVEL_TEXT = { green: "Grün", yellow: "Gelb", red: "Rot" } as const;
const LEVEL_HINT = {
  green: "Hohe Konfidenz: Beispiele des Blatts bestanden, Lösungen einig.",
  yellow: "Nur ein Hinweis: erwartete Ausgaben bitte prüfen.",
  red: "Keine verlässlichen Testfälle möglich.",
} as const;

/** "12,3 s" (one decimal below 10 s). */
function seconds(ms: number): string {
  const s = ms / 1000;
  return `${s < 10 ? s.toFixed(1).replace(".", ",") : Math.round(s)} s`;
}

/** Duration per step, e.g. "Analyse 24 s · Lösungen 31 s · …" (steps without time left out). */
function phaseTimes(stats: GenerateResult["stats"]): string | null {
  const p = stats.phaseMs;
  if (!p) return null;
  const parts: [string, number][] = [
    ["Analyse", p.structure],
    ["Lösungen", p.solutions],
    ["Reparatur", p.repairs],
    ["Eingaben", p.inputs],
    ["Mehrheitsentscheid", p.majority],
  ];
  const text = parts
    .filter(([, ms]) => ms > 0)
    .map(([name, ms]) => `${name} ${seconds(ms)}`)
    .join(" · ");
  const prompt =
    stats.promptTokens && stats.promptMs
      ? ` · Prompt: ${stats.promptTokens} Token in ${seconds(stats.promptMs)}`
      : "";
  return text ? text + prompt : null;
}

/** Number of tests on which the solutions disagreed (with outputs to show). */
function disagreeing(r: GenerateResult): number {
  return r.tests.filter((t) => (t.alternatives ?? []).length > 0).length;
}

export function modeName(m: CompareMode): string {
  if (m.kind === "lines") return "Zeilen (exakt)";
  if (m.kind === "tokens") return "Wörter (Leerraum egal)";
  return "Zahlen mit Toleranz";
}

function sameMode(a: CompareMode | null, b: CompareMode | null): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}

function progressLine(p: AiProgress | null, seconds: number): string {
  if (!p) return `KI wird gestartet … (${seconds} s)`;
  const parts = [p.message];
  if (p.tokensPerSecond !== null) parts.push(`${p.tokensPerSecond.toFixed(1).replace(".", ",")} Token/s`);
  if (p.etaText) parts.push(`noch ${p.etaText}`);
  else if (p.etaSeconds !== null && p.etaSeconds > 0) parts.push(`noch ca. ${formatDuration(p.etaSeconds)}`);
  parts.push(`${formatDuration(seconds)} vergangen`);
  return parts.join(" · ");
}

function formatDuration(s: number): string {
  if (s < 60) return `${s} s`;
  return `${Math.floor(s / 60)} min ${s % 60} s`;
}

/** "Testfälle mit KI erzeugen": progress, cancel, confidence, reference solution. */
export function AiPanel({
  status,
  blockedReason,
  taskText,
  language,
  compareMode,
  onResult,
  templates,
  onDropTemplates,
  onApplyMode,
  onOpenSetup,
  onRunningChange,
  onFinished,
}: Props) {
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<AiProgress | null>(null);
  const [seconds, setSeconds] = useState(0);
  const [result, setResult] = useState<GenerateResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [cancelled, setCancelled] = useState(false);
  const [modeApplied, setModeApplied] = useState(false);
  // Reference solution hidden by default; hidden again for every new run.
  const [showSolution, setShowSolution] = useState(false);
  const solutionId = useId();
  const timer = useRef<number | null>(null);

  useEffect(() => {
    const unlisten = onAiProgress(setProgress);
    return () => {
      void unlisten.then((f) => f());
      if (timer.current !== null) window.clearInterval(timer.current);
    };
  }, []);

  const generate = async () => {
    setRunning(true);
    onRunningChange(true);
    setError(null);
    setCancelled(false);
    setResult(null);
    setShowSolution(false);
    setModeApplied(false);
    setProgress(null);
    setSeconds(0);
    const started = Date.now();
    timer.current = window.setInterval(() => setSeconds(Math.round((Date.now() - started) / 1000)), 1000);
    let failed = false;
    let errorText: string | undefined;
    try {
      const text = taskText;
      const r = await generateTests({
        taskText: text,
        language,
        compareMode: compareMode ?? undefined,
      });
      setResult(r);
      onResult(r, text);
    } catch (e) {
      if (String(e) === CANCELLED) setCancelled(true);
      else {
        errorText = String(e);
        setError(errorText);
        failed = true;
      }
    } finally {
      if (timer.current !== null) window.clearInterval(timer.current);
      timer.current = null;
      setRunning(false);
      onRunningChange(false);
      onFinished(failed, errorText);
    }
  };

  const modelReady = status?.modelReady ?? false;
  const aiAvailable = status?.hardware.aiAvailable ?? true;
  const suggestion = result?.suggestedCompareMode ?? null;
  const showSuggestion =
    suggestion !== null && !modeApplied && !sameMode(suggestion, compareMode) && result?.confidence.level !== "red";

  return (
    <section className="card ai-panel" aria-labelledby="ai-heading">
      <div className="card-header">
        <h2 id="ai-heading">Testfälle mit KI</h2>
        {!modelReady && (aiAvailable || (status?.retired.length ?? 0) > 0) && (
          // Without enough RAM only to delete a no longer supported model.
          <button onClick={onOpenSetup} disabled={running} className="attention">
            {aiAvailable ? "KI-Modell einrichten …" : "KI-Modell verwalten …"}
          </button>
        )}
      </div>
      <div className="toolbar wrap">
        <button
          onClick={() => void generate()}
          disabled={running || blockedReason !== null}
          title={blockedReason ?? "Erzeugt Testfälle aus der Aufgabenstellung (lokal, ohne Internet)"}
        >
          {running ? "KI arbeitet …" : "Testfälle mit KI erzeugen"}
        </button>
        {running && <button onClick={() => void cancelAi()}>Abbrechen</button>}
        {!running && blockedReason && <span className="muted small">{blockedReason}</span>}
      </div>
      {running && (
        <div className="ai-progress small">
          <span>{progressLine(progress, seconds)}</span>
          {progress?.current != null && progress.total != null && (
            <progress max={progress.total} value={progress.current} />
          )}
        </div>
      )}
      {!running && !result && !error && !cancelled && (
        <p className="muted small">
          Die KI schreibt mehrere Lösungen und Testeingaben; die erwarteten Ausgaben entstehen durch
          Ausführen der Lösungen, die die Beispiele des Blatts bestehen. Bei Klassen- und
          Methoden-Aufgaben ohne Hauptprogramm schreibt sie stattdessen Testprogramme, die die
          Methoden direkt aufrufen. Je nach Rechner dauert das 1–10 Minuten.
        </p>
      )}
      {cancelled && <p className="muted small">Abgebrochen.</p>}
      {error && <div className="banner error small">{error}</div>}
      {result?.unsupported === "API_TASK" && (
        <div className="ai-result">
          <div className="note small" role="status">
            <strong>Klassen-Aufgabe erkannt – keine Testfälle.</strong>
            <ul className="reasons">
              {result.confidence.reasons.map((r) => (
                <li key={r}>{r}</li>
              ))}
            </ul>
          </div>
        </div>
      )}
      {result && !result.unsupported && (
        <div className="ai-result">
          <div className="row">
            <span className={`status conf-${result.confidence.level}`}>
              Konfidenz: {LEVEL_TEXT[result.confidence.level]}
            </span>
            <span className="small muted">{LEVEL_HINT[result.confidence.level]}</span>
          </div>
          {result.ioAssumptionNote && (
            <p className="note small" role="note">
              <strong>Methoden-Aufgabe:</strong> {result.ioAssumptionNote}
            </p>
          )}
          <ul className="small reasons">
            {result.confidence.reasons
              .filter((r) => r !== result.ioAssumptionNote)
              .map((r) => (
                <li key={r}>{r}</li>
              ))}
          </ul>
          {result.taskKind === "api" && (
            <p className="small muted">
              {result.tests.length} Testfälle mit Testprogramm übernommen (mit „KI“ markiert) ·{" "}
              {result.stats.solutionsPassed} von {result.stats.solutionsRequested} Lösungen übersetzt ·{" "}
              {result.stats.programsGenerated ?? 0} Testprogramm(e) geschrieben
              {(result.stats.programsDiscarded ?? 0) > 0 && `, ${result.stats.programsDiscarded} verworfen`} ·{" "}
              {Math.round(result.stats.durationMs / 1000)} s · kein Variationstest (Testprogramme)
            </p>
          )}
          <p className="small muted" hidden={result.taskKind === "api"}>
            {result.tests.length} Testfälle übernommen (mit „KI“ markiert) ·{" "}
            {result.stats.solutionsPassed} von {result.stats.solutionsRequested} Lösungen bestanden ·{" "}
            {result.stats.examplesFound} Beispiel(e) aus dem Blatt
            {result.stats.templatesFound > 0 && ` · ${result.stats.templatesFound} Ausgabevorlage(n)`}
            {(result.stats.templatesDiscarded ?? 0) + (result.stats.templatesMerged ?? 0) > 0 &&
              ` (${(result.stats.templatesDiscarded ?? 0) + (result.stats.templatesMerged ?? 0)} verworfen/zusammengeführt)`}
            {result.stats.noInput && " · Aufgabe liest keine Eingabe"}
            {result.stats.fixedValues && " (feste Werte laut Aufgabentext)"}
            {(result.stats.solutionsReadInput ?? 0) > 0 &&
              ` · ${result.stats.solutionsReadInput} Lösung(en) lasen trotzdem eine Eingabe (verworfen)`}
            {(result.stats.solutionsIgnoringInput ?? 0) > 0 &&
              ` · ${result.stats.solutionsIgnoringInput} Lösung(en) ignorierten die Eingabe`}
            {(result.stats.inputsInvalid ?? 0) > 0 &&
              ` · ${result.stats.inputsInvalid} ungültige KI-Eingabe(n) nicht übernommen`}
            {(result.stats.testsRedundant ?? 0) > 0 &&
              ` · ${result.stats.testsRedundant} gleichartige Testfälle weggelassen`}
            {(result.stats.inputsOutOfRange ?? 0) > 0 &&
              ` · ${result.stats.inputsOutOfRange} KI-Eingabe(n) außerhalb der Grenzen der Aufgabe verworfen`}
            {(result.stats.inputsLikeOutput ?? 0) > 0 &&
              ` · ${result.stats.inputsLikeOutput} KI-Eingabe(n) verworfen, weil sie Ausgaben statt Eingaben waren`}
            {(result.stats.testsOverflow ?? 0) > 0 &&
              ` · ${result.stats.testsOverflow} Testfall/-fälle mit vermutetem Überlauf verworfen`} ·{" "}
            {Math.round(result.stats.durationMs / 1000)} s
            {result.stats.tokensPerSecond !== null &&
              ` · ${result.stats.tokensPerSecond.toFixed(1).replace(".", ",")} Token/s`}
          </p>
          {disagreeing(result) > 0 && (
            <div className="note warn small">
              Bei {disagreeing(result)} {disagreeing(result) === 1 ? "Testfall" : "Testfällen"} waren sich die
              Lösungen nicht einig. Die abweichenden Ausgaben stehen beim jeweiligen Testfall (Reiter
              „Testfälle“) – bitte die erwartete Ausgabe dort prüfen.
              <details>
                <summary>Abweichende Ausgaben anzeigen</summary>
                {result.tests
                  .filter((t) => (t.alternatives ?? []).length > 0)
                  .map((t) => (
                    <div key={t.name}>
                      <strong>{t.name}</strong>: übernommen (Mehrheit, {Math.round(t.agreement * 100)} %)
                      <pre className="output">{t.expected}</pre>
                      Andere Lösungen gaben aus:
                      {(t.alternatives ?? []).map((a, i) => (
                        <div key={i}>
                          <span className="muted">
                            {a.count}× {a.truncated && "(gekürzt)"}
                          </span>
                          <pre className="output">
                            {a.output}
                            {a.truncated && "…"}
                          </pre>
                        </div>
                      ))}
                    </div>
                  ))}
              </details>
            </div>
          )}
          {phaseTimes(result.stats) && (
            <details className="small muted">
              <summary>Zeit je Schritt</summary>
              <span title="Die Testeingaben entstehen gleichzeitig mit den Lösungen.">
                {phaseTimes(result.stats)}
              </span>
            </details>
          )}
          {showSuggestion && suggestion && (
            <div className="row small">
              <span>
                Die KI schlägt den Vergleich „{modeName(suggestion)}“ vor (aktuell:{" "}
                {compareMode ? `„${modeName(compareMode)}“` : "ungültig"}).
              </span>
              <button
                onClick={() => {
                  onApplyMode(suggestion);
                  setModeApplied(true);
                }}
              >
                Vorschlag übernehmen
              </button>
            </div>
          )}
          {templates.length > 0 && (
            <div className="ai-template small">
              <div className="row">
                <strong>Ausgabevorlage erkannt</strong>
                <button onClick={onDropTemplates}>Vorlage nicht verwenden</button>
              </div>
              <p className="muted">
                {[...new Set(templates.flatMap((t) => t.placeholders))].map((p) => (
                  <span key={p}>
                    Platzhalter {p} steht für {PLACEHOLDER_KIND[placeholderKind(p)]}.{" "}
                  </span>
                ))}
                Beim Prüfen muss die Ausgabe dieses Format haben, sonst lautet das Ergebnis „Ausgabeformat
                weicht von Vorlage ab“.
              </p>
              {templates.map((t) => (
                <pre key={t.text} className="output">
                  {t.text}
                </pre>
              ))}
            </div>
          )}
          {result.referenceSolution && (
            <>
              {/* Disclosure button: the label says what a click does, aria-expanded the state. */}
              <button
                type="button"
                className="solution-toggle"
                aria-expanded={showSolution}
                aria-controls={solutionId}
                onClick={() => setShowSolution((v) => !v)}
              >
                {showSolution ? "Musterlösung ausblenden" : "Musterlösung anzeigen"}
                {(result.referenceFiles?.length ?? 0) > 1 && ` (${result.referenceFiles?.length} Dateien)`}
              </button>
              {(result.referenceFiles?.length ?? 0) > 1 ? (
                // Several files: one block per file, headed by its path.
                <div id={solutionId} hidden={!showSolution}>
                  {result.referenceFiles?.map((f) => (
                    <div key={f.path}>
                      <p className="small muted">
                        <code>{f.path}</code>
                      </p>
                      <pre className="output solution-code">{f.content}</pre>
                    </div>
                  ))}
                </div>
              ) : (
                <pre id={solutionId} className="output solution-code" hidden={!showSolution}>
                  {result.referenceSolution}
                </pre>
              )}
            </>
          )}
        </div>
      )}
    </section>
  );
}
