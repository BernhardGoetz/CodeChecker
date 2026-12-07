// Tests für die Markdown-Umwandlung der Website (scripts/build-site.mjs):
// rohes HTML und unsichere Link-Schemata brechen den Build ab.
//
//   npm run test:site
import { test } from "node:test";
import assert from "node:assert/strict";
import { checkHref, findUnfinished, jsonLdScript, renderMarkdown } from "./build-site.mjs";

const doc = { src: "README.md", slug: "doku/anleitung/", title: "Anleitung", lang: "de" };
const render = (md) => renderMarkdown(md, doc).html;

test("rohes HTML wird abgelehnt", () => {
  assert.throws(() => render("# T\n\n<script>alert(1)</script>\n"), /Rohes HTML.*README\.md.*Block.*<script>/);
  assert.throws(() => render("# T\n\nText <img src=x onerror=alert(1)> Text\n"), /Rohes HTML.*Inline.*onerror/);
  assert.throws(() => render("# T\n\n<details><summary>x</summary>y</details>\n"), /Rohes HTML/);
  assert.throws(() => render("# T\n\nZeile<br>Zeile\n"), /Rohes HTML/);
  assert.throws(() => render("# T\n\n| a |\n|---|\n| <kbd>x</kbd> |\n"), /Rohes HTML/);
  assert.throws(() => render("# <b>T</b>\n"), /Rohes HTML/);
});

test("HTML-Kommentare werden still entfernt", () => {
  const html = render("# T\n\n<!-- Hinweis\nüber zwei Zeilen -->\n\nText <!-- inline --> weiter\n");
  assert.doesNotMatch(html, /<!--|Hinweis|inline/);
  assert.match(html, /Text  weiter/);
  assert.throws(() => render("# T\n\n<!-- offen\n\nText\n"), /Rohes HTML/);
});

test("unsichere Link-Schemata werden abgelehnt", () => {
  for (const href of ["javascript:alert(1)", "JaVaScRiPt:alert(1)", "data:text/html,<b>x</b>", "vbscript:x", "file:///etc/passwd"]) {
    assert.throws(() => render(`# T\n\n[x](${href})\n`), /Unsicherer Link in README\.md/, href);
  }
  assert.throws(() => render("# T\n\n[x]( javascript:alert(1))\n"), /Unsicherer Link/);
  assert.throws(() => render("# T\n\n<javascript:alert(1)>\n"), /Unsicherer Link/);
  assert.throws(() => render("# T\n\n[x][r]\n\n[r]: javascript:alert(1)\n"), /Unsicherer Link/);
  assert.throws(() => render("# T\n\n![x](data:image/png;base64,AAAA)\n"), /Unsicherer Link/);
  assert.throws(() => render("# T\n\n[x](&#106;avascript:alert(1))\n"), /Unsicherer Link/);
});

test("checkHref normalisiert wie ein Browser", () => {
  for (const href of [" javascript:x", "\u0001javascript:x", "\tjava\nscript:x", "JAVASCRIPT:x", "java\u0000script:x", "//evil.example/", "\\\\evil"]) {
    assert.throws(() => checkHref(href, "t.md"), /Unsicherer Link in t\.md/, JSON.stringify(href));
  }
  assert.equal(checkHref(" https://example.org/ ", "t.md"), "https://example.org/");
  assert.equal(checkHref("mailto:a@example.org", "t.md"), "mailto:a@example.org");
  assert.equal(checkHref("#abschnitt", "t.md"), "#abschnitt");
});

test("normale Links und Code-Spans funktionieren", () => {
  const html = render(
    "# T\n\nSiehe [Doku](https://example.org/a?b=1), [Mail](mailto:a@example.org), " +
      "[Anker](#t), [Mitmachen](CONTRIBUTING.md#tests) und [Lizenz](LICENSE).\n\n" +
      "Datei `Code-Pruefer_<Version>_x64-setup.exe` und\n\n```\n<script>im Codeblock</script>\n```\n",
  );
  assert.match(html, /href="https:\/\/example\.org\/a\?b=1"/);
  assert.match(html, /href="mailto:a@example\.org"/);
  assert.match(html, /href="#t"/);
  assert.match(html, /href="\.\.\/\.\.\/doku\/mitmachen\/#tests"/);
  assert.match(html, /href="https:\/\/github\.com\/BernhardGoetz\/CodeChecker\/blob\/main\/LICENSE"/);
  assert.match(html, /<code>Code-Pruefer_&lt;Version&gt;_x64-setup\.exe<\/code>/);
  assert.match(html, /&lt;script&gt;im Codeblock&lt;\/script&gt;/);
  assert.doesNotMatch(html, /<script/);
});

test("Abschnitte Inhalt und About (English summary) entfallen, eigene h1", () => {
  const md =
    "# Code-Prüfer\n\nEinleitung\n\n---\n\n## About (English summary)\n\nEnglish text\n\n---\n\n## Inhalt\n\n1. [A](#1-a)\n\n---\n\n## 1. A\n\nText\n";
  const r = renderMarkdown(md, { ...doc, h1: "Anleitung zum Code-Prüfer" });
  assert.doesNotMatch(r.html, /English text|About/);
  assert.doesNotMatch(r.html, /<h2[^>]*>Inhalt/);
  assert.equal((r.html.match(/<hr>/g) ?? []).length, 1);
  assert.match(r.html, /<h1 id="anleitung-zum-code-prüfer">Anleitung zum Code-Prüfer<\/h1>/);
  assert.equal(r.h1, "Anleitung zum Code-Prüfer");
  assert.deepEqual(r.toc, [{ id: "1-a", text: "1. A" }]);
});

test("Platzhalter für fehlende Angaben werden gefunden", () => {
  assert.deepEqual(findUnfinished("a\nName: [[BITTE AUSFÜLLEN: Name]]\nb\n[[BITTE AUSFÜLLEN: Ort]]"), [2, 4]);
  assert.deepEqual(findUnfinished("fertig\n[[Andere Klammern]]"), []);
});

test("JSON-LD kann das script-Element nicht beenden", () => {
  const html = jsonLdScript({ "@context": "https://schema.org", name: "</script><script>alert(1)</script>" });
  assert.match(html, /^<script type="application\/ld\+json">\{.*\}<\/script>$/);
  assert.equal((html.match(/<\/script>/g) ?? []).length, 1);
  const json = html.slice('<script type="application/ld+json">'.length, -"</script>".length);
  assert.equal(JSON.parse(json).name, "</script><script>alert(1)</script>");
});
