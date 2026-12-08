import { useState, type ReactNode } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ENGINE_NAME, type DockerStatus, type EngineChoice, type PodmanOutdated } from "../api";

// The only URLs the app may open (synced with capabilities/default.json by a
// test in src-tauri/src/lib.rs – keep the literals in this file).
// macOS: installer (.pkg) and instructions on podman.io; Windows: fallback
// when the build has no bundled installer.
const PODMAN_URL = "https://podman.io/";

function ExtLink({ href, children }: { href: string; children: string }) {
  return (
    <a
      href={href}
      onClick={(e) => {
        e.preventDefault();
        void openUrl(href);
      }}
    >
      {children}
    </a>
  );
}

/** „Podman installieren“ (bundled installer) or the link to podman.io. */
function InstallAction({ status, onInstall }: { status: DockerStatus; onInstall: () => void }) {
  if (status.state === "notInstalled" && status.installAvailable)
    return (
      <button onClick={onInstall} title="Installiert den mitgelieferten Podman-Installer für Ihr Benutzerkonto (ohne Administratorrechte)">
        Podman installieren
      </button>
    );
  return (
    <span>
      {" "}
      Download und Anleitung: <ExtLink href={PODMAN_URL}>podman.io</ExtLink>.
    </span>
  );
}

/**
 * „Podman-Umgebung reparieren“ with an inline confirmation: the Podman machine
 * (with its containers and images) is deleted and created anew.
 */
export function RepairAction({ onRepair, disabled }: { onRepair: () => void; disabled?: boolean }) {
  const [asking, setAsking] = useState(false);
  if (!asking)
    return (
      <button onClick={() => setAsking(true)} disabled={disabled}>
        Podman-Umgebung reparieren …
      </button>
    );
  return (
    <span className="repair-confirm">
      {" "}
      Die Podman-Maschine wird gelöscht und neu angelegt (ihre Container und Images gehen verloren; die
      Prüf-Umgebungen lädt der Code-Prüfer danach neu). Ein veraltetes Podman wird vorher aktualisiert (ist es für alle
      Benutzer installiert, fragt Windows nach Administratorrechten). Das kann einige Minuten dauern.{" "}
      <button
        className="attention"
        onClick={() => {
          setAsking(false);
          onRepair();
        }}
      >
        Jetzt neu anlegen
      </button>
      <button onClick={() => setAsking(false)}>Abbrechen</button>
    </span>
  );
}

/** The outdated Podman of a status (Windows), if any. */
export function outdatedOf(status: DockerStatus | null): PodmanOutdated | undefined {
  return status !== null && status.state !== "notInstalled" ? status.outdated : undefined;
}

/** What the update of an outdated Podman does, by where it is installed (German). */
export function upgradeExplanation(o: PodmanOutdated): string {
  if (o.scope === "perUser")
    return `Podman wird für Ihr Benutzerkonto auf ${o.target} aktualisiert (ohne Administratorrechte).`;
  if (o.scope === "legacy")
    return `Podman ${o.found} wurde mit dem älteren Podman-Setup für alle Benutzer installiert. Es wird zuerst deinstalliert (Container, Images und Maschinen bleiben erhalten), danach wird Podman ${o.target} für alle Benutzer installiert. Windows fragt dafür einmal nach Administratorrechten.`;
  return `Podman ist für alle Benutzer installiert und wird für alle Benutzer auf ${o.target} aktualisiert. Windows fragt dafür einmal nach Administratorrechten.`;
}

/**
 * „Podman auf <Version> aktualisieren“ with an inline confirmation (where it is
 * installed; machine-wide with an administrator prompt), or the podman.io link
 * when this build has no installer.
 */
export function UpgradeAction({
  outdated,
  onUpgrade,
  disabled,
}: {
  outdated: PodmanOutdated;
  onUpgrade: () => void;
  disabled?: boolean;
}) {
  const [asking, setAsking] = useState(false);
  if (!outdated.upgradeAvailable)
    return (
      <span>
        {" "}
        Bitte Podman {outdated.target} oder neuer installieren: <ExtLink href={PODMAN_URL}>podman.io</ExtLink>.
      </span>
    );
  if (!asking)
    return (
      <button onClick={() => setAsking(true)} disabled={disabled}>
        Podman auf {outdated.target} aktualisieren …
      </button>
    );
  return (
    <span className="repair-confirm">
      {" "}
      {upgradeExplanation(outdated)} Die Podman-Maschine wird dafür angehalten.{" "}
      <button
        className="attention"
        onClick={() => {
          setAsking(false);
          onUpgrade();
        }}
      >
        Jetzt aktualisieren
      </button>
      <button onClick={() => setAsking(false)}>Abbrechen</button>
    </span>
  );
}

export interface ImagesState {
  /** Progress text while images are prepared/updated, otherwise null. */
  busy: string | null;
  note: { text: string; error: boolean } | null;
}

/** Engine state shared by the header, the notices and the settings. */
export interface EngineState {
  status: DockerStatus | null;
  engine: EngineChoice | null;
  /** Status message while the engine is being started, otherwise null. */
  starting: string | null;
  startError: string | null;
  /** Podman is being installed or updated (Windows, bundled installer). */
  installing: boolean;
  /** The running installation is the update of an outdated Podman. */
  upgrading?: boolean;
  /** Result of the last installation (German). */
  installNote: { text: string; error: boolean } | null;
  /** Probe container or a run could not apply the sandbox limits (German). */
  limitsError: string | null;
  /** „Podman-Umgebung reparieren“ is running. */
  repairing: boolean;
  /** Result of the last repair (German). */
  repairNote: { text: string; error: boolean } | null;
  images: ImagesState;
}

type Tone = "ok" | "warn" | "error" | "busy" | "neutral";

const name = ENGINE_NAME;

function summary({ status, starting, installing, upgrading, repairing }: EngineState): { tone: Tone; text: string } {
  if (installing) return { tone: "busy", text: upgrading ? "Podman wird aktualisiert …" : "Podman wird installiert …" };
  if (repairing) return { tone: "busy", text: "Podman-Umgebung wird repariert …" };
  if (starting !== null) return { tone: "busy", text: starting };
  if (status === null) return { tone: "neutral", text: "Suche Podman …" };
  const old = outdatedOf(status);
  if (old) return { tone: "warn", text: `Podman ${old.found} ist veraltet` };
  if (status.state === "ok") return { tone: "ok", text: `${status.product} ${status.version} läuft` };
  if (status.state === "notRunning") return { tone: "warn", text: `${name} ist nicht gestartet` };
  return { tone: "error", text: `${name} ist nicht installiert` };
}

/** Header: dot + short text, „<Engine> starten“ while the engine is stopped. */
export function EngineStatus({ state, onStart }: { state: EngineState; onStart: () => void }) {
  const { tone, text } = summary(state);
  return (
    <div
      className="engine-status"
      role="status"
      title={state.status?.state === "ok" ? "Code wird lokal in isolierten Containern ausgeführt." : undefined}
    >
      <span className={`dot tone-${tone}`} aria-hidden="true" />
      <span className="engine-text">{text}</span>
      {state.starting === null && state.status?.state === "notRunning" && (
        <button className="compact" onClick={onStart}>
          {name} starten
        </button>
      )}
    </div>
  );
}

/**
 * Notices under the header that need attention: Podman missing/stopped,
 * the one-time Docker-to-Podman notice, start/install errors, security
 * warnings, failed image preparation.
 */
export function EngineNotices({
  state,
  onRetry,
  onInstall,
  onAcknowledge,
  onRepair,
  onUpgrade,
}: {
  state: EngineState;
  onRetry: () => void;
  onInstall: () => void;
  /** „Podman auf … aktualisieren“ (after the inline confirmation). */
  onUpgrade?: () => void;
  /** „Podman-Umgebung reparieren“ (after the inline confirmation). */
  onRepair: () => void;
  /** Confirms the one-time notice „Ab 1.2.0 nutzt der Code-Prüfer Podman“. */
  onAcknowledge: () => void;
}) {
  const { status, engine, starting, startError, images, installing, installNote, limitsError, repairing, repairNote } =
    state;
  const notices: ReactNode[] = [];
  if (repairing) {
    notices.push(
      <p key="rep" className="note busy">
        Podman-Umgebung wird repariert … <span className="muted">Das kann einige Minuten dauern.</span>
      </p>,
    );
  } else if (limitsError) {
    notices.push(
      <p key="lim" className="note error">
        <strong>Die Prüf-Container können nicht sicher begrenzt werden.</strong> {limitsError}
        <RepairAction onRepair={onRepair} />
      </p>,
    );
  } else if (repairNote) {
    notices.push(
      <p key="repn" className={repairNote.error ? "note error" : "note ok"}>
        {repairNote.text}
      </p>,
    );
  }
  if (engine?.dockerMigration)
    notices.push(
      <p key="mig" className="note warn">
        <strong>Ab 1.2.0 nutzt der Code-Prüfer Podman.</strong> Docker Desktop wird nicht mehr unterstützt; es
        bleibt installiert und wird nicht verändert. Die Runner-Images werden in Podman neu geladen.
        {status?.state === "notInstalled" && !installing && <InstallAction status={status} onInstall={onInstall} />}
        <button onClick={onAcknowledge}>Verstanden</button>
      </p>,
    );
  const old = outdatedOf(status);
  if (installing) {
    notices.push(
      <p key="inst" className="note busy">
        {state.upgrading ? "Podman wird aktualisiert …" : "Podman wird installiert …"}{" "}
        <span className="muted">Das kann einige Minuten dauern.</span>
      </p>,
    );
  } else if (old && onUpgrade && !repairing) {
    notices.push(
      <p key="old" className="note warn">
        <strong>
          Podman {old.found} ist veraltet.
        </strong>{" "}
        Der Code-Prüfer braucht Podman {old.target} oder neuer: Erst damit bekommen neue Podman-Maschinen unter
        WSL die Grenzen für Speicher, Prozesse und CPU.{" "}
        <UpgradeAction outdated={old} onUpgrade={onUpgrade} disabled={starting !== null} />
      </p>,
    );
  }
  if (!installing && installNote) {
    notices.push(
      <p key="instn" className={installNote.error ? "note error" : "note ok"}>
        {installNote.text}
      </p>,
    );
  }
  if (starting !== null) {
    notices.push(
      <p key="st" className="note busy">
        {starting} <span className="muted">Bitte warten – das kann bis zu zwei Minuten dauern.</span>
      </p>,
    );
  } else if (status !== null && status.state !== "ok" && !installing) {
    if (startError)
      notices.push(
        <p key="se" className="note error">
          <strong>Start fehlgeschlagen:</strong> {startError}
        </p>,
      );
    if (status.state === "notRunning") {
      notices.push(
        <p key="nr" className="note warn">
          <strong>{name} ist installiert, aber nicht gestartet.</strong> Die App startet Podman automatisch;
          alternativ „podman machine start“ ausführen und dann erneut prüfen.
          <button onClick={onRetry}>Erneut prüfen</button>
          {status.reason && <span className="engine-reason muted">Verbindungsversuch: {status.reason}</span>}
        </p>,
      );
    } else if (!engine?.dockerMigration) {
      notices.push(
        <p key="ni" className="note error">
          <strong>{name} ist nicht installiert.</strong> Der Code-Prüfer führt Programme in Podman-Containern aus
          (kostenlos, Open Source).
          <InstallAction status={status} onInstall={onInstall} />
          <button onClick={onRetry}>Erneut prüfen</button>
        </p>,
      );
    }
  }
  if (status?.state === "ok" && status.warning)
    notices.push(
      <p key="w" className="note warn">
        {status.warning}
      </p>,
    );
  if (images.busy === null && images.note?.error)
    notices.push(
      <p key="in" className="note warn">
        {images.note.text}
      </p>,
    );
  if (notices.length === 0) return null;
  return (
    <div className="engine-notices" aria-live="polite">
      {notices}
    </div>
  );
}

/** „Container-Engine“ section of the settings dialog. */
export function EngineSettings({
  state,
  busy,
  onStart,
  onRetry,
  onInstall,
  onUpdateImages,
  onRepair,
}: {
  state: EngineState;
  /** A check or AI run is in progress. */
  busy: boolean;
  onStart: () => void;
  onRetry: () => void;
  onInstall: () => void;
  onUpdateImages: () => void;
  onRepair: () => void;
}) {
  const { status, starting, startError, images, installing, repairing, repairNote, limitsError } = state;
  const { tone, text } = summary(state);
  const ok = status?.state === "ok";
  return (
    <>
      <p className="setting-hint muted">
        Der Code-Prüfer führt Programme lokal in isolierten Podman-Containern aus. Podman wird beim Start der App
        automatisch gestartet.
      </p>
      <div className="setting-status" role="status">
        <span className={`dot tone-${tone}`} aria-hidden="true" />
        <span>{text}</span>
      </div>
      {startError && status?.state !== "ok" && (
        <p className="note error">
          <strong>Start fehlgeschlagen:</strong> {startError}
        </p>
      )}
      {ok && status.warning && <p className="note warn">{status.warning}</p>}
      <div className="row">
        {starting === null && status?.state === "notRunning" && <button onClick={onStart}>{name} starten</button>}
        {starting === null && !installing && status?.state === "notInstalled" && (
          <InstallAction status={status} onInstall={onInstall} />
        )}
        {starting === null && !installing && status !== null && !ok && <button onClick={onRetry}>Erneut prüfen</button>}
        <button
          onClick={onUpdateImages}
          disabled={!ok || busy || images.busy !== null}
          title={
            ok
              ? "Lädt die Runner-Images dieser Version neu von ghcr.io (Internet nötig)"
              : "Erst verfügbar, wenn Podman läuft"
          }
        >
          Images aktualisieren
        </button>
      </div>
      {status !== null && status.state !== "notInstalled" && (
        <>
          <p className="setting-hint muted">
            Startet kein Prüf-Container („memory.max“, fehlende Grenzen) oder hängt Podman dauerhaft, legt
            „Podman-Umgebung reparieren“ die Podman-Maschine neu an (Windows und macOS).
          </p>
          <div className="row">
            <RepairAction onRepair={onRepair} disabled={busy || repairing || starting !== null || installing} />
          </div>
        </>
      )}
      {repairing && <p className="note busy">Podman-Umgebung wird repariert …</p>}
      {!repairing && limitsError && <p className="note error">{limitsError}</p>}
      {!repairing && repairNote && (
        <p className={repairNote.error ? "note error" : "note ok"}>{repairNote.text}</p>
      )}
      {images.busy !== null && <p className="note busy">{images.busy}</p>}
      {images.busy === null && images.note && (
        <p className={images.note.error ? "note warn" : "note ok"}>{images.note.text}</p>
      )}
      <p className="setting-hint muted">
        Ältere Versionen der Images werden automatisch gelöscht; behalten werden die aktuelle und die
        vorherige Version.
      </p>
    </>
  );
}
