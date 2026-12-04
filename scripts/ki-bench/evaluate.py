#!/usr/bin/env python3
"""Wertet KI-Benchmark-Ergebnisse (JSONL von src-tauri/tests/ki_bench.rs) aus.

Für jeden erzeugten Test wird das Referenzprogramm der Aufgabe
(scripts/ki-bench/tasks/<name>.json, Feld "reference") mit der Eingabe
ausgeführt und seine Ausgabe normalisiert (Leerzeichen am Zeilenende,
Leerzeilen am Ende) mit der Erwartung verglichen.

Einstufung je Lauf:
  korrekt      Grün/Gelb und alle Tests stimmen mit der Referenz überein
  falsch-grün  Grün, aber mindestens ein Test weicht ab
  falsch-gelb  Gelb, aber mindestens ein Test weicht ab
  rot-leer     Rot (keine Tests)
  fehler       der Lauf brach ab (Fehlermeldung im JSONL)
Aufgaben mit kind "api" haben keine ausführbare Referenz: Rot gilt dort als
erwartet ("rot-leer"), Grün/Gelb als "api-ungeprüft". Ab 1.1.2-e3 meldet die
Pipeline solche Klassen-Aufgaben ehrlich ("unsupported": "API_TASK", in der
Ampel-Spalte "A"; zählt als "rot-leer").
Aufgaben mit kind "method_demo" (Methode plus Programm, aber keine Konsolen-
Ein-/Ausgabe verlangt, z. B. backwards ab 1.1.2-e3b): Die Ein-/Ausgabe der
Tests ist dort eine Annahme, deshalb wird nicht gegen die Referenz geprüft.
  korrekt      Gelb und Hinweis vorhanden ("ioAssumptionNote")
  falsch-grün  Grün
  falsch-gelb  Gelb ohne Hinweis
  rot-leer     Rot (Gründe aus der Pipeline, keine Tests)
In der Ampel-Spalte steht dort "M" für Gelb mit Hinweis.
Aufgaben mit kind "api_test" (Klassen-/Methoden-Aufgaben ab 1.2.0, z. B.
bankaccount, backwards): Die Tests sind Testprogramme ("program"). Jedes wird
im Runner-Image (Podman, ohne Netz) gegen die Referenzklassen
"reference_files" übersetzt und ausgeführt – mit derselben Ablage wie
src-tauri/src/runner/test_program.rs (Java: CodePrueferTest, import für jedes
Paket; Python: der Lader py_loader.py aus dem Repo). "reference_variants"
nennt weitere vertretbare Lesarten der Aufgabe; ein Test stimmt, wenn er zu
einer davon passt. Kategorien wie bei Programm-Aufgaben; ohne Podman
"ungeprüft". Ältere Läufe (ohne Feld "taskKind") werden mit "previous_kind"
der Aufgabe bewertet, damit alte Ergebnisdateien unverändert auswerten.

Programm-Aufgaben mit "compare": "numbers" (Aufgaben, deren Blatt den
Wortlaut der Ausgabe offen lässt, z. B. „in vollständigen Sätzen“): Ein Test
stimmt, wenn die Zahlen der Referenzausgabe der Reihe nach in der Erwartung
vorkommen (Toleranz 0,006 bzw. 1e-6 relativ, also auch auf zwei Stellen
gerundet), die Erwartung sonst nur Zahlen aus der Eingabe wiederholt und jede
Phrase aus "phrases" genau dann in der Erwartung steht, wenn sie in der
Referenzausgabe steht (z. B. die Fehlermeldung).

Selbstprüfung der Aufgaben (--check-tasks): "checks" einer Aufgabe nennt
Eingaben mit erwarteter Ausgabe (Programm-Aufgaben) bzw. Testprogramme mit
erwarteter Ausgabe (api_test). Geprüft werden die Referenz ("reference" bzw.
"reference_files") und, falls vorhanden, die Musterlösung aus mehreren Dateien
"solution_files" (Start "solution_start": Java-Klasse voll qualifiziert,
Python-Datei) im Runner-Image.

Aufruf (nur Standardbibliothek):
  python3 -I scripts/ki-bench/evaluate.py ERGEBNIS.jsonl [...]
  python3 -I scripts/ki-bench/evaluate.py --compare vorher.jsonl nachher.jsonl
  python3 -I scripts/ki-bench/evaluate.py --check-tasks
  Optionen: --tasks VERZEICHNIS, --details (abweichende Tests zeigen)
"""

import argparse
import base64
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections import OrderedDict

# Container-Programm für die Referenzprüfung (wie die App: Podman).
CONTAINER_CLI = os.environ.get("CONTAINER_CLI", "podman")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
LOADER = os.path.join(REPO, "src-tauri", "src", "runner", "py_loader.py")
CATEGORIES = ["korrekt", "falsch-grün", "falsch-gelb", "rot-leer", "api-ungeprüft", "ungeprüft",
              "fehler"]
PHASES = ["structure", "solutions", "repairs", "inputs", "majority"]


NUMBER = re.compile(r"[-+]?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?")


def numbers(text):
    return [float(m.group()) for m in NUMBER.finditer(text)]


def close(a, b):
    return abs(a - b) <= max(0.006, 1e-6 * abs(b))


def numbers_match(task, stdin, expected, actual):
    """Vergleich für "compare": "numbers" (siehe Modul-Doku)."""
    want = numbers(actual)
    got = numbers(expected)
    echo = numbers(stdin)
    i = 0
    for g in got:
        if i < len(want) and close(g, want[i]):
            i += 1
        elif not any(close(g, e) for e in echo):
            return False
    if i < len(want):
        return False
    return all((p in expected) == (p in actual) for p in task.get("phrases", []))


def matches(task, stdin, expected, actual):
    """Ob die Erwartung eines Tests zur Referenzausgabe passt."""
    if task.get("compare") == "numbers":
        return numbers_match(task, stdin, expected, actual)
    return normalize(actual) == normalize(expected)


def normalize(text):
    lines = [line.rstrip() for line in text.replace("\r\n", "\n").split("\n")]
    while lines and lines[-1] == "":
        lines.pop()
    return "\n".join(lines)


def load_tasks(directory):
    tasks = {}
    for name in sorted(os.listdir(directory)):
        if name.endswith(".json"):
            with open(os.path.join(directory, name), encoding="utf-8") as f:
                t = json.load(f)
            tasks[t["name"]] = t
    return tasks


def load_runs(path):
    runs = []
    with open(path, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            line = line.strip()
            if not line:
                continue
            try:
                runs.append(json.loads(line))
            except json.JSONDecodeError as e:
                print(f"{path}:{n}: unlesbare Zeile ({e})", file=sys.stderr)
    return runs


class Reference:
    """Führt Referenzprogramme aus (Ergebnisse je Eingabe zwischengespeichert)."""

    def __init__(self, tasks):
        self.tasks = tasks
        self.dir = tempfile.mkdtemp(prefix="ki-bench-ref-")
        self.cache = {}

    def output(self, task, stdin):
        key = (task, stdin)
        if key not in self.cache:
            path = os.path.join(self.dir, f"{task}.py")
            if not os.path.exists(path):
                with open(path, "w", encoding="utf-8") as f:
                    f.write(self.tasks[task]["reference"])
            try:
                p = subprocess.run(
                    [sys.executable, "-I", path],
                    input=stdin,
                    capture_output=True,
                    text=True,
                    timeout=10,
                    cwd=self.dir,
                )
                self.cache[key] = (p.returncode, p.stdout)
            except subprocess.TimeoutExpired:
                self.cache[key] = (None, "")
        return self.cache[key]


def java_test_source(program, packages):
    """(Dateiname ohne .java, Quelltext, Startklasse) wie runner/test_program.rs."""
    imports = "".join(f"import {p}.*;\n" for p in packages)
    if re.search(r"\bstatic\s+void\s+main\s*\(", program):
        public = re.search(r"\bpublic\s+(?:final\s+|abstract\s+)*class\s+(\w+)", program)
        first = re.search(r"\bclass\s+(\w+)", program)
        name = (public or first).group(1) if (public or first) else "CodePrueferTest"
        return name, imports + program, name
    head, body, in_head = [], [], True
    for line in program.split("\n"):
        t = line.strip()
        if in_head and (t.startswith("import ") or not t):
            head.append(line)
        else:
            in_head = False
            body.append("        " + line)
    source = (imports + "\n".join(head) + "\npublic class CodePrueferTest {\n"
              "    public static void main(String[] args) throws Exception {\n"
              + "\n".join(body) + "\n    }\n}\n")
    return "CodePrueferTest", source, "CodePrueferTest"


JAVA_SCRIPT = r"""
cd /work && cp -r /src/ref/. /work/ || exit 3
find /work -name '*.java' > /tmp/files
javac -J-Xmx256m -encoding UTF-8 -d . @/tmp/files 2>/tmp/err || { echo "@@REF_FAIL $(base64 -w0 /tmp/err)"; exit 0; }
for d in /src/tests/*/; do
  n=$(basename "$d"); t=/work/.code-pruefer/$n; mkdir -p "$t"
  if javac -J-Xmx256m -encoding UTF-8 -cp /work -sourcepath "$t" -implicit:none -d "$t" "$d"/*.java 2>/tmp/cerr; then
    timeout 10 java -Xmx256m -Dfile.encoding=UTF-8 -Dstdout.encoding=UTF-8 -cp "$t:/work" "$(cat "$d/class")" </dev/null >/tmp/out 2>/tmp/err
    echo "@@T $n run $? $(base64 -w0 /tmp/out)"
  else
    echo "@@T $n compile 1 $(base64 -w0 /tmp/cerr)"
  fi
done
"""

PYTHON_SCRIPT = r"""
cd /work && cp -r /src/ref/. /work/ || exit 3
mkdir -p /work/.code-pruefer && cp /src/loader.py /work/.code-pruefer/loader.py
for f in /src/tests/*.py; do
  n=$(basename "$f" .py); t=/work/.code-pruefer/$n.py; cp "$f" "$t"
  if python -m py_compile "$t" 2>/tmp/cerr; then
    timeout 10 python -u /work/.code-pruefer/loader.py "$t" $MODULES </dev/null >/tmp/out 2>/tmp/err
    echo "@@T $n run $? $(base64 -w0 /tmp/out)"
  else
    echo "@@T $n compile 1 $(base64 -w0 /tmp/cerr)"
  fi
done
"""


class ApiReference:
    """Führt Testprogramme gegen die Referenzklassen im Runner-Image aus
    (Ergebnisse je Aufgabe, Referenz-Variante und Programm zwischengespeichert)."""

    def __init__(self, tasks):
        self.tasks = tasks
        self.cache = {}
        self._engine = None

    def engine_ok(self):
        if self._engine is None:
            try:
                self._engine = subprocess.run([CONTAINER_CLI, "info"], capture_output=True,
                                              timeout=30).returncode == 0
            except (OSError, subprocess.TimeoutExpired):
                self._engine = False
        return self._engine

    @staticmethod
    def image(language):
        env = {"java": "CODE_PRUEFER_JAVA_IMAGE", "python": "CODE_PRUEFER_PYTHON_IMAGE"}[language]
        return os.environ.get(env) or f"code-pruefer-{language}:dev"

    def variants(self, name):
        t = self.tasks[name]
        return [t["reference_files"], *t.get("reference_variants", [])]

    def outputs(self, name, programs):
        """Je Programm eine Liste über die Referenz-Varianten von (Art, Code, Ausgabe):
        Art "run" (Code = Exit-Code) oder "compile"; None ohne Podman."""
        if not self.engine_ok():
            return None
        todo = [p for p in dict.fromkeys(programs)
                if any((name, v, p) not in self.cache for v in range(len(self.variants(name))))]
        for v, files in enumerate(self.variants(name)):
            missing = [p for p in todo if (name, v, p) not in self.cache]
            if missing:
                self._run(name, v, files, missing)
        return [[self.cache[(name, v, p)] for v in range(len(self.variants(name)))]
                for p in programs]

    def _run(self, name, variant, files, programs):
        language = self.tasks[name]["language"]
        root = tempfile.mkdtemp(prefix="ki-bench-api-")
        try:
            for rel, content in files.items():
                path = os.path.join(root, "ref", rel)
                os.makedirs(os.path.dirname(path), exist_ok=True)
                with open(path, "w", encoding="utf-8") as f:
                    f.write(content)
            tests = os.path.join(root, "tests")
            os.makedirs(tests)
            env = []
            if language == "java":
                packages = sorted({m.group(1) for c in files.values()
                                   for m in [re.search(r"^\s*package\s+([\w.]+)\s*;", c, re.M)] if m})
                for i, p in enumerate(programs):
                    stem, source, cls = java_test_source(p, packages)
                    d = os.path.join(tests, f"t{i + 1}")
                    os.makedirs(d)
                    with open(os.path.join(d, f"{stem}.java"), "w", encoding="utf-8") as f:
                        f.write(source)
                    with open(os.path.join(d, "class"), "w", encoding="utf-8") as f:
                        f.write(cls)
                script = JAVA_SCRIPT
            else:
                shutil.copy(LOADER, os.path.join(root, "loader.py"))
                modules = sorted(rel[:-3].replace("/", ".").removesuffix(".__init__")
                                 for rel in files if rel.endswith(".py"))
                env = ["-e", "MODULES=" + " ".join(modules)]
                for i, p in enumerate(programs):
                    with open(os.path.join(tests, f"t{i + 1}.py"), "w", encoding="utf-8") as f:
                        f.write(p)
                script = PYTHON_SCRIPT
            for dirpath, dirnames, filenames in os.walk(root):
                os.chmod(dirpath, 0o755)
                for fn in filenames:
                    os.chmod(os.path.join(dirpath, fn), 0o644)
            cmd = [CONTAINER_CLI, "run", "--rm", "--network", "none", "--read-only",
                   "--tmpfs", "/work:rw,size=64m,mode=1777", "--tmpfs", "/tmp:rw,size=16m,mode=1777",
                   "--user", "1000:1000", "--memory", "512m", "--pids-limit", "64",
                   "-v", f"{root}:/src:ro", *env, self.image(language), "sh", "-c", script]
            p = subprocess.run(cmd, capture_output=True, text=True, timeout=600)
            results = {}
            for line in p.stdout.splitlines():
                if line.startswith("@@REF_FAIL"):
                    err = base64.b64decode(line.split(" ", 1)[1] if " " in line else "").decode()
                    raise RuntimeError(f"Referenz von {name} übersetzt nicht: {err}")
                if line.startswith("@@T "):
                    parts = line.split(" ")
                    data = base64.b64decode(parts[4] if len(parts) > 4 else "").decode("utf-8", "replace")
                    results[parts[1]] = (parts[2], int(parts[3]), data)
            for i, prog in enumerate(programs):
                self.cache[(name, variant, prog)] = results.get(
                    f"t{i + 1}", ("run", None, f"kein Ergebnis (Podman: {p.stderr.strip()[:200]})"))
        finally:
            shutil.rmtree(root, ignore_errors=True)


SOLUTION_SCRIPT = r"""
cd /work && cp -r /src/sol/. /work/ || exit 3
if [ "$LANG_ID" = java ]; then
  find /work -name '*.java' > /tmp/files
  javac -J-Xmx256m -encoding UTF-8 -d /work @/tmp/files 2>/tmp/err || { echo "@@SOL_FAIL $(base64 -w0 /tmp/err)"; exit 0; }
fi
for f in /src/in/*; do
  n=$(basename "$f")
  if [ "$LANG_ID" = java ]; then
    timeout 10 java -Xmx256m -Dfile.encoding=UTF-8 -Dstdout.encoding=UTF-8 -cp /work "$START" <"$f" >/tmp/out 2>/tmp/err
  else
    timeout 10 python -u "$START" <"$f" >/tmp/out 2>/tmp/err
  fi
  echo "@@T $n run $? $(base64 -w0 /tmp/out)"
done
"""


def run_solution(task, inputs):
    """Führt die Musterlösung aus mehreren Dateien ("solution_files") im
    Runner-Image mit jeder Eingabe aus: Liste von (Exit-Code, Ausgabe)."""
    language = task["language"]
    root = tempfile.mkdtemp(prefix="ki-bench-sol-")
    try:
        for rel, content in task["solution_files"].items():
            path = os.path.join(root, "sol", rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as f:
                f.write(content)
        os.makedirs(os.path.join(root, "in"))
        for i, stdin in enumerate(inputs):
            with open(os.path.join(root, "in", f"i{i + 1}"), "w", encoding="utf-8") as f:
                f.write(stdin)
        for dirpath, dirnames, filenames in os.walk(root):
            os.chmod(dirpath, 0o755)
            for fn in filenames:
                os.chmod(os.path.join(dirpath, fn), 0o644)
        cmd = [CONTAINER_CLI, "run", "--rm", "--network", "none", "--read-only",
               "--tmpfs", "/work:rw,size=64m,mode=1777", "--tmpfs", "/tmp:rw,size=16m,mode=1777",
               "--user", "1000:1000", "--memory", "512m", "--pids-limit", "64", "-w", "/work",
               "-v", f"{root}:/src:ro", "-e", f"LANG_ID={language}",
               "-e", f"START={task['solution_start']}", ApiReference.image(language),
               "sh", "-c", SOLUTION_SCRIPT]
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=600)
        results = {}
        for line in p.stdout.splitlines():
            if line.startswith("@@SOL_FAIL"):
                err = base64.b64decode(line.split(" ", 1)[1] if " " in line else "").decode()
                raise RuntimeError(f"Musterlösung von {task['name']} übersetzt nicht: {err}")
            if line.startswith("@@T "):
                parts = line.split(" ")
                data = base64.b64decode(parts[4] if len(parts) > 4 else "").decode("utf-8", "replace")
                results[parts[1]] = (int(parts[3]), data)
        return [results.get(f"i{i + 1}", (None, f"kein Ergebnis (Podman: {p.stderr.strip()[:200]})"))
                for i in range(len(inputs))]
    finally:
        shutil.rmtree(root, ignore_errors=True)


def check_tasks(tasks, ref, api):
    """Prüft die Referenzen der Aufgaben gegen ihre "checks"; Rückgabe: Zahl der Fehler."""
    errors = 0
    for name, task in tasks.items():
        checks = task.get("checks")
        if not checks:
            continue
        kind = task.get("kind")
        problems = []
        if kind == "api_test":
            if not api.engine_ok():
                print(f"- {name}: ungeprüft (kein Podman)")
                continue
            programs = [c["program"] for c in checks]
            for c, per_variant in zip(checks, api.outputs(name, programs)):
                for v, (k, code, out) in enumerate(per_variant):
                    if k != "run" or code != 0 or normalize(out) != normalize(c["expected"]):
                        problems.append(f"Referenz {v}, Testprogramm {c['program']!r}: {k} {code} {out!r}")
        else:
            for c in checks:
                code, out = ref.output(name, c["input"])
                if code != 0 or normalize(out) != normalize(c["expected"]):
                    problems.append(f"reference, Eingabe {c['input']!r}: Exit {code}, {out!r}")
            if task.get("solution_files"):
                if not api.engine_ok():
                    problems.append("solution_files ungeprüft (kein Podman)")
                else:
                    outs = run_solution(task, [c["input"] for c in checks])
                    for c, (code, out) in zip(checks, outs):
                        if code != 0 or normalize(out) != normalize(c["expected"]):
                            problems.append(f"solution_files, Eingabe {c['input']!r}: Exit {code}, {out!r}")
        extra = f" + {len(task['solution_files'])} Dateien" if task.get("solution_files") else ""
        if problems:
            errors += len(problems)
            print(f"- {name}: FEHLER")
            for pr in problems:
                print(f"    {pr}")
        else:
            print(f"- {name}: {len(checks)} Prüfungen bestanden ({kind}{extra})")
    return errors


def task_kind(run, task):
    """Art der Aufgabe für diesen Lauf (ältere Läufe: previous_kind)."""
    if task is None:
        return None
    kind = task.get("kind")
    if kind == "api_test" and "taskKind" not in run:
        return task.get("previous_kind", kind)
    return kind


def classify(run, tasks, ref, api=None):
    """Kategorie und Liste der abweichenden Tests eines Laufs."""
    if run.get("error"):
        return "fehler", []
    level = run.get("level")
    task = tasks.get(run["task"])
    kind = task_kind(run, task)
    if level == "red":
        return "rot-leer", []
    if kind == "api_test":
        tests = run.get("tests", [])
        programs = [t.get("program") or "" for t in tests]
        results = api.outputs(run["task"], programs) if api is not None else None
        if results is None:
            return "ungeprüft", []
        wrong = []
        for t, per_variant in zip(tests, results):
            if not t.get("program"):
                wrong.append((t, "kein Testprogramm"))
                continue
            if any(k == "run" and code == 0 and normalize(out) == normalize(t["expected"])
                   for k, code, out in per_variant):
                continue
            k, code, out = per_variant[0]
            if k == "compile":
                wrong.append((t, f"übersetzt nicht gegen die Referenz: {out.strip()[:300]}"))
            elif code != 0:
                wrong.append((t, f"Referenz bricht ab (Exit {code}): {out}"))
            else:
                wrong.append((t, out))
        if not wrong:
            return "korrekt", []
        return ("falsch-grün" if level == "green" else "falsch-gelb"), wrong
    if kind == "method_demo":
        if level == "green":
            return "falsch-grün", []
        return ("korrekt" if run.get("ioAssumptionNote") else "falsch-gelb"), []
    if task is None or kind == "api":
        return "api-ungeprüft", []
    wrong = []
    for t in run.get("tests", []):
        code, out = ref.output(run["task"], t["input"])
        if code != 0:
            wrong.append((t, f"Referenz lehnt die Eingabe ab (Exit {code})"))
        elif not matches(task, t["input"], t["expected"], out):
            wrong.append((t, out))
    if not wrong:
        return "korrekt", []
    return ("falsch-grün" if level == "green" else "falsch-gelb"), wrong


def mean(values):
    values = [v for v in values if v is not None]
    return sum(values) / len(values) if values else None


def fmt(v, digits=0):
    if v is None:
        return "–"
    return f"{v:.{digits}f}"


def summarize(runs, tasks, ref, details=False, api=None):
    """Zusammenfassung je Aufgabe: OrderedDict name -> dict."""
    out = OrderedDict()
    for run in sorted(runs, key=lambda r: (r["task"], r.get("seed", 0))):
        s = out.setdefault(
            run["task"],
            {"runs": 0, "cat": {c: 0 for c in CATEGORIES}, "levels": [], "phase": {p: [] for p in PHASES},
             "wall": [], "prompt": [], "cached": [], "completion": [], "tests": [], "truncated": 0,
             "solutions": 0, "wrong": []},
        )
        cat, wrong = classify(run, tasks, ref, api)
        s["runs"] += 1
        s["cat"][cat] += 1
        level = {"green": "G", "yellow": "Y", "red": "R"}.get(run.get("level"), "E")
        if run.get("unsupported") == "API_TASK":
            level = "A"
        elif level == "Y" and run.get("ioAssumptionNote"):
            level = "M"
        s["levels"].append(level)
        if not run.get("error"):
            for p in PHASES:
                s["phase"][p].append(run.get("phaseMs", {}).get(p, 0) / 1000.0)
            s["prompt"].append(run.get("promptTokens"))
            s["cached"].append(run.get("cachedTokens"))
            s["completion"].append(run.get("completionTokens"))
            s["tests"].append(run.get("testCount"))
            s["truncated"] += run.get("solutionsTruncated", 0)
            s["solutions"] += len(run.get("solutionTokens", []))
        s["wall"].append(run.get("wallMs", 0) / 1000.0)
        if details:
            for t, got in wrong:
                s["wrong"].append((run.get("seed"), t, got))
    return out


def print_table(label, summary, details=False):
    print(f"\n## {label}\n")
    head = ["Aufgabe", "Läufe", "korrekt", "f-grün", "f-gelb", "rot", "api?", "ungepr.", "Fehler",
            "Ampel",
            "Tests", "Struktur s", "Lösungen s", "Repar. s", "Eingaben s", "Mehrheit s", "Gesamt s",
            "Prompt", "Cache", "Ausgabe", "abgeschn."]
    rows = []
    total = {c: 0 for c in CATEGORIES}
    for name, s in summary.items():
        for c in CATEGORIES:
            total[c] += s["cat"][c]
        rows.append([
            name, str(s["runs"]), str(s["cat"]["korrekt"]), str(s["cat"]["falsch-grün"]),
            str(s["cat"]["falsch-gelb"]), str(s["cat"]["rot-leer"]), str(s["cat"]["api-ungeprüft"]),
            str(s["cat"]["ungeprüft"]), str(s["cat"]["fehler"]), "".join(s["levels"]), fmt(mean(s["tests"]), 1),
            *[fmt(mean(s["phase"][p]), 1) for p in PHASES], fmt(mean(s["wall"]), 1),
            fmt(mean(s["prompt"])), fmt(mean(s["cached"])), fmt(mean(s["completion"])),
            f"{s['truncated']}/{s['solutions']}",
        ])
    widths = [max(len(h), *(len(r[i]) for r in rows)) if rows else len(h) for i, h in enumerate(head)]
    print("| " + " | ".join(h.ljust(w) for h, w in zip(head, widths)) + " |")
    print("|" + "|".join("-" * (w + 2) for w in widths) + "|")
    for r in rows:
        print("| " + " | ".join(c.ljust(w) for c, w in zip(r, widths)) + " |")
    runs = sum(s["runs"] for s in summary.values())
    print(f"\nSumme über {runs} Läufe: " + ", ".join(f"{c} {total[c]}" for c in CATEGORIES))
    print("Ampel: G grün, Y gelb, R rot, A Klassen-Aufgabe (ehrliche Meldung, keine Ampel), "
          "M gelb mit Hinweis zur Methoden-Aufgabe, E Fehler; Zeiten und Tokens: Mittel je Lauf; "
          "abgeschn.: abgeschnittene / alle Lösungsantworten.")
    if details:
        for name, s in summary.items():
            for seed, t, got in s["wrong"]:
                what = (f"Testprogramm {t['program']!r}" if t.get("program")
                        else f"Eingabe {t['input']!r}")
                print(f"\n- {name} Seed {seed}, {t['name']}: {what}\n"
                      f"  erwartet (KI): {t['expected']!r}\n  Referenz:      {got!r}")


def print_compare(la, sa, lb, sb):
    print(f"\n## Vergleich: {la} → {lb}\n")
    head = ["Aufgabe", "korrekt", "falsch (g+y)", "rot", "Ampel", "Gesamt s", "Prompt", "Cache",
            "Ausgabe", "abgeschn."]
    print("| " + " | ".join(head) + " |")
    print("|" + "|".join("---" for _ in head) + "|")

    def pair(a, b, f):
        return f"{f(a) if a else '–'} → {f(b) if b else '–'}"

    for name in list(OrderedDict.fromkeys([*sa.keys(), *sb.keys()])):
        a, b = sa.get(name), sb.get(name)
        cells = [
            name,
            pair(a, b, lambda s: f"{s['cat']['korrekt']}/{s['runs']}"),
            pair(a, b, lambda s: str(s["cat"]["falsch-grün"] + s["cat"]["falsch-gelb"])),
            pair(a, b, lambda s: str(s["cat"]["rot-leer"])),
            pair(a, b, lambda s: "".join(s["levels"])),
            pair(a, b, lambda s: fmt(mean(s["wall"]), 1)),
            pair(a, b, lambda s: fmt(mean(s["prompt"]))),
            pair(a, b, lambda s: fmt(mean(s["cached"]))),
            pair(a, b, lambda s: fmt(mean(s["completion"]))),
            pair(a, b, lambda s: f"{s['truncated']}/{s['solutions']}"),
        ]
        print("| " + " | ".join(cells) + " |")


def label_of(path, runs):
    for r in runs:
        if r.get("label"):
            return r["label"]
    return os.path.splitext(os.path.basename(path))[0]


def main():
    ap = argparse.ArgumentParser(description="Wertet KI-Benchmark-Ergebnisse aus.")
    ap.add_argument("files", nargs="*", help="JSONL-Dateien")
    ap.add_argument("--compare", nargs=2, metavar=("VORHER", "NACHHER"))
    ap.add_argument("--tasks", default=os.path.join(HERE, "tasks"))
    ap.add_argument("--details", action="store_true", help="abweichende Tests anzeigen")
    ap.add_argument("--check-tasks", action="store_true",
                    help="Referenzen der Aufgaben gegen ihre \"checks\" prüfen")
    args = ap.parse_args()
    if not args.files and not args.compare and not args.check_tasks:
        ap.error("JSONL-Datei(en), --compare oder --check-tasks angeben")
    tasks = load_tasks(args.tasks)
    ref = Reference(tasks)
    api = ApiReference(tasks)
    if args.check_tasks:
        print("\n## Selbstprüfung der Aufgaben\n")
        if check_tasks(tasks, ref, api):
            sys.exit(1)
    for path in args.files:
        runs = load_runs(path)
        print_table(label_of(path, runs), summarize(runs, tasks, ref, args.details, api),
                    args.details)
    if args.compare:
        a, b = (load_runs(p) for p in args.compare)
        print_compare(label_of(args.compare[0], a), summarize(a, tasks, ref, api=api),
                      label_of(args.compare[1], b), summarize(b, tasks, ref, api=api))


if __name__ == "__main__":
    main()
