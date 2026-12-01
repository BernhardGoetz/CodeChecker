// Multi-file workspace of one language: pure helpers (no React, no IPC).
// Paths are relative with "/" (e.g. "bank/Konto.java"); the backend checks
// them again (src-tauri/src/runner/sources.rs), this is only for quick
// feedback while typing a file name.
import type { LanguageInfo, SourceFile } from "./api";

export interface Workspace {
  files: SourceFile[];
  /** Path of the file shown in the editor. */
  active: string;
  /** Chosen start class (Java, qualified) or start file (Python); null = automatic. */
  entry: string | null;
}

/** Same limits as src-tauri/src/runner/sources.rs. */
export const MAX_FILES = 50;
const MAX_DEPTH = 8;
const MAX_PATH_CHARS = 200;

const PUBLIC_TYPE = /\bpublic\s+(?:(?:final|abstract|sealed|non-sealed|strictfp)\s+)*(?:class|interface|enum|record)\s+([A-Za-z_$][\w$]*)/;

/** File name of a single file: Python "main.py", Java "<public class>.java". */
export function defaultFileName(lang: LanguageInfo, content: string): string {
  if (!lang.sourceFile.includes("<")) return lang.sourceFile;
  const m = PUBLIC_TYPE.exec(content);
  return lang.sourceFile.replace(/<[^>]*>/, m ? m[1] : "Main");
}

/** Start state: one file with the language's template. */
export function templateWorkspace(lang: LanguageInfo): Workspace {
  const path = defaultFileName(lang, lang.template);
  return { files: [{ path, content: lang.template }], active: path, entry: null };
}

/** Only the unchanged template: an import replaces it without asking. */
export function isPristine(ws: Workspace | undefined, lang: LanguageInfo): boolean {
  return ws === undefined || (ws.files.length === 1 && ws.files[0].content === lang.template);
}

/** Workspace from imported files (first file active, start automatic). */
export function fromFiles(files: SourceFile[]): Workspace {
  return { files, active: files[0]?.path ?? "", entry: null };
}

export function activeFile(ws: Workspace): SourceFile | undefined {
  return ws.files.find((f) => f.path === ws.active) ?? ws.files[0];
}

/**
 * Why `path` cannot be used as a file name (German), or null. `except` is
 * the file being renamed (it may keep its name or change only the case).
 */
export function pathProblem(path: string, lang: LanguageInfo, files: SourceFile[], except?: string): string | null {
  const exts = lang.extensions.map((e) => "." + e).join(", ");
  if (path.trim() === "") return "Bitte einen Dateinamen eingeben.";
  if (path.length > MAX_PATH_CHARS) return `Der Name ist zu lang (höchstens ${MAX_PATH_CHARS} Zeichen).`;
  if (path.includes("\\")) return "Bitte „/“ als Trenner für Unterordner verwenden.";
  if (path.startsWith("/")) return `Bitte einen relativen Pfad angeben, z. B. „bank/Konto.${lang.extensions[0]}“.`;
  const segments = path.split("/");
  if (segments.length > MAX_DEPTH) return `Zu tief verschachtelt (höchstens ${MAX_DEPTH} Ebenen).`;
  for (const seg of segments) {
    if (seg === "") return "Der Pfad enthält einen leeren Abschnitt („//“ oder „/“ am Ende).";
    if (seg === "." || seg === "..") return `„${seg}“ ist als Ordnername nicht erlaubt.`;
    if (seg.startsWith(".")) return `„${seg}“ beginnt mit einem Punkt (versteckter Name).`;
    if (seg.startsWith("-")) return `„${seg}“ beginnt mit „-“.`;
    const bad = [...seg].find((c) => !/[A-Za-z0-9_.-]/.test(c));
    if (bad !== undefined)
      return `${bad === " " ? "Leerzeichen sind" : `„${bad}“ ist`} nicht erlaubt – nur Buchstaben ohne Umlaute, Ziffern, „_“, „-“ und „.“.`;
  }
  const file = segments[segments.length - 1];
  const dot = file.lastIndexOf(".");
  if (dot <= 0 || !lang.extensions.includes(file.slice(dot + 1)))
    return `Der Name muss auf ${exts} enden (nur Quelltextdateien für ${lang.name}).`;
  const lower = path.toLowerCase();
  for (const f of files) {
    if (f.path === except) continue;
    const other = f.path.toLowerCase();
    if (other === lower) return `„${f.path}“ gibt es schon (Groß-/Kleinschreibung zählt nicht).`;
    if (other.startsWith(lower + "/") || lower.startsWith(other + "/"))
      return `„${f.path}“ und „${path}“ passen nicht zusammen: ein Name wäre zugleich Datei und Ordner.`;
  }
  return null;
}

/** Content of a new file: Java gets a class (with package from the folders), Python stays empty. */
export function newFileContent(path: string, lang: LanguageInfo): string {
  if (lang.id !== "java") return "";
  const segments = path.split("/");
  const name = segments[segments.length - 1].replace(/\.java$/, "");
  const pkg = segments.slice(0, -1).join(".");
  const head = pkg ? `package ${pkg};\n\n` : "";
  return /^[A-Za-z_$][\w$]*$/.test(name) ? `${head}public class ${name} {\n}\n` : head;
}

export function addFile(ws: Workspace, path: string, content: string): Workspace {
  return { ...ws, files: [...ws.files, { path, content }], active: path };
}

export function renameFile(ws: Workspace, from: string, to: string): Workspace {
  return {
    files: ws.files.map((f) => (f.path === from ? { ...f, path: to } : f)),
    active: ws.active === from ? to : ws.active,
    // A Python start file is a path; a Java start class does not depend on it.
    entry: ws.entry === from ? to : ws.entry,
  };
}

/** Removes a file (never the last one); the neighbour becomes active. */
export function removeFile(ws: Workspace, path: string): Workspace {
  if (ws.files.length <= 1) return ws;
  const index = ws.files.findIndex((f) => f.path === path);
  if (index < 0) return ws;
  const files = ws.files.filter((f) => f.path !== path);
  const active = ws.active === path ? files[Math.min(index, files.length - 1)].path : ws.active;
  return { files, active, entry: ws.entry === path ? null : ws.entry };
}

export function setContent(ws: Workspace, path: string, content: string): Workspace {
  return { ...ws, files: ws.files.map((f) => (f.path === path ? { ...f, content } : f)) };
}

/**
 * What „Prüfen“ sends: one file exactly as before (as `code`, the backend
 * names it main.py or <class>.java), several as `files` plus the start.
 */
export function runPayload(ws: Workspace): { code: string; files?: SourceFile[]; entry?: string | null } {
  if (ws.files.length === 1) return { code: ws.files[0].content };
  return { code: "", files: ws.files, entry: ws.entry };
}

/** At least one file with code. */
export function hasCode(ws: Workspace | undefined): boolean {
  return ws !== undefined && ws.files.some((f) => f.content.trim() !== "");
}
