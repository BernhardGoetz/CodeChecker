# Code-Prüfer

**Programmieraufgaben automatisch und sicher auf dem eigenen Computer prüfen.**

Dieses Programm ist für Schülerinnen, Schüler und Studierende gedacht (und für Lehrkräfte). Du schreibst ein kleines Programm in **Python** oder **Java**, der Code-Prüfer testet es – und sagt dir, ob es richtig arbeitet.

> Du willst das Programm nur **benutzen**? Dann bist du hier richtig.
> Du willst es **weiterentwickeln**? Dann lies [`CONTRIBUTING.md`](CONTRIBUTING.md).
>
> **Website mit Download und Anleitung:** <https://bernhardgoetz.github.io/CodeChecker/>

---

## About (English summary)

Code-Prüfer is a free desktop application for Windows and macOS that checks programming exercises (Python and Java) locally against test cases: each program runs in an isolated Podman container without network access, and no code ever leaves the computer. Optional AI features use a local model (llama.cpp) to suggest test cases. The project is open source under the [MIT License](LICENSE); see the [Code signing policy](#code-signing-policy) ([`docs/CODE_SIGNING_POLICY.md`](docs/CODE_SIGNING_POLICY.md)) for what is signed and the team roles, and the [Privacy policy](docs/Privacy%20Policy.md) ([`docs/Privacy Policy.md`](docs/Privacy%20Policy.md)) for the network connections and data handling.

---

## Inhalt

1. [Was ist der Code-Prüfer?](#1-was-ist-der-code-prüfer)
2. [Was du brauchst (Systemvoraussetzungen)](#2-was-du-brauchst-systemvoraussetzungen)
3. [Installation Schritt für Schritt](#3-installation-schritt-für-schritt)
4. [Erster Start](#4-erster-start)
5. [So funktioniert das Programm](#5-so-funktioniert-das-programm)
6. [Bedienung Schritt für Schritt](#6-bedienung-schritt-für-schritt)
7. [Häufige Probleme und Lösungen](#7-häufige-probleme-und-lösungen)
8. [Bekannte Einschränkungen und Pläne](#8-bekannte-einschränkungen-und-pläne)
9. [Datenschutz in Kürze](#9-datenschutz-in-kürze)
10. [Weiterentwickeln und Lizenz](#10-weiterentwickeln-und-lizenz)

Außerdem: [About (English summary)](#about-english-summary) · [Code signing policy](#code-signing-policy)

---

## 1. Was ist der Code-Prüfer?

Stell dir vor, du bekommst im Unterricht diese Aufgabe: *„Lies eine Zahl ein und gib das Doppelte aus.“* Du schreibst ein Programm. Aber stimmt es auch? Normalerweise muss jemand es von Hand ausprobieren.

Der Code-Prüfer macht das für dich:

- Du gibst deinen **Code** ein (oder lädst eine Datei hoch).
- Du legst **Testfälle** an. Ein Testfall besteht aus einer **Eingabe** („Das tippt jemand ein“) und der **erwarteten Ausgabe** („Das soll das Programm antworten“).
- Du drückst auf **„Prüfen“**. Der Code-Prüfer startet dein Programm mit jeder Eingabe und vergleicht die Antwort mit dem, was erwartet wird.
- Du siehst pro Testfall: **bestanden** oder nicht – und bei Fehlern genau, was anders war.

Das Programm läuft **komplett auf deinem Computer**. Es gibt keinen Server im Internet, an den dein Code geschickt wird.

Außerdem gibt es optionale **KI-Funktionen** (KI = „künstliche Intelligenz“). Die KI läuft ebenfalls nur auf deinem Computer. Sie kann zum Beispiel:

- aus einem Aufgabenblatt **Testfälle vorschlagen**,
- Fehler korrigieren, wenn ein **eingescanntes Aufgabenblatt** nicht sauber gelesen wurde.

Die KI ist nur eine Hilfe. Ob dein Code richtig ist, entscheidet immer das **tatsächliche Ausführen** deines Programms – nie die KI.

---

## 2. Was du brauchst (Systemvoraussetzungen)

| Was | Details |
|---|---|
| **Betriebssystem** | **Windows**: ein aktuelles Windows 10 oder 11 (64 Bit). Der Code-Prüfer nutzt zum Lesen von Bildern und PDF-Dateien Funktionen, die Windows selbst mitbringt (`Windows.Media.Ocr` für die Texterkennung und `Windows.Data.Pdf` für PDF-Seiten). Dein Windows muss diese Funktionen haben; eine bestimmte Build-Nummer ist im Programm nicht festgelegt. **macOS**: ebenfalls aktuell. Dort nutzt das Programm die Apple-Funktionen *Vision* (Texterkennung) und *PDFKit* (PDF-Seiten). Es gibt Installationsdateien für Apple Silicon und Intel-Macs. |
| **Prozessor** | Muss **Virtualisierung** unterstützen (nur Windows, siehe Abschnitt 3). Fast alle Prozessoren der letzten Jahre können das. |
| **Container-Programm** | **Podman** (Open Source). Unter Windows bringt der Installer des Code-Prüfers Podman mit (Version 6.2.1) und installiert es auf Wunsch für dich – ohne Administratorrechte. Diese Podman-Version braucht **Windows 11** und ein aktuelles WSL (2.5.1 oder neuer, `wsl --update`); unter Windows 10 musst du Podman selbst von <https://podman.io/> installieren (Podman 5.x). Docker Desktop wird ab Version 1.2.0 nicht mehr unterstützt. |
| **Arbeitsspeicher (RAM)** | Mindestens **8 GB**, bzw. so viel, dass dein Betriebssystem auch mit Podman im Hintergrund noch flüssig läuft. Für die **KI-Funktionen** brauchst du mindestens **12 GB** (z. B. 16 GB), siehe unten. Mit weniger zeigt die App, dass die KI auf diesem Rechner nicht verfügbar ist; das Prüfen ohne KI funktioniert weiter. |
| **Speicherplatz** | Etwa **10 GB** frei (Code-Prüfer mit den Java-/Python-Umgebungen, Podman mit seiner Podman-Maschine und das KI-Modell mit ca. 4,4 GB). |
| **Internet** | Nur zum Installieren, zum Herunterladen des KI-Modells und für Updates. Zum Prüfen von Code brauchst du **kein** Internet. |

**Welches KI-Modell braucht die App?**

| Dein Arbeitsspeicher | KI-Modell | Dateigröße | Dauer pro Aufgabe (Schätzung der Entwickler, nicht auf Schul-PCs gemessen) |
|---|---|---|---|
| unter 12 GB | keins: Die KI-Funktion ist auf diesem Rechner nicht verfügbar. Code prüfen und eigene Testfälle gehen ohne KI. | – | – |
| ab 12 GB | Qwen2.5-Coder 7B | ca. 4,4 GB | ca. 4–10 Minuten |

Das frühere kleine Modell (Qwen2.5-Coder 1.5B) wird seit Version 1.1.1 nicht mehr unterstützt: Es lieferte zu oft falsche Testfälle. Hast du es schon heruntergeladen, zeigt die App unter „KI-Modell“ einen Hinweis und bietet an, es zu löschen.

Hat dein Prozessor kein sogenanntes *AVX2* (eine Rechenfunktion), warnt dich die App: Die KI ist dann sehr langsam. Die KI ist freiwillig – ohne sie funktioniert das Prüfen trotzdem.

---

## 3. Installation Schritt für Schritt

Zuerst ein paar Begriffe, damit du weißt, wozu das alles nötig ist:

- **Container:** Eine Art „Mini-Computer im Computer“. Er ist von deinem echten Windows (bzw. macOS) streng abgetrennt. Der Code-Prüfer startet dein Programm *darin*. Dein Programm kann so nichts auf deinem Rechner kaputt machen und hat kein Internet.
- **Container-Engine:** Das Programm, das solche Container verwaltet und startet. Der Code-Prüfer nutzt **Podman** (Open Source, Apache-2.0). Docker Desktop wird ab Version 1.2.0 nicht mehr unterstützt.
- **Virtualisierung:** Eine Fähigkeit deines Prozessors, „virtuelle“ Computer zu betreiben. Podman braucht sie. Sie kann im Windows oder im **BIOS/UEFI** (dem Grundprogramm deines Computers, das vor Windows startet) ausgeschaltet sein.
- **WSL 2:** „Windows-Subsystem für Linux, Version 2“. Eine Windows-Funktion, auf der Podman unter Windows aufbaut.
- **Admin-Rechte:** Für einige Schritte brauchst du Administratorrechte. Auf einem Schulrechner darfst du das vielleicht nicht – frag dann deine IT-Betreuung.

**Gute Nachricht:** Du musst Podman **nicht vorher selbst installieren**. Der Windows-Installer des Code-Prüfers bringt die offizielle Podman-Version mit und installiert sie auf Wunsch für dich (siehe Schritt 1).

### Windows

#### Schritt 1: Den Code-Prüfer installieren (mit Container-Engine)

1. Öffne die Download-Seite (die sogenannte **Releases-Seite** auf GitHub): <https://github.com/BernhardGoetz/CodeChecker/releases>
2. Nimm das **neueste Release** (ganz oben, **nicht** eines, das „QAS“ im Namen trägt – das sind Testversionen).
3. Lade unter **„Assets“** die Windows-Datei herunter. Sie heißt so: `Code-Pruefer_<Version>_x64-setup.exe` (statt `<Version>` steht eine Zahl wie `1.0.1`).
4. Starte die heruntergeladene Datei.
5. **Windows-Warnung „Der Computer wurde durch Windows geschützt“ (SmartScreen):** Der Windows-Installer ist **zurzeit noch nicht signiert** (siehe [Code signing policy](#code-signing-policy)). Deshalb zeigt Windows diese Meldung, weil es die Installationsdatei noch nicht kennt. Ausführlich erklärt (auch: was bei „Smart App Control“ passiert und wie du die Echtheit der Datei prüfst): [`docs/WARNUNG_BEIM_INSTALLIEREN.md`](docs/WARNUNG_BEIM_INSTALLIEREN.md).
   - Klicke auf **„Weitere Informationen“**.
   - Dann erscheint der Knopf **„Trotzdem ausführen“**. Klicke darauf.
   - Mach das bitte **nur**, wenn du die Datei selbst von der oben genannten GitHub-Seite geladen hast.
6. Der Installer ist auf Deutsch. **Ist Podman noch nicht installiert**, siehst du eine Seite **„Podman“** mit dem Häkchen **„Podman jetzt installieren (empfohlen)“**. Lass es gesetzt:
   - Der Installer installiert die mitgelieferte, offizielle Podman-Version (Open Source, Apache-2.0) **für deinen Windows-Benutzer**. Dafür sind **keine Administratorrechte** nötig, Windows fragt also nicht nach.
   - Die Installation kann einige Minuten dauern. Verlangt Windows danach einen **Neustart**, starte den Computer neu.
   - **Ist ein älteres Podman (vor 6.2) installiert**, zeigt die Seite stattdessen **„Podman X ist veraltet – auf 6.2.1 aktualisieren“** (angehakt). Podman wird dort aktualisiert, wo es installiert ist; ist es für alle Benutzer installiert (z. B. früher mit winget), fragt Windows einmal nach Administratorrechten. Ein älteres Podman-Setup wird dabei vorher deinstalliert (Container, Images und Maschinen bleiben erhalten). Dasselbe bietet die App beim Start mit dem Knopf **„Podman auf 6.2.1 aktualisieren“** an.
   - Schlägt die Installation fehl, wird der Code-Prüfer trotzdem installiert. Du kannst Podman später in der App über **„Podman installieren“** nachholen oder von <https://podman.io/> selbst installieren.
   - Ohne Häkchen wird nichts installiert.
   - Läuft der Installer „still“ oder „passiv“ (z. B. bei einem Update aus der App), wird nichts gefragt und nichts installiert.
   - **Docker Desktop** wird nicht mehr gebraucht. Ist es installiert, bleibt es unverändert; du kannst es selbst deinstallieren, wenn du es sonst nicht nutzt.
7. Podman braucht unter Windows **WSL 2** (siehe Begriffe oben). Fehlt WSL 2, zeigt der Code-Prüfer beim ersten Start einen Hinweis (siehe Schritt 2).

Der Code-Prüfer wird für deinen Windows-Benutzer installiert.

#### Schritt 2: Was beim ersten Start passiert

Starte den **Code-Prüfer**. Er sucht Podman und **startet es selbst**, wenn es nicht läuft; dabei wartet er bis zu zwei Minuten.

- Gibt es noch keine „Podman-Maschine“ (eine kleine virtuelle Linux-Umgebung, in der Podman arbeitet), richtet der Code-Prüfer sie **einmalig selbst ein** (`podman machine init`) und startet sie dann (`podman machine start`). Dabei wird ein Image heruntergeladen – das braucht **Internet** und kann **einige Minuten** dauern (einige hundert MB).
- Vorher prüft der Code-Prüfer, ob **WSL 2** bereit ist. Fehlt es, richtet er nichts ein und zeigt stattdessen den Hinweis: In einer **PowerShell als Administrator** `wsl --install` ausführen, danach **neu starten** (siehe Fix 3 unten).
- Ist Podman nicht installiert, zeigt die App oben **„Podman ist nicht installiert“** und den Knopf **„Podman installieren“**. Er installiert die mitgelieferte Podman-Version für deinen Benutzer (ohne Administratorrechte, einige Minuten).
- Hast du bisher **Docker Desktop** mit dem Code-Prüfer genutzt, erscheint einmalig der Hinweis **„Ab 1.2.0 nutzt der Code-Prüfer Podman.“** – mit dem Knopf „Podman installieren“, falls Podman fehlt, und „Verstanden“. Die Prüf-Umgebungen werden danach in Podman neu geladen (ohne Internet). Docker Desktop wird nicht verändert.
- Zurück im Code-Prüfer: oben muss **„Podman … läuft“** stehen (sonst „Erneut prüfen“ klicken).

**Test, ob Podman klappt** (optional, braucht einmalig Internet): Öffne PowerShell und tippe

```powershell
podman run --rm quay.io/podman/hello
```

Es erscheint unter anderem **„Hello Podman World“**.

**Wenn Podman nicht startet – Fehlersuche in dieser Reihenfolge:**

Typisch beim ersten Start: Die Einrichtung der Podman-Maschine scheitert mit einer Meldung zu **WSL** oder zur **Virtualisierung** (sinngemäß: Virtualisierung ist nicht aktiv).

**Fix 1 – Windows-Hypervisor einschalten (zuerst versuchen):**

1. Klicke auf Start, tippe **cmd**, mache einen Rechtsklick auf „Eingabeaufforderung“ und wähle **„Als Administrator ausführen“**.
2. Tippe diesen Befehl und drücke Enter:

   ```bat
   bcdedit /set hypervisorlaunchtype auto
   ```
3. **Starte den Computer neu**, danach den Code-Prüfer erneut starten.


**Fix 2 – Virtualisierung im BIOS/UEFI einschalten (Rückfallebene):** Der Befehl aus Fix 1 schaltet nur den Hypervisor **in Windows** ein. Ist die **Hardware-Virtualisierung im BIOS/UEFI ausgeschaltet**, hilft der Befehl allein **nicht**. Dann musst du sie dort aktivieren:

*Erst prüfen, ob sie schon an ist:*

1. Drücke `Strg` + `Umschalt` + `Esc` (Task-Manager; ggf. unten links „Mehr Details“).
2. Klicke links auf **„Leistung“** und dann auf **„CPU“**.
3. Rechts unten steht **„Virtualisierung:“**. Steht dort **„Aktiviert“**, ist die Hardware-Virtualisierung in Ordnung (dann liegt es eher an Fix 1 oder an WSL, siehe Fix 3). Steht dort **„Deaktiviert“**, mache weiter:

*Im BIOS/UEFI einschalten:*

1. Speichere alles; der Computer wird gleich neu gestartet.
2. Starte **ins BIOS/UEFI**:
   - **Weg 1 (über Windows):** *Einstellungen* → **System** → **Wiederherstellung** → bei „Erweiterter Start“ **„Jetzt neu starten“** → **Problembehandlung** → **Erweiterte Optionen** → **UEFI-Firmwareeinstellungen** → **Neu starten**.
   - **Weg 2 (Taste beim Start):** Neu starten und beim Hersteller-Logo mehrfach eine Taste drücken, typisch `Entf`, `F2`, `F10`, `F12` oder `Esc` (steht meist kurz auf dem Startbildschirm).
3. Suche die Virtualisierungs-Option (oft unter *Advanced*, *CPU Configuration* oder *Security*):
   - **Intel:** „Intel Virtualization Technology“ / „Intel VT-x“ / „VT-x“
   - **AMD:** „SVM Mode“ / „SVM“ / „AMD-V“
4. Stelle sie auf **Enabled**, **speichern und beenden** (meist `F10`), der Computer startet neu.
5. Prüfe im Task-Manager noch einmal: Jetzt muss **„Aktiviert“** stehen.

Tipp: Jedes BIOS sieht anders aus. Suche im Internet nach *„Virtualisierung aktivieren“* plus der Modellbezeichnung deines Computers.

**Fix 3 – WSL 2 einrichten oder aktualisieren:**

1. PowerShell **als Administrator** öffnen (Rechtsklick auf „Windows PowerShell“ → „Als Administrator ausführen“).
2. Ausführen:

   ```powershell
   wsl --install
   ```

   Danach **neu starten**, wenn Windows es verlangt. Falls ein Linux-Fenster (meist „Ubuntu“) nach Benutzername und Passwort fragt: eintragen und merken.
3. Zur Sicherheit aktualisieren:

   ```powershell
   wsl --update
   ```

`wsl --install` schaltet auch die nötigen Windows-Funktionen ein, vor allem **„Virtual Machine Platform“** und das „Windows-Subsystem für Linux“. Von Hand geht das so: Start → `optionalfeatures` eintippen → diese beiden Häkchen setzen → neu starten.

**Typische Fehlermeldungen** (der genaue Wortlaut kann je nach Podman- und Windows-Version abweichen):

| Meldung | Lösung |
|---|---|
| Meldung zur **Virtualisierung** (z. B. „Virtualization support not detected“, „Please enable the Virtual Machine Platform Windows feature and ensure virtualization is enabled in the BIOS“) | Fix 1, danach Fix 2 (BIOS/UEFI). |
| Hinweis des Code-Prüfers **„WSL2 ist nicht eingerichtet …“** bzw. **„Podman benötigt unter Windows WSL2 …“**, „WSL needs updating“ oder „The Windows Subsystem for Linux is not installed“ | Fix 3: `wsl --install` und `wsl --update`, neu starten. |
| Der Start der Podman-Maschine dauert sehr lange oder bricht ab | Geduld (beim ersten Mal mehrere Minuten). Sonst: Code-Prüfer beenden, Computer neu starten, `wsl --update` ausführen, Code-Prüfer erneut starten. |
| „Podman konnte nicht installiert werden (msiexec-Code …)“ | Code 1618: Eine andere Installation läuft gerade – warten und erneut „Podman installieren“ klicken. Andere Codes: das genannte Protokoll ansehen oder Podman von <https://podman.io/> selbst installieren. |
| **„Podman kann für die Prüf-Container keine Speicher-, Prozess- und CPU-Grenzen setzen …“** (früher z. B. „HTTP 500: crun: open `memory.max` for writing“) | In der Podman-Maschine fehlen die cgroup-Controller (typisch bei einer Maschine, die mit Podman 6.1 oder älter angelegt wurde). Einstellungen → Container-Engine → **„Podman-Umgebung reparieren“** und bestätigen: Die Podman-Maschine wird gelöscht und neu angelegt (Container und Images darin gehen verloren; die Prüf-Umgebungen lädt der Code-Prüfer danach neu, ohne Internet). Ohne diese Grenzen startet der Code-Prüfer bewusst keine Programme. |
| Podman lässt sich gar nicht installieren | Schulrechner sind oft gesperrt. Frag deine IT-Betreuung, ob Podman erlaubt ist. |

### macOS

Es gibt Installationsdateien für **Apple Silicon** (`…_aarch64.dmg`) und **Intel-Macs** (`…_x64.dmg`) auf der [Releases-Seite](https://github.com/BernhardGoetz/CodeChecker/releases). Einen BIOS-Schritt gibt es auf dem Mac nicht.

1. **Podman installieren:** Auf dem Mac installiert **der Code-Prüfer Podman nicht selbst**. Installiere vorher Podman mit dem offiziellen Installer (`.pkg`) von <https://podman.io/>. Docker Desktop wird ab Version 1.2.0 nicht mehr unterstützt.
2. **Code-Prüfer installieren:** DMG öffnen und „Code-Prüfer“ in den Ordner „Programme“ ziehen.
3. **Erster Start:** Die Mac-Version ist noch **nicht signiert**; macOS blockiert den ersten Start. Meldung schließen, dann **Systemeinstellungen** → **„Datenschutz und Sicherheit“** öffnen, nach unten scrollen und bei „Code-Prüfer“ auf **„Dennoch öffnen“** klicken, danach bestätigen (so beschreibt es [Apple](https://support.apple.com/de-de/102445)). Der früher übliche Weg per Rechtsklick → „Öffnen“ funktioniert nur noch bis macOS 14; seit macOS 15 gilt der Weg über die Systemeinstellungen. Für Fortgeschrittene geht es auch im Terminal: `xattr -dr com.apple.quarantine "/Applications/Code-Prüfer.app"`. Schritt für Schritt erklärt: [`docs/WARNUNG_BEIM_INSTALLIEREN.md`](docs/WARNUNG_BEIM_INSTALLIEREN.md#4-macos-schritt-für-schritt).
4. **Podman:** Der Code-Prüfer startet Podman beim Start selbst. Die „Podman-Maschine“ wird beim ersten Start einmalig eingerichtet (`podman machine init`, Internet nötig, einige Minuten); den `podman`-Befehl findet die App auch unter `/opt/podman/bin`, `/opt/homebrew/bin` und `/usr/local/bin`.


### Linux

Für Linux gibt es keine fertigen Installer. Es gibt auch keine Texterkennung und keinen automatischen Start der Engine; Entwicklerinnen und Entwickler finden Hinweise in [`CONTRIBUTING.md`](CONTRIBUTING.md).

---

## 4. Erster Start

Starte den **Code-Prüfer** über das Startmenü. Oben im Fenster siehst du ein kleines Statuslämpchen mit Text zur **Container-Engine** (Podman).

### Die Engine wird erkannt

Der Code-Prüfer sucht beim Start selbst nach Podman (Einzelheiten zum allerersten Start stehen in Abschnitt 3, Schritt 2):

- **„Podman … läuft“** (grünes Lämpchen): Alles gut.
- **„Podman ist nicht gestartet“** (gelb): Der Code-Prüfer versucht, Podman **von selbst zu starten** und wartet bis zu zwei Minuten. Du kannst auch oben auf **„Podman starten“** klicken und dann **„Erneut prüfen“** drücken.
- **„Podman ist nicht installiert“** (rot): Unter der Kopfzeile erscheint ein Hinweis. Unter Windows installiert der Knopf **„Podman installieren“** die mitgelieferte Podman-Version für deinen Benutzer (ohne Administratorrechte); auf dem Mac führt ein Link zu <https://podman.io/>. Siehe [Abschnitt 3](#3-installation-schritt-für-schritt).

### Die Prüf-Umgebungen für Python und Java

Der Code-Prüfer bringt „Bauanleitungen“ für die Container (sogenannte **Images**) für Python und Java gleich im Installationspaket mit. Beim ersten Start mit laufendem Podman lädt er sie automatisch in Podman. Dafür brauchst du **kein Internet**. Der Fortschritt steht neben dem Knopf „Prüfen“. Solange das läuft, ist „Prüfen“ kurz gesperrt.

Damit nach Updates kein Speicherplatz verloren geht, **löscht der Code-Prüfer alte Prüf-Umgebungen automatisch** (in Podman): Er behält die Images der aktuellen und der vorherigen Version und entfernt ältere Versionen im Hintergrund, nachdem die aktuellen Images bereitstehen. Images neuerer Versionen, selbst gebaute Images und Images anderer Programme rührt er nicht an; ein Image, das gerade von einem Container benutzt wird, bleibt ebenfalls stehen.

### KI-Modell einrichten (freiwillig)

Das brauchst du nur, wenn du die KI-Funktionen nutzen willst (Testfälle erzeugen lassen, Texterkennungsfehler korrigieren lassen). Zum Prüfen von Code ist die KI **nicht** nötig.

1. Klicke oben rechts auf das **Zahnrad** (Einstellungen) und dann bei „KI-Modell“ auf **„KI-Modell verwalten …“**. (Alternativ: im Tab „Testfälle“ auf **„KI-Modell einrichten …“** klicken.)
2. Du siehst eine Liste mit zwei Modellen. Das für deinen Rechner passende trägt das Kennzeichen **„empfohlen“**. Oben steht, wie viel Arbeitsspeicher dein Rechner hat.
3. Klicke beim empfohlenen Modell auf **„Herunterladen“**. Ein Fortschrittsbalken zeigt den Download. Der Download wird auf Korrektheit geprüft (Prüfsumme). Bricht er ab, kannst du ihn mit **„Download fortsetzen“** weiterführen.
4. Wenn das Modell fertig ist, klicke auf **„Auswählen“**. Es erscheint das Kennzeichen **„ausgewählt“**.

Ab jetzt läuft die KI ohne Internet. Der Download kommt von `huggingface.co` (eine bekannte Plattform für KI-Modelle).

**Kein Internet am Lernrechner?** Dann lade die Modelldatei (`.gguf`) auf einem anderen Rechner herunter, kopiere sie per USB-Stick und nutze in der Modellverwaltung **„Weitere Optionen (ohne Internet)“ → „Datei importieren …“**. Die App sagt dir dort genau, welche Datei sie erwartet und wo du sie findest.

---

## 5. So funktioniert das Programm

### Der Weg vom Code zum Ergebnis

```mermaid
flowchart TD
    A["Du schreibst Code<br/>(Python oder Java)"] --> B["Du legst Testfälle an:<br/>Eingabe + erwartete Ausgabe"]
    B --> C["Du klickst auf 'Prüfen'"]
    C --> D["Der Code-Prüfer startet<br/>einen frischen Container in Podman"]
    D --> E["Code wird in den Container kopiert<br/>und ggf. übersetzt (Java) bzw. auf Syntax geprüft (Python)"]
    E --> F["Für jeden Testfall:<br/>Programm starten, Eingabe senden,<br/>Ausgabe auffangen"]
    F --> G["Ausgabe mit der Erwartung vergleichen<br/>(nach dem gewählten Vergleichsmodus)"]
    G --> H["Container wird gelöscht"]
    H --> I["Ergebnis: bestanden / falsche Ausgabe /<br/>Zeitüberschreitung / Laufzeitfehler"]
    I -.optional.-> J["Variationstest:<br/>Läuft der Code auch mit anderen Werten richtig?"]
```

### Die einzelnen Bausteine

**Code, Eingabe und Ausgabe.** Die Programme lesen ihre Eingaben von der **Standardeingabe** („stdin“, bei Python z. B. `input()`) und schreiben ihre Ergebnisse auf die **Standardausgabe** („stdout“, bei Python z. B. `print()`). Genau das testet der Code-Prüfer: Eingabe rein, Ausgabe raus, vergleichen.

**Podman-Container als Sicherheitsraum.** Jede Prüfung bekommt einen **frischen Container**, der danach immer gelöscht wird. Darin gilt:
- **kein Netzwerk** und das Dateisystem kann nicht verändert werden (nur ein kleiner Arbeitsbereich im Arbeitsspeicher),
- nur 512 MB Arbeitsspeicher, 1 Prozessorkern und höchstens 64 Prozesse,
- **Zeitlimit pro Test:** Python 5 Sekunden, Java 8 Sekunden (Kompilieren: 30 Sekunden). Eine Endlosschleife wird also abgebrochen.
- Höchstens **3 Prüf-Container** laufen gleichzeitig; weitere warten kurz (mit Hinweis). Vor der ersten Prüfung testet der Code-Prüfer einmal, ob Podman diese Grenzen wirklich setzen kann – ohne sie startet er keine Programme.
- Der Code läuft ohne besondere Rechte (kein Administrator).

So kann auch fremder oder fehlerhafter Code deinen Rechner nicht beschädigen.

**Python und Java.** Für jede Programmiersprache gibt es ein eigenes Container-Paket (Image). Bei Java ist der **Klassenname frei wählbar** (z. B. `Time`, wenn das Aufgabenblatt das verlangt): Gestartet wird die Klasse mit `public static void main(String[] args)`, und die Datei wird intern nach der öffentlichen (`public`) Klasse benannt (z. B. `Time.java`). Eine `package`-Zeile ist erlaubt.

**Mehrere Dateien.** Eine Abgabe darf aus mehreren Dateien bestehen: bei Java mehrere Klassen, auch in Packages (Ordner wie `bank/Konto.java` mit `import`), bei Python Module und Packages neben einer Startdatei. Über **„Öffnen“** lädst du **Dateien**, einen **Ordner** oder eine **ZIP-Datei** (oder ziehst sie ins Fenster); jede Datei steht im Editor in einem eigenen Tab, mit **„+ Datei“** legst du weitere an. Kommen mehrere Klassen mit `main`-Methode bzw. mehrere Python-Startdateien in Frage, wählst du oben die **Startklasse** bzw. **Startdatei**. Übernommen werden nur `.java`- und `.py`-Dateien, höchstens 50 Dateien und 1 MB Quelltext; eine ZIP-Datei darf höchstens 10 MB groß sein. Der Variationstest ist bei mehreren Dateien noch nicht möglich.

**Testfälle.** Du kannst bis zu **50 Testfälle** pro Prüfung anlegen, von Hand oder mit der KI. Ein Testfall besteht aus Name, Eingabe und erwarteter Ausgabe. Statt einer Eingabe kann ein Testfall ein **Testprogramm** haben: ein kleines Programm, das die Klassen und Methoden deiner Abgabe direkt aufruft (z. B. `new BankAccount("Max")` und `deposit(100)`). So lassen sich auch Abgaben ohne `main`-Methode prüfen.

**Vergleichsmodi.** Wie streng soll die Ausgabe mit der Erwartung verglichen werden? Du wählst über den Testfällen bei **„Vergleich:“**:

| Modus | Bedeutung |
|---|---|
| **Zeilen (exakt)** (Standard) | Zeile für Zeile gleich. Leerzeichen am Zeilenende und leere Zeilen ganz am Ende werden ignoriert (abschaltbar). |
| **Wörter (Leerraum egal)** | Nur die Wörter zählen. Leerzeichen, Tabs und Zeilenumbrüche sind egal. Groß-/Kleinschreibung zählt. |
| **Zahlen mit Toleranz** | Wie „Wörter“, aber Zahlen dürfen leicht abweichen (z. B. `0.3333334` statt `0.3333333`). Die erlaubte Abweichung stellst du als „Toleranz“ ein (Voreinstellung `1e-6`, also 0,000001). Alles, was keine Zahl ist, muss exakt passen. |

Zusätzlich gibt es die Option **„Zeilenumbruch am Ende verbieten“**: Dann gilt eine Ausgabe, die mit einem Zeilenumbruch endet (z. B. durch `println` oder `print()`), als nicht bestanden – egal, was erwartet wird.

**Eingabeaufforderungen bei KI-Testfällen.** Viele Programme schreiben vor dem Einlesen eine Aufforderung wie „Zahl eingeben: “ (Python `input("Zahl eingeben: ")`, Java `System.out.print("Name: ")`). Bei **KI-Testfällen** (Markierung „KI“) zählt so ein Text nicht als Ausgabe: Passt die Ausgabe erst ohne ihn, gilt der Test als bestanden, und im Ergebnis steht „Eingabeaufforderungen wurden ignoriert (KI-Testfall)“ mit dem ignorierten Text. Ein falscher Wert besteht nie, Beschriftungen wie „Ergebnis:“ oder „Summe:“ gelten nie als Aufforderung, und ohne Eingabe wird nichts ignoriert. **Selbst geschriebene Testfälle werden immer streng geprüft.** Ein KI-Testfall bleibt auch nach dem Bearbeiten (auch der erwarteten Ausgabe) ein KI-Testfall; streng geprüft wird er erst, wenn du bei ihm das Häkchen „KI-Markierung entfernen“ setzt.

**Ergebnisse.** Pro Testfall siehst du einen Status:

| Status | Bedeutung |
|---|---|
| **Bestanden** | Die Ausgabe stimmt. |
| **Falsche Ausgabe** | Die Ausgabe weicht ab. Darunter siehst du einen Zeilenvergleich („erwartet“ gegen „tatsächlich“). |
| **Zeitüberschreitung** | Das Programm war zu langsam, z. B. eine Endlosschleife – oder es wartet auf eine Eingabe, die der Testfall nicht liefert. |
| **Laufzeitfehler** | Das Programm ist abgestürzt (z. B. eine Ausnahme/Exception). |
| **Fehler** | Die Prüfumgebung selbst ist ausgefallen. |
| **Testprogramm passt nicht zum Code** | Das Testprogramm ruft eine Klasse, Methode oder einen Konstruktor auf, die es in deinem Code nicht (oder mit anderen Parametern) gibt, z. B. „Methode deposit(int) fehlt in BankAccount“. |
| **Ausgabeformat weicht von Vorlage ab** | Siehe unten bei „Ausgabevorlagen“. |
| **Nur für die gegebenen Werte richtig** | Siehe unten bei „Variationstest“. |

Lässt sich dein Code gar nicht übersetzen, siehst du statt der Testfälle einen **Kompilierfehler** mit der Meldung des Compilers.

**Aufgabenblatt hochladen (Tab „Aufgabe“).** Du kannst die Aufgabenstellung einfügen oder über **„Aufgabe hochladen …“** eine Datei laden: **Word (.docx), PDF oder Bild (PNG, JPEG)**, höchstens 20 MB und 20 Seiten. Der Text wird auf deinem Computer gelesen. Bei Bildern und eingescannten PDF-Seiten benutzt die App die **Texterkennung (OCR)** von Windows bzw. macOS. Unter Windows muss dafür eine Sprache mit Texterkennung installiert sein (*Einstellungen → Zeit und Sprache → Sprache*). Erkannter Text kann Fehler enthalten (z. B. `0` statt `O` oder `1` statt `l`) – deshalb musst du ihn prüfen und das Häkchen **„Text geprüft und korrigiert“** setzen.

**KI: „Testfälle mit KI erzeugen“ (Tab „Testfälle“).** Die KI geht so vor – und die Reihenfolge ist wichtig:
1. Sie liest die Aufgabe und schreibt **mehrere eigene Lösungen** (je nach Modell 5 oder 3) und **Testeingaben**. Nennt das Blatt bei Java eine Klasse (z. B. „Klasse `Time`“ oder „Time.java“), verwendet die KI diesen Klassennamen, sonst `Main`.
2. Die Lösungen werden in der Sandbox (im Container) wirklich **ausgeführt**.
3. Die **erwartete Ausgabe** ist die, auf die sich die Mehrheit der Lösungen einigt. Die KI *schreibt* die erwarteten Ausgaben also nie selbst.
4. Du bekommst eine **Konfidenz** (Vertrauensstufe): **Grün** = hohe Sicherheit (die Beispiele des Aufgabenblatts bestanden, die Lösungen sind sich bei jedem Testfall einig), **Gelb** = nur ein Hinweis, bitte die erwarteten Ausgaben prüfen, **Rot** = keine verlässlichen Testfälle möglich (dann gibt es auch keine). Liest eine Aufgabe Eingaben und bleibt nur ein einziger Testfall übrig, ist die Konfidenz höchstens Gelb.

Verlangt eine Aufgabe nur eine Klasse oder Methoden und kein Hauptprogramm (z. B. „BankAccount“ mit `deposit` und `withdraw`), schreibt die KI **Testprogramme** statt Eingaben. Grün gibt es dort nur, wenn sich alle Lösungen übersetzen ließen und bei jedem Testprogramm dasselbe ausgeben. Bricht eine Lösung bei allen Beispielen mit einem Fehler ab, der nicht an der Eingabe liegt (z. B. ein vergessener `import`), repariert die KI sie einmal.

Die erzeugten Testfälle werden an deine vorhandenen angehängt und mit **„KI“** markiert. Du kannst sie bearbeiten. Die Musterlösung der KI ist zunächst verborgen; mit **„Musterlösung anzeigen“** blendest du sie ein und mit **„Musterlösung ausblenden“** wieder aus (bei jeder neuen Erzeugung ist sie wieder verborgen). Bei Aufgaben ohne Beispiele, mit mehreren richtigen Lösungen, mit Zufall, GUI oder Dateien ist das Ergebnis höchstens ein Hinweis. Liest eine Aufgabe keine Eingabe, erzeugt die KI keine Testeingaben (das spart Zeit); es gibt dann einen Testfall mit leerer Eingabe. Nennt das Blatt feste Werte (z. B. „Die Uhrzeit ist 15:17:51 … Speichern Sie Stunde, Minute und Sekunde in Variablen“) und verlangt nirgends eine Eingabe, erkennt der Code-Prüfer das auch ohne KI: Lösungen der KI, die trotzdem etwas einlesen, zählen dann als fehlgeschlagen und werden mit dem Hinweis repariert, die vorgegebenen Werte zu verwenden. Unter „Zeit je Schritt“ siehst du, wie lange die einzelnen Schritte gedauert haben.

**Uneinige Lösungen.** Sind sich die Lösungen bei einem Testfall nicht einig, übernimmt der Testfall die Ausgabe der Mehrheit; beim Testfall steht dann, was die **anderen Lösungen ausgegeben** haben (mit Anzahl, lange Ausgaben gekürzt). Prüfe in diesem Fall anhand der Aufgabe, welche Ausgabe stimmt – die Mehrheit kann sich irren. Bei **Testprogrammen** entscheidet keine Mehrheit: Sind sich die Lösungen dort nicht einig, wird das Testprogramm verworfen, und die Konfidenz ist höchstens Gelb. Die KI wartet immer alle Lösungen ab: Sie werden in einem Durchgang gemeinsam geschrieben und kommen zusammen an (deshalb zählt die Anzeige die Lösungen erst beim Prüfen hoch).

**Restdauer.** Während die KI arbeitet, zeigt die Anzeige eine Spanne wie „noch ca. 4–6 Min.“. Sie wird aus der gemessenen Geschwindigkeit deines Rechners berechnet, alle paar Sekunden aktualisiert und eher vorsichtig geschätzt. Beim ersten Lauf eines Modells nimmt die App einen langsamen Rechner an; danach merkt sie sich die gemessene Geschwindigkeit (Datei `ai-speed.json` im Konfigurationsordner).

**Passende Testeingaben.** Die KI bekommt für die Testeingaben das Ausgabeformat, die Beispiele des Blatts und die Grenzen der Eingabe (z. B. „1 ≤ n ≤ 1000“), sofern das Blatt welche nennt. Ein Beispiel aus dem Blatt zählt nur, wenn Eingabe und Ausgabe im Text nahe beieinanderstehen (die Ausgabe nach der Eingabe). Brechen **alle** Lösungen bei einer KI-Eingabe ab, passt die Eingabe wohl nicht zur Aufgabe: Sie wird nicht übernommen und nur als Hinweis genannt (die Konfidenz wird dadurch nicht schlechter). Haben mehr als drei KI-Testfälle dieselbe erwartete Ausgabe, werden nur die ersten drei übernommen.

**Ausgabevorlagen.** Manche Aufgabenblätter zeigen nur das *Format* der Ausgabe mit einem Platzhalter, z. B. „12345678 seconds have passed“. Erkennt die KI so eine Vorlage, wird sie beim Prüfen nur als **Formatprüfung** genutzt (nicht als feste Erwartung). Steht im Blatt ausdrücklich, dass ein Wert nur ein Platzhalter ist, oder stehen nach „Ausgabe:“ eindeutige Platzhalter wie `<n>` oder `___`, findet der Code-Prüfer die Vorlage auch selbst. Zeilen, die erst einzeln in den Teilaufgaben und dann zusammen als Block stehen, werden zu einer Vorlage zusammengeführt; mehrere Vorlagen dürfen in der Reihenfolge des Blatts nacheinander ausgegeben werden. Passt keine einzige Ausgabe der KI-Lösungen zur Vorlage, wird sie verworfen und die Konfidenz ist höchstens „Gelb“. Unter „Testfälle mit KI“ siehst du die erkannte Vorlage und kannst sie mit **„Vorlage nicht verwenden“** verwerfen. Das ist nützlich, wenn eigene Randfälle (z. B. „Ungültige Eingabe“) absichtlich etwas anderes ausgeben.

**Variationstest.** Ein Programm kann *zufällig* das richtige Ergebnis liefern, obwohl die Rechnung falsch ist. Beispiel: Mit einer falschen Formel kommt für genau die Zahlen der Aufgabe das richtige Ergebnis heraus, mit anderen Zahlen aber nicht. Der Variationstest ändert deshalb Werte und lässt deinen Code **und** die Musterlösung der KI laufen. Weicht dein Code ab, bekommen bisher bestandene Tests den Status „Nur für die gegebenen Werte richtig“. Der Variationstest läuft nur, wenn
- dein Code kompiliert und mindestens ein Test bestanden ist,
- vorher „Testfälle mit KI erzeugen“ für genau diesen Aufgabentext gelaufen ist (daher kommt die Musterlösung),
- ein KI-Modell eingerichtet ist.

Er ist ein starker Hinweis, aber kein Beweis (die Musterlösung ist ja selbst von der KI). Du kannst ihn mit dem Schalter neben „Prüfen“ ausschalten.

**OCR-Korrektur.** Wurde ein Aufgabenblatt per Texterkennung gelesen, gibt es unter dem Text die Schaltfläche **„Erkennungsfehler mit KI korrigieren“**. Die KI schlägt dann nur **kleine Zeichenkorrekturen** vor (z. B. `1`/`l`, `0`/`O`, fehlende Anführungszeichen oder Klammern). Jeder Vorschlag wird dir farbig gezeigt, und du entscheidest einzeln: **Übernehmen** oder **Verwerfen** – oder **„Alle übernehmen“**. Mit **„Ursprünglichen Text wiederherstellen“** gehst du zurück zum Rohtext. Es wird nichts automatisch geändert.

**Updates.** Die installierte Version sucht beim Start (danach höchstens einmal am Tag) auf GitHub nach einer neuen Version. Findet sie eine, erscheint **„Update verfügbar“** mit den Neuerungen. Mit **„Jetzt aktualisieren“** lädt die App das Update, prüft seine Signatur, installiert es und startet neu. Mit **„Später“** wirst du beim nächsten Mal wieder gefragt. **Achtung:** Beim Neustart gehen nicht gespeicherte Eingaben (Code, Testfälle) verloren. Unter *Zahnrad → Updates* kannst du einstellen, wie oft gesucht wird (täglich, wöchentlich, nie) oder sofort suchen.

**Was wird gespeichert?** Dein Code, die Aufgabe und die Testfälle werden **nicht** gespeichert. Wenn du das Programm schließt, sind sie weg. Kopiere dir deinen Code also vorher, wenn du ihn behalten willst. Gespeichert werden nur Einstellungen (z. B. Farbschema, gewähltes KI-Modell, Update-Intervall).

---

## 6. Bedienung Schritt für Schritt

So sieht ein typischer Ablauf aus. Das Fenster hat oben den **Code-Editor** mit dem Knopf **„Prüfen“** und darunter drei Reiter: **Aufgabe**, **Testfälle**, **Ergebnis**.

1. **Podman prüfen:** Oben rechts muss stehen, dass Podman läuft (grünes Lämpchen). Wenn nicht, siehe [Erster Start](#4-erster-start).
2. **Sprache wählen:** Links über dem Editor wählst du **Python** oder **Java**. Im Editor steht schon ein kleines Beispielprogramm, das du überschreiben kannst. Bei Java darf die Klasse beliebig heißen; sie braucht eine `main`-Methode (außer bei Testfällen mit Testprogramm).
3. **Code eingeben** – oder über **„Öffnen“** Dateien, einen Ordner oder eine ZIP-Datei laden (oder ins Fenster ziehen). Mehrere Dateien erscheinen in eigenen Tabs.
4. **Aufgabe eintragen (optional, nötig für die KI):** Im Tab **„Aufgabe“** den Text einfügen oder mit **„Aufgabe hochladen …“** laden. Den Text kontrollieren, ggf. korrigieren und **„Text geprüft und korrigiert“** anhaken.
5. **Testfälle anlegen:** Im Tab **„Testfälle“** mit **„+ Testfall hinzufügen“** einen Testfall erstellen. Trage die **Eingabe (stdin)** und die **erwartete Ausgabe (stdout)** ein. Beispiel: Eingabe `Welt`, erwartete Ausgabe `Hallo, Welt!`. Oder: mit **„Testfälle mit KI erzeugen“** vorschlagen lassen (dafür siehe KI-Einrichtung oben) und die Ergebnisse kritisch prüfen.
6. **Vergleich wählen:** Bei **„Vergleich:“** den Modus einstellen (meist reicht „Zeilen (exakt)“).
7. **Auf „Prüfen“ klicken.** Die App springt zum Tab **„Ergebnis“**. Oben steht z. B. **„3 von 4 Tests bestanden“**.
8. **Ergebnis lesen:** Bei jedem Testfall siehst du den Status, bei Fehlern den Vergleich **erwartet gegen tatsächlich**, dazu `stdout`, `stderr` (Fehlermeldungen) und die Laufzeit. Leerzeichen am Zeilenende erscheinen als `·` und ein Zeilenumbruch am Ende als `⏎`, damit du solche unsichtbaren Unterschiede findest.
9. **Code verbessern und erneut prüfen.**
10. Ist der **Variationstest** an, läuft er nach dem Ergebnis automatisch (wenn die Voraussetzungen erfüllt sind). Du siehst „Prüfe mit veränderten Werten …“ und kannst abbrechen.

**Einstellungen (Zahnrad oben rechts):** Farbschema (hell, dunkel, System), Container-Engine (Podman, ggf. mit „Podman installieren“) mit **„Images aktualisieren“** und **„Podman-Umgebung reparieren“**, KI-Modell verwalten, Updates.

---

## 7. Häufige Probleme und Lösungen

**„Podman ist nicht installiert“ / „Podman ist nicht gestartet“**
Nicht installiert: unter Windows **„Podman installieren“** klicken, auf dem Mac den Installer von <https://podman.io/> nutzen. Nicht gestartet: **„Podman starten“** bzw. **„Erneut prüfen“** klicken. Die Meldung nennt zu jedem Verbindungsversuch einen Grund – der hilft bei der Suche. Läuft auf dem Rechner eine andere Container-Engine (z. B. Docker Desktop), wird sie nicht benutzt; der Code-Prüfer arbeitet nur mit Podman.

**Podman startet nicht (Hinweis zu WSL 2 oder zur Virtualisierung)**
Siehe [Abschnitt 3](#3-installation-schritt-für-schritt), „Wenn Podman nicht startet“: zuerst `bcdedit /set hypervisorlaunchtype auto` (CMD als Administrator, danach neu starten), dann ggf. Virtualisierung im BIOS/UEFI einschalten, dann `wsl --install` und `wsl --update`.

**„Das Runner-Image für … ist nicht vorhanden“**
Die Prüf-Umgebung konnte nicht geladen werden. Internet prüfen und unter *Zahnrad → Container-Engine* auf **„Images aktualisieren“** klicken – oder den Code-Prüfer neu installieren.

**Mein Test meldet „Zeitüberschreitung“, obwohl der Code stimmt**
Dein Programm wartet vielleicht auf mehr Eingaben, als der Testfall liefert. Die Eingabe muss **alle** Zeilen enthalten, die dein Programm liest (jedes `input()` braucht eine Zeile).

**„Falsche Ausgabe“, aber sie sieht gleich aus**
Oft ist es ein unsichtbarer Unterschied: ein Leerzeichen am Zeilenende oder ein Zeilenumbruch am Ende. Schau auf die Symbole `·` und `⏎` im Ergebnis. Probiere ggf. den Vergleichsmodus **„Wörter (Leerraum egal)“**.

**„Testfälle mit KI erzeugen“ ist ausgegraut**
Fahre mit der Maus darüber oder lies den Hinweis daneben. Meistens fehlt eines davon: Aufgabentext nicht als geprüft markiert, kein KI-Modell eingerichtet, eine Prüfung läuft noch, Podman startet gerade, die Prüf-Umgebungen werden noch vorbereitet.

**Die KI-Konfidenz ist Gelb oder Rot**
Lege Testfälle von Hand an oder prüfe die vorgeschlagenen erwarteten Ausgaben. Oft hilft ein klarerer Aufgabentext mit Beispielen.

**Tests zeigen „Ausgabeformat weicht von Vorlage ab“**
Im Tab „Testfälle“ prüfen, ob die erkannte Vorlage stimmt. Gilt sie nicht für diesen Testfall (z. B. bei einem Randfall), auf **„Vorlage nicht verwenden“** klicken und erneut prüfen.

**„Variationstest übersprungen“**
Der Hinweis nennt den Grund (z. B. keine Musterlösung vorhanden, kein KI-Modell). Das ist kein Fehler. Du kannst den Test mit dem Schalter neben „Prüfen“ abschalten.

**Die KI bricht ab („Die KI-Laufzeit ist abgestürzt …“ / „… antwortet seit … nicht mehr“)**
Der Code-Prüfer überwacht die KI-Laufzeit. Stürzt sie ab oder hängt sie, startet er sie einmal neu und wiederholt den letzten Schritt – die Fortschrittsanzeige sagt das. Scheitert auch die Wiederholung, endet der Lauf mit einer Meldung; dann einfach erneut starten. Häufigste Ursache ist zu wenig Arbeitsspeicher: andere Programme schließen oder das kleinere Modell wählen. Einzelheiten stehen in der Logdatei `ki-laufzeit.log`: im Dialog *KI-Modell* oder unter *Zahnrad → KI-Modell* auf **„Log-Ordner öffnen“** klicken (Windows: `%LOCALAPPDATA%\de.bernhardgoetz.codepruefer\logs`, macOS: `~/Library/Logs/de.bernhardgoetz.codepruefer`). Die Datei enthält keine Aufgabentexte, keinen Code und keine Antworten der KI; du kannst sie einer Fehlermeldung beilegen.

**Die KI startet unter Windows nicht**
Es fehlt die **Microsoft Visual C++ Laufzeit**. Die App zeigt dazu einen Link zum Microsoft-Download an (`https://aka.ms/vs/17/release/vc_redist.x64.exe`).

**Keine Texterkennung unter Windows (Bild/PDF wird nicht gelesen)**
Installiere unter *Einstellungen → Zeit und Sprache → Sprache* eine Sprache mit Texterkennung, z. B. „Deutsch (Deutschland)“.

**Das KI-Modell lässt sich nicht herunterladen**
Prüfe die Internetverbindung (Download von `huggingface.co`). In Schulnetzen kann das gesperrt sein. Dann: Datei auf einem anderen Rechner laden und über „Weitere Optionen (ohne Internet)“ importieren.

**Die KI ist sehr langsam**
Das ist bei Rechnern ohne Grafikbeschleunigung normal. Wähle ggf. das kleinere Modell. Schließe andere Programme. Prüfe, ob die App eine AVX2-Warnung zeigt.

**macOS meldet beim Start „… kann nicht geöffnet werden“**
Die macOS-Version ist noch nicht signiert. Meldung schließen, dann **Systemeinstellungen** → **„Datenschutz und Sicherheit“** → nach unten scrollen → **„Dennoch öffnen“** (gilt seit macOS 15; Rechtsklick → „Öffnen“ geht nur noch bis macOS 14). Details und Terminal-Alternative: [`docs/WARNUNG_BEIM_INSTALLIEREN.md`](docs/WARNUNG_BEIM_INSTALLIEREN.md#4-macos-schritt-für-schritt).

**Ich habe etwas geschlossen und mein Code ist weg**
Der Code-Prüfer speichert Code, Aufgaben und Testfälle nicht. Kopiere deinen Code in eine eigene Datei, bevor du das Programm schließt oder ein Update installierst.

---

## 8. Bekannte Einschränkungen und Pläne

- Nur **Python** und **Java**. Die Prüf-Umgebungen enthalten Python 3.15 bzw. Java 25 (Eclipse Temurin), siehe `images/python/Dockerfile` und `images/java/Dockerfile`. Eine Abgabe hat höchstens 50 Dateien und 1 MB Quelltext (nur `.java` bzw. `.py`); Testfälle mit Eingabe brauchen eine Startklasse mit `public static void main(String[] args)` bzw. eine Startdatei.
- Die KI-Testfälle sind ein Vorschlag: Machen alle Musterlösungen denselben Fehler, merkt das kein Mehrheitsentscheid. Gibt das Aufgabenblatt von einer längeren Ausgabe nur die erste Zeile vor (z. B. eine Tabelle), ist die Konfidenz meist Rot.
- Aufgaben und Testfälle werden nicht gespeichert (siehe Abschnitt 5, „Was wird gespeichert?“).
- Verglichen wird nur die Standardausgabe (Zeilen, Wörter oder Zahlen mit Toleranz, optional gegen eine Ausgabevorlage).
- Ausgabevorlagen erkennt nur die KI; von Hand lässt sich keine Vorlage anlegen. Die Vorlagenprüfung gilt für alle Testfälle, auch für Randfälle mit anderer Ausgabe – dann „Vorlage nicht verwenden“.
- Der Variationstest braucht eine Musterlösung der KI und ersetzt vorgegebene Werte nur in einfachen Zuweisungen (`x = 15`, `int x = 15;`, `this.x = 15;`, `self.x = 15`), nicht in Formeln, Arrays, Methodenaufrufen oder Mehrfachzuweisungen wie `a, b = 15, 10`. Er kann einen Fehler übersehen und irrt, wenn die Musterlösung falsch ist.
- Die Programme sind noch nicht signiert: Windows (SmartScreen) und macOS (Gatekeeper) warnen beim ersten Start. Der Antrag auf kostenlose Windows-Signatur bei der SignPath Foundation wurde im November 2026 abgelehnt (Projekt noch zu neu), eine erneute Bewerbung ist geplant (siehe [Code signing policy](#code-signing-policy)); macOS-Signatur und Notarisierung fehlen noch. Wie du trotzdem sicher installierst: [`docs/WARNUNG_BEIM_INSTALLIEREN.md`](docs/WARNUNG_BEIM_INSTALLIEREN.md).
- Die portable Windows-Version aktualisiert sich nicht selbst.
- Der Installer ist groß, weil er die Prüf-Umgebungen enthält (Windows-Installer von Version 1.0.1: rund 200 MB).
- Es wird **Podman** gebraucht; der Windows-Installer bringt es mit und installiert es auf Wunsch für den aktuellen Benutzer. Docker Desktop wird ab 1.2.0 nicht mehr unterstützt.
- Texterkennung gibt es nur unter Windows und macOS.

**Geplant für spätere Versionen:** weitere Programmiersprachen (C/C++/C#/JavaScript), ein signierter Aufgabenkatalog und die macOS-Signatur.

---

## 9. Datenschutz in Kürze

- Dein **Code, deine Aufgaben und Testfälle verlassen deinen Rechner nie.**
- Es gibt **keine Benutzerkonten, keine Telemetrie** (Nutzungsdaten-Sammlung) und **keine Absturzberichte**.
- Die **Logdatei der KI-Laufzeit** (`ki-laufzeit.log`, höchstens rund 10 MB) liegt nur auf deinem Rechner und wird nie verschickt. Sie enthält keine Aufgabentexte, keinen Code und keine Antworten der KI.
- Das Programm nutzt das Internet nur für: den einmaligen Download des KI-Modells (`huggingface.co`), das Nachladen der Prüf-Umgebungen aus dem Internet (`ghcr.io`, nur falls nötig), die Suche nach Updates (`github.com`, abschaltbar), das einmalige Einrichten der Podman-Maschine (Podman lädt dabei ein Image herunter). Die Installation von Podman unter Windows braucht kein Internet: Der Installer ist im Paket enthalten.
- Podman selbst ist ein Programm eines anderen Projekts und kann nach seinen eigenen Einstellungen Verbindungen aufbauen.
- Die verbindliche (englische) Fassung steht in der [Privacy policy](docs/Privacy%20Policy.md).

---

## 10. Weiterentwickeln und Lizenz

Wenn du am Code-Prüfer mitarbeiten willst (Fehler beheben, neue Programmiersprache oder neues KI-Modell ergänzen, das Programm selbst bauen), findest du alles Nötige in **[`CONTRIBUTING.md`](CONTRIBUTING.md)**.

**Lizenz:** [MIT-Lizenz](LICENSE), © 2026 Bernhard Götz. Du darfst das Programm frei nutzen, verändern und weitergeben. Die mitgelieferte Drittsoftware (u. a. llama.cpp) steht in [`THIRD_PARTY_NOTICES.txt`](THIRD_PARTY_NOTICES.txt).

**Weitere Dokumente:** [`CHANGELOG.md`](CHANGELOG.md) (Änderungen je Version), [`docs/UPDATER.md`](docs/UPDATER.md) (Wie Updates funktionieren), [Code signing policy](#code-signing-policy) ([`docs/CODE_SIGNING_POLICY.md`](docs/CODE_SIGNING_POLICY.md)), [`SECURITY.md`](SECURITY.md) (Sicherheitslücken vertraulich melden).

---

## Code signing policy

Die vollständige Richtlinie (englisch, verbindlich): [`docs/CODE_SIGNING_POLICY.md`](docs/CODE_SIGNING_POLICY.md)

**Stand:** Der Antrag auf kostenlose Code-Signierung der Windows-Programmdateien bei der SignPath Foundation wurde im November 2026 abgelehnt (Projekt noch zu neu), eine erneute Bewerbung ist geplant. Bis dahin sind die Windows-Installer unsigniert (siehe Abschnitt 3, Schritt 5, und [`docs/WARNUNG_BEIM_INSTALLIEREN.md`](docs/WARNUNG_BEIM_INSTALLIEREN.md)). Die macOS-Versionen sind von dieser Richtlinie nicht erfasst.

<!-- AGENT: Aktivierung der Attribution erst NACH der schriftlichen Zusage der SignPath Foundation UND nachdem das erste mit SignPath signierte Release veröffentlicht ist (Bernhard gibt das ausdrücklich an; nicht selbst entscheiden).
Dann den Absatz "Stand" oben ersetzen durch genau diese Zeile (mit Links wie in docs/CODE_SIGNING_POLICY.md Zeilen 6-7):

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

Der Wortlaut ohne Links lautet: Free code signing provided by SignPath.io, certificate by SignPath Foundation
Gleichzeitig in docs/CODE_SIGNING_POLICY.md den Status von "beantragt" auf "genehmigt" setzen und die Release-Notizen-Zeile ergänzen (siehe AGENT-AUFTRAG.md, Aufgaben 4 und 7a). Diesen Kommentar danach löschen. -->

**Rollen** (alle Rollen hat derzeit eine Person):

| Rolle | Person |
|---|---|
| Committer | [Bernhard Götz](https://github.com/BernhardGoetz) |
| Reviewer | [Bernhard Götz](https://github.com/BernhardGoetz) |
| Approver (gibt jeden Signaturauftrag frei) | [Bernhard Götz](https://github.com/BernhardGoetz) |

**Datenschutz (Privacy policy):** Die App arbeitet lokal, hat keine Konten, keine Telemetrie und sendet weder Code noch Aufgaben oder Testfälle an Dritte. Netzwerkverbindungen gibt es nur für den optionalen Modell-Download (`huggingface.co`), das Laden der Prüf-Umgebungen (`ghcr.io`, über Podman), die abschaltbare Update-Suche (`github.com`) und das einmalige Einrichten der Podman-Maschine. Einzelheiten stehen in [Abschnitt 9](#9-datenschutz-in-kürze) und in der [Privacy policy](docs/Privacy%20Policy.md).
