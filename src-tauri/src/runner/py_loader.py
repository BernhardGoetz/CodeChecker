"""Fester Lader für Python-Testprogramme des Code-Prüfers (nicht von der KI).

Aufruf (im Container, Arbeitsordner /work):
    python -u /work/.code-pruefer/loader.py TESTPROGRAMM MODUL [MODUL ...]

1. Jedes Modul der Abgabe wird geladen wie bei `import MODUL`, aber
   - mit `__name__ = MODUL` (nicht "__main__"): Demo-Code unter
     `if __name__ == "__main__":` läuft nicht,
   - mit leerer Standardeingabe und ohne sichtbare Ausgabe (stdout/stderr
     werden verworfen),
   - eine Ausnahme beim Laden (z. B. EOFError durch ein `input()` auf
     oberster Ebene) beendet nur das Laden dieses Moduls; alles, was bis
     dahin definiert wurde, bleibt erhalten (Hinweis auf stderr).
2. Alle öffentlichen Namen (ohne führenden Unterstrich) der Module stehen dem
   Testprogramm direkt zur Verfügung; spätere Module überschreiben frühere
   (das Startmodul kommt zuletzt).
3. `import X` bzw. `from X import Y` mit einem Modulnamen, den es weder in der
   Abgabe noch in der Standardbibliothek gibt, liefert ein Modul mit genau
   diesen Namen (das Testprogramm kennt den Dateinamen der Abgabe nicht).
4. Das Testprogramm läuft als `__main__` mit leerer Standardeingabe; seine
   Ausgabe wird mit der erwarteten Ausgabe verglichen.
"""

import builtins
import contextlib
import importlib.abc
import importlib.machinery
import importlib.util
import io
import sys

WORK = "/work"
PREFIX = "[Code-Prüfer]"


def note(text):
    print(f"{PREFIX} {text}", file=sys.__stderr__)


def load(name):
    """Lädt ein Modul der Abgabe (siehe Punkt 1); None, wenn es fehlt."""
    if name in sys.modules:
        return sys.modules[name]
    saved_stdin = sys.stdin
    sys.stdin = io.StringIO("")
    try:
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            try:
                spec = importlib.util.find_spec(name)
            except BaseException as e:  # Elternpaket bricht beim Laden ab
                note(f"Modul {name} konnte nicht geladen werden ({type(e).__name__}: {e}).")
                return sys.modules.get(name)
            if spec is None or spec.loader is None:
                return None
            module = importlib.util.module_from_spec(spec)
            sys.modules[name] = module
            parent, _, child = name.rpartition(".")
            if parent and parent in sys.modules:
                setattr(sys.modules[parent], child, module)
            try:
                spec.loader.exec_module(module)
            except BaseException as e:
                note(
                    f"Beim Laden von Modul {name} brach der Code ab ({type(e).__name__}: {e}); "
                    "bis dahin definierte Namen bleiben erhalten."
                )
            return module
    finally:
        sys.stdin = saved_stdin


class Fallback(importlib.abc.MetaPathFinder, importlib.abc.Loader):
    """Unbekannte Module (siehe Punkt 3); steht als letzter Finder in sys.meta_path."""

    def __init__(self, names):
        self.names = names
        self.stdlib = set(getattr(sys, "stdlib_module_names", ()))

    def find_spec(self, fullname, path=None, target=None):
        if path is not None or fullname in self.stdlib:
            return None
        return importlib.machinery.ModuleSpec(fullname, self)

    def create_module(self, spec):
        return None

    def exec_module(self, module):
        module.__dict__.update(self.names)


def main():
    if len(sys.argv) < 2:
        note("Aufruf: loader.py TESTPROGRAMM [MODUL ...]")
        sys.exit(2)
    test_path, modules = sys.argv[1], sys.argv[2:]
    # Wie `python main.py` im Arbeitsordner: Module der Abgabe zuerst.
    sys.path[0] = WORK
    names = {}
    for name in modules:
        module = load(name)
        if module is None:
            continue
        for key, value in vars(module).items():
            if not key.startswith("_"):
                names[key] = value
    sys.meta_path.append(Fallback(names))
    with open(test_path, encoding="utf-8") as f:
        source = f.read()
    code = compile(source, test_path, "exec")
    namespace = {"__name__": "__main__", "__file__": test_path, "__builtins__": builtins}
    namespace.update(names)
    sys.argv = [test_path]
    sys.stdin = io.StringIO("")
    exec(code, namespace)


if __name__ == "__main__":
    main()
