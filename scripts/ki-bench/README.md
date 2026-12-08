# KI-Benchmark

Misst die Testfall-Erzeugung (`pipeline::generate`) mit echtem Modell, echtem
llama-server und echter Sandbox auf festen Aufgaben, damit Änderungen an
Prompts und Pipeline vorher/nachher verglichen werden können.

- `tasks/*.json`: Aufgaben (`name`, `language` `python`/`java`, `text`,
  `kind` `program`/`api`/`method_demo`/`api_test`, `reference`). `reference` ist bei `program` ein
  Python-Programm (stdin → stdout), das die richtigen Ausgaben liefert; bei
  `api` (Klassen/Methoden ohne Konsolen-Ein-/Ausgabe) nur eine Beschreibung,
  dort gilt Rot/keine Tests als erwartet (ab 1.1.2-e3 meldet die Pipeline das
  ehrlich als Klassen-Aufgabe, Ampel-Spalte „A“). `kind` `method_demo`
  (Methode plus Programm, aber keine Konsolen-Ein-/Ausgabe verlangt): erwartet
  ist höchstens Gelb mit Hinweis (`ioAssumptionNote`, Ampel-Spalte „M“), Grün
  gilt als falsch; die Tests werden nicht gegen die Referenz geprüft.
  `backwards` war bis 1.1.2-e2 `api`, in 1.1.2-e3 `program` und ist seit
  1.1.2-e3b `method_demo`; frühere Läufe sind für diese Aufgabe nicht direkt
  vergleichbar.
- `kind` `api_test` (ab 1.2.0-e1: `bankaccount`, `backwards`): Klassen- und
  Methoden-Aufgaben, für die die App Testprogramme erzeugt (Issue #59).
  `reference_files` (`{"Pfad": "Inhalt"}`) ist die Referenz in der
  Aufgabensprache, `reference_variants` optional weitere vertretbare Lesarten
  der Aufgabe. `evaluate.py` übersetzt jedes erzeugte Testprogramm im
  Runner-Image (`code-pruefer-<sprache>:dev`, ohne Netz, read-only, wie die
  App) gegen die Referenz, führt es aus und vergleicht mit der erwarteten
  Ausgabe; ein Test stimmt, wenn er zu einer Referenz passt. Podman ist dafür
  Pflicht (Programm per `CONTAINER_CLI`, Standard `podman`), ohne Podman
  zählt der Lauf als `ungeprüft`. Läufe aus Versionen vor
  1.2.0 (ohne Feld `taskKind`) werden nach `previous_kind` bewertet, damit
  alte Ergebnisdateien unverändert auswerten.
- Aufgaben für mehrere Dateien (ab 1.2.0-e2, `"multi_file": true`):
  `java-warenkorb-mehrdatei` (drei Klassen + `Main` im Default-Package, jede in
  einer eigenen Datei), `java-packages` (`bank/Konto.java` und `app/Main.java`
  mit `import`), `py-module` (Modul neben `main.py`), `py-package` (Package mit
  `__init__.py` und zwei Modulen) als `program`, dazu `java-klassen-mehrdatei`
  (drei Klassen in eigenen Dateien) und `py-bankkonto` als `api_test`. Bei
  Programm-Aufgaben bleibt `reference` das Python-Programm; `solution_files`
  (mit `solution_start`, Java voll qualifiziert, Python Startdatei) ist eine
  Musterlösung aus mehreren Dateien, mit der sich die Aufgabe selbst prüfen
  lässt. Freigegebene Schwelle: mindestens Gelb und korrekt in 2 von 3 Seeds.
- `py-temperaturrechner` (ab 1.2.0-e4): echtes Übungsblatt „Temperaturrechner mit
  Fehlerbehandlung“ (Text so, wie ihn der PDF-Import der App liefert), `try`/`except`
  und freie Formulierung der Ausgabe („in vollständigen Sätzen“). Dafür gibt es
  `"compare": "numbers"`: Ein Test stimmt, wenn die Zahlen der Referenzausgabe der Reihe
  nach in der Erwartung stehen (Toleranz 0,006, auch gerundet), sonst nur Zahlen aus der
  Eingabe wiederholt werden und jede Phrase aus `phrases` (hier die Fehlermeldung) genau
  dann vorkommt, wenn sie in der Referenzausgabe steht.
- `checks` (optional): Prüfungen der Referenzen – Eingabe und erwartete
  Ausgabe (`program`) bzw. Testprogramm und erwartete Ausgabe (`api_test`).
  `python3 -I scripts/ki-bench/evaluate.py --check-tasks` führt sie aus
  (Referenz, Referenz-Varianten und `solution_files` im Runner-Image) und
  endet bei einer Abweichung mit Exit-Code 1. Neue Aufgaben damit prüfen,
  bevor sie gemessen werden.
- `src-tauri/tests/ki_bench.rs`: der Lauf (`#[ignore]`), schreibt je Lauf
  eine JSON-Zeile nach `src-tauri/target/ki-bench/<label>.jsonl`.
- `evaluate.py`: prüft die erzeugten Tests gegen die Referenzen.
- `results/`: eingecheckte Messungen (z. B. `1.1.1-baseline.jsonl`).
  `1.2.0-e5a.jsonl` ist ein einzelner Zwischenlauf (`java-klassen-mehrdatei`, Seed 2)
  mit dem Stand vor der Einstimmigkeitsregel für Testprogramme. Nach der Reparatur stimmte
  dort die richtige Lösung wieder ab, verlor aber 1:2, also falsch-gelb statt
  falsch-grün. Daraus entstand die Regel, die in `1.2.0-e5` gemessen ist.

## Vorbereitung (Linux)

```sh
scripts/ki-bench/fetch-model.sh ~/llm-bench/models          # 4,7 GB, prüft SHA-256
scripts/fetch-llama-server.sh linux-x64 ~/llm-bench/llama   # gepinnte Version
podman build -t code-pruefer-python:dev images/python
podman build -t code-pruefer-java:dev images/java
# Podman-API für die App-Pipeline (rootful hier: Socket unter /run/podman)
podman system service --time=0 unix:///run/podman/podman.sock &
export CONTAINER_HOST=unix:///run/podman/podman.sock
```

## Lauf

```sh
cd src-tauri
KI_BENCH_MODEL=~/llm-bench/models/qwen2.5-coder-7b-instruct-q4_k_m.gguf \
KI_BENCH_LLAMA_SERVER=~/llm-bench/llama/llama-server \
KI_BENCH_LABEL=mein-versuch \
cargo test --test ki_bench -- --ignored --nocapture
```

Weitere Variablen: `KI_BENCH_RUNS` (Läufe je Aufgabe, Standard 3),
`KI_BENCH_SEED` (erster Seed, Standard 1), `KI_BENCH_TASKS`
(z. B. `time,py-summe`), `KI_BENCH_SOLUTIONS` (Standard 3),
`KI_BENCH_TIMEOUT_S` (je Lauf, Standard 3600), `KI_BENCH_TASKS_DIR` (Ordner mit
Aufgabendateien statt `tasks/`, z. B. für einen kurzen Versuch mit einer eigenen
Aufgabe). Läufe, die schon in der
Ergebnisdatei stehen (gleiche Aufgabe und Seed), werden übersprungen; ein
abgebrochener Benchmark setzt also einfach fort. Auf einer CPU mit 4 Kernen
dauert ein Lauf einige Minuten, alle 17 Aufgaben × 3 Seeds einige Stunden (Mehrdatei-Aufgaben dauern länger);
am besten mit `nohup … > bench.log 2>&1 &` starten.

Die Seeds machen die Anfragen wiederholbar, aber nicht bitgenau: parallele
Slots rechnen in gemeinsamen Batches.

## Auswertung

```sh
python3 -I scripts/ki-bench/evaluate.py src-tauri/target/ki-bench/mein-versuch.jsonl
python3 -I scripts/ki-bench/evaluate.py --details …          # abweichende Tests zeigen
python3 -I scripts/ki-bench/evaluate.py --compare \
  scripts/ki-bench/results/1.1.1-baseline.jsonl src-tauri/target/ki-bench/mein-versuch.jsonl
```

Kategorien je Lauf: `korrekt` (Grün/Gelb, alle Tests stimmen mit der
Referenz), `falsch-grün`, `falsch-gelb` (mindestens ein Test weicht ab),
`rot-leer` (Rot, keine Tests; bei `method_demo` zählt Gelb mit Hinweis als
`korrekt`, Grün als `falsch-grün`), `api-ungeprüft` (Grün/Gelb bei einer
`api`-Aufgabe), `ungeprüft` (`api_test` ohne Podman), `fehler` (Lauf
abgebrochen). Dazu je Aufgabe die mittleren
Zeiten je Phase, Prompt-, Cache- und Ausgabe-Tokens und die Zahl der am
Token-Limit abgeschnittenen Lösungen.

## Bekannte Grenzen

- `py-temperaturtabelle` (Tabelle ohne Eingabe, ohne vollständiges Beispiel): In
  1.2.0-e2 bis -e4 meist Rot, in 1.2.0-e4 einmal Falsch-Gelb. Die Rohdaten zeigen keine
  gemeinsame Ursache, sondern verschiedene Fehler des Modells: Es rollt die Schleife
  von Hand aus und hört nach 3 oder 4 Zeilen auf (50 °C fehlt), addiert den
  Fahrenheit-Wert des Schritts (`fahrenheit_start + fahrenheit_step`, also 73 statt 41),
  nimmt nur die Werte -10, 15, 50 oder gibt ganze Zahlen statt `-10.0` aus. Weil das Blatt
  nur die erste Zeile vorgibt, kann kein Beispiel die falschen Lösungen aussortieren.
  Rot ist hier die ehrliche Antwort. Das Falsch-Gelb (e4, Seed 3) entsteht, weil zwei von
  drei Lösungen dieselbe Zeile weglassen; die Abweichung steht beim Testfall. Eine
  allgemeine, risikoarme Korrektur gibt es dafür nicht: Ein Prompt-Hinweis wie „Schleife
  statt Ausrollen, Grenzen einschließen“ würde die Prompts aller Einzeldatei-Aufgaben
  ändern und bräuchte eine volle Messung. Deshalb bleibt das eine bekannte Grenze.
- Klassen-Aufgaben (`api_test`): Seit 1.2.0-e5 wird ein Testprogramm verworfen, sobald
  die Lösungen, die es ausgeführt haben, nicht einstimmig sind; Grün braucht alle
  Lösungen, und eine nicht übersetzte Lösung wird immer repariert. Machen alle drei
  Lösungen denselben Fehler, hilft das nicht. Kein Mehrheitsentscheid kann das
  erkennen.
