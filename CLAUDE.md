# CLAUDE.md

## Windows-Testversion nach jeder Änderung

Der Nutzer baut die App nicht selbst. Nach jeder Code-Änderung, die committet und gepusht wurde, gilt:

- Eine Windows-Testversion per Cross-Build im Linux-Container bauen. Dieser Ablauf ist verifiziert:
  1. `apt-get install -y mingw-w64 nsis unzip jq podman skopeo` und `rustup target add x86_64-pc-windows-gnu`.
  2. `scripts/export-image-archives.sh amd64` (baut und speichert die Runner-Images mit Podman; kein Daemon nötig). Das legt die Runner-Images unter `src-tauri/resources/images` ab.
  3. `scripts/fetch-llama-server.sh win-x64` (KI-Laufzeit nach `src-tauri/resources/llama`) und `scripts/fetch-podman-installer.sh` (Podman-Installer nach `src-tauri/resources/podman`).
  4. `npm run tauri build -- --target x86_64-pc-windows-gnu --bundles nsis --config src-tauri/tauri.release.windows.conf.json`
  5. Den Installer findest du unter `src-tauri/target/x86_64-pc-windows-gnu/release/bundle/nsis/`. Prüfe den genauen Pfad mit `find`.
- Bekannte Abweichungen vom offiziellen Build, die du dem Nutzer jedes Mal mitteilst:
  - Die Visual-C++-Laufzeit-DLLs fehlen; ohne installierte VC++-Laufzeit startet die KI nicht.
  - Das KI-Modell ist nicht enthalten; die App lädt es selbst herunter.
  - Der Installer ist unsigniert.
  - Gebaut wird mit der GNU-Toolchain statt mit MSVC.
- Die erzeugte `.exe` mit Commit-Hash im Dateinamen (z. B. `Code-Pruefer_test_<hash>_x64-setup.exe`) in das Scratchpad kopieren und dem Nutzer direkt im Chat zum Download senden (SendUserFile).
- Dazu angeben: SHA256, enthaltene bzw. fehlende Ressourcen (Images, KI-Laufzeit, Podman-Installer), Hinweis auf fehlende Signatur (SmartScreen: „Weitere Informationen“ → „Trotzdem ausführen“).
- Schlägt der Build fehl, dem Nutzer das ehrlich mitteilen, mit Fehlerursache.
- Den Nutzer nicht auf lokale Build-Schritte (npm, cargo, Rust-Installation) verweisen.

## Graphify-Wissensgraph

Im Repo liegt unter `docs/graphify/` ein per Graphify erzeugter Wissensgraph des Codes.

- Zur Navigation im Repo zuerst den Graphen nutzen: `docs/graphify/GRAPH_REPORT.md` (Kernmodule, Cluster, Brücken) und `docs/graphify/graph.json` (Knoten und Kanten; z. B. mit `jq` oder `graphify query`, falls verfügbar). Erst danach gezielt mit `grep` suchen und Dateien lesen. Der Graph ist eine Orientierungshilfe; Aussagen immer im Code prüfen, Kanten mit INFERRED oder AMBIGUOUS sind Vermutungen.
- Nach jeder Änderung, die committet und gepusht wurde, einen Graphify-Lauf über das gesamte Repo machen und das Ergebnis als eigenen Commit („Wissensgraph aktualisieren“) pushen.
- Reine Graph-Commits brauchen keine Windows-Testversion.
- Nur Code-Analyse per AST/tree-sitter: kein LLM-Backend, kein `--backend`, kein API-Key, keine externen Dienste, kein Upload. Keine Hook- oder Assistenten-Installationsbefehle von Graphify, kein `graphify ingest` und kein `graphify add`.
- Dieser Ablauf ist verifiziert:
  1. `graphifyy` in genau Version 0.9.102 per uv installieren (nie ohne Version, nie `--upgrade`): `uv tool install --force "graphifyy==0.9.102"`, dann `export PATH="$HOME/.local/bin:$PATH"`; `graphify --version` muss 0.9.102 zeigen.
  2. Umgebung setzen: `export GRAPHIFY_BACKEND=none GRAPHIFY_QUERY_LOG_DISABLE=1`.
  3. Den versionierten Stand in ein Scratch-Verzeichnis außerhalb des Repos auspacken: `git archive HEAD | tar -x -C <scratch>/src`. Dort `CLAUDE.md`, `.claude/` und `docs/graphify/` entfernen (sonst fließt der alte Graph-Bericht als Quelle in den neuen Graphen ein).
  4. Im Scratch-Verzeichnis `graphify update .` ausführen.
  5. Nur `graphify-out/GRAPH_REPORT.md`, `graphify-out/graph.json` und `graphify-out/graph.html` nach `docs/graphify/` im Repo kopieren. `graphify-out/` selbst nie ins Repo legen oder committen.
  6. Die Titelzeile in `docs/graphify/GRAPH_REPORT.md` auf `# Graph Report - Code-Prüfer  (<Datum>)` setzen.
  7. Vor dem Commit prüfen, dass `docs/graphify/` keine Namen von KI-Modellen oder ihren Herstellern, keine E-Mail-Adressen, Tokens oder absoluten Pfade (z. B. `/home/`, `/root/`, `/tmp/`) enthält, z. B. per `grep -niE`.
