#!/usr/bin/env node
// Baut die Website (GitHub Pages) nach site-dist/.
//
//   npm run build:site
//
// - Seiten aus site/ (HTML-Fragmente mit Kopfkommentar <!-- page: {...} -->)
//   bekommen Kopf, Navigation und Fußzeile; Platzhalter wie {{version}} oder
//   {{dl.windows}} werden ersetzt (unbekannte Platzhalter sind ein Fehler).
// - Die Doku-Unterseiten entstehen aus den Markdown-Dateien des Repositorys
//   (README.md, CONTRIBUTING.md, docs/...). Relative Links zeigen danach auf
//   die passende Unterseite oder auf die Datei bei GitHub. Ein Link auf eine
//   Datei, die es nicht gibt, bricht den Build ab.
// - Version und Download-Links kommen aus src-tauri/tauri.conf.json, sofern
//   das Release dieser Version auf GitHub veröffentlicht ist; sonst gilt die
//   neueste veröffentlichte Version (siehe resolveRelease).
// - Bestätigungs-Tags für Suchmaschinen aus site/verification.json.
// - Dazu sitemap.xml (mit lastmod aus dem Git-Datum der Quelle, wenn die
//   Historie vollständig ist), robots.txt, OpenGraph-/Twitter-Tags, App-Icon
//   und strukturierte Daten (JSON-LD: WebSite, SoftwareApplication,
//   BreadcrumbList).
// - Eine Sitemap für Besucher (/sitemap/ und /en/sitemap/): dieselbe
//   Seitenliste wie sitemap.xml, als Baum nach URL-Pfaden. Kurztexte je Seite
//   stehen in SITEMAP_TEXT; fehlt dort eine Seite (oder steht dort eine, die
//   es nicht gibt), bricht der Build ab.
//
// Keine externen Ressourcen: alles liegt unter site-dist/.
import { cp, mkdir, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { existsSync, statSync } from "node:fs";
import { execFileSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { Marked, Renderer } from "marked";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const SRC = path.join(ROOT, "site");
const OUT = path.join(ROOT, "site-dist");

export const SITE_URL = "https://bernhardgoetz.github.io/CodeChecker/";
const SITE_PATH = new URL(SITE_URL).pathname; // "/CodeChecker/"
const REPO = "https://github.com/BernhardGoetz/CodeChecker";
const OG_IMAGE = "img/og-image.png";

// Content-Security-Policy jeder Seite (als <meta>, GitHub Pages setzt keine
// eigenen Header). Alles kommt von der Website selbst; es gibt keine
// Inline-Styles, <style>-Blöcke, Inline-Skripte oder data:-Bilder, deshalb
// weder 'unsafe-inline' noch data:. frame-ancestors wirkt in <meta> nicht
// und fehlt deshalb. scripts/check-site-links.mjs prüft, dass jede Seite
// diese Richtlinie trägt und nichts Inline enthält. Einzige Ausnahme sind
// JSON-LD-Datenblöcke (<script type="application/ld+json">): Der Browser
// führt sie nicht aus, script-src gilt für sie nicht, deshalb braucht die
// Richtlinie dafür keine Lockerung.
export const CSP = [
  "default-src 'none'",
  "img-src 'self'",
  "style-src 'self'",
  "script-src 'self'",
  "font-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
  "object-src 'none'",
].join("; ");

// Doku-Unterseiten: Quelle im Repository -> Pfad auf der Website.
const DOCS = [
  {
    src: "README.md",
    slug: "doku/anleitung/",
    title: "Anleitung",
    // <title> der Seite (sonst "<H1> – Code-Prüfer"). Die README beginnt mit
    // "# Code-Prüfer"; auf der Website heißt die Überschrift deshalb anders
    // (h1), auf GitHub bleibt die README unverändert.
    pageTitle: "Anleitung: Installation und Bedienung – Code-Prüfer",
    h1: "Anleitung zum Code-Prüfer",
    description: "Benutzerhandbuch des Code-Prüfers: Installation, erster Start, Bedienung, häufige Probleme und Datenschutz.",
    lang: "de",
  },
  {
    src: "docs/WARNUNG_BEIM_INSTALLIEREN.md",
    slug: "doku/warnung-beim-installieren/",
    title: "Warnung beim Installieren",
    pageTitle: "Windows-/macOS-Warnung beim Installieren – Code-Prüfer",
    description: "Warum Windows bzw. macOS beim Installieren warnt, wie du die Warnung sicher umgehst und die Echtheit der Datei prüfst.",
    lang: "de",
  },
  {
    src: "docs/Privacy Policy.md",
    slug: "doku/datenschutz/",
    title: "Privacy policy",
    pageTitle: "Privacy policy – Code-Prüfer",
    description: "Verbindliche Datenschutzerklärung des Programms (englisch): welche Verbindungen es gibt und welche Daten nie den Computer verlassen.",
    // <meta name="description"> in der Sprache der Seite (description steht
    // in der deutschen Übersicht unter /doku/).
    metaDescription: "Privacy policy of the Code-Prüfer desktop app: which network connections it makes and which data never leaves your computer.",
    lang: "en",
  },
  {
    src: "docs/CODE_SIGNING_POLICY.md",
    slug: "doku/code-signing-policy/",
    title: "Code signing policy",
    pageTitle: "Code signing policy – Code-Prüfer",
    description: "Was signiert wird, wer welche Rolle hat und wie ein Release entsteht (englisch).",
    metaDescription: "Code signing policy of Code-Prüfer: what is signed, who holds which role and how a release is built and approved.",
    lang: "en",
  },
  {
    src: "CONTRIBUTING.md",
    slug: "doku/mitmachen/",
    title: "Mitmachen",
    pageTitle: "Mitmachen und selbst bauen – Code-Prüfer",
    description: "Für Entwicklerinnen und Entwickler: Aufbau des Programms, selbst bauen, Tests, Release-Ablauf und Beitragsregeln.",
    lang: "de",
  },
];

const UI = {
  de: {
    skip: "Zum Inhalt springen",
    mainNav: "Hauptnavigation",
    nav: [
      { key: "start", label: "Start", href: "" },
      { key: "download", label: "Download", href: "#download" },
      { key: "faq", label: "Fragen", href: "#faq" },
      { key: "doku", label: "Doku", href: "doku/" },
      { key: "kontakt", label: "Wie du uns erreichst", href: "kontakt/" },
      { key: "en", label: "English", href: "en/", lang: "en" },
    ],
    footer: [
      { label: "Anleitung", href: "doku/anleitung/" },
      { label: "Alle Dokumente", href: "doku/" },
      { label: "Wie du uns erreichst", href: "kontakt/" },
      { label: "Datenschutz", href: "doku/datenschutz/", hreflang: "en" },
      { label: "Impressum", href: "impressum/" },
      { key: "sitemap", label: "Sitemap", href: "sitemap/" },
      { label: "Quellcode auf GitHub", href: `${REPO}` },
      { label: "English", href: "en/", lang: "en" },
    ],
    footerLine: (v) => `Code-Prüfer ${v} · <a href="${REPO}/blob/main/LICENSE">MIT-Lizenz</a> · privates, nicht kommerzielles Open-Source-Projekt`,
    locale: "de_DE",
    ogAlt: "Code-Prüfer: Programmieraufgaben lokal und sicher prüfen",
  },
  en: {
    skip: "Skip to content",
    mainNav: "Main navigation",
    nav: [
      { key: "en", label: "Home", href: "en/" },
      { key: "download", label: "Download", href: "en/#download" },
      { key: "faq", label: "FAQ", href: "en/#faq" },
      { key: "doku", label: "Manual (German)", href: "doku/anleitung/", hreflang: "de" },
      { key: "start", label: "Deutsch", href: "", lang: "de" },
    ],
    footer: [
      { label: "Privacy policy", href: "doku/datenschutz/" },
      { label: "Code signing policy", href: "doku/code-signing-policy/" },
      { label: "How to reach us (German)", href: "kontakt/", hreflang: "de" },
      { label: "Legal notice (Impressum)", href: "impressum/", hreflang: "de" },
      { key: "sitemap", label: "Sitemap", href: "en/sitemap/" },
      { label: "Source code on GitHub", href: `${REPO}` },
    ],
    footerLine: (v) => `Code-Prüfer ${v} · <a href="${REPO}/blob/main/LICENSE">MIT License</a> · private, non-commercial open-source project`,
    locale: "en_US",
    ogAlt: "Code-Prüfer: check programming exercises locally",
  },
};

// Platzhalter für Angaben, die noch fehlen (z. B. im Impressum). Solange einer
// irgendwo auf der Website steht, schlägt scripts/check-site-links.mjs fehl,
// damit nichts Unfertiges veröffentlicht wird.
export const UNFINISHED_MARK = "[[BITTE AUSFÜLLEN";

/** Zeilennummern (ab 1), in denen ein Platzhalter UNFINISHED_MARK steht. */
export function findUnfinished(text) {
  return String(text)
    .split("\n")
    .flatMap((line, i) => (line.includes(UNFINISHED_MARK) ? [i + 1] : []));
}

const escapeHtml = (s) =>
  String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

const decodeEntities = (s) =>
  s
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&amp;/g, "&");

/** Relativer Weg von einer Seite (z. B. "doku/anleitung/") zur Wurzel. */
const rootFor = (urlPath) => "../".repeat(urlPath.split("/").filter(Boolean).length) || "./";

/** Wie GitHub Überschriften-Anker bildet (github-slugger). */
function makeSlugger() {
  const seen = new Map();
  return (text) => {
    const base = text
      .toLowerCase()
      .trim()
      .replace(/[^\p{L}\p{M}\p{N}\p{Pc} -]/gu, "")
      .replace(/ /g, "-");
    const n = seen.get(base) ?? 0;
    seen.set(base, n + 1);
    return n === 0 ? base : `${base}-${n}`;
  };
}

async function readVersion() {
  const conf = JSON.parse(await readFile(path.join(ROOT, "src-tauri/tauri.conf.json"), "utf8"));
  const version = conf.version;
  if (typeof version !== "string" || !/^\d+\.\d+\.\d+$/.test(version)) {
    throw new Error(`Version in src-tauri/tauri.conf.json ungültig: ${version}`);
  }
  return version;
}

/** Asset-Namen wie in scripts/release-notes.sh bzw. release.yml. */
export function assetNames(version) {
  return {
    windows: `Code-Pruefer_${version}_x64-setup.exe`,
    macArm: `Code-Pruefer_${version}_aarch64.dmg`,
    macIntel: `Code-Pruefer_${version}_x64.dmg`,
    sums: "SHA256SUMS.txt",
  };
}

// Erkennt die Installer unter den Assets eines Releases, falls sich die
// Namen einmal ändern (dann gelten die Namen aus dem Release).
const ASSET_PATTERNS = {
  windows: /_x64-setup\.exe$/,
  macArm: /_aarch64\.dmg$/,
  macIntel: /_x64\.dmg$/,
  sums: /^SHA256SUMS\.txt$/,
};

const API = "https://api.github.com/repos/BernhardGoetz/CodeChecker/releases";

/**
 * Welche Version die Download-Links zeigen. Die Version aus tauri.conf.json
 * kann auf main schon erhöht sein, bevor ihr Release veröffentlicht ist; die
 * Links würden dann ins Leere zeigen. Deshalb:
 * - Release v<Version> veröffentlicht: diese Version, Dateinamen aus den
 *   Assets des Releases.
 * - Release fehlt (404, auch Entwurf): neueste veröffentlichte Version
 *   (releases/latest), mit Warnung.
 * - GitHub nicht erreichbar (offline, 403 Rate-Limit, 5xx ...): die
 *   konfigurierte Version, mit deutlicher Warnung; der Build scheitert nicht.
 * `fetchImpl` und `token` sind für Tests bzw. den Workflow (GITHUB_TOKEN).
 */
export async function resolveRelease(configured, { fetchImpl = globalThis.fetch, token = process.env.GITHUB_TOKEN, warn = console.warn } = {}) {
  const headers = { Accept: "application/vnd.github+json", "User-Agent": "code-pruefer-site-build" };
  if (token) headers.Authorization = `Bearer ${token}`;
  const get = async (url) => {
    let res = await fetchImpl(url, { headers, signal: AbortSignal.timeout(15000) });
    if (res.status === 401 && headers.Authorization) {
      // Ungültiger Token: ohne Anmeldung erneut (öffentliche Daten).
      delete headers.Authorization;
      res = await fetchImpl(url, { headers, signal: AbortSignal.timeout(15000) });
    }
    return { status: res.status, body: res.status === 200 ? await res.json() : null };
  };
  const fromRelease = (rel, version) => {
    const expected = assetNames(version);
    const names = (rel.assets ?? []).map((a) => a.name);
    const files = {};
    for (const [k, name] of Object.entries(expected)) {
      const found = names.includes(name) ? name : names.find((n) => ASSET_PATTERNS[k].test(n));
      if (!found) warn(`Warnung: Release v${version} hat keine Datei ${name}; der Link darauf wird ins Leere zeigen.`);
      files[k] = found ?? name;
    }
    return files;
  };
  const offline = (why) => {
    warn(
      `WARNUNG: GitHub-Releases nicht abrufbar (${why}). Die Download-Links nutzen ungeprüft die konfigurierte Version ${configured}; ` +
        "ist deren Release noch nicht veröffentlicht, zeigen sie ins Leere.",
    );
    return { version: configured, configured, files: assetNames(configured), source: "configured" };
  };
  try {
    const tagged = await get(`${API}/tags/v${configured}`);
    if (tagged.status === 200 && !tagged.body.draft && !tagged.body.prerelease) {
      return { version: configured, configured, files: fromRelease(tagged.body, configured), source: "release" };
    }
    if (tagged.status !== 200 && tagged.status !== 404) return offline(`HTTP ${tagged.status}`);
    const latest = await get(`${API}/latest`);
    if (latest.status !== 200) return offline(`releases/latest: HTTP ${latest.status}`);
    const version = String(latest.body.tag_name ?? "").replace(/^v/, "");
    if (!/^\d+\.\d+\.\d+$/.test(version)) return offline(`unerwarteter Tag ${excerpt(latest.body.tag_name)}`);
    warn(
      `Warnung: Release v${configured} ist noch nicht veröffentlicht. Die Website zeigt bis dahin Version ${version} ` +
        "(Download-Links, Versionsangabe, JSON-LD).",
    );
    return { version, configured, files: fromRelease(latest.body, version), source: "latest" };
  } catch (err) {
    return offline(err instanceof Error ? err.message : String(err));
  }
}

export function downloads(version, files = assetNames(version)) {
  const tag = `v${version}`;
  const vars = {
    version,
    repo: REPO,
    release: `${REPO}/releases/tag/${tag}`,
    releases: `${REPO}/releases`,
  };
  for (const [k, f] of Object.entries(files)) {
    vars[`file.${k}`] = f;
    vars[`dl.${k}`] = `${REPO}/releases/download/${tag}/${f}`;
  }
  return vars;
}

function fillPlaceholders(html, vars, where) {
  return html.replace(/\{\{([\w.]+)\}\}/g, (_, key) => {
    if (!(key in vars)) throw new Error(`Unbekannter Platzhalter {{${key}}} in ${where}`);
    return escapeHtml(vars[key]);
  });
}

// ---------------------------------------------------------------------------
// Markdown -> HTML

/** Wandelt ein einfaches Mermaid-Flussdiagramm in eine nummerierte Liste. */
function flowchartToList(src) {
  const labels = new Map();
  const order = [];
  const optional = new Set();
  for (const line of src.split("\n")) {
    for (const m of line.matchAll(/(\w+)\["([^"]*)"\]/g)) {
      if (!labels.has(m[1])) {
        labels.set(m[1], m[2]);
        order.push(m[1]);
      }
    }
    const opt = line.match(/-\.\s*\w+\s*\.->\s*(\w+)/);
    if (opt) optional.add(opt[1]);
  }
  if (order.length === 0) return null;
  const items = order.map((id) => {
    const text = escapeHtml(labels.get(id).replace(/<br\s*\/?>/gi, " ").replace(/\s+/g, " ").trim());
    return optional.has(id)
      ? `<li class="flow-optional"><em>optional:</em> ${text}</li>`
      : `<li>${text}</li>`;
  });
  return `<ol class="flow">\n${items.join("\n")}\n</ol>\n`;
}

/** Repository-Pfad -> Doku-Unterseite (falls veröffentlicht). */
const DOC_BY_SRC = new Map(DOCS.map((d) => [d.src, d]));

// Erlaubte Link-Ziele im Markdown: https:, http:, mailto:, relative Pfade und
// #-Anker. Alles andere (javascript:, data:, vbscript:, file: ...) bricht den
// Build ab, damit aus einem Dokument im Repository kein Skript-Link wird.
const ALLOWED_SCHEMES = new Set(["https", "http", "mailto"]);

/** Kurzer, lesbarer Ausschnitt für Fehlermeldungen. */
const excerpt = (s) => JSON.stringify(String(s).length > 80 ? `${String(s).slice(0, 80)}…` : String(s));

/**
 * Prüft ein Link-Ziel aus dem Markdown und gibt es bereinigt zurück.
 * Browser entfernen führende Leer- und Steuerzeichen sowie Tab und
 * Zeilenumbruch mitten in der URL; "\x01JaVaScRiPt:" wäre also ein
 * Skript-Link. Deshalb wird erst so normalisiert wie im Browser und dann das
 * Schema (ohne Rücksicht auf Groß-/Kleinschreibung) geprüft.
 */
export function checkHref(href, where) {
  const raw = String(href ?? "");
  const url = raw.replace(/^[\u0000-\u0020]+|[\u0000-\u0020]+$/g, "").replace(/[\t\n\r]/g, "");
  const fail = (why) => {
    throw new Error(`Unsicherer Link in ${where}: ${why}: ${excerpt(raw)}`);
  };
  if (/[\u0000-\u001f\u007f]/.test(url)) fail("Steuerzeichen im Link");
  if (url === "" || url.startsWith("#")) return url;
  // Zeichenreferenzen wie "&#106;" oder "&colon;" vor dem Pfad würde der
  // Browser auflösen; sie könnten ein Schema verstecken.
  // Bis zum ersten "/" oder "?" gelesen, weil "#" zu "&#106;" gehören kann.
  const head = url.split(/[/?]/, 1)[0];
  if (/&(#|[a-z])/i.test(head)) fail("Zeichenreferenz im Schema-Teil");
  if (/^[/\\]{2}/.test(url)) fail("protokollrelative Links sind nicht erlaubt");
  if (url.startsWith("\\")) fail("Backslash am Anfang");
  const scheme = url.match(/^([a-z][a-z0-9+.-]*):/i);
  if (scheme) {
    if (!ALLOWED_SCHEMES.has(scheme[1].toLowerCase())) fail(`Schema "${scheme[1]}:" ist nicht erlaubt`);
  } else if (url.split(/[/?#]/, 1)[0].includes(":")) {
    // z. B. "1x:..." oder "-x:...": kein gültiges Schema, aber auch kein
    // eindeutiger relativer Pfad.
    fail("unklares Schema");
  }
  return url;
}

function rewriteHref(href, doc) {
  href = checkHref(href, doc.src);
  if (!href || href.startsWith("#") || /^[a-z][a-z0-9+.-]*:/i.test(href)) return href;
  const hashAt = href.indexOf("#");
  const rawPath = hashAt >= 0 ? href.slice(0, hashAt) : href;
  const hash = hashAt >= 0 ? href.slice(hashAt) : "";
  const target = path.posix.normalize(path.posix.join(path.posix.dirname(doc.src), decodeURI(rawPath)));
  if (target.startsWith("..")) throw new Error(`Link außerhalb des Repositorys in ${doc.src}: ${href}`);
  const mapped = DOC_BY_SRC.get(target.replace(/\/$/, ""));
  if (mapped) return `${rootFor(doc.slug)}${mapped.slug}${hash}`;
  const abs = path.join(ROOT, target);
  if (!existsSync(abs)) throw new Error(`Link auf eine fehlende Datei in ${doc.src}: ${href}`);
  const kind = statSync(abs).isDirectory() ? "tree" : "blob";
  const encoded = target.replace(/\/$/, "").split("/").map(encodeURIComponent).join("/");
  return `${REPO}/${kind}/main/${encoded}${hash}`;
}

// Rohes HTML im Markdown (Block und Inline, außerhalb von Code) ist nicht
// erlaubt: Die Doku-Seiten sollen nur das enthalten, was Markdown ausdrücken
// kann, und ein eingeschmuggeltes <script> oder <img onerror> darf nicht auf
// der Website landen. HTML-Kommentare (z. B. Hinweise an Bearbeiter) werden
// still entfernt. Eine Whitelist harmloser Tags gibt es bewusst nicht, weil
// die Quellen heute keine brauchen; wer z. B. <Version> schreiben will, nimmt
// einen Code-Span (`<Version>`).
const stripComments = (s) => s.replace(/<!--[\s\S]*?-->/g, "");

function checkTokens(tokens, marked, doc) {
  marked.walkTokens(tokens, (t) => {
    if (t.type === "html") {
      if (stripComments(t.raw).trim() !== "") {
        throw new Error(
          `Rohes HTML im Markdown ist nicht erlaubt (${doc.src}, ${t.block ? "Block" : "Inline"}): ${excerpt(t.raw.trim())}`,
        );
      }
    } else if (t.type === "link") {
      t.href = rewriteHref(t.href, doc);
    } else if (t.type === "image") {
      checkHref(t.href, doc.src);
      throw new Error(`Bilder im Markdown werden nicht unterstützt (${doc.src}): ${excerpt(t.raw)}`);
    }
  });
}

// Abschnitte (## ...), die auf der Website entfallen.
const SKIPPED_SECTIONS = new Set(["Inhalt", "About (English summary)"]);

export function renderMarkdown(source, doc) {
  const md = source;
  const marked = new Marked({ gfm: true });
  const base = new Renderer();
  const tableLabel = doc.lang === "en" ? "Table" : "Tabelle";
  let tables = 0;
  marked.use({
    renderer: {
      heading(token) {
        const inner = this.parser.parseInline(token.tokens);
        return `<h${token.depth} id="${escapeHtml(token.id)}">${inner}</h${token.depth}>\n`;
      },
      code(token) {
        if (token.lang === "mermaid") {
          const list = flowchartToList(token.text);
          if (list) return list;
        }
        return `<pre tabindex="0"><code>${escapeHtml(token.text)}</code></pre>\n`;
      },
      html(token) {
        // checkTokens hat alles außer Kommentaren schon abgelehnt; escapen
        // bleibt als zweite Sicherung.
        const rest = stripComments(token.text);
        return rest.trim() ? escapeHtml(rest) : "";
      },
      table(token) {
        return `<div class="table-wrap" tabindex="0" role="region" aria-label="${tableLabel} ${++tables}">\n${base.table.call(this, token)}</div>\n`;
      },
    },
  });

  let tokens = marked.lexer(md);
  checkTokens(tokens, marked, doc);

  // Handgeschriebene Inhaltsverzeichnisse ("## Inhalt") entfallen; die Seite
  // bekommt ein erzeugtes Inhaltsverzeichnis. Die englische Zusammenfassung
  // der README ist für GitHub gedacht; die Website hat dafür /en/.
  const out = [];
  let skipping = false;
  for (const t of tokens) {
    if (t.type === "heading" && t.depth <= 2) skipping = t.depth === 2 && SKIPPED_SECTIONS.has(t.text.trim());
    if (!skipping) out.push(t);
  }
  // Doppelte Trennlinien (vor und nach dem entfernten Abschnitt) zusammenfassen.
  tokens = out.filter((t, i, arr) => {
    if (t.type !== "hr") return true;
    for (let j = i - 1; j >= 0; j--) {
      if (arr[j].type === "space") continue;
      return arr[j].type !== "hr";
    }
    return true;
  });

  // Ohne Überschrift erster Ebene wird die erste Überschrift zur h1.
  const headings = tokens.filter((t) => t.type === "heading");
  if (!headings.some((h) => h.depth === 1) && headings.length > 0) headings[0].depth = 1;
  // Eigene Überschrift für die Website (doc.h1), z. B. für die README.
  const h1Token = headings.find((h) => h.depth === 1);
  if (doc.h1 && h1Token) {
    h1Token.text = doc.h1;
    h1Token.tokens = marked.Lexer.lexInline(doc.h1);
  }

  const slug = makeSlugger();
  const toc = [];
  for (const h of headings) {
    const plain = decodeEntities(marked.parseInline(h.text).replace(/<[^>]*>/g, ""));
    h.id = slug(plain);
    if (h.depth === 2) toc.push({ id: h.id, text: plain });
  }
  const title = headings.find((h) => h.depth === 1);

  const html = marked.parser(tokens);
  return {
    html,
    toc,
    h1: title ? decodeEntities(marked.parseInline(title.text).replace(/<[^>]*>/g, "")) : doc.title,
  };
}

// ---------------------------------------------------------------------------
// Seitenrahmen

function navLinks(items, root, current) {
  return items
    .map((it) => {
      const href = /^https?:/.test(it.href) ? it.href : `${root}${it.href}`;
      const attrs = [
        `href="${escapeHtml(href)}"`,
        it.key && it.key === current ? 'aria-current="page"' : "",
        it.lang ? `lang="${it.lang}" hreflang="${it.lang}"` : "",
        it.hreflang ? `hreflang="${it.hreflang}"` : "",
      ]
        .filter(Boolean)
        .join(" ");
      return `<li><a ${attrs}>${escapeHtml(it.label)}</a></li>`;
    })
    .join("\n          ");
}

/**
 * JSON-LD-Datenblock. "<" wird als \u003c geschrieben, damit kein Text im
 * Block das <script>-Element beenden kann.
 */
export function jsonLdScript(data) {
  return `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, "\\u003c")}</script>`;
}

// Bestätigung der Website bei Suchmaschinen (Search Console, Bing Webmaster
// Tools): Wert aus site/verification.json oder der Umgebungsvariablen, als
// <meta> nur auf der deutschen Startseite. Leer = kein Tag.
const VERIFICATION = [
  { key: "google", env: "GOOGLE_SITE_VERIFICATION", meta: "google-site-verification" },
  { key: "bing", env: "BING_SITE_VERIFICATION", meta: "msvalidate.01" },
];

/** <meta>-Tags zur Bestätigung; `config` wie site/verification.json. */
export function verificationMeta(config = {}, env = process.env) {
  return VERIFICATION.flatMap(({ key, env: name, meta }) => {
    const value = String(env[name] ?? config[key] ?? "").trim();
    if (!value) return [];
    if (!/^[A-Za-z0-9_-]{1,200}$/.test(value)) throw new Error(`Bestätigungswert für ${key} ungültig (nur Buchstaben, Ziffern, - und _): ${excerpt(value)}`);
    return [`<meta name="${meta}" content="${value}">`];
  });
}

/** WebSite + SoftwareApplication für die Startseiten (DE und EN). */
function softwareJsonLd({ lang, description, version, vars }) {
  return {
    "@context": "https://schema.org",
    "@graph": [
      {
        "@type": "WebSite",
        "@id": `${SITE_URL}#website`,
        name: "Code-Prüfer",
        url: SITE_URL,
        inLanguage: ["de", "en"],
      },
      {
        "@type": "SoftwareApplication",
        "@id": `${SITE_URL}#software`,
        name: "Code-Prüfer",
        description,
        url: lang === "en" ? `${SITE_URL}en/` : SITE_URL,
        image: new URL(OG_IMAGE, SITE_URL).href,
        screenshot: new URL("img/ergebnis-hell.webp", SITE_URL).href,
        operatingSystem: "Windows 10, Windows 11, macOS",
        applicationCategory: "EducationalApplication",
        softwareVersion: version,
        downloadUrl: vars.release,
        license: `${REPO}/blob/main/LICENSE`,
        // Sprache der Programmoberfläche.
        inLanguage: "de",
        isAccessibleForFree: true,
        offers: { "@type": "Offer", price: "0", priceCurrency: "EUR" },
      },
    ],
  };
}

/** BreadcrumbList: [[Name, Pfad], ...] (Pfade relativ zu SITE_URL). */
function breadcrumbJsonLd(items) {
  return {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: items.map(([name, urlPath], i) => ({
      "@type": "ListItem",
      position: i + 1,
      name,
      item: new URL(urlPath, SITE_URL).href,
    })),
  };
}

/**
 * Seitenrahmen. `lang` ist die Sprache des Inhalts (<html lang>, og:locale),
 * `ui` die Sprache von Navigation und Fußzeile (Standard: wie `lang`). Weicht
 * sie ab (englische Doku-Seiten mit deutscher Navigation), tragen Kopf und
 * Fußzeile ein eigenes lang-Attribut. `noindex`: kein Canonical, nicht in
 * Suchmaschinen (404-Seite).
 */
function layout({ urlPath, title, description, lang = "de", ui: uiLang = lang, nav, body, version, alternates = null, absoluteRoot = false, script = false, noindex = false, jsonLd = [], extraMeta = [] }) {
  const root = absoluteRoot ? SITE_PATH : rootFor(urlPath);
  const ui = UI[uiLang] ?? UI.de;
  const locale = (UI[lang] ?? UI.de).locale;
  const uiAttr = uiLang !== lang ? ` lang="${uiLang}"` : "";
  const canonical = new URL(urlPath, SITE_URL).href;
  const ogImage = new URL(OG_IMAGE, SITE_URL).href;
  // alternates: Pfade der deutschen und englischen Fassung, z. B.
  // { de: "", en: "en/" }; x-default ist die deutsche.
  const alt = alternates
    ? `\n  <link rel="alternate" hreflang="de" href="${SITE_URL}${alternates.de}">\n  <link rel="alternate" hreflang="en" href="${SITE_URL}${alternates.en}">\n  <link rel="alternate" hreflang="x-default" href="${SITE_URL}${alternates.de}">`
    : "";
  const indexing = noindex ? `\n  <meta name="robots" content="noindex">` : `\n  <link rel="canonical" href="${canonical}">${alt}`;
  const ld = jsonLd.map((d) => `\n  ${jsonLdScript(d)}`).join("");
  const extra = extraMeta.map((m) => `\n  ${m}`).join("");
  return `<!doctype html>
<html lang="${lang}">
<head>
  <meta charset="utf-8">
  <meta http-equiv="Content-Security-Policy" content="${CSP}">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${escapeHtml(title)}</title>
  <meta name="description" content="${escapeHtml(description)}">${indexing}${extra}
  <meta name="color-scheme" content="light dark">
  <meta name="theme-color" content="#ffffff" media="(prefers-color-scheme: light)">
  <meta name="theme-color" content="#0d1117" media="(prefers-color-scheme: dark)">
  <meta name="referrer" content="strict-origin-when-cross-origin">
  <link rel="icon" href="${root}img/favicon.png" type="image/png" sizes="32x32">
  <link rel="apple-touch-icon" href="${root}img/apple-touch-icon.png">
  <link rel="stylesheet" href="${root}assets/site.css">
  <meta property="og:type" content="website">
  <meta property="og:site_name" content="Code-Prüfer">
  <meta property="og:locale" content="${locale}">
  <meta property="og:title" content="${escapeHtml(title)}">
  <meta property="og:description" content="${escapeHtml(description)}">
${noindex ? "" : `  <meta property="og:url" content="${canonical}">\n`}  <meta property="og:image" content="${ogImage}">
  <meta property="og:image:type" content="image/png">
  <meta property="og:image:width" content="1200">
  <meta property="og:image:height" content="630">
  <meta property="og:image:alt" content="${escapeHtml(ui.ogAlt)}">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="${escapeHtml(title)}">
  <meta name="twitter:description" content="${escapeHtml(description)}">
  <meta name="twitter:image" content="${ogImage}">
  <meta name="twitter:image:alt" content="${escapeHtml(ui.ogAlt)}">${script ? `\n  <script src="${root}assets/site.js" defer></script>` : ""}${ld}
</head>
<body>
  <a class="skip-link" href="#inhalt"${uiAttr}>${ui.skip}</a>
  <header class="site-header"${uiAttr}>
    <div class="container">
      <a class="brand" href="${lang === "en" ? `${root}en/` : root}">
        <img src="${root}img/icon.png" alt="" width="32" height="32">
        <span>Code-Prüfer</span>
      </a>
      <nav class="site-nav" aria-label="${ui.mainNav}">
        <ul>
          ${navLinks(ui.nav, root, nav)}
        </ul>
      </nav>
    </div>
  </header>
  <main id="inhalt" tabindex="-1">
${body}
  </main>
  <footer class="site-footer"${uiAttr}>
    <div class="container">
      <ul>
        ${navLinks(ui.footer, root, nav)}
      </ul>
      <p>${ui.footerLine(escapeHtml(version))}</p>
    </div>
  </footer>
</body>
</html>
`;
}

function docBody(doc, rendered, sourceVersion, releasedVersion) {
  // Die Doku entsteht aus dem Quellcode; ist dessen Version noch nicht
  // veröffentlicht, steht das dabei.
  const stand =
    sourceVersion === releasedVersion
      ? `Version ${escapeHtml(sourceVersion)}`
      : `Quellcode für Version ${escapeHtml(sourceVersion)}, noch nicht veröffentlicht; aktuell zum Download: ${escapeHtml(releasedVersion)}`;
  const root = rootFor(doc.slug);
  const langAttr = doc.lang !== "de" ? ` lang="${doc.lang}"` : "";
  const deAttr = doc.lang !== "de" ? ' lang="de"' : "";
  const toc =
    rendered.toc.length >= 3
      ? `<nav class="doc-toc" aria-label="Inhalt dieser Seite"${deAttr}>
        <details data-toc>
          <summary>Inhalt dieser Seite</summary>
          <ol>
${rendered.toc.map((t) => `            <li><a href="#${escapeHtml(t.id)}">${escapeHtml(t.text)}</a></li>`).join("\n")}
          </ol>
        </details>
      </nav>`
      : "";
  return `    <div class="container">
      <div class="doc-layout${toc ? "" : " no-toc"}">
      ${toc}
      <article class="doc-content"${langAttr}>
        <nav class="breadcrumb" aria-label="Brotkrümelnavigation" lang="de">
          <ol>
            <li><a href="${root}">Start</a></li>
            <li><a href="${root}doku/">Doku</a></li>
            <li aria-current="page">${escapeHtml(doc.title)}</li>
          </ol>
        </nav>
${rendered.html}
        <p class="doc-meta" lang="de">Diese Seite wird automatisch aus
          <a href="${REPO}/blob/main/${doc.src.split("/").map(encodeURIComponent).join("/")}"><code>${escapeHtml(doc.src)}</code></a>
          im Repository erzeugt (Stand: ${stand}).</p>
      </article>
      </div>
    </div>`;
}

function docsIndexBody() {
  const root = rootFor("doku/");
  const items = DOCS.map(
    (d) => `          <li>
            <a href="${root}${d.slug}">${escapeHtml(d.title)}</a>${d.lang === "en" ? ' <span lang="de">(englisch)</span>' : ""}
            <p>${escapeHtml(d.description)}</p>
          </li>`,
  ).join("\n");
  return `    <div class="container">
      <div class="page">
        <h1>Dokumentation</h1>
        <p class="lead">Alle Anleitungen zum Code-Prüfer. Die Seiten entstehen automatisch aus den Dokumenten im Repository und sind damit immer auf dem Stand des Quellcodes.</p>
        <ul class="doc-list">
${items}
        </ul>
        <p>Weitere Dokumente (Änderungsprotokoll, Sicherheitsrichtlinie, Lizenzen) liegen im
          <a href="${REPO}">Repository auf GitHub</a>, zum Beispiel das
          <a href="${REPO}/blob/main/CHANGELOG.md">Änderungsprotokoll</a> und die
          <a href="${REPO}/blob/main/SECURITY.md">Sicherheitsrichtlinie</a>.</p>
      </div>
    </div>`;
}


// ---------------------------------------------------------------------------
// Sitemap für Besucher (/sitemap/, /en/sitemap/)

// Kurzname und Kurzbeschreibung jeder Seite in beiden Sprachen. Schlüssel ist
// der URL-Pfad wie in sitemap.xml; die Reihenfolge hier ist die Reihenfolge
// unter Geschwistern im Baum. Die Seitenliste selbst kommt aus dem Build
// (dieselbe wie für sitemap.xml); checkSitemapText prüft, dass beide
// zusammenpassen.
const SITEMAP_TEXT = {
  "": {
    de: { label: "Start", text: "Was der Code-Prüfer kann, Download für Windows und macOS, So funktioniert es und häufige Fragen." },
    en: { label: "Start page (German)", text: "What Code-Prüfer does, downloads for Windows and macOS, how it works and FAQ." },
  },
  "doku/": {
    de: { label: "Dokumentation", text: "Übersicht über alle Anleitungen und Dokumente." },
    en: { label: "Documentation (German)", text: "Overview of all manuals and documents." },
  },
  "doku/anleitung/": {
    de: { label: "Anleitung", text: "Installation, erster Start, Bedienung, häufige Probleme und Datenschutz." },
    en: { label: "User manual (German)", text: "Installation, first start, everyday use, common problems and privacy." },
  },
  "doku/warnung-beim-installieren/": {
    de: { label: "Warnung beim Installieren", text: "Warum Windows bzw. macOS warnt und wie du die Echtheit der Datei prüfst." },
    en: { label: "Warning during installation (German)", text: "Why Windows or macOS shows a warning and how to verify the download." },
  },
  "doku/datenschutz/": {
    de: { label: "Privacy policy (englisch)", text: "Verbindliche Datenschutzerklärung des Programms." },
    en: { label: "Privacy policy", text: "Which network connections the app makes and which data never leaves your computer." },
  },
  "doku/code-signing-policy/": {
    de: { label: "Code signing policy (englisch)", text: "Was signiert wird, wer welche Rolle hat und wie ein Release entsteht." },
    en: { label: "Code signing policy", text: "What is signed, who holds which role and how a release is built and approved." },
  },
  "doku/mitmachen/": {
    de: { label: "Mitmachen", text: "Für Entwicklerinnen und Entwickler: Aufbau, selbst bauen, Tests und Beitragsregeln." },
    en: { label: "Contributing (German)", text: "For developers: architecture, building from source, tests and contribution rules." },
  },
  "kontakt/": {
    de: { label: "Wie du uns erreichst", text: "Kontakt über GitHub, Sicherheitsmeldungen und Hinweise zum Betrieb dieser Website." },
    en: { label: "How to reach us (German)", text: "Contact via GitHub, reporting security issues and notes on running this website." },
  },
  "impressum/": {
    de: { label: "Impressum", text: "Anbieterkennzeichnung und Verantwortlicher für die Inhalte." },
    en: { label: "Legal notice (Impressum, German)", text: "Provider identification and person responsible for the content." },
  },
  "sitemap/": {
    de: { label: "Sitemap", text: "Diese Übersicht über alle Seiten." },
    en: { label: "Sitemap (German)", text: "This overview of all pages, in German." },
  },
  "en/": {
    de: { label: "English version", text: "Startseite auf Englisch: Download, Funktionen, Systemvoraussetzungen und Fragen." },
    en: { label: "Home", text: "Download, features, system requirements and FAQ." },
  },
  "en/sitemap/": {
    de: { label: "Sitemap (englisch)", text: "Diese Übersicht auf Englisch." },
    en: { label: "Sitemap", text: "This overview of all pages." },
  },
};

const SITEMAP_UI = {
  de: {
    urlPath: "sitemap/",
    title: "Sitemap – Code-Prüfer",
    description: "Alle Seiten der Website des Code-Prüfers auf einen Blick: Start, Download, Dokumentation, Kontakt und Impressum.",
    h1: "Sitemap",
    lead: "Alle Seiten dieser Website auf einen Blick. Unterseiten stehen eingerückt unter ihrer übergeordneten Seite.",
    navLabel: "Alle Seiten der Website",
    other: "englisch",
    crumbs: [["Start", ""], ["Sitemap", "sitemap/"]],
  },
  en: {
    urlPath: "en/sitemap/",
    title: "Sitemap – Code-Prüfer",
    description: "All pages of the Code-Prüfer website at a glance: home, download, documentation, contact and legal notice.",
    h1: "Sitemap",
    lead: "All pages of this website at a glance. Sub-pages are indented below their parent page. Most pages are in German; English ones are the home page, the privacy policy and the code signing policy.",
    navLabel: "All pages of the website",
    other: "German",
    crumbs: [["Home", "en/"], ["Sitemap", "en/sitemap/"]],
  },
};

/** Bricht ab, wenn SITEMAP_TEXT und die Seitenliste nicht zusammenpassen. */
export function checkSitemapText(pages, text = SITEMAP_TEXT) {
  const missing = pages.filter((p) => !(p in text));
  const stale = Object.keys(text).filter((p) => !pages.includes(p));
  const incomplete = Object.entries(text)
    .filter(([, t]) => !["de", "en"].every((l) => t[l]?.label && t[l]?.text))
    .map(([p]) => p);
  const why = [
    missing.length ? `ohne Eintrag: ${missing.map((p) => `/${p}`).join(", ")}` : "",
    stale.length ? `Eintrag ohne Seite: ${stale.map((p) => `/${p}`).join(", ")}` : "",
    incomplete.length ? `ohne Kurzname/-text in beiden Sprachen: ${incomplete.map((p) => `/${p}`).join(", ")}` : "",
  ].filter(Boolean);
  if (why.length) throw new Error(`SITEMAP_TEXT in scripts/build-site.mjs passt nicht zu den Seiten (${why.join("; ")})`);
}

/**
 * Baum der Seiten nach URL-Pfaden: Eltern-Seite ist die Seite mit dem
 * längsten Pfad, der Präfix des eigenen ist ("" ist die Wurzel). Für die
 * englische Fassung steht der englische Teilbaum (en/) als eigene Wurzel vorn.
 */
export function sitemapTree(pages, lang, order = Object.keys(SITEMAP_TEXT)) {
  const rank = (p) => (order.includes(p) ? order.indexOf(p) : order.length);
  const parentOf = (p) =>
    pages.filter((q) => q !== p && p.startsWith(q)).sort((a, b) => b.length - a.length)[0] ?? null;
  const node = (p) => ({
    path: p,
    children: pages
      .filter((q) => q !== p && parentOf(q) === p && !(lang === "en" && p === "" && q === "en/"))
      .sort((a, b) => rank(a) - rank(b))
      .map(node),
  });
  const roots = lang === "en" && pages.includes("en/") ? ["en/", ""] : [""];
  return roots.filter((p) => pages.includes(p)).map(node);
}

/** Inhalt der Sitemap-Seite. `pageLang`: Sprache jeder Seite (URL-Pfad -> de/en). */
function sitemapBody(lang, pages, pageLang) {
  const ui = SITEMAP_UI[lang];
  const root = rootFor(ui.urlPath);
  const renderNodes = (nodes, depth) => {
    const pad = "  ".repeat(depth * 2 + 6);
    return nodes
      .map(({ path: p, children }) => {
        const t = SITEMAP_TEXT[p][lang];
        const other = pageLang.get(p) !== lang;
        const current = p === ui.urlPath;
        const linkAttrs = [`href="${root}${p}"`, other ? `hreflang="${pageLang.get(p)}"` : "", current ? 'aria-current="page"' : ""]
          .filter(Boolean)
          .join(" ");
        const sub = children.length
          ? `\n${pad}  <ul>\n${renderNodes(children, depth + 1)}\n${pad}  </ul>`
          : "";
        return `${pad}<li>
${pad}  <div class="sitemap-entry">
${pad}    <a ${linkAttrs}>${escapeHtml(t.label)}</a>
${pad}    <span class="sitemap-path" aria-hidden="true">/${escapeHtml(p)}</span>
${pad}    <p>${escapeHtml(t.text)}</p>
${pad}  </div>${sub}
${pad}</li>`;
      })
      .join("\n");
  };
  return `    <div class="container">
      <div class="page">
        <h1>${escapeHtml(ui.h1)}</h1>
        <p class="lead">${escapeHtml(ui.lead)}</p>
        <nav class="sitemap" aria-label="${escapeHtml(ui.navLabel)}">
          <ul class="sitemap-tree">
${renderNodes(sitemapTree(pages, lang), 0)}
          </ul>
        </nav>
      </div>
    </div>`;
}

// ---------------------------------------------------------------------------

async function listHtml(dir, rel = "") {
  const out = [];
  for (const e of await readdir(dir, { withFileTypes: true })) {
    if (e.name.startsWith("_") || e.name.startsWith(".")) continue;
    const r = rel ? `${rel}/${e.name}` : e.name;
    if (e.isDirectory()) {
      if (r === "assets" || r === "img") continue;
      out.push(...(await listHtml(path.join(dir, e.name), r)));
    } else if (e.name.endsWith(".html")) out.push(r);
  }
  return out;
}

function parsePage(raw, file) {
  const m = raw.match(/^<!--\s*page:\s*(\{[\s\S]*?\})\s*-->\s*\n/);
  if (!m) throw new Error(`${file}: Kopfkommentar <!-- page: {...} --> fehlt`);
  return { meta: JSON.parse(m[1]), content: raw.slice(m[0].length) };
}

/**
 * Liefert eine Funktion, die zu Quelldateien das Datum (JJJJ-MM-TT) des
 * letzten Commits ermittelt. Ohne Git oder bei flacher Historie (Checkout mit
 * fetch-depth 1: jede Datei hätte das Datum des letzten Commits) gibt es kein
 * Datum; dann fehlt lastmod, statt falsch zu sein.
 */
function gitDates() {
  const git = (args) => execFileSync("git", args, { cwd: ROOT, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
  try {
    if (git(["rev-parse", "--is-shallow-repository"]) !== "false") return () => null;
  } catch {
    return () => null;
  }
  return (files) => {
    if (files.length === 0) return null;
    try {
      const d = git(["log", "-1", "--format=%cs", "--", ...files]);
      return /^\d{4}-\d{2}-\d{2}$/.test(d) ? d : null;
    } catch {
      return null;
    }
  };
}

async function write(rel, content) {
  const file = path.join(OUT, rel);
  await mkdir(path.dirname(file), { recursive: true });
  await writeFile(file, content);
}

export async function build() {
  const configured = await readVersion();
  const release = await resolveRelease(configured);
  // Ab hier: die veröffentlichte Version (Links, Anzeige, JSON-LD).
  const version = release.version;
  const vars = downloads(version, release.files);
  await rm(OUT, { recursive: true, force: true });
  await mkdir(OUT, { recursive: true });

  await cp(path.join(SRC, "assets"), path.join(OUT, "assets"), { recursive: true });
  await cp(path.join(SRC, "img"), path.join(OUT, "img"), { recursive: true });
  // App-Icon direkt aus src-tauri/icons (nicht doppelt im Repository).
  await cp(path.join(ROOT, "src-tauri/icons/64x64.png"), path.join(OUT, "img/icon.png"));
  await cp(path.join(ROOT, "src-tauri/icons/32x32.png"), path.join(OUT, "img/favicon.png"));
  await cp(path.join(ROOT, "src-tauri/icons/128x128@2x.png"), path.join(OUT, "img/apple-touch-icon.png"));
  await writeFile(path.join(OUT, ".nojekyll"), "");

  const pages = [];
  const verification = verificationMeta(JSON.parse(await readFile(path.join(SRC, "verification.json"), "utf8")));
  // Quelldateien je Seite (für lastmod in der Sitemap).
  const sources = new Map();
  // Sprache je Seite (für die Sitemap-Seiten).
  const pageLang = new Map();

  for (const rel of await listHtml(SRC)) {
    const { meta, content } = parsePage(await readFile(path.join(SRC, rel), "utf8"), `site/${rel}`);
    const urlPath = rel === "index.html" ? "" : rel.endsWith("/index.html") ? rel.slice(0, -"index.html".length) : rel;
    const absoluteRoot = rel === "404.html";
    const root = absoluteRoot ? SITE_PATH : rootFor(urlPath);
    const body = fillPlaceholders(content, { ...vars, root }, `site/${rel}`);
    const title = meta.fullTitle ? meta.title : `${meta.title} – Code-Prüfer`;
    const lang = meta.lang ?? "de";
    const home = rel === "index.html" || rel === "en/index.html";
    await write(
      rel,
      layout({
        urlPath,
        title,
        description: meta.description,
        lang,
        nav: meta.nav,
        body,
        version,
        alternates: home ? { de: "", en: "en/" } : null,
        absoluteRoot,
        noindex: absoluteRoot,
        script: body.includes("data-download"),
        jsonLd: home ? [softwareJsonLd({ lang, description: meta.description, version, vars })] : [],
        extraMeta: rel === "index.html" ? verification : [],
      }),
    );
    if (!absoluteRoot) {
      pages.push(urlPath);
      pageLang.set(urlPath, lang);
      sources.set(urlPath, home ? [`site/${rel}`, "src-tauri/tauri.conf.json"] : [`site/${rel}`]);
    }
  }

  await write(
    "doku/index.html",
    layout({
      urlPath: "doku/",
      title: "Dokumentation – Code-Prüfer",
      description: "Anleitung, Hinweise zur Installation, Datenschutz, Code signing policy und Informationen zum Mitmachen.",
      nav: "doku",
      body: docsIndexBody(),
      version,
      jsonLd: [breadcrumbJsonLd([["Start", ""], ["Doku", "doku/"]])],
    }),
  );
  pages.push("doku/");
  pageLang.set("doku/", "de");
  sources.set("doku/", ["scripts/build-site.mjs"]);

  for (const doc of DOCS) {
    const source = await readFile(path.join(ROOT, doc.src), "utf8");
    const rendered = renderMarkdown(source, doc);
    await write(
      `${doc.slug}index.html`,
      layout({
        urlPath: doc.slug,
        title: doc.pageTitle ?? `${rendered.h1} – Code-Prüfer`,
        description: doc.metaDescription ?? doc.description,
        lang: doc.lang,
        ui: "de",
        nav: "doku",
        body: docBody(doc, rendered, configured, version),
        version,
        script: true,
        jsonLd: [breadcrumbJsonLd([["Start", ""], ["Doku", "doku/"], [doc.title, doc.slug]])],
      }),
    );
    pages.push(doc.slug);
    pageLang.set(doc.slug, doc.lang);
    sources.set(doc.slug, [doc.src]);
  }

  // Sitemap für Besucher: aus derselben Seitenliste wie sitemap.xml, die
  // beiden Sitemap-Seiten eingeschlossen.
  const sitemapSources = [...new Set([...sources.values()].flat().filter((f) => f.startsWith("site/") || f.endsWith(".md")))];
  for (const lang of ["de", "en"]) {
    pages.push(SITEMAP_UI[lang].urlPath);
    pageLang.set(SITEMAP_UI[lang].urlPath, lang);
    sources.set(SITEMAP_UI[lang].urlPath, ["scripts/build-site.mjs", ...sitemapSources]);
  }
  checkSitemapText(pages);
  for (const lang of ["de", "en"]) {
    const ui = SITEMAP_UI[lang];
    await write(
      `${ui.urlPath}index.html`,
      layout({
        urlPath: ui.urlPath,
        title: ui.title,
        description: ui.description,
        lang,
        nav: "sitemap",
        body: sitemapBody(lang, pages, pageLang),
        version,
        alternates: { de: SITEMAP_UI.de.urlPath, en: SITEMAP_UI.en.urlPath },
        jsonLd: [breadcrumbJsonLd(ui.crumbs)],
      }),
    );
  }

  const urls = [...new Set(pages)].sort((a, b) => a.length - b.length || a.localeCompare(b));
  const dated = gitDates();
  await write(
    "sitemap.xml",
    `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${urls
  .map((u) => {
    const lastmod = dated(sources.get(u) ?? []);
    return `  <url><loc>${escapeHtml(new URL(u, SITE_URL).href)}</loc>${lastmod ? `<lastmod>${lastmod}</lastmod>` : ""}</url>`;
  })
  .join("\n")}
</urlset>
`,
  );
  await write("robots.txt", `User-agent: *\nAllow: /\n\nSitemap: ${SITE_URL}sitemap.xml\n`);

  for (const f of ["img/og-image.png"]) {
    if (!(await stat(path.join(OUT, f)).catch(() => null))) throw new Error(`${f} fehlt (scripts/site-screenshots.mjs)`);
  }
  const note = version === configured ? "" : `; konfiguriert ${configured}, noch nicht veröffentlicht`;
  const checked = release.source === "configured" ? " (ungeprüft, GitHub nicht erreichbar)" : "";
  console.log(`Website gebaut: ${path.relative(ROOT, OUT)}/ (${urls.length} Seiten, Version ${version}${checked}${note})`);
  for (const rel of await listHtml(SRC)) {
    const lines = findUnfinished(await readFile(path.join(SRC, rel), "utf8"));
    if (lines.length) {
      console.warn(`Achtung: site/${rel} enthält noch ${UNFINISHED_MARK} …]] (Zeile ${lines.join(", ")}); npm run check:site schlägt fehl, bis die Angaben eingetragen sind.`);
    }
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  build().catch((err) => {
    console.error(err instanceof Error ? err.message : err);
    process.exit(1);
  });
}
