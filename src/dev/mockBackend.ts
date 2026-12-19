// DEV ONLY: mocked Tauri backend for the browser preview
// (`VITE_MOCK=1 npm run dev`). Imported from main.tsx behind
// import.meta.env.DEV, so it is not part of production builds.
import type { Channel } from "@tauri-apps/api/core";
import { mockIPC } from "@tauri-apps/api/mocks";
import type {
  AiStatus,
  ImportResult,
  InstallProgress,
  LanguageInfo,
  RunReport,
  RunRequest,
  UpdateInfo,
  VariationRequest,
  VariationResult,
} from "../api";

const PY = `def gruss(name: str) -> str:
    return f"Hallo, {name}!"


def main() -> None:
    n = int(input())
    for _ in range(n):
        name = input().strip()
        print(gruss(name))


if __name__ == "__main__":
    main()
`;

const JAVA = `import java.util.Scanner;

public class Main {
    public static void main(String[] args) {
        Scanner in = new Scanner(System.in);
        System.out.println("Hallo, " + in.nextLine() + "!");
    }
}
`;

const LANGUAGES: LanguageInfo[] = [
  { id: "python", name: "Python 3.15", sourceFile: "main.py", extensions: ["py"], template: PY, image: "ghcr.io/bernhardgoetz/code-pruefer-python:1", runTimeoutSecs: 5 },
  { id: "java", name: "Java 25", sourceFile: "<Klassenname>.java", extensions: ["java"], template: JAVA, image: "ghcr.io/bernhardgoetz/code-pruefer-java:1", runTimeoutSecs: 10 },
];

const IMPORTED_SOURCES = {
  language: "java",
  files: [
    {
      path: "app/Main.java",
      content:
        "package app;\n\nimport bank.BankAccount;\n\npublic class Main {\n    public static void main(String[] args) {\n        BankAccount a = new BankAccount(\"Max\");\n        System.out.println(a.deposit(100));\n    }\n}\n",
    },
    {
      path: "app/Demo.java",
      content: "package app;\n\npublic class Demo {\n    public static void main(String[] args) {\n        System.out.println(\"Demo\");\n    }\n}\n",
    },
    {
      path: "bank/BankAccount.java",
      content:
        "package bank;\n\npublic class BankAccount {\n    private double balance;\n    public BankAccount(String owner) {}\n    public String deposit(double amount) {\n        balance += amount;\n        return \"Your current balance is €\" + balance;\n    }\n}\n",
    },
  ],
  skipped: [
    { path: "Übung 1/notizen.txt", reason: "keine Quelltextdatei (nur .java und .py werden übernommen)" },
    { path: "Übung 1/out/", reason: "Build- oder Systemordner – ignoriert" },
  ],
  notes: ["Der gemeinsame Ordner „Übung 1“ wurde entfernt; die Pfade beginnen darunter."],
};

const AI: AiStatus = {
  hardware: { totalRamBytes: 16e9, physicalCores: 8, appleSilicon: false, avx2: true, aiAvailable: true, suggestedModel: "qwen-7b", warnings: [] },
  models: [
    { id: "qwen-7b", name: "Qwen2.5-Coder 7B", sizeBytes: 4.7e9, license: "Apache-2.0", known: true, pinned: true, installed: true, verified: true, repo: null, quant: "Q4_K_M", importedParts: 0, missingParts: [], partialBytes: 0, suggested: true, selected: true },
  ],
  retired: [],
  selected: "qwen-7b",
  modelReady: true,
  runtimeAvailable: true,
  runtimeError: null,
  llamaVersion: "b6000",
  modelsDir: "C:\\Users\\Schüler\\AppData\\Local\\Code-Prüfer\\models",
};

const SHEET = `<svg xmlns="http://www.w3.org/2000/svg" width="600" height="800" viewBox="0 0 600 800"><rect width="600" height="800" fill="#fdfdfb"/><g font-family="Georgia,serif" fill="#222"><text x="48" y="80" font-size="28" font-weight="bold">Aufgabe 3: Begrüßung</text><text x="48" y="130" font-size="18">Schreibe ein Programm, das zuerst eine Zahl n</text><text x="48" y="158" font-size="18">und danach n Namen einliest. Für jeden Namen</text><text x="48" y="186" font-size="18">soll „Hallo, &lt;Name&gt;!“ ausgegeben werden.</text><text x="48" y="240" font-size="18" font-weight="bold">Beispiel</text><text x="48" y="272" font-size="16" font-family="monospace">Eingabe: 2 / Anna / Ben</text><text x="48" y="300" font-size="16" font-family="monospace">Ausgabe: Hallo, Anna! / Hallo, Ben!</text></g><g stroke="#ccc">${Array.from({ length: 14 }, (_, i) => `<line x1="48" x2="552" y1="${360 + i * 30}" y2="${360 + i * 30}"/>`).join("")}</g></svg>`;

const IMPORTED: ImportResult = {
  fileName: "Aufgabe-3.png",
  text:
    "Aufgabe 3: Begrüßung\n\nSchreibe ein Programm, das zuerst eine Zahl n und danach n Namen einliest.\nFür jeden Namen soll „Hallo, <Name>!“ ausgegeben werden.\n\nBeispiel\nEingabe:\n2\nAnna\nBen\nAusgabe:\nHallo, Anna!\nHallo, Ben!\n",
  source: "image",
  pages: 1,
  ocrUsed: true,
  warnings: [],
  preview: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(SHEET)}`,
};

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

function report(req: RunRequest): RunReport {
  const files = req.files && req.files.length > 0 ? req.files.map((f) => f.path) : undefined;
  return {
    language: req.language,
    files,
    entry: files ? (req.entry ?? null) : null,
    image: LANGUAGES.find((l) => l.id === req.language)?.image ?? "",
    compile: null,
    compileOk: true,
    hint: null,
    passed: req.tests.length - 1,
    total: req.tests.length,
    tests: req.tests.map((t, i) => {
      const failed = i === 1;
      // AI tests: the first one shows the prompt tolerance.
      const prompt = !failed && t.origin === "ai" && i === req.tests.findIndex((x) => x.origin === "ai");
      const stdout = failed ? "Hallo, Anna! \nHallo,Ben!\n" : prompt ? `Name eingeben: ${t.expected}` : t.expected;
      return {
        index: i,
        name: t.name,
        status: failed ? "failed" : "passed",
        output: { stdout, stderr: "", stdoutTruncated: false, stderrTruncated: false, exitCode: 0, timedOut: false, durationMs: 41 + i * 7 },
        diff: failed
          ? [
              { kind: "expected", text: "Hallo, Anna!", finalNewline: false },
              { kind: "actual", text: "Hallo, Anna! ", finalNewline: false },
              { kind: "expected", text: "Hallo, Ben!", finalNewline: true },
              { kind: "actual", text: "Hallo,Ben!", finalNewline: true },
            ]
          : [],
        message: prompt ? "Eingabeaufforderungen wurden ignoriert (KI-Testfall): „Name eingeben:“." : null,
        onlyTrailingWhitespaceDiffers: false,
        promptsIgnored: prompt ? ["Name eingeben:"] : [],
      };
    }),
  };
}

// ?update=available (default) | none | error | progress | notConfigured | portable
const UPDATE_NOTES = `Neu in dieser Version:
- Updates: Der Code-Prüfer sucht beim Start nach neuen Versionen (Einstellungen → Updates).
- Testfälle mit KI: schneller auf Rechnern ohne Grafikkarte.
- Texterkennung: bessere Einrückung bei Screenshots.

Behoben:
- „Images aktualisieren“ meldete Fehler doppelt.`;

function updateMock(param: string) {
  let info: UpdateInfo = {
    currentVersion: "1.0.0",
    availability: param === "notConfigured" ? "notConfigured" : param === "portable" ? "portable" : "available",
    interval: "daily",
    lastCheck: Date.parse("2026-10-29T08:15:00Z"),
    releasesUrl: "https://github.com/bernhardgoetz/codechecker/releases",
  };
  const offer = { version: "1.1.0", currentVersion: "1.0.0", notes: UPDATE_NOTES, date: "2026-10-28T12:00:00Z" };
  return async (cmd: string, a: Record<string, unknown>) => {
    switch (cmd) {
      case "update_info":
        return info;
      case "set_update_interval":
        info = { ...info, interval: a.interval as UpdateInfo["interval"] };
        return info;
      case "check_for_update":
        if (info.availability !== "available") return null;
        await sleep(a.manual ? 700 : 100);
        if (param === "error" && a.manual)
          throw "Keine Verbindung zum Update-Server (GitHub). Bitte die Internetverbindung prüfen und es später erneut versuchen.";
        info = { ...info, lastCheck: Date.now() };
        return param === "none" || param === "error" ? null : offer;
      case "install_update": {
        const ch = a.onProgress as Channel<InstallProgress>;
        const total = 27_400_000;
        const stop = param === "progress" ? 0.45 : 1;
        for (let f = 0.05; f <= stop + 1e-9; f += 0.05) {
          await sleep(120);
          ch.onmessage({ kind: "download", downloaded: Math.round(total * f), total });
        }
        if (param === "progress") return new Promise(() => undefined);
        ch.onmessage({ kind: "installing" });
        await sleep(800);
        throw "Vorschau: Installation und Neustart werden im Browser nicht ausgeführt.";
      }
      default:
        return undefined;
    }
  };
}

let noticeShown = false;
let repaired = false;
let upgraded = false;

export function installMock(): void {
  const params = new URLSearchParams(location.search);
  const state = params.get("engine") ?? "ok";
  const update = updateMock(params.get("update") ?? "available");
  mockIPC(
    async (cmd, args) => {
      const a = args as Record<string, unknown>;
      switch (cmd) {
        case "docker_status":
          // ?engine=missing: Windows build with bundled installer; ?engine=missingmac: only podman.io.
          if (state === "missing" || state === "docker") return { state: "notInstalled", installAvailable: true };
          if (state === "missingmac") return { state: "notInstalled", installAvailable: false };
          if (state === "stopped" || state === "stopfail")
            return {
              state: "notRunning",
              reason:
                "npipe:////./pipe/podman-machine-default: Endpunkt nicht vorhanden – die Engine läuft nicht (os error 2); npipe:////./pipe/docker_engine: antwortet, ist aber nicht Podman (Docker Desktop 4.40.0 (Engine 28.3.2)) – der Code-Prüfer nutzt ab 1.2.0 nur Podman",
            };
          if (state === "tcp")
            return {
              state: "ok",
              product: "Docker Desktop",
              version: "28.3.2",
              warning: 
                "Achtung: CONTAINER_HOST/DOCKER_HOST=tcp://192.168.1.20:2375 verbindet unverschlüsselt und ohne Anmeldung über das Netzwerk. Wer diesen Port erreicht, kann Container starten und den Rechner übernehmen. Bitte nur auf dem eigenen Rechner verwenden oder auf den Socket bzw. die Named Pipe der Engine umstellen.",
            };
          // ?engine=outdated: Podman 5.8.11 for all users (older setup) – offers the update.
          if (state === "outdated" && !upgraded)
            return {
              state: "ok",
              product: "Podman",
              version: "5.8.11",
              outdated: { found: "5.8.11", target: "6.2.1", scope: "legacy", upgradeAvailable: true },
            };
          return { state: "ok", product: "Podman", version: "6.2.1" };
        case "upgrade_podman":
          await sleep(1500);
          upgraded = true;
          return "Podman wurde auf Version 6.2.1 aktualisiert. Funktionieren danach die Grenzen der Prüf-Container nicht (Podman-Maschine aus der alten Version), bitte „Podman-Umgebung reparieren“ wählen.";
        case "start_engine":
          await sleep(800);
          // ?engine=stopfail: the automatic start fails (header shows „… starten“).
          if (state === "stopfail")
            throw "Podman wurde gestartet, antwortet aber nach 120 s noch nicht. Bitte „Erneut prüfen“ klicken; hilft das nicht, den Computer neu starten.";
          return { state: "ok", product: "Podman", version: "6.2.1" };
        case "get_engine":
          // ?engine=docker: update from 1.1.x with Docker Desktop (one-time notice).
          return { engine: "podman", source: "registry", dockerMigration: state === "docker" && !noticeShown };
        case "acknowledge_engine_notice":
          noticeShown = true;
          return { engine: "podman", source: "config", dockerMigration: false };
        case "install_podman":
          await sleep(1500);
          return "Podman wurde installiert. Die Podman-Maschine wird beim ersten Prüfen eingerichtet (einmalig, kann einige Minuten dauern).";
        case "list_languages":
          return LANGUAGES;
        case "prepare_images":
          await sleep(300);
          // ?engine=limits: rootless machine without cgroup controllers (offers the repair).
          if (state === "limits" && !repaired)
            return {
              done: [],
              errors: [],
              limitsError:
                "Podman kann die Grenzen der Prüf-Container (Speicher, Prozesse, CPU) nicht setzen; ohne diese Grenzen startet der Code-Prüfer keine Prüfung. Bitte „Podman-Umgebung reparieren“ wählen. Podman meldet: cgroup=v2 controllers=[] rootless=true (Technisch: crun: open `memory.max` for writing: No such file or directory)",
            };
          return { done: [], errors: [] };
        case "update_images":
          await sleep(300);
          return { done: [], errors: [] };
        case "repair_podman":
          await sleep(2000);
          repaired = true;
          return "Die Podman-Umgebung wurde neu angelegt. Die Grenzen der Prüf-Container greifen wieder.";
        case "ai_status":
        case "select_model":
          return AI;
        case "warm_up_ai":
          return true;
        case "pick_files":
          if (a.kind === "sourceFiles" || a.kind === "sourceFolder" || a.kind === "sourceZip")
            return { token: `mock-${String(a.kind)}`, fileNames: ["Übung 1"] };
          return a.kind === "taskDocument"
            ? { token: "mock-token", fileNames: ["Aufgabe-3.png"] }
            : { token: "mock-token", fileNames: ["modell-q4_k_m.gguf"] };
        case "import_sources":
          await sleep(200);
          // ?import=error: the ZIP is rejected.
          if (params.get("import") === "error")
            throw "Die ZIP-Datei enthält einen unsicheren Pfad („../evil.py“) und wird nicht geöffnet.";
          return IMPORTED_SOURCES;
        case "inspect_sources": {
          const files = (a.files as { path: string; content: string }[]) ?? [];
          const mains = files.filter((f) => f.content.includes("static void main"));
          const entries = mains.map((f) => {
            const pkg = /package\s+([\w.]+)\s*;/.exec(f.content)?.[1];
            const cls = f.path.split("/").pop()!.replace(/\.java$/, "");
            return pkg ? `${pkg}.${cls}` : cls;
          });
          return {
            entries,
            entry: entries.length === 1 ? entries[0] : null,
            hint:
              entries.length > 1
                ? `Mehrere Klassen enthalten eine main-Methode (${entries.join(", ")}). Bitte bei „Startklasse“ eine auswählen.`
                : null,
            warnings: [],
            targets: files.map((f) => f.path),
          };
        }
        case "import_task_document":
          await sleep(200);
          return IMPORTED;
        case "run_tests":
          await sleep(600);
          return report(a.request as RunRequest);
        case "suggest_ocr_fixes":
          await sleep(500);
          return { fixes: [], rejected: 0 };
        case "generate_tests":
          await sleep(1500);
          return {
            tests: [
              { name: "KI: drei Namen", input: "3\nA\nB\nC\n", expected: "Hallo, A!\nHallo, B!\nHallo, C!\n", source: "generated", agreement: 1, alternatives: [] },
              // Disagreement: the minority's output is shown with the test.
              {
                name: "KI: ein Name",
                input: "1\nZoe\n",
                expected: "Hallo, Zoe!\n",
                source: "generated",
                agreement: 2 / 3,
                alternatives: [{ output: "Hallo Zoe!\n", truncated: false, count: 1 }],
              },
            ],
            referenceSolution: PY,
            confidence: { level: "green", reasons: ["Beide Beispiele des Blatts bestanden.", "3 von 3 Lösungen liefern dieselben Ausgaben."] },
            suggestedCompareMode: null,
            compareMode: { kind: "lines", trim: true },
            outputTemplates: [{ text: "Hallo, <Name>!", placeholders: ["<Name>"] }],
            inputFormat: "Eine Zahl n, danach n Namen (je eine Zeile).",
            inputConstraints: "0 <= n <= 20",
            variationSuggested: false,
            unsupported: null,
            stats: { solutionsRequested: 3, solutionsCompiled: 3, solutionsRepaired: 0, solutionsPassed: 3, examplesFound: 1, examplesDiscarded: 0, templatesFound: 1, templatesDiscarded: 0, templatesMerged: 2, inputsGenerated: 4, testsDropped: 0, inputsInvalid: 1, testsRedundant: 0, noInput: false, fixedValues: false, solutionsReadInput: 0, llmCalls: 4, completionTokens: 900, promptTokens: 2400, promptMs: 31000, tokensPerSecond: 14.2, durationMs: 72000, phaseMs: { structure: 24000, solutions: 41000, repairs: 0, inputs: 38000, majority: 6000 } },
          };
        case "check_variations": {
          await sleep(900);
          const code = (a.request as VariationRequest).studentCode;
          if (code.includes("86400 %"))
            return {
              state: "failed",
              findings: [
                {
                  description: "hour = 3 statt 15",
                  input: "",
                  expected: "11430 seconds have passed since midnight.\n74970 seconds are left until midnight.\n",
                  actual: "11430 seconds have passed since midnight.\n6390 seconds are left until midnight.\n",
                  diff: [],
                },
              ],
              explanation: "Die Sekunden bis Mitternacht werden mit Modulo statt mit einer Subtraktion berechnet; richtig wäre 86400 - Sekunden.",
              explanationQuote: "86400 %",
              note: "1 von 1 Variante(n) liefern ein anderes Ergebnis als die Musterlösung.",
              checked: 1,
              unclear: [],
            } satisfies VariationResult;
          return {
            state: "ok",
            findings: [],
            explanation: null,
            explanationQuote: null,
            note: "2 Variante(n) geprüft – der Code rechnet auch mit veränderten Werten richtig.",
            checked: 2,
            unclear: [],
          } satisfies VariationResult;
        }
        case "cancel_ai":
          return null;
        case "open_log_dir":
          return "C:\\Users\\demo\\AppData\\Local\\de.bernhardgoetz.codepruefer\\logs";
        case "cancel_variations":
          return 1;
        case "update_info":
        case "set_update_interval":
        case "check_for_update":
        case "install_update":
          return update(cmd, a);
        default:
          console.warn("mock: unhandled", cmd, args);
          return null;
      }
    },
    { shouldMockEvents: true },
  );
}
