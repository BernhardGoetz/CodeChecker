# Änderungsprotokoll

Alle nennenswerten Änderungen am Code-Prüfer stehen in dieser Datei.
Format nach [Keep a Changelog](https://keepachangelog.com/de/1.1.0/), Versionen nach
[Semantic Versioning](https://semver.org/lang/de/). Die Release-Notizen auf GitHub
übernehmen den Abschnitt der jeweiligen Version (`scripts/release-notes.sh`).

## [Unveröffentlicht]

## [1.2.2] - 2026-12-28

### Behoben

- **Klassenaufgaben mit frei wählbarer Demo-Main** (#97): Aufgaben ohne Eingabe, die nur
  eine selbst gewählte Demo-Main verlangen, werden mit Testprogrammen geprüft, statt an
  unterschiedlichen Ausgaben auf Rot zu laufen. Fehlende Sichtbarkeiten, Getter/Setter und
  Importe in den Lösungen der KI werden vor dem Übersetzen ergänzt. Sind sich die Lösungen
  bei einem Testprogramm nicht einig, wird es vor der ersten Abweichung gekürzt; das
  Ergebnis ist dann höchstens Gelb.

## [1.2.1] - 2026-12-13

### Hinzugefügt

- **Überwachung der KI-Laufzeit:** Der Code-Prüfer überwacht llama-server während der
  Testfall-Erzeugung, der OCR-Korrektur und des Variationstests. Ein Absturz wird sofort
  erkannt. Antwortet die Laufzeit zwei Minuten lang nicht (`/health`, Prüfung alle 30 s)
  oder kommt eine laufende Anfrage zehn Minuten lang nicht voran (`/slots`), wird sie
  beendet. Vor dem Wiederverwenden einer laufenden KI-Laufzeit prüft die App, ob sie
  noch antwortet, und startet sie sonst neu.
- **Selbstheilung:** Nach einem Absturz, Hänger oder Verbindungsabbruch startet die App
  die KI-Laufzeit neu und wiederholt den betroffenen Schritt einmal („Die KI-Laufzeit
  wurde neu gestartet; der letzte Schritt wird einmal wiederholt …“). Gleichzeitige
  Anfragen teilen sich einen Neustart. Scheitert auch die Wiederholung, endet der Lauf
  mit einer klaren Meldung (Exit-Code bzw. Signal mit Erklärung, z. B. Speichermangel)
  statt mit „eine Lösung fehlgeschlagen“. Messwerte eines Laufs mit Neustart werden
  nicht als Startwert der Restzeit-Schätzung gespeichert.
- **Logdatei der KI-Laufzeit** `ki-laufzeit.log` im Log-Ordner der App (Windows:
  `%LOCALAPPDATA%\de.bernhardgoetz.codepruefer\logs`, macOS:
  `~/Library/Logs/de.bernhardgoetz.codepruefer`): Start, Wiederverwendung,
  fehlgeschlagene Prüfungen, Hänger, Ende mit Erklärung, Neustarts, Fehlerart, Abbrechen
  sowie die Meldungen von llama-server (Stufe „info“). Sie enthält keine Aufgabentexte,
  keinen Code, keine Prompts und keine Antworten; der API-Schlüssel und der
  Benutzerordner werden unkenntlich gemacht. Höchstens 5 MiB plus eine ältere Datei.
  Sie bleibt auf dem Rechner.
- Knopf **„Log-Ordner öffnen“** im Dialog „KI-Modell“ und in den Einstellungen unter
  „KI-Modell“.

### Geändert

- Eine KI-Anfrage hat keine feste Zeitgrenze von 15 Minuten mehr; nur der
  Verbindungsaufbau ist begrenzt. Lange Antworten auf langsamen Rechnern brechen
  dadurch nicht mehr ab; Hänger erkennt jetzt die Überwachung.
- Ein endgültiger Fehler der KI-Laufzeit beendet die Testfall-Erzeugung als Ganzes
  (auch in Reparatur- und Nachfrage-Schritten, die Modellfehler bisher übergingen). Der
  Variationstest wird in diesem Fall wie bisher „übersprungen“ und nennt die Meldung.
- Das Modell zu löschen oder zu importieren, während die KI arbeitet, beendet die
  KI-Laufzeit mit „Die KI-Laufzeit wurde beendet.“, ohne Neustart; die App wartet dabei
  bis zu 5 Sekunden, bis die Laufzeit die Modelldatei freigegeben hat.
- Bricht nur die Verbindung zur KI-Laufzeit ab, während sie weiterläuft und antwortet,
  wird sie nicht neu gestartet; der Schritt wird einmal wiederholt. Verbindungen zur
  KI-Laufzeit werden nicht mehr offen gehalten und wiederverwendet.
- Beim Laden des Modells (Start und Neustart) wartet die App, solange die KI-Laufzeit
  „Modell wird geladen“ meldet, bis zu 10 Minuten; ohne jede Antwort bricht sie wie
  bisher nach 2 Minuten ab. Während eines Neustarts zeigt sie die Ladezeit an.
- Scheitert ein Neustart, versuchen gleichzeitig wartende Schritte ihn nicht erneut.
- Die Meldungen von llama-server werden auch nach Zeichen weitergelesen, die kein
  gültiges UTF-8 sind (bisher endete das Mitschreiben dort).
- Lässt sich die Logdatei nicht rotieren (weder verschieben noch leeren), schreibt die
  App bis zum nächsten Start nicht weiter hinein, statt sie wachsen zu lassen. Unter
  Windows wird der Benutzerordner unabhängig von der Groß-/Kleinschreibung
  unkenntlich gemacht.

### Hinweis zum Update

- Die Prüf-Umgebungen tragen die Versionsnummer der App. Nach dem Update lädt der
  Code-Prüfer sie beim ersten Start einmalig automatisch aus dem Installer (ohne
  Download, kann einige Minuten dauern); Handeln ist nicht nötig. Die Images von 1.2.0
  bleiben als vorherige Version erhalten, ältere werden wie bisher automatisch gelöscht.

## [1.2.0] - 2026-12-08

### Hinzugefügt

- Windows: Der Installer bringt den offiziellen Podman-Installer mit (Podman 6.2.1,
  Apache-2.0, Prüfsumme gepinnt; Podman 6 braucht Windows 11 und WSL 2.5.1 oder neuer).
  Fehlt Podman, bietet eine Installer-Seite „Podman jetzt installieren (empfohlen)“ an;
  in der App gibt es dafür den Knopf „Podman installieren“. Installiert wird für den aktuellen Benutzer, ohne Administratorrechte
  und ohne Download. Bei einem Update (Passiv-Modus) wird nichts still installiert.
- Windows: **Veraltetes Podman (vor 6.2) wird erkannt.** Die App zeigt dann oben
  „Podman X ist veraltet“ mit dem Knopf „Podman auf 6.2.1 aktualisieren“ (nur nach
  Rückfrage). Aktualisiert wird dort, wo Podman installiert ist: pro Benutzer ohne
  Administratorrechte, für alle Benutzer (z. B. eine frühere winget-Installation) für
  alle Benutzer mit einer Administrator-Abfrage; ein älteres Podman-Setup (`setup.exe`,
  `Program Files\RedHat\Podman`) wird dabei vorher deinstalliert, weil der neue
  Installer sonst abbricht. Es entsteht nie ein zweites Podman daneben. Danach prüft die
  App, dass der verwendete `podman`-Befehl wirklich 6.2 oder neuer ist. Der Installer
  zeigt die Podman-Seite bei veraltetem Podman ebenfalls („auf 6.2.1 aktualisieren“,
  angehakt); bei einem Update im Passiv-Modus aktualisiert er nichts.
- Knopf **„Podman-Umgebung reparieren“** (Einstellungen → Container-Engine, außerdem im
  Hinweis bei fehlenden Grenzen), nur nach Bestätigung: Die Podman-Maschine wird
  gestoppt, gelöscht und neu angelegt; greifen die Grenzen danach immer noch nicht, wird
  sie „rootful“ betrieben. Anschließend lädt die App die Prüf-Umgebungen neu und prüft
  die Grenzen erneut. Unter Windows wird ein älteres Podman (vor 6.2) vorher aus dem
  mitgelieferten Installer dort aktualisiert, wo es installiert ist (siehe oben).
- Vorabprüfung der Container-Grenzen: Vor der ersten Prüfung bzw. nach dem Laden der
  Images startet die App einmal einen Prüf-Container mit genau den Grenzen der
  Sandbox (Speicher, Prozesse, CPU). Fehlen in der Podman-Maschine die
  cgroup-Controller (z. B. „crun: open `memory.max` for writing“ bei einer rootless
  Maschine aus Podman 6.1 oder älter unter WSL), erscheint eine klare deutsche Meldung
  mit dem Reparatur-Knopf statt „HTTP 500“, und es gibt keine sinnlosen
  Wiederholungen. Die Grenzen werden nie abgeschaltet.
- Vor dem Einrichten der Podman-Maschine prüft die App unter Windows, ob WSL2 bereit ist,
  und zeigt sonst nur den Hinweis „wsl --install“ mit anschließendem Neustart.
- Abgaben aus mehreren Dateien in der Oberfläche: Der
  Editor zeigt jede Datei in einem eigenen Tab. Dateien lassen sich anlegen („+ Datei“,
  Unterordner über den Namen, z. B. `bank/BankAccount.java`), umbenennen (Doppelklick
  oder F2) und schließen (mit Rückfrage). Bei mehreren `main`-Methoden bzw.
  Startdateien wählt man oben „Startklasse“ bzw. „Startdatei“; das Ergebnis nennt die
  gestartete Klasse.
- Menü „Öffnen“ mit „Dateien …“ (Mehrfachauswahl), „Ordner …“ und „ZIP-Datei …“;
  außerdem lassen sich Dateien, Ordner oder eine ZIP-Datei ins Fenster ziehen. Ein
  Import ersetzt die geöffneten Dateien (vorher Rückfrage, wenn sie mehr als die Vorlage
  enthalten) und wechselt bei Bedarf die Sprache. Ein gemeinsamer Ordner wie „Übung 1/“
  oder „Abgabe/src/“ wird entfernt, Java-Paketordner und Python-Packages bleiben.
  Übernommen werden nur `.java`- und `.py`-Dateien; `.txt` und andere Dateien sowie
  Build-Ordner (`out`, `bin`, `target` …) erscheinen als Liste „nicht übernommen“,
  versteckte Dateien und `__MACOSX` werden still ignoriert. Dateien, die nicht in UTF-8
  gespeichert sind, werden als Windows-1252 gelesen (mit Hinweis). Pfade mit Umlauten
  oder Leerzeichen, die nach dem Entfernen des gemeinsamen Ordners übrig bleiben, werden
  mit Begründung abgelehnt.
- Sicherer ZIP-Import: Das Archiv wird nur im Speicher gelesen; Einträge mit `..`,
  absolutem Pfad oder Laufwerksbuchstaben lehnen das ganze Archiv ab, Verknüpfungen und
  verschlüsselte Einträge werden übersprungen, Größe und Anzahl werden vor dem Entpacken
  geprüft (ZIP höchstens 10 MB, höchstens 2000 Einträge, 50 Quelltextdateien und 1 MB
  Quelltext). Beim Ordner-Import werden Verknüpfungen nie verfolgt.
- Abgaben aus mehreren Dateien: Der Prüf-Teil im Hintergrund übersetzt und startet jetzt
  auch Programme aus mehreren Dateien – Java mit mehreren Klassen und Packages in
  Ordnern (`import`, Start über den voll qualifizierten Klassennamen, bei mehreren
  `main`-Methoden mit wählbarer Startklasse), Python mit Modulen, Packages (mit und ohne
  `__init__.py`) und einer Startdatei auch in einem Unterordner. Jeder Dateipfad wird
  vorher geprüft: nur relative Pfade ohne `..`, ohne versteckte Namen, nur `.java`- bzw.
  `.py`-Dateien, höchstens 50 Dateien und 1 MB pro Abgabe.
- Testprogramme für Klassen- und Methoden-Aufgaben (#59): Für Aufgaben ohne
  Hauptprogramm wie „BankAccount“ (Klasse mit `deposit` und `withdraw`) oder
  „Backwards“ (Methode `reverseString`) schreibt die KI jetzt kleine Testprogramme,
  die die Methoden direkt aufrufen, z. B. `new BankAccount("Max")` und `deposit(100)` →
  „Your current balance is €100.0“. Die erwarteten Ausgaben entstehen
  weiterhin nur durch Ausführen der drei KI-Musterlösungen mit Mehrheitsentscheid je
  Testprogramm; ein Testprogramm, das sich gegen die Mehrheit der Lösungen nicht
  übersetzen lässt, wird verworfen. Konfidenz Grün nur bei mindestens drei
  Testprogrammen, alle einstimmig, und nur, wenn sich alle drei Lösungen übersetzen ließen
  und bei keinem Testprogramm ohne klare Mehrheit auseinanderliefen. Eine Lösung, die
  sich nicht übersetzen lässt, bekommt bei Klassen-Aufgaben immer eine Reparaturrunde,
  auch wenn die beiden anderen übersetzt wurden: Ohne sie könnten zwei Lösungen mit
  demselben Fehler die erwarteten Ausgaben allein bestimmen (im KI-Benchmark verglich
  gerade die Lösung mit fehlendem `import` die Studenten richtig nach Matrikelnummer).
  Liefern die Lösungen bei einem Testprogramm verschiedene Ausgaben (oder bricht eine
  ab), wird es verworfen statt die 2:1-Mehrheit zu übernehmen; die Konfidenz ist dann
  höchstens Gelb mit dem Hinweis, dieses Verhalten selbst zu prüfen. Im Benchmark lag die
  Mehrheit dort falsch, weil zwei Lösungen denselben Fehler machten
  (`HashSet.contains` ohne `equals`).
- Reparaturrunde auch bei Laufzeitfehlern, die jede Eingabe trifft: Bricht eine
  KI-Musterlösung bei allen Beispielen des Aufgabenblatts mit einem Fehler ab, der nicht
  von der Eingabe abhängt (Python `NameError`, `ImportError`, `ModuleNotFoundError`;
  Java z. B. `NoClassDefFoundError` oder „Could not find or load main class“), bekommt die
  KI die Fehlermeldung (gekürzt auf das Ende) und repariert die Lösung einmal – etwa
  einen vergessenen `import` im Hauptprogramm. Wie bei Übersetzungsfehlern höchstens eine
  Runde, nur ohne klare Mehrheit bestandener Lösungen und mit höchstens 3 gleichzeitigen
  KI-Anfragen; die reparierte Lösung muss die Beispiele danach bestehen.
- Testprogramme lassen sich auch von Hand anlegen: Im Testfall-Editor kann ein Testfall
  statt „Eingabe (stdin)“ ein „Testprogramm“ haben (Java: Klasse mit `main`, z. B.
  `CodePrueferTest`, oder nur Anweisungen; Python: Skript). Der Code der Abgabe – auch
  aus mehreren Dateien und Packages – wird zusammen mit dem Testprogramm übersetzt; eine
  eigene `main` der Abgabe stört nicht, bei Python läuft kein Demo-Code unter
  `if __name__ == "__main__"`.
- KI-Musterlösungen aus mehreren Dateien: Verlangt eine
  Aufgabe mehrere Dateien – Klassen „jeweils in einer eigenen Datei“, Java-Pakete wie
  `bank` mit `import`, Python-Module wie `geometrie` neben `main.py` oder ausdrücklich
  genannte Dateien wie `bank/Konto.java` –, schreibt die KI ihre drei Musterlösungen
  als mehrere Dateien. Erkannt wird das nur am Aufgabentext, ohne das KI-Modell;
  Aufgaben ohne solche Hinweise bleiben Einzeldatei-Aufgaben mit unveränderten
  Prompts. Jede Datei wird vor dem Übersetzen geprüft wie eine Abgabe (nur Buchstaben,
  Ziffern, `_`, `-`, `.`, höchstens 50 Dateien und 1 MB); ungültige oder fehlende Pfade
  und Programme ohne eindeutige Startklasse bzw. ohne `main.py` gehen mit einem Hinweis
  zur Reparatur an die KI zurück. Testprogramme für Klassen-Aufgaben laufen auch gegen
  Lösungen aus mehreren Dateien. Die Musterlösung zeigt jede Datei mit ihrem Pfad; der
  Variationstest ist bei mehreren Dateien noch nicht möglich und wird übersprungen.
- KI-Benchmark (für die Entwicklung): sechs neue Aufgaben für Abgaben aus mehreren
  Dateien und Klassen-Aufgaben – mehrere Klassen mit `Main` im Default-Package, Java-Pakete
  mit `import`, ein Python-Modul neben `main.py`, ein Python-Package, drei Klassen in
  eigenen Dateien mit Testprogrammen und eine Python-Klasse `Bankkonto` mit
  Testprogrammen. Jede Aufgabe hat Prüfungen ihrer Referenz (`checks`), die
  `evaluate.py --check-tasks` ausführt, bei Programm-Aufgaben auch mit einer Musterlösung
  aus mehreren Dateien im Runner-Image.
- Neuer Prüfstatus „Testprogramm passt nicht zum Code“ mit verständlicher Meldung, z. B.
  „Methode deposit(int) fehlt in BankAccount oder hat eine andere Signatur.“, „Klasse
  Konto nicht gefunden“ oder „Konstruktor BankAccount(String) … hat andere Parameter“.
- Website: eigene Seitentitel und Beschreibungen, überarbeitete deutsche und ausgebaute
  englische Startseite, strukturierte Daten für Suchmaschinen, ein Impressum und eine
  Sitemap für Besucher (`/sitemap/`, `/en/sitemap/`). Die Download-Links zeigen nur noch
  auf veröffentlichte Releases, und die Screenshots zeigen die Podman-Statuszeile. Die
  App selbst ändert sich dadurch nicht.
- Wissensgraph des Quelltexts (für die Entwicklung, `docs/graphify/`): Bericht, Graph und
  interaktive Ansicht, erzeugt nur aus dem Code (ohne KI-Modell und ohne externe
  Dienste). Für dich als Nutzer ändert sich dadurch nichts.

### Geändert

- **Nur noch Podman:** Der Code-Prüfer arbeitet ab 1.2.0 ausschließlich mit Podman
  (Windows und macOS). Docker Desktop wird nicht mehr unterstützt und nicht verändert;
  die Engine-Auswahl entfällt. Jeder Verbindungsweg (auch `DOCKER_HOST` bzw.
  `CONTAINER_HOST`) muss über `/version` als Podman antworten. „Nicht installiert“
  meldet die App nur noch, wenn keine echte `podman`-Programmdatei gefunden wird; der
  Exit-Code von `podman machine list` wird geprüft. Wer bisher Docker Desktop nutzte,
  sieht einmalig den Hinweis „Ab 1.2.0 nutzt der Code-Prüfer Podman.“ (mit „Podman
  installieren“ und „Verstanden“); die Runner-Images werden in Podman neu geladen.
  macOS: Podman von podman.io installieren (Link in der App).
- Parallelität begrenzt: höchstens 3 Prüf-Container gleichzeitig (weitere warten mit
  Hinweis) und höchstens 3 gleichzeitige KI-Anfragen (`--parallel 3`, vorher 4). Die
  Anfrage nach den Testeingaben wartet auf einen freien Platz, statt als vierte Anfrage
  zu laufen. Kontext je Platz 6 144 Token (gesamt 18 432), damit drei Reparaturrunden
  mit Abgaben aus mehreren Dateien gleichzeitig passen; der Prompt-Cache des KI-Servers
  ist auf 1 GiB begrenzt (`--cache-ram 1024`, vorher 8 GiB). Meldet der KI-Server
  „Context size has been exceeded“, zeigt die App eine verständliche deutsche Meldung.
- Runner-Images: Java 25 LTS (Eclipse Temurin 25.0.5) statt Java 24, Python 3.15.2 mit
  neuem Digest-Pin. Anzeige „Java 25“ bzw. „Python 3.15“, die KI-Prompts nennen die
  neuen Versionen. Die Images werden mit Podman gebaut und exportiert
  (`podman build`/`save`, skopeo; CI und Release-Workflow ebenfalls).
- KI: Bei Aufgaben, die deutsche Noten vergleichen („4 oder besser“), erklärt ein
  zusätzlicher Satz im Lösungs-Prompt die Notenskala (1 ist die beste Note); andere
  Aufgaben behalten ihre Prompts unverändert.
- KI: Liest eine Aufgabe Eingaben und bleibt nur ein einziger Testfall übrig, zeigt die
  Ampel höchstens Gelb (mit Begründung) statt Grün.
- KI: Widerspricht die Analyse sich selbst (die Aufgabe liest eine Eingabe, das erkannte
  Eingabeformat lautet aber „keine Eingabe“), bekommen Lösungs- und Eingaben-Prompt kein
  Eingabeformat mehr. Testeingaben, die in Wahrheit Ausgaben sind (sie enthalten eine
  Zeile des erkannten Ausgabeformats, z. B. ganze Bildschirmausgaben
  „Temperaturrechner …“), werden verworfen; bleibt keine übrig, fragt die App einmal mit
  Hinweis nach neuen Testeingaben (sonst Rot mit eigener Begründung). Beides führte bei einem einfachen
  Temperaturrechner mit `try`/`except` zu Rot („keine Mehrheit“ bzw. „Lösungen lesen die
  Eingabe nicht“), obwohl alle Lösungen richtig waren.
- KI: Bricht die Antwort mit den Testeingaben am Token-Limit ab, übernimmt die App die
  bis dahin vollständigen Eingaben, statt eine zweite Anfrage zu stellen (schneller,
  z. B. bei sehr langen Eingaben).
- Vor jedem Übersetzen wird der Arbeitsordner im Container geleert, damit keine Dateien
  eines früheren Programms (z. B. übersetzte Klassen einer anderen KI-Musterlösung)
  mitlaufen. Abgaben aus einer Datei verhalten sich sonst wie bisher (gleiche
  Dateinamen, Befehle und Meldungen).
- Eine Byte-Order-Mark (BOM) am Dateianfang wird bei Abgaben aus mehreren Dateien
  entfernt; `javac` lehnt sie sonst ab.
- Klassen-Aufgaben melden nicht mehr „Automatische Testfälle sind dafür noch nicht
  möglich“, sondern bekommen Testprogramme. Methoden-Aufgaben mit Demo-Programm (z. B.
  „Backwards“) bekommen nur noch Testprogramme statt Testfällen mit angenommener Ein- und
  Ausgabe; der Gelb-Hinweis aus 1.1.2 entfällt, die Ampel folgt der normalen Regel.
- Eine Abgabe ohne `main` lässt sich mit Testprogrammen prüfen; der Hinweis „Keine
  Klasse mit einer main-Methode“ betrifft nur noch Testfälle mit Eingabe.
- Der Variationstest wird für Testprogramm-Testfälle übersprungen („Bei Testprogrammen
  gibt es keinen Variationstest.“).
- „Datei hochladen …“ heißt jetzt „Öffnen“ (Dateiauswahl im Hintergrundprozess wie beim
  Aufgabenblatt). Eine einzelne Datei wird geprüft wie bisher (gleiche Dateinamen und
  Befehle); der Variationstest wird bei mehreren Dateien mit Hinweis übersprungen.
- KI: Passt ein wörtlich gefundenes Beispiel des Aufgabenblatts nicht zu den erkannten
  Ausgabevorlagen (etwa weil die Vorlage einer Zeile wie „Zu zahlen: <Betrag nach dem
  Gutschein>“ wegen der Leerzeichen im Platzhalter verworfen wurde), verwirft die KI die
  Vorlagen und prüft die Lösungen nur am Beispiel. Vorher fiel dort jede richtige
  Musterlösung durch, und es entstanden keine Testfälle.
- KI: Fehlt einer Musterlösung aus mehreren Dateien eine Datei, die der Aufgabentext
  nennt (z. B. `Notenliste.java`), geht sie mit diesem Hinweis zur Reparatur an die KI
  zurück, statt mit den vorhandenen Dateien weiterzulaufen; eine leere `__init__.py`
  bleibt optional. Dateinamen in Klammern am Satzende („(… Notenliste.java).“) werden
  jetzt erkannt.
- KI-Benchmark: Aufgabenart `api_test` mit Referenzklassen (`reference_files`);
  `evaluate.py` führt die erzeugten Testprogramme im Runner-Image gegen die Referenz
  aus. `bankaccount` und `backwards` sind jetzt `api_test`; ältere Ergebnisdateien
  werten unverändert aus.

### Behoben

- PDF-Import: Bei Aufgabenblättern aus iOS/macOS (z. B. über „Drucken → als PDF“ oder
  „Teilen“ auf iPhone/iPad) fehlten Leerzeichen zwischen Wörtern („solles“,
  „Betragzur“, „Hinweis:Für“). Solche PDFs setzen Wortabstände als Zeichenabstand
  innerhalb einer Zeichenkette; diese Abstände werden jetzt ebenfalls als Leerzeichen
  erkannt. Der Text anderer PDFs (z. B. aus Word) bleibt unverändert.
- Prüf-Container werden nach einem Test sofort beendet, statt rund 10 Sekunden auf das
  Ende des Containers zu warten. Prüfungen und die Testfall-Erzeugung mit KI sind
  dadurch schneller, und ein Platz unter den höchstens 3 gleichzeitigen Prüf-Containern
  wird sofort wieder frei.

### Bekannte Einschränkungen

- KI: Gibt das Aufgabenblatt von einer längeren Ausgabe nur die erste Zeile vor (z. B.
  eine Temperaturtabelle ohne vollständiges Beispiel), kann kein Beispiel falsche
  Lösungen aussortieren. Die Ampel ist dann meist Rot, selten Gelb; prüfe solche
  Testfälle selbst (Einzelheiten in `scripts/ki-bench/README.md`).
- KI: Machen alle drei Musterlösungen denselben Fehler, kann kein Mehrheitsentscheid
  das erkennen. Auch Grün ist deshalb kein Beweis.
- Windows: Das mitgelieferte Podman 6.2.1 braucht Windows 11 und WSL 2.5.1 oder neuer;
  unter Windows 10 muss Podman 5.x selbst von podman.io installiert werden. Auf dem Mac
  installierst du Podman weiterhin selbst.
- Windows-Installer und macOS-DMGs sind noch nicht signiert; SmartScreen und Gatekeeper
  warnen beim ersten Start.

## [1.1.2] - 2026-11-26

### Hinzugefügt

- Website für den Code-Prüfer (GitHub Pages, https://bernhardgoetz.github.io/CodeChecker/):
  Startseite mit Download-Knöpfen für Windows und macOS, „So funktioniert es“,
  Screenshots, Voraussetzungen, Datenschutz in Kürze und häufige Fragen, dazu die
  Anleitung und die übrigen Dokumente als Unterseiten, eine englische Kurzseite und
  die Kontaktseite „Wie du uns erreichst“. Die Seiten entstehen aus den vorhandenen
  Markdown-Dateien (`npm run build:site`) und laden keine externen Ressourcen. Die App
  selbst ist dadurch unverändert.
- KI-Benchmark im Repository (für die Entwicklung, `scripts/ki-bench/`,
  `src-tauri/tests/ki_bench.rs`): feste Aufgaben mit Referenzprogrammen, mit denen sich
  die echte Testfall-Erzeugung messen und Vorher/Nachher vergleichen lässt
  (`evaluate.py`). Jede Änderung an der KI in dieser Version wurde damit gemessen. Die
  Statistik einer Testfall-Erzeugung zählt zusätzlich die Prompt-Tokens aus dem
  Zwischenspeicher, die Länge jeder Lösung und abgeschnittene Lösungen. Für dich als
  Nutzer ändert sich dadurch nichts.

### Geändert

- KI: Die Musterlösungen sind kürzer und schneller fertig. Die KI schreibt keine
  Kommentare und Erklärungen mehr in den Code, sondern benennt Zwischenwerte mit
  sprechenden Variablennamen. Bei Aufgaben ohne Eingabe bleibt vor jeder Ausgabezeile
  ein kurzer Kommentar mit der Teilaufgabe (z. B. „c)“), weil die Lösungen ohne ihn
  öfter mit dem Wert einer anderen Teilaufgabe rechneten. Eine Lösung darf höchstens
  640 statt 1024 Tokens lang sein; ist sie länger, wird sie mit dem Hinweis „kürzer
  schreiben“ neu angefordert. Es bleibt bei drei Lösungen je Aufgabe (#46).
- KI: Alle Schritte der Testfall-Erzeugung beginnen mit demselben Prompt-Anfang
  (Systemprompt und Aufgabentext); die Regeln des jeweiligen Schritts folgen danach.
  So muss die KI-Laufzeit den Aufgabentext nicht bei jedem Schritt neu lesen, sondern
  nimmt ihn aus ihrem Zwischenspeicher. Die Regeln selbst sind unverändert. Die
  Restzeit-Schätzung zählt nur noch den Teil des Prompts, der wirklich neu verarbeitet
  wird (#47).
- KI: Das Häkchen „Auf zufällig richtige Ergebnisse prüfen (Variationstest)“ wird nach
  jeder Testfall-Erzeugung automatisch passend gesetzt: an bei Aufgaben mit festen
  Werten oder ohne Eingabe, sonst aus. Ein kurzer Hinweis am Häkchen zeigt, dass die KI
  es gesetzt hat; du kannst es danach jederzeit von Hand umschalten. Deine von Hand
  gewählte Voreinstellung bleibt gespeichert.
- KI: Aufgaben, die nur eine Klasse mit Methoden und kein Hauptprogramm verlangen
  (z. B. „BankAccount“ mit Konstruktoren, `deposit` und `withdraw`), werden erkannt.
  Statt sich ein Hauptprogramm auszudenken und dessen Ausgabe als richtig zu nehmen,
  sagt die App ehrlich, dass automatische Testfälle dafür noch nicht möglich sind –
  ohne Ampel und ohne KI-Aufruf. Ein passendes Testprogramm für solche Aufgaben ist für
  1.2.0 geplant (#59). Aufgaben, die Methoden *und* ein Programm verlangen (z. B.
  „Schreiben Sie das Programm Backwards …“), bleiben normale Programmaufgaben.
- KI: Methoden-Aufgaben mit Programm, die aber keine Eingabe über die Konsole und keine
  Ausgabe verlangen (z. B. „Schreiben Sie das Programm Backwards. Dieses Programm
  enthält die Methode `reverseString` …“), bekommen höchstens Gelb, nie Grün. Die
  Testfälle müssen dort eine Ein- und Ausgabe annehmen (etwa „eine Zeile einlesen,
  umgedreht ausgeben“), die der Text nicht verlangt. Ein Hinweis nennt die Methode und
  sagt, was die Testfälle annehmen; schlägt beim Prüfen ein Testfall fehl, steht der
  Hinweis auch beim Ergebnis. Rot gibt es dort nur noch aus Gründen, die nichts mit
  dieser Annahme zu tun haben (z. B. keine Lösung bestand die Beispiele); dann gibt es
  keine Testfälle. Der Variationstest wird für solche Aufgaben nicht vorgeschlagen.
  Verlangt der Text Ein- oder Ausgabe ausdrücklich, bleibt alles wie bisher.

### Behoben

- KI: Lesen die Musterlösungen die Eingabe gar nicht und geben für verschiedene
  Eingaben immer dasselbe aus (z. B. nur `reverseString("Uni")`), gibt es nie mehr Grün.
  Die betroffenen Lösungen werden einmal mit einem Hinweis repariert; lesen sie danach
  die Eingabe, ist das Ergebnis höchstens Gelb, sonst Rot mit verständlichem Grund und
  ohne Testfälle.
- KI: Beispiele aus dem Aufgabentext werden strenger geprüft. Sie zählen nur noch, wenn
  Eingabe und Ausgabe dort wirklich zusammen als Beispiel stehen. Zahlen, die nur
  verstreut im Text vorkommen („75 bis 89 Punkte 2, 60 bis 74 Punkte 3“), ergeben kein
  Beispiel „75 → 3“ mehr; bisher konnte so ein erfundenes Beispiel richtige Lösungen
  verwerfen.
- KI: Standard- und Startwerte von Attributen oder Variablen („standardmäßig auf 0.0
  gesetzt“), Punktangaben („1 Punkt“) und Zahlen in Beispielsätzen („z. B. …“) gelten
  nicht mehr als feste Werte einer Aufgabe ohne Eingabe.
- KI: Beispielsätze wie „z. B. “Your current balance is €100.0”“ werden nicht mehr als
  feste Ausgabevorlage übernommen, wenn das Blatt darin keinen Platzhalter angibt.

## [1.1.1] - 2026-11-16

### Entfernt

- KI: Das kleine Modell Qwen2.5-Coder 1.5B wird nicht mehr angeboten. Es lieferte bei
  Aufgaben ohne Eingabe in einem Vergleich mit 12 Läufen nur 2 richtige Ergebnisse. Die KI
  verwendet nur noch das 7B-Modell. Wer das 1.5B schon heruntergeladen hat, sieht unter
  „KI-Modell“ den Hinweis, dass es nicht mehr unterstützt wird, und kann es dort löschen,
  um Speicherplatz freizugeben. War es ausgewählt, übernimmt das 7B-Modell, wenn es
  eingerichtet ist; sonst ist kein Modell ausgewählt. Eine Auswahl oder ein Import der
  1.5B-Datei wird abgelehnt.
- KI: Rechner mit weniger als 12 GB Arbeitsspeicher bekamen bisher das 1.5B-Modell
  empfohlen. Jetzt zeigt die App dort ehrlich an, dass die KI-Funktion auf diesem Rechner
  nicht verfügbar ist. Code prüfen und eigene Testfälle funktionieren weiterhin.

### Behoben

- KI: Bei Aufgaben ohne Eingabe lasen alle Lösungen eine Zeitangabe gleich falsch
  („15 Uhr, 17 Minuten und 51 Sekunden“ als 17:51:00, Blatt „Aufgabe 2.2 Time“,
  7B-Modell); ein Mehrheitsentscheid kann das nicht korrigieren. Die App liest jetzt
  Angaben aus Zahl und Einheit (Uhr, Stunden, Minuten, Sekunden, km, Euro, % …) ohne KI
  aus dem Aufgabentext und gibt sie den Lösungen als feste Werte vor; Format- und
  Beispielzeilen zählen nicht dazu. Außerdem schreibt jede Lösung je Ausgabezeile einen
  Kommentar mit den verwendeten Werten. Im Vergleich stimmte das Blatt „Time“ damit in 3
  von 3 Läufen (vorher 0 von 3). Aufgaben mit Eingabe sind davon nicht betroffen. Die
  Lösungen werden dadurch länger; die Restdauer rechnet damit.
- KI: Eingaben der KI, die außerhalb der Grenzen der Aufgabe liegen (z. B. „1 <= n <= 100“,
  „von 1 bis 1440“, „positive Zahl“), werden verworfen. Eine Grenze zählt nur, wenn sie im
  Aufgabentext steht.
- KI: Testfälle mit einem Ganzzahl-Überlauf konnten grün sein. Beispiel: Für die Summe der
  Quadrate bis 5000 gaben alle Java-Lösungen mit `int` dieselbe negative Zahl aus. Solche
  Java-Testfälle (große negative Zahl, obwohl Eingabe und Beispiele keine negativen Zahlen
  haben) werden jetzt verworfen, und das Ergebnis ist höchstens gelb, mit Begründung. Ein
  Überlauf, der eine positive Zahl ergibt, wird so nicht erkannt.
- KI: Grün gibt es nur noch, wenn alle Lösungen bei jedem Testfall dieselbe Ausgabe haben.
  Bisher genügten 4 von 5.

- KI: Die Testfall-Erzeugung konnte vorzeitig enden, sobald eine bloße Mehrheit (z. B. 2 von
  3 Lösungen) übereinstimmte, auch wenn diese falsch war und die nicht abgewartete Lösung
  richtig gewesen wäre (Blatt „Aufgabe 2.2 Time“, 7B-Modell: „9630“ statt „441“ Sekunden).
  Die Lösungen werden jetzt in einem Durchgang gemeinsam geschrieben und kommen zusammen
  an; es wird also immer jede Lösung abgewartet und mitgezählt. Das vorzeitige Ende und die
  Angabe „Lösung(en) nicht abgewartet“ entfallen.
- KI: Aufgaben mit festen Werten und ohne Eingabe (z. B. „Die aktuelle Uhrzeit ist
  15:17:51 … Speichern Sie Stunde, Minute und Sekunde in Variablen“) wurden als
  „liest Eingabe“ behandelt; die Lösungen lasen die Werte von der Standardeingabe und die
  KI erzeugte passende Eingaben (1.5B-Modell). Die Lösungen sollen solche Werte jetzt als
  Konstanten verwenden. Zusätzlich erkennt eine Prüfung ohne KI solche Aufgaben am Text
  (keine Eingabe-Hinweise wie „einlesen“, „Eingabe“, „Scanner“, „stdin“, aber feste Werte
  für Variablen); dann gibt es keine KI-Eingaben, und Lösungen, die ohne Eingabe abstürzen,
  auf Eingabe warten oder mit Eingabe etwas anderes ausgeben, zählen als fehlgeschlagen
  und werden mit einem entsprechenden Hinweis repariert.
- KI: Die Prompt-Statistik im KI-Panel („Prompt: … Token in … s“) war bei gleichzeitig
  laufenden Anfragen um ein Vielfaches zu hoch, weil die Zeiten paralleler Anfragen addiert
  wurden. Sie zeigt jetzt die tatsächlich vergangene Zeit; ein gemeinsamer Prompt mehrerer
  Lösungen zählt einmal.

### Geändert

- KI: Testfälle werden schneller erzeugt. Alle Lösungen der ersten Runde gehen als eine
  Anfrage an die KI-Laufzeit, die den (langen) Prompt nur noch einmal statt einmal je
  Lösung verarbeitet. Der KV-Cache bleibt in voller Genauigkeit (f16), weil die
  Komprimierung (q8_0) die Prompt-Verarbeitung um etwa 20 % bremste; komprimiert wird nur
  noch, wenn der freie Arbeitsspeicher knapp ist (weniger als Modellgröße + 2 GB). Die
  Prompt-Verarbeitung nutzt so viele Threads wie physische Kerne. Gemessen mit dem
  1.5B-Modell auf 4 Kernen: Lösungsphase etwa 144 s → 84 s. Reparaturen und die
  Testeingaben bleiben einzelne Anfragen.
- KI: Die Restdauer ist adaptiv und eher vorsichtig (vorher zu optimistisch). Sie wird als
  Spanne angezeigt („noch ca. 4–6 Min.“) und alle 5 Sekunden aktualisiert. Sie rechnet
  mit den verbleibenden Prompt- und Ausgabe-Token, der gemessenen Geschwindigkeit des
  ganzen KI-Servers (alle parallelen Lösungen zusammen) und den Sandbox-Zeiten, mit
  Sicherheitsaufschlag. Startwert sind die Messwerte des letzten Laufs je Modell
  (`ai-speed.json` im Konfigurationsordner), beim ersten Lauf vorsichtige Annahmen.
- KI: Sind sich die Lösungen bei einem Testfall uneinig, zeigt der Testfall (und das
  KI-Panel) die abweichenden Ausgaben der anderen Lösungen mit Anzahl an, damit die
  übernommene Mehrheitsausgabe geprüft werden kann. Während die Lösungen geschrieben
  werden, zählt die Anzeige sie erst beim Prüfen hoch (sie kommen zusammen an).

## [1.1.0] - 2026-11-16

### Hinzugefügt

- Java: Die Hauptklasse muss nicht mehr `Main` heißen. Gestartet wird die Klasse mit
  `public static void main(String[] args)` (auch `String... args`, `final`,
  Annotationen); die Datei heißt nach der `public`-Klasse (z. B. `Time.java`).
  Kommentare und Zeichenketten werden dabei ignoriert. Eine `package`-Zeile ist erlaubt
  (übersetzt mit `javac -d .`, gestartet mit dem vollständigen Namen). Fehlt `main` oder
  haben mehrere Klassen eine `main`-Methode, gibt es einen deutschen Hinweis und das
  Ergebnis „Nicht startbar“.
- KI: Nennt das Aufgabenblatt eine Java-Klasse (z. B. „Öffnen Sie die bereitgestellte
  Java-Klasse `Time`“ oder „Time.java“), schreibt die KI ihre Lösungen mit diesem
  Klassennamen, sonst wie bisher mit `Main`.
- KI-Testfälle tolerieren Eingabeaufforderungen: Schreibt ein Programm vor dem Einlesen
  einen Text wie „Zahl eingeben: “ (Python `input("…")`, Java `System.out.print("…")`),
  besteht es einen KI-Testfall trotzdem, wenn die Werte stimmen; das Ergebnis nennt die
  ignorierten Texte. Beschriftungen wie „Ergebnis:“ oder „Summe:“ werden nie ignoriert,
  ohne Eingabe gibt es keine Toleranz. Handgeschriebene Testfälle bleiben streng. Ein
  bearbeiteter KI-Testfall bleibt markiert (mit Hinweis bei geänderter Erwartung); per
  Häkchen „KI-Markierung entfernen“ wird er wie handgeschrieben streng geprüft. Der
  Variationstest wertet ebenso.
- KI-Testfälle: Ausgabevorlagen mit ausdrücklich erklärtem Platzhalter („12345678 ist ein
  Platzhalter“) oder eindeutigen Platzhaltern (`<n>`, `___`, `XX.XX`, `[Name]`) nach
  „Ausgabe:“ werden jetzt auch ohne die KI erkannt und mit den Vorlagen der KI
  zusammengeführt.
- KI-Testfälle: Unter „Zeit je Schritt“ zeigt die Statistik, wie lange Analyse, Lösungen,
  Reparatur, Testeingaben und Mehrheitsentscheid gedauert haben (dazu die verarbeiteten
  Prompt-Token), damit sich messen lässt, wo die Zeit bleibt.
- Alte Prüf-Umgebungen werden automatisch gelöscht, um Speicherplatz zu sparen: Nach dem
  Bereitstellen der aktuellen Images (beim Start und nach „Images aktualisieren“) entfernt
  der Code-Prüfer im Hintergrund in Docker und Podman die eigenen Runner-Images, die älter
  als die aktuelle und die vorherige Version sind. Neuere Versionen, selbst gebaute
  `:dev`-Images, fremde Images und von Containern benutzte Images bleiben unangetastet.
- Neue Einsteiger-Anleitung `docs/WARNUNG_BEIM_INSTALLIEREN.md`: warum Windows
  (SmartScreen, Smart App Control) und macOS (Gatekeeper) beim Installieren warnen, wie
  man die Warnung Schritt für Schritt übergeht und wie man die Echtheit der Datei mit
  `SHA256SUMS.txt` prüft.

### Geändert

- KI-Testfälle schneller: Liest eine Aufgabe keine Eingabe, erzeugt die KI keine
  Testeingaben mehr; es gibt einen Test mit leerer Eingabe. Ein Probelauf mit Eingabe prüft
  diese Einschätzung; liest das Programm doch etwas, werden die Eingaben nachträglich
  erzeugt.
- KI-Testfälle schneller: Bei Aufgaben ohne Eingabe wird nicht auf die letzte Lösung
  gewartet, wenn die Mehrheit schon feststeht und dadurch keine bessere Konfidenz verloren
  geht. Nicht abgewartete Lösungen zählen als Gegenstimme; die Konfidenz nennt den
  vorzeitigen Abschluss.
- KI-Testfälle passen besser zur Aufgabe: Die KI bekommt für die Testeingaben das
  Ausgabeformat, die Beispielpaare des Blatts und die Grenzen der Eingabe (neu erkannt,
  z. B. „1 <= n <= 1000“); die Eingaben sollen die Grenzen einhalten und keine Fälle
  enthalten, die das Programm laut Aufgabe nicht verarbeiten muss. Der Variationstest
  nutzt die Grenzen ebenfalls.
- KI-Testfälle: Brechen alle Lösungen bei einer KI-Eingabe ab oder überschreiten das
  Zeitlimit, wird die Eingabe als „passt nicht zur Aufgabe“ weggelassen und nur als Hinweis
  genannt (kein Grund mehr für Gelb). Von KI-Testfällen mit derselben erwarteten Ausgabe
  werden höchstens drei übernommen.
- KI-Testfälle: Geben einige der erzeugten Lösungen Eingabeaufforderungen aus, wird die
  Ausgabe ohne sie als Erwartung genommen (Einstufung dann höchstens Gelb). Auch die
  Java-Lösungen der KI sollen keine Eingabeaufforderungen mehr ausgeben (wie schon bei
  Python).
- Mehrere Ausgabevorlagen werden als Folge geprüft: Eine Ausgabe passt, wenn sie zu einer
  Vorlage passt oder aus mehreren Vorlagen in der Reihenfolge des Blatts besteht.
- „Testfälle mit KI“: Die Musterlösung ist standardmäßig verborgen und wird über die
  Schaltfläche „Musterlösung anzeigen“ / „Musterlösung ausblenden“ vollständig ein- bzw.
  ausgeblendet (barrierefrei mit `aria-expanded`). Nach jeder neuen KI-Erzeugung ist sie
  wieder verborgen.
- README: Der Weg zum ersten Start unter macOS folgt jetzt der Anleitung von Apple
  (Systemeinstellungen → „Datenschutz und Sicherheit“ → „Dennoch öffnen“); der
  Rechtsklick-Weg funktioniert seit macOS 15 nicht mehr.
- Signatur-Status in README und Code signing policy aktualisiert: Der Antrag bei der
  SignPath Foundation wurde abgelehnt (Projekt noch zu neu), eine erneute Bewerbung ist
  geplant.

### Behoben

- Das 7B-Modell wurde doppelt heruntergeladen (Einzeldatei und Teile, ~9,4 statt
  ~4,7 GB). Ursache: `scripts/pin-models.sh` trug für Qwen2.5-Coder 7B sowohl die
  einzelne `.gguf`-Datei als auch die beiden Teile der aufgeteilten Datei ein. Das Skript
  trägt jetzt genau eine Variante ein (die Einzeldatei, sonst die Teile; `--check` warnt
  bei alten Einträgen mit beiden). Die App lädt bei solchen Einträgen nur die Einzeldatei
  und zeigt die richtige Größe an; ein früherer Download der Teile gilt weiter als
  installiert und wird nicht erneut geladen. Übrig gebliebene Dateien entfernt „Löschen“
  beim Modell.
- KI-Testfälle: Stehen die Zeilen einer Ausgabevorlage erst einzeln in den Teilaufgaben und
  dann zusammen als Block (z. B. „Aufgabe 2.2 Time“), entsteht wieder eine mehrzeilige
  Vorlage statt drei einzelner. Bisher endete so ein Blatt mit „Rot“, obwohl alle Lösungen
  dasselbe ausgaben.
- KI-Testfälle: Passt keine einzige Ausgabe zur erkannten Vorlage, obwohl alle Lösungen
  einig sind, wird die Vorlage verworfen (höchstens „Gelb“, mit Hinweis); sind sie sich
  nicht einig, nennt „Rot“ jetzt die Vorlage als Grund statt „nicht mehrheitlich einig“.
- KI-Testfälle: Ein Beispiel aus dem Blatt zählt nur noch, wenn seine Ausgabe nach der
  Eingabe und nahe bei ihr steht. Bisher reichte es, dass Eingabe und Ausgabe irgendwo im
  Text vorkamen (bei kurzen Eingaben wie „5“ fast immer).
- Kompatibilität mit sysinfo 0.40 (Dependabot-Update): Der Code wurde an die neue API
  angepasst; ohne diese Anpassung ließ sich `main` nicht bauen.

## [1.0.3] - 2026-11-07

### Hinzugefügt

- Neue Einsteiger-Anleitung (README) mit Installation, Bedienung und Fehlerbehebung,
  einer kurzen englischen Zusammenfassung sowie `CONTRIBUTING.md` für alle, die den
  Code-Prüfer weiterentwickeln.
- Abschnitt „Code signing policy“ in der README; die Release-Notizen verlinken die
  Policy und beschreiben kurz, was der Code-Prüfer tut.
- `SECURITY.md`: Sicherheitslücken vertraulich über GitHub melden.
- `THIRD_PARTY_NOTICES.txt` nennt zusätzlich die NSIS-Plugins und die Basis-Images der
  Runner.

### Geändert

- Die Code signing policy (`docs/CODE_SIGNING_POLICY.md`) ist an die Anforderungen der
  SignPath Foundation angepasst (Rollen, Datenschutz, Status).
- Dokumentation zur Veröffentlichung aktualisiert.

### Entfernt

- Die vorbereitete Signierung von Fremdbinaries (llama.cpp-Laufzeit, NSIS-Plugins) über
  SignPath, samt Artefaktkonfiguration und Workflow-Variable. Signiert werden künftig nur
  selbst gebaute Windows-Dateien. Für Anwender ändert sich nichts.

## [1.0.2] - 2026-11-06

### Geändert

- Update-Adresse und Links auf das umbenannte Repository CodeChecker umgestellt.

## [1.0.1] - 2026-11-04

### Hinzugefügt

- **Ausgabevorlagen mit Platzhaltern** (z. B. `Summe: {n}`) werden im erwarteten Ergebnis
  erkannt und nur als Formatprüfung genutzt, nicht als feste Soll-Ausgabe.
- **Variationstest:** erkennt Code, der nur für die gegebenen Werte zufällig stimmt
  (etwa fest eingetragene Ergebnisse), indem die Eingaben variiert werden.
- **Gezielter Abbruch** des Variationstests.

### Behoben

- Fehler im KI-Gate behoben.

### Geändert

- README überarbeitet.

## [1.0.0] - 2026-11-03

Erste stabile Version.

### Hinzugefügt

- **Lokale Prüfung** von Programmieraufgaben gegen eigene Testfälle (stdin → stdout),
  ohne zentralen Server: Ausführung in Docker oder Podman, je Prüfung ein frischer,
  abgeschotteter Container (kein Netzwerk, read-only Dateisystem, nicht-root, ohne
  Capabilities, Speicher-, CPU-, Prozess- und Zeitlimits; übrig gebliebene Container
  werden automatisch entfernt).
- **Sprachen:** Python 3.12 und Java 21; die Runner-Images sind im Installer enthalten
  und werden beim ersten Start geladen („Images aktualisieren“ lädt sie neu).
- **Ergebnisse** je Testfall (Bestanden, Falsche Ausgabe, Zeitüberschreitung,
  Laufzeitfehler) mit Zeilen-Diff, stderr und Kompilierfehlern.
- **Vergleichsmodi:** Zeilen (exakt), Wörter (Leerraum egal) und Zahlen mit Toleranz.
  Leerzeichen und Zeilenumbruch am Zeilenende werden sichtbar gemacht (`·`, `⏎`), mit
  Hinweis, wenn sich Ausgaben nur dort unterscheiden. Option „Zeilenumbruch am Ende
  verbieten“.
- **Aufgabenblatt hochladen:** Word (DOCX), PDF und Bilder; Scans und Bilder per
  systemeigener Texterkennung (Windows OCR, Apple Vision) mit Bildvorbereitung
  (Graustufen, Invertieren dunkler Hintergründe, Kontrast, Zuschnitt, Hochskalieren) und
  Rekonstruktion der Einrückung. Erkennungsfehler lassen sich mit der lokalen KI
  korrigieren: Vorschläge (alt → neu) einzeln oder alle übernehmen.
- **Testfälle mit KI:** lokales Sprachmodell (Qwen2.5-Coder über llama.cpp, ohne
  Cloud-Dienst). Erwartete Ausgaben entstehen durch Ausführen mehrerer geprüfter
  Lösungen und Mehrheitsentscheid, mit Konfidenz (grün/gelb/rot). Modell-Download in der
  App mit Prüfsummenkontrolle oder Import einer `.gguf`-Datei.
- **Windows-Installer** auf Deutsch mit Auswahl der Container-Engine (Docker Desktop oder
  Podman) und optionaler Installation über winget; die App startet die gewählte Engine
  bei Bedarf selbst.
- **Einstellungen** (Darstellung, Container-Engine, KI-Modell, Updates) und helles/dunkles
  Erscheinungsbild.
- **Updates:** Die App sucht nach neuen veröffentlichten Versionen, prüft deren Signatur
  und installiert sie auf Wunsch.
- **Release-Ablauf über QAS:** Jede Version wird als QAS-Pre-Release gebaut und abgenommen;
  das Release entsteht aus genau diesem Build und wird nach dem Merge nach `main`
  veröffentlicht.

### Behoben

- Integrationstest für den Rückgriff auf das lokale `:dev`-Image hängt nicht mehr davon
  ab, welche Images in der Registry (GHCR) veröffentlicht sind.
- Die Release-Notizen beginnen jetzt mit „Code-Prüfer <Version>“, ohne Hinweis auf den
  Vorab-Status des Releases.

### Bekannte Einschränkungen

- Windows-Installer und macOS-DMGs sind noch nicht signiert (SignPath bzw. Apple-Signatur
  und Notarisierung sind noch nicht eingerichtet); SmartScreen und Gatekeeper warnen beim
  ersten Start.

[Unveröffentlicht]: https://github.com/BernhardGoetz/CodeChecker/compare/v1.2.2...HEAD
[1.2.2]: https://github.com/BernhardGoetz/CodeChecker/compare/v1.2.1...v1.2.2
[1.2.1]: https://github.com/BernhardGoetz/CodeChecker/compare/v1.2.0...v1.2.1
[1.2.0]: https://github.com/BernhardGoetz/CodeChecker/compare/v1.1.2...v1.2.0
[1.1.2]: https://github.com/BernhardGoetz/CodeChecker/compare/v1.1.1...v1.1.2
[1.1.1]: https://github.com/BernhardGoetz/CodeChecker/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/BernhardGoetz/CodeChecker/compare/v1.0.3...v1.1.0
[1.0.3]: https://github.com/BernhardGoetz/CodeChecker/compare/v1.0.2...v1.0.3
[1.0.2]: https://github.com/BernhardGoetz/CodeChecker/compare/v1.0.1...v1.0.2
[1.0.1]: https://github.com/BernhardGoetz/CodeChecker/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/BernhardGoetz/CodeChecker/releases/tag/v1.0.0
