// Tests for src/workspace.ts (pure helpers of the multi-file editor).
// Run: npm run test:workspace (Node strips the TypeScript types).
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  addFile,
  defaultFileName,
  fromFiles,
  hasCode,
  isPristine,
  newFileContent,
  pathProblem,
  removeFile,
  renameFile,
  runPayload,
  setContent,
  templateWorkspace,
} from "../src/workspace.ts";

const JAVA = {
  id: "java",
  name: "Java 21",
  sourceFile: "<Klassenname>.java",
  extensions: ["java"],
  template: "public class Main {\n}\n",
  image: "",
  runTimeoutSecs: 8,
};
const PY = { ...JAVA, id: "python", name: "Python 3.12", sourceFile: "main.py", extensions: ["py"], template: "print(1)\n" };

test("template workspace: one file named like before", () => {
  assert.deepEqual(templateWorkspace(PY), { files: [{ path: "main.py", content: "print(1)\n" }], active: "main.py", entry: null });
  assert.equal(templateWorkspace(JAVA).active, "Main.java");
  assert.equal(defaultFileName(JAVA, "public final class Rechner {}"), "Rechner.java");
  assert.equal(defaultFileName(JAVA, "class X {}"), "Main.java");
});

test("pristine only while the template is unchanged", () => {
  const ws = templateWorkspace(PY);
  assert.equal(isPristine(ws, PY), true);
  assert.equal(isPristine(undefined, PY), true);
  assert.equal(isPristine(setContent(ws, "main.py", "x = 1\n"), PY), false);
  assert.equal(isPristine(addFile(ws, "b.py", ""), PY), false);
});

test("single file is sent as code, several as files with entry", () => {
  const ws = templateWorkspace(PY);
  assert.deepEqual(runPayload(ws), { code: "print(1)\n" });
  const two = { ...addFile(ws, "app/util.py", "X = 1\n"), entry: "main.py" };
  assert.deepEqual(runPayload(two), { code: "", files: two.files, entry: "main.py" });
});

test("path problems in German", () => {
  const files = [{ path: "bank/Konto.java", content: "" }];
  assert.equal(pathProblem("app/Main.java", JAVA, files), null);
  assert.match(pathProblem("Übung.java", JAVA, files), /„Ü“ ist nicht erlaubt/);
  assert.match(pathProblem("mein Konto.java", JAVA, files), /Leerzeichen/);
  assert.match(pathProblem("../x.java", JAVA, files), /„\.\.“/);
  assert.match(pathProblem("/x.java", JAVA, files), /relativen Pfad/);
  assert.match(pathProblem(".x/a.java", JAVA, files), /Punkt/);
  assert.match(pathProblem("a\\b.java", JAVA, files), /„\/“/);
  assert.match(pathProblem("daten.txt", JAVA, files), /auf \.java enden/);
  assert.match(pathProblem("BANK/konto.java", JAVA, files), /gibt es schon/);
  assert.match(pathProblem("bank/Konto.java/X.java", JAVA, files), /zugleich Datei und Ordner/);
  assert.match(pathProblem("", JAVA, files), /Dateinamen/);
  // Renaming a file to itself (or another case) is fine.
  assert.equal(pathProblem("bank/konto.java", JAVA, files, "bank/Konto.java"), null);
});

test("new Java files get a class and the package of their folder", () => {
  assert.equal(newFileContent("bank/Konto.java", JAVA), "package bank;\n\npublic class Konto {\n}\n");
  assert.equal(newFileContent("Konto.java", JAVA), "public class Konto {\n}\n");
  assert.equal(newFileContent("modul.py", PY), "");
});

test("rename and remove keep active file and entry consistent", () => {
  let ws = fromFiles([
    { path: "main.py", content: "import util\n" },
    { path: "util.py", content: "X = 1\n" },
    { path: "app/start.py", content: "" },
  ]);
  ws = { ...ws, active: "app/start.py", entry: "app/start.py" };
  ws = renameFile(ws, "app/start.py", "app/run.py");
  assert.equal(ws.active, "app/run.py");
  assert.equal(ws.entry, "app/run.py");
  ws = removeFile(ws, "app/run.py");
  assert.equal(ws.active, "util.py");
  assert.equal(ws.entry, null);
  ws = removeFile(ws, "main.py");
  assert.deepEqual(ws.files.map((f) => f.path), ["util.py"]);
  // The last file stays.
  assert.equal(removeFile(ws, "util.py"), ws);
  assert.equal(hasCode(ws), true);
  assert.equal(hasCode(setContent(ws, "util.py", "  \n")), false);
});
