import Editor, { type Monaco, type OnMount } from "@monaco-editor/react";
import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactNode } from "react";
import type { LanguageInfo, SourcePickKind, SourcesInfo } from "../api";
import { readStored, writeStored, type Theme } from "../theme";
import {
  MAX_FILES,
  activeFile,
  addFile,
  newFileContent,
  pathProblem,
  removeFile,
  renameFile,
  setContent,
  type Workspace,
} from "../workspace";
import { FILE_PANEL_ID, FileTabs, fileTabId } from "./FileTabs";
import { Modal } from "./Modal";

interface Props {
  language: LanguageInfo | undefined;
  workspace: Workspace | undefined;
  onChange: (ws: Workspace) => void;
  /** „Öffnen“: files, folder or ZIP (dialog and import in the caller). */
  onOpen: (kind: SourcePickKind) => void;
  /** Why opening is not possible right now (title), or null. */
  openBlocked: string | null;
  /** Result of inspect_sources for several files (start candidates, hints), or null. */
  info: SourcesInfo | null;
  /** Import result and other notes below the toolbar. */
  notices?: ReactNode;
  theme: Theme;
  /** Left part of the toolbar (language selection). */
  toolbarStart?: ReactNode;
  /** Right part of the toolbar ("Prüfen" and its status). */
  toolbarEnd?: ReactNode;
}

const HEIGHT_KEY = "code-pruefer.editorHeight";
export const MIN_EDITOR_HEIGHT = 200;
const STEP = 24;

const maxHeight = () => Math.max(MIN_EDITOR_HEIGHT, Math.round(window.innerHeight * 0.85));
const clamp = (h: number) => Math.min(maxHeight(), Math.max(MIN_EDITOR_HEIGHT, Math.round(h)));

function storedHeight(): number | null {
  const v = Number(readStored(HEIGHT_KEY));
  return Number.isFinite(v) && v >= MIN_EDITOR_HEIGHT ? v : null;
}

/** Default height (CSS: about half the window) or the height set with the drag handle. */
function useEditorHeight() {
  const [height, setHeightState] = useState<number | null>(storedHeight);
  const setHeight = (h: number | null) => {
    const v = h === null ? null : clamp(h);
    setHeightState(v);
    writeStored(HEIGHT_KEY, v === null ? null : String(v));
  };
  // Keep a stored height inside the window when it gets smaller.
  useEffect(() => {
    const onResize = () => setHeightState((h) => (h === null ? null : clamp(h)));
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);
  return [height, setHeight] as const;
}

const OPEN_ITEMS: { kind: SourcePickKind; label: string; title: string }[] = [
  { kind: "sourceFiles", label: "Dateien …", title: "Eine oder mehrere Quelltextdateien (.java, .py) öffnen" },
  { kind: "sourceFolder", label: "Ordner …", title: "Den Ordner einer Abgabe mit allen Unterordnern öffnen" },
  { kind: "sourceZip", label: "ZIP-Datei …", title: "Eine Abgabe als ZIP-Datei öffnen" },
];

/** „Öffnen ▾“ with files, folder and ZIP (menu button pattern). */
function OpenMenu({ onOpen, blocked }: { onOpen: (kind: SourcePickKind) => void; blocked: string | null }) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const items = useRef<(HTMLButtonElement | null)[]>([]);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    items.current[0]?.focus();
    const onDown = (e: MouseEvent) => {
      if (!box.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", onDown);
    return () => document.removeEventListener("mousedown", onDown);
  }, [open]);

  const close = () => {
    setOpen(false);
    button.current?.focus();
  };
  const onMenuKey = (e: KeyboardEvent<HTMLDivElement>) => {
    const list = items.current.filter((x): x is HTMLButtonElement => x !== null);
    const i = list.indexOf(document.activeElement as HTMLButtonElement);
    let next: number | null = null;
    if (e.key === "ArrowDown") next = (i + 1) % list.length;
    else if (e.key === "ArrowUp") next = (i - 1 + list.length) % list.length;
    else if (e.key === "Home") next = 0;
    else if (e.key === "End") next = list.length - 1;
    else if (e.key === "Escape" || e.key === "Tab") {
      if (e.key === "Escape") e.preventDefault();
      close();
      return;
    }
    if (next === null) return;
    e.preventDefault();
    list[next]?.focus();
  };

  return (
    <div className="open-menu" ref={box}>
      <button
        ref={button}
        type="button"
        aria-haspopup="menu"
        aria-expanded={open}
        disabled={blocked !== null}
        title={blocked ?? "Quelltext öffnen: Dateien, Ordner oder ZIP-Datei (ersetzt die geöffneten Dateien)"}
        onClick={() => setOpen((o) => !o)}
        onKeyDown={(e) => {
          if (e.key === "ArrowDown") {
            e.preventDefault();
            setOpen(true);
          }
        }}
      >
        Öffnen ▾
      </button>
      {open && (
        <div role="menu" aria-label="Öffnen" className="menu" onKeyDown={onMenuKey}>
          {OPEN_ITEMS.map((item, i) => (
            <button
              key={item.kind}
              ref={(el) => {
                items.current[i] = el;
              }}
              type="button"
              role="menuitem"
              tabIndex={-1}
              title={item.title}
              onClick={() => {
                close();
                onOpen(item.kind);
              }}
            >
              {item.label}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

export function CodeEditor({
  language,
  workspace,
  onChange,
  onOpen,
  openBlocked,
  info,
  notices,
  theme,
  toolbarStart,
  toolbarEnd,
}: Props) {
  const box = useRef<HTMLDivElement>(null);
  const drag = useRef<{ startY: number; startH: number } | null>(null);
  const [height, setHeight] = useEditorHeight();
  // File to close after the question „… schließen?“.
  const [closing, setClosing] = useState<string | null>(null);
  const file = workspace ? activeFile(workspace) : undefined;
  const files = workspace?.files ?? [];
  const multi = files.length > 1;
  const editorRef = useRef<Parameters<OnMount>[0] | null>(null);
  const monacoRef = useRef<Monaco | null>(null);
  const modelPath = (path: string) => `inmemory://${language?.id ?? "code"}/${path}`;

  // Models of closed or renamed files are disposed; otherwise a new file
  // with the same name would get the old model (and its old text).
  const pathsKey = files.map((f) => f.path).join("\n");
  useEffect(() => {
    const monaco = monacoRef.current;
    if (!monaco || !language) return;
    const open = new Set(pathsKey.split("\n"));
    for (const model of monaco.editor.getModels()) {
      const uri = model.uri;
      if (uri.scheme === "inmemory" && uri.authority === language.id && !open.has(uri.path.slice(1))) model.dispose();
    }
  }, [pathsKey, language]);
  // After switching files the shown model must hold the file's text.
  useEffect(() => {
    const model = editorRef.current?.getModel();
    if (model && file && model.getValue() !== file.content) model.setValue(file.content);
  }, [file?.path]);

  const onAdd = (path: string): string | null => {
    if (!workspace || !language) return "Keine Sprache gewählt.";
    if (files.length >= MAX_FILES) return `Höchstens ${MAX_FILES} Dateien pro Abgabe.`;
    const problem = pathProblem(path, language, files);
    if (problem) return problem;
    onChange(addFile(workspace, path, newFileContent(path, language)));
    return null;
  };
  const onRename = (from: string, to: string): string | null => {
    if (!workspace || !language) return "Keine Sprache gewählt.";
    const problem = pathProblem(to, language, files, from);
    if (problem) return problem;
    onChange(renameFile(workspace, from, to));
    return null;
  };
  const onRemove = (path: string) => {
    if (!workspace) return;
    const f = files.find((x) => x.path === path);
    if (f && f.content.trim() !== "") setClosing(path);
    else onChange(removeFile(workspace, path));
  };
  const targets =
    info && info.targets.length === files.length
      ? Object.fromEntries(files.map((f, i) => [f.path, info.targets[i]]))
      : undefined;
  const startLabel = language?.id === "java" ? "Startklasse" : "Startdatei";
  const entries = multi ? (info?.entries ?? []) : [];
  const showStart = entries.length > 1;
  // A chosen start that no longer exists (renamed, removed) counts as automatic.
  const chosen = workspace?.entry && entries.includes(workspace.entry) ? workspace.entry : null;
  const startValue = chosen ?? info?.entry ?? "";

  const currentHeight = () => height ?? box.current?.getBoundingClientRect().height ?? 400;

  const onPointerDown = (e: PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    drag.current = { startY: e.clientY, startH: currentHeight() };
    document.body.classList.add("resizing");
  };
  const onPointerMove = (e: PointerEvent<HTMLDivElement>) => {
    if (!drag.current) return;
    setHeight(drag.current.startH + e.clientY - drag.current.startY);
  };
  const endDrag = () => {
    drag.current = null;
    document.body.classList.remove("resizing");
  };
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const h = currentHeight();
    if (e.key === "ArrowUp") setHeight(h - STEP);
    else if (e.key === "ArrowDown") setHeight(h + STEP);
    else if (e.key === "Home") setHeight(MIN_EDITOR_HEIGHT);
    else if (e.key === "End") setHeight(maxHeight());
    else if (e.key === "Enter" || e.key === "Escape") setHeight(null);
    else return;
    e.preventDefault();
  };

  return (
    <section className="code" aria-labelledby="code-heading">
      <h2 id="code-heading" className="sr-only">
        Code
      </h2>
      <div className="code-toolbar">
        <div className="toolbar-group">
          {toolbarStart}
          <OpenMenu onOpen={onOpen} blocked={openBlocked} />
          {showStart && (
            <label className="start-select small">
              {startLabel}:
              <select
                value={startValue}
                onChange={(e) => workspace && onChange({ ...workspace, entry: e.target.value || null })}
              >
                {startValue === "" && <option value="">– bitte wählen –</option>}
                {entries.map((e) => (
                  <option key={e} value={e}>
                    {e}
                  </option>
                ))}
              </select>
            </label>
          )}
        </div>
        <div className="toolbar-group end">{toolbarEnd}</div>
      </div>
      <div className="code-notes small">
        {language?.id === "java" && (
          <span className="muted">
            Hinweis: Der Klassenname ist frei wählbar; gestartet wird die Klasse mit{" "}
            <code>public static void main(String[] args)</code>. Mehrere Dateien und Packages sind möglich
            (Unterordner über den Namen, z. B. <code>bank/Konto.java</code>).
          </span>
        )}
        {language?.id === "python" && multi && (
          <span className="muted">
            Mehrere Dateien: Module und Packages wie im Projektordner (z. B. <code>geometrie/punkt.py</code>);
            gestartet wird <code>main.py</code> bzw. die gewählte Startdatei.
          </span>
        )}
        {/* With several candidates the hint asks for a choice; once chosen it is gone. */}
        {multi && info?.hint && !(chosen && entries.length > 1) && <span className="note warn">{info.hint}</span>}
        {multi && info?.warnings.map((w) => <span key={w} className="note warn">{w}</span>)}
        {notices}
      </div>
      {workspace && (
        <FileTabs
          files={files}
          active={file?.path ?? ""}
          onSelect={(path) => onChange({ ...workspace, active: path })}
          onAdd={onAdd}
          onRename={onRename}
          onRemove={onRemove}
          targets={targets}
        />
      )}
      <div
        className="editor"
        id={FILE_PANEL_ID}
        ref={box}
        role="tabpanel"
        aria-labelledby={file ? fileTabId(files.indexOf(file)) : undefined}
        style={height === null ? undefined : { height }}
      >
        <Editor
          height="100%"
          // One model per file: each keeps its own undo history.
          path={file ? modelPath(file.path) : undefined}
          language={language?.id ?? "plaintext"}
          value={file?.content ?? ""}
          theme={theme === "dark" ? "cp-dark" : "cp-light"}
          onMount={(editor, monaco) => {
            editorRef.current = editor;
            monacoRef.current = monaco;
          }}
          onChange={(v) => workspace && file && onChange(setContent(workspace, file.path, v ?? ""))}
          options={{
            minimap: { enabled: false },
            fontSize: 14,
            fontFamily: '"Cascadia Code", "JetBrains Mono", Consolas, ui-monospace, monospace',
            lineHeight: 21,
            padding: { top: 12, bottom: 12 },
            scrollBeyondLastLine: false,
            automaticLayout: true,
            renderLineHighlight: "line",
            overviewRulerBorder: false,
            hideCursorInOverviewRuler: true,
            tabSize: 4,
          }}
        />
      </div>
      <div
        className="resizer"
        role="separator"
        aria-orientation="horizontal"
        aria-label="Höhe des Code-Editors"
        aria-controls="code-editor"
        aria-valuemin={MIN_EDITOR_HEIGHT}
        aria-valuemax={maxHeight()}
        aria-valuenow={Math.round(height ?? box.current?.getBoundingClientRect().height ?? 0) || undefined}
        tabIndex={0}
        title="Ziehen oder Pfeiltasten: Höhe ändern · Doppelklick oder Enter: Standardhöhe"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={endDrag}
        onPointerCancel={endDrag}
        onLostPointerCapture={endDrag}
        onDoubleClick={() => setHeight(null)}
        onKeyDown={onKeyDown}
      >
        <span className="resizer-grip" aria-hidden="true" />
      </div>
      {closing !== null && workspace && (
        <Modal title="Datei schließen?" onClose={() => setClosing(null)}>
          <p>
            „{closing}“ wird geschlossen; der Inhalt geht verloren (Dateien auf der Festplatte bleiben unverändert).
          </p>
          <div className="row">
            <button
              className="primary"
              onClick={() => {
                onChange(removeFile(workspace, closing));
                setClosing(null);
              }}
            >
              Datei schließen
            </button>
            <button onClick={() => setClosing(null)}>Abbrechen</button>
          </div>
        </Modal>
      )}
    </section>
  );
}
