import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import type { SourceFile } from "../api";

interface Props {
  files: SourceFile[];
  active: string;
  onSelect: (path: string) => void;
  /** Returns a German problem (shown at the input) or null when added. */
  onAdd: (path: string) => string | null;
  /** Returns a German problem or null when renamed. */
  onRename: (from: string, to: string) => string | null;
  /** Asks before removing (the caller decides). */
  onRemove: (path: string) => void;
  /** Path in the container per file (tooltip), if known. */
  targets?: Record<string, string>;
  disabled?: boolean;
}

/** DOM id of the tab at `index` (paths may differ only in characters an id cannot hold). */
export const fileTabId = (index: number) => `file-tab-${index}`;
export const FILE_PANEL_ID = "code-editor";

type Editing = { mode: "add" } | { mode: "rename"; path: string };

/**
 * Tabs of the source files: ARIA tablist (arrow keys, Home/End), F2 or a
 * double click renames, Delete or × closes (the last file stays), „+ Datei“
 * adds a file. Subfolders come from the name, e.g. "bank/Konto.java".
 */
export function FileTabs({ files, active, onSelect, onAdd, onRename, onRemove, targets, disabled }: Props) {
  const refs = useRef<Record<string, HTMLButtonElement | null>>({});
  const input = useRef<HTMLInputElement>(null);
  const addButton = useRef<HTMLButtonElement>(null);
  const [editing, setEditing] = useState<Editing | null>(null);
  const [value, setValue] = useState("");
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    if (editing) input.current?.select();
  }, [editing]);

  const startAdd = () => {
    setEditing({ mode: "add" });
    setValue("");
    setProblem(null);
  };
  const startRename = (path: string) => {
    if (disabled) return;
    setEditing({ mode: "rename", path });
    setValue(path);
    setProblem(null);
  };
  const stop = (focus: string | null, refocus = true) => {
    setEditing(null);
    setProblem(null);
    // Back to the tab (or „+ Datei“) so keyboard users keep their place.
    if (refocus) window.setTimeout(() => (focus ? refs.current[focus] : addButton.current)?.focus(), 0);
  };
  const commit = (refocus = true) => {
    if (!editing) return;
    const name = value.trim();
    if (editing.mode === "rename" && name === editing.path) return stop(editing.path, refocus);
    if (editing.mode === "add" && name === "") return stop(null, refocus);
    const p = editing.mode === "add" ? onAdd(name) : onRename(editing.path, name);
    if (p !== null) {
      setProblem(p);
      return;
    }
    stop(name, refocus);
  };

  const onTabKey = (e: KeyboardEvent<HTMLButtonElement>, index: number) => {
    let next: number | null = null;
    if (e.key === "ArrowRight") next = (index + 1) % files.length;
    else if (e.key === "ArrowLeft") next = (index - 1 + files.length) % files.length;
    else if (e.key === "Home") next = 0;
    else if (e.key === "End") next = files.length - 1;
    else if (e.key === "F2") {
      e.preventDefault();
      startRename(files[index].path);
      return;
    } else if (e.key === "Delete" && files.length > 1 && !disabled) {
      e.preventDefault();
      onRemove(files[index].path);
      return;
    }
    if (next === null) return;
    e.preventDefault();
    onSelect(files[next].path);
    refs.current[files[next].path]?.focus();
  };

  const editor = editing && (
    <span className="file-tab-edit">
      <input
        ref={input}
        className="file-tab-input"
        value={value}
        aria-label={editing.mode === "add" ? "Name der neuen Datei" : `Neuer Name für ${editing.path}`}
        aria-invalid={problem !== null}
        aria-describedby={problem ? "file-tab-problem" : undefined}
        placeholder="z. B. bank/Konto.java"
        spellCheck={false}
        onChange={(e) => {
          setValue(e.target.value);
          setProblem(null);
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            commit();
          } else if (e.key === "Escape") {
            e.preventDefault();
            e.stopPropagation();
            stop(editing.mode === "rename" ? editing.path : null);
          }
        }}
        onBlur={() => {
          // Clicking elsewhere confirms; with a problem the field stays open (Esc cancels).
          if (problem === null) commit(false);
        }}
      />
      {problem && (
        <span id="file-tab-problem" className="note error small file-tab-problem" role="alert">
          {problem}
        </span>
      )}
    </span>
  );

  return (
    <div className="file-tabs">
      <div role="tablist" aria-label="Dateien" className="file-tablist">
        {files.map((f, i) => {
          const selected = f.path === active;
          if (editing?.mode === "rename" && editing.path === f.path)
            return (
              <span key={f.path} className="file-tab editing">
                {editor}
              </span>
            );
          const target = targets?.[f.path];
          return (
            <span key={f.path} className={selected ? "file-tab active" : "file-tab"}>
              <button
                ref={(el) => {
                  refs.current[f.path] = el;
                }}
                role="tab"
                type="button"
                id={fileTabId(i)}
                aria-selected={selected}
                aria-controls={FILE_PANEL_ID}
                tabIndex={selected ? 0 : -1}
                className="file-tab-name"
                title={
                  (target && target !== f.path ? `Im Container: ${target}. ` : "") +
                  "Doppelklick oder F2: umbenennen" +
                  (files.length > 1 ? " · Entf: schließen" : "")
                }
                onClick={() => onSelect(f.path)}
                onDoubleClick={() => startRename(f.path)}
                onKeyDown={(e) => onTabKey(e, i)}
              >
                {f.path}
              </button>
              {files.length > 1 && (
                <button
                  type="button"
                  className="file-tab-close"
                  tabIndex={-1}
                  aria-label={`${f.path} schließen`}
                  title={`${f.path} schließen`}
                  disabled={disabled}
                  onClick={() => onRemove(f.path)}
                >
                  ×
                </button>
              )}
            </span>
          );
        })}
      </div>
      {editing?.mode === "add" ? (
        editor
      ) : (
        <button
          ref={addButton}
          type="button"
          className="file-tab-add"
          onClick={startAdd}
          disabled={disabled}
          title="Weitere Datei anlegen; Unterordner über den Namen, z. B. bank/Konto.java"
        >
          + Datei
        </button>
      )}
    </div>
  );
}
