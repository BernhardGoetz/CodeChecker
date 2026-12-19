import { useState } from "react";
import { openLogDir } from "../api";

/**
 * „Log-Ordner öffnen“: shows the folder with the log file of the AI runtime
 * (ki-laufzeit.log) in the file manager. The file holds no task texts, code
 * or answers; it helps when the AI stops unexpectedly.
 */
export function LogFolderButton() {
  const [note, setNote] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const open = async () => {
    setError(null);
    try {
      const dir = await openLogDir();
      setNote(`Logdatei „ki-laufzeit.log“ in: ${dir}`);
    } catch (e) {
      setNote(null);
      setError(String(e));
    }
  };
  return (
    <>
      <div className="row">
        <button onClick={() => void open()}>Log-Ordner öffnen</button>
        <span className="small muted">
          Protokoll der KI-Laufzeit (ohne Aufgabentexte, Code oder Antworten) – hilfreich, wenn die KI
          unerwartet abbricht.
        </span>
      </div>
      {note && <p className="small muted">{note}</p>}
      {error && <div className="banner warn small">{error}</div>}
    </>
  );
}
