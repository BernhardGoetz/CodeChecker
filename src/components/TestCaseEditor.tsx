import { useState } from "react";
import type { AlternativeOutput, CompareMode, TestCase } from "../api";
import { CompareModeSelect } from "./CompareModeSelect";
import { endingStatus, endsWithNewline } from "./VisibleWhitespace";

interface Props {
  /** Language of the submission (template of a new test program). */
  language: string;
  tests: TestCase[];
  onChange: (tests: TestCase[]) => void;
  /** null while the settings are invalid (e.g. tolerance). */
  compareMode: CompareMode | null;
  onCompareModeChange: (mode: CompareMode | null) => void;
  /** Changes when the mode is set from outside (AI suggestion). */
  compareModeKey?: number;
  /** „Zeilenumbruch am Ende verbieten“ (independent of the compare mode). */
  forbidTrailingNewline: boolean;
  onForbidTrailingNewlineChange: (forbid: boolean) => void;
}

/** Same limit as MAX_TESTS in src-tauri/src/runner/mod.rs. */
export const MAX_TESTS = 50;

let nextId = 1000;
export const newTestCase = (n: number): TestCase => ({
  id: nextId++,
  name: `Test ${n}`,
  input: "",
  expected: "",
});

/** Starting point of a hand-written test program (issue #59). */
export function programTemplate(language: string): string {
  return language === "java"
    ? `public class CodePrueferTest {
    public static void main(String[] args) {
        // Klassen und Methoden der Abgabe direkt aufrufen, jedes Ergebnis ausgeben, z. B.:
        // BankAccount konto = new BankAccount("Max");
        // System.out.println(konto.deposit(100));
    }
}
`
    : `# Klassen und Funktionen der Abgabe sind schon definiert, z. B.:
# konto = BankAccount("Max")
# print(konto.deposit(100))
`;
}

const PROGRAM_HINT: Record<string, string> = {
  java:
    "Eine Klasse mit main (z. B. CodePrueferTest) oder nur Anweisungen. Die Klassen der Abgabe sind ohne import erreichbar (Pakete werden automatisch importiert); eine eigene main der Abgabe wird nicht gestartet.",
  python:
    "Ein Skript; die Klassen und Funktionen der Abgabe sind schon definiert. Beim Laden der Abgabe läuft kein Demo-Code unter if __name__ == \"__main__\", input() bekommt keine Eingabe.",
};

/** "67 %" */
const percent = (x: number) => `${Math.round(x * 100)} %`;

/**
 * The AI solutions disagreed on this input: the expected output is the
 * majority's, the other outputs are shown so that it can be checked by hand.
 */
function Disagreement({
  agreement,
  alternatives,
}: {
  agreement: number | undefined;
  alternatives: AlternativeOutput[];
}) {
  const others = alternatives.reduce((n, a) => n + a.count, 0);
  return (
    <div className="note warn ai-disagreement">
      <p>
        Die KI-Lösungen waren sich nicht einig
        {agreement !== undefined && ` (Übereinstimmung ${percent(agreement)})`}. Die erwartete Ausgabe
        stammt von der Mehrheit – bitte anhand der Aufgabe prüfen. Andere Lösungen ({others}) gaben aus:
      </p>
      {alternatives.map((a, i) => (
        <div key={i}>
          <span className="muted">
            {a.count} {a.count === 1 ? "Lösung" : "Lösungen"}
            {a.truncated && " (gekürzt)"}:
          </span>
          <pre className="output">
            {a.output}
            {a.truncated && "…"}
          </pre>
        </div>
      ))}
    </div>
  );
}

export function TestCaseEditor({
  language,
  tests,
  onChange,
  compareMode,
  onCompareModeChange,
  compareModeKey,
  forbidTrailingNewline,
  onForbidTrailingNewlineChange,
}: Props) {
  const update = (id: number, patch: Partial<TestCase>) =>
    onChange(tests.map((t) => (t.id === id ? { ...t, ...patch } : t)));
  // AI expected outputs are the executed reference solution; if that ends
  // with a line break, the forbid option can make these tests fail. The
  // hint is shown once (again only when more such tests appear).
  const aiWithNewline = forbidTrailingNewline
    ? tests.filter((t) => t.origin === "ai" && endsWithNewline(t.expected)).length
    : 0;
  const [hintDismissedAt, setHintDismissedAt] = useState(0);

  return (
    <section className="card tests-main" aria-labelledby="tests-heading">
      <div className="card-header">
        <h2 id="tests-heading">Testfälle</h2>
        <span className="muted small">
          {tests.length} von höchstens {MAX_TESTS}
        </span>
      </div>
      <div className="compare-settings">
        <div className="compare-mode small">
          <CompareModeSelect key={compareModeKey} value={compareMode} onChange={onCompareModeChange} />
          <label
            className="inline"
            title="Jede Ausgabe, die mit einem Zeilenumbruch endet (z. B. durch println oder print()), gilt als nicht bestanden – unabhängig vom Vergleich und von der erwarteten Ausgabe."
          >
            <input
              type="checkbox"
              checked={forbidTrailingNewline}
              onChange={(e) => onForbidTrailingNewlineChange(e.target.checked)}
            />{" "}
            Zeilenumbruch am Ende verbieten
          </label>
        </div>
      </div>
      {aiWithNewline > hintDismissedAt && (
        <div className="note warn small">
          Die erwarteten Ausgaben der KI-Testfälle stammen aus der ausgeführten Musterlösung – und die
          endet selbst mit einem Zeilenumbruch ({aiWithNewline}{" "}
          {aiWithNewline === 1 ? "Testfall" : "Testfälle"}). Mit „Zeilenumbruch am Ende verbieten“
          können diese Tests deshalb fehlschlagen, bei „Zeilen (exakt)“ ohne Ignorieren des
          Zeilenendes sogar immer. Bitte die erwartete Ausgabe prüfen.{" "}
          <button onClick={() => setHintDismissedAt(aiWithNewline)}>Verstanden</button>
        </div>
      )}
      {tests.length === 0 && <p className="muted">Noch keine Testfälle angelegt.</p>}
      {tests.map((t) => (
        <div key={t.id} className="testcase">
          <div className="testcase-head">
            {t.origin === "ai" && (
              <span className="badge ai" title="Von der KI erzeugt – bitte prüfen">
                KI
              </span>
            )}
            <input
              className="test-name"
              value={t.name}
              onChange={(e) => update(t.id, { name: e.target.value })}
              aria-label="Name des Testfalls"
            />
            <select
              className="test-kind small"
              value={t.program !== undefined ? "program" : "input"}
              onChange={(e) =>
                update(t.id, {
                  program: e.target.value === "program" ? programTemplate(language) : undefined,
                })
              }
              aria-label="Art des Testfalls"
              title="Eingabe: das Programm bekommt die Eingabe über stdin. Testprogramm: ein kleines Programm ruft Klassen und Methoden der Abgabe direkt auf (für Aufgaben ohne Hauptprogramm)."
            >
              <option value="input">Eingabe (stdin)</option>
              <option value="program">Testprogramm</option>
            </select>
            <button
              className="danger ghost"
              onClick={() => onChange(tests.filter((x) => x.id !== t.id))}
              title="Testfall entfernen"
            >
              Entfernen
            </button>
          </div>
          <div className={t.program !== undefined ? "io io-program" : "io"}>
            {t.program !== undefined ? (
              <label>
                Testprogramm
                <textarea
                  className="code"
                  rows={9}
                  value={t.program}
                  spellCheck={false}
                  onChange={(e) => update(t.id, { program: e.target.value })}
                />
                <span className="field-status">{PROGRAM_HINT[language] ?? ""}</span>
              </label>
            ) : (
              <label>
                Eingabe (stdin)
                <textarea
                  rows={4}
                  value={t.input}
                  spellCheck={false}
                  onChange={(e) => update(t.id, { input: e.target.value })}
                />
              </label>
            )}
            <label>
              {t.program !== undefined ? "Erwartete Ausgabe des Testprogramms" : "Erwartete Ausgabe (stdout)"}
              <textarea
                rows={4}
                value={t.expected}
                spellCheck={false}
                onChange={(e) => update(t.id, { expected: e.target.value })}
              />
              <span
                className={
                  forbidTrailingNewline && endsWithNewline(t.expected)
                    ? "field-status warn-text"
                    : "field-status"
                }
              >
                {endingStatus(t.expected)}
              </span>
            </label>
          </div>
          {t.origin === "ai" && (
            <div className="testcase-origin small">
              {t.aiAlternatives && t.aiAlternatives.length > 0 && (
                <Disagreement agreement={t.aiAgreement} alternatives={t.aiAlternatives} />
              )}
              {t.aiExpected !== undefined && t.expected !== t.aiExpected && (
                <p className="muted">
                  {t.program !== undefined
                    ? "Erwartung geändert – der Testfall ist weiterhin als KI-Testfall markiert."
                    : "Erwartung geändert – der Testfall ist weiterhin als KI-Testfall markiert und wird tolerant geprüft (Eingabeaufforderungen zählen nicht als Ausgabe)."}
                </p>
              )}
              <label className="inline" htmlFor={`strict-${t.id}`}>
                <input
                  id={`strict-${t.id}`}
                  type="checkbox"
                  checked={false}
                  onChange={(e) => {
                    if (e.target.checked)
                      update(t.id, {
                        origin: undefined,
                        aiExpected: undefined,
                        aiAgreement: undefined,
                        aiAlternatives: undefined,
                      });
                  }}
                />{" "}
                KI-Markierung entfernen (Testfall wie handgeschrieben streng prüfen)
              </label>
            </div>
          )}
        </div>
      ))}
      <button
        className="add-test"
        onClick={() => onChange([...tests, newTestCase(tests.length + 1)])}
        disabled={tests.length >= MAX_TESTS}
        title={tests.length >= MAX_TESTS ? `Höchstens ${MAX_TESTS} Testfälle pro Prüfung` : undefined}
      >
        + Testfall hinzufügen
      </button>
    </section>
  );
}
