/** Shown while files are dragged over the window (event from the backend). */
export function DropOverlay() {
  return (
    <div className="drop-overlay" aria-hidden="true">
      <div className="drop-overlay-box">Dateien, Ordner oder ZIP-Datei hier ablegen</div>
    </div>
  );
}
