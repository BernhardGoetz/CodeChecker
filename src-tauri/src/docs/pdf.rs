//! Text layer of PDF files (pure Rust, `pdf-extract` on top of `lopdf`).
//!
//! Pages without a usable text layer (scans) are detected here; their OCR
//! happens in [`super::ocr`].
//!
//! Both crates do not limit their work on hostile files (decompression
//! bombs, self-referencing XObjects); [`load`] therefore runs the checks of
//! [`super::pdf_guard`] first, and the whole import runs in the
//! memory- and time-limited worker process ([`super::worker`]).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};

use pdf_extract::{Document, MediaBox, OutputDev, OutputError, Transform};

use super::{DocsError, MAX_PAGES};

/// A page with fewer non-whitespace characters than this counts as scanned.
pub const MIN_TEXT_CHARS: usize = 50;

/// Text layer of every page (index 0 = page 1). `None`: the page could not
/// be read.
#[derive(Debug)]
pub struct PdfText {
    pub pages: Vec<Option<String>>,
}

fn damaged(detail: impl std::fmt::Display) -> DocsError {
    DocsError::Invalid(format!(
        "Die PDF-Datei konnte nicht gelesen werden ({detail}). Ist sie beschädigt?"
    ))
}

/// Runs `f` and turns a panic of the PDF crates into an error message.
fn guarded<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|p| {
        p.downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| p.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "interner Fehler".into())
    })
}

/// Debug self-test of the worker only: skips the [`super::pdf_guard`]
/// checks, so tests can show that the worker's limits alone contain the
/// audit PoCs.
static SKIP_GUARD: AtomicBool = AtomicBool::new(false);

pub(crate) fn skip_guard_for_self_test() {
    if cfg!(debug_assertions) {
        SKIP_GUARD.store(true, Ordering::SeqCst);
    }
}

fn guard_enabled() -> bool {
    !(cfg!(debug_assertions) && SKIP_GUARD.load(Ordering::SeqCst))
}

/// Loads (and, with an empty password, decrypts) the document and checks
/// the page limit and [`super::pdf_guard`] before any text is extracted.
pub fn load(bytes: &[u8]) -> Result<Document, DocsError> {
    let limits = super::pdf_guard::LIMITS;
    if guard_enabled() {
        super::pdf_guard::check_raw(bytes, &limits)?;
    }
    let mut doc = guarded(|| Document::load_mem(bytes))
        .map_err(damaged)?
        .map_err(damaged)?;
    if doc.is_encrypted() {
        // Many PDFs are "encrypted" with an empty user password (only
        // printing/copying restricted); those can be read.
        let ok = guarded(|| doc.decrypt("").is_ok()).unwrap_or(false);
        if !ok {
            return Err(DocsError::Invalid(
                "Die PDF-Datei ist mit einem Passwort geschützt. Bitte eine ungeschützte Fassung \
                 hochladen."
                    .into(),
            ));
        }
    }
    let pages = doc.get_pages().len();
    if pages == 0 {
        return Err(damaged("keine Seiten"));
    }
    if pages > MAX_PAGES {
        return Err(DocsError::TooManyPages(pages));
    }
    if guard_enabled() {
        guarded(|| super::pdf_guard::check_document(&doc, &limits)).map_err(damaged)??;
    }
    Ok(doc)
}

pub fn page_count(doc: &Document) -> usize {
    doc.get_pages().len()
}

/// A gap inside one string of at least this many font sizes (ems) becomes
/// a space (see [`TextOutput`]). Word gaps there are about a space wide
/// (0.25–0.45 em); letter spacing of headings stays below.
const INNER_GAP_EMS: f64 = 0.2;

/// Plain text of a page: the rules of `pdf_extract::PlainTextOutput`
/// (line break when the baseline moves, space for a gap between two
/// strings), plus spaces for gaps *inside* a string.
///
/// `PlainTextOutput` only looks at the position of the first character of
/// each string (`Tj`, or a part of a `TJ` array). PDFs from iOS/macOS
/// (Quartz) often draw several words as one string and make the gaps with
/// character spacing (`Tc`, e.g. `0.43 Tc [(:F) 429 (ü) …] TJ` for
/// „: Für“); there the spaces were lost („solles“, „Betragzur“).
struct TextOutput<'a> {
    out: &'a mut String,
    /// Height of the media box (PDF y grows upwards, ours downwards).
    page_height: f64,
    last_end: f64,
    last_y: f64,
    first_char: bool,
}

impl<'a> TextOutput<'a> {
    fn new(out: &'a mut String) -> Self {
        TextOutput {
            out,
            page_height: 0.0,
            last_end: 100_000.0,
            last_y: 0.0,
            first_char: false,
        }
    }

    fn ends_with_whitespace(&self) -> bool {
        self.out.chars().next_back().is_none_or(char::is_whitespace)
    }
}

impl OutputDev for TextOutput<'_> {
    fn begin_page(
        &mut self,
        _page_num: u32,
        media_box: &MediaBox,
        _art_box: Option<(f64, f64, f64, f64)>,
    ) -> Result<(), OutputError> {
        self.page_height = media_box.ury - media_box.lly;
        Ok(())
    }

    fn end_page(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn output_character(
        &mut self,
        trm: &Transform,
        width: f64,
        _spacing: f64,
        font_size: f64,
        char: &str,
    ) -> Result<(), OutputError> {
        let (x, y) = (trm.m31, self.page_height - trm.m32);
        // The vector (font_size, font_size) in device space; the side of
        // the square with the same area is the effective font size.
        let size_x = font_size * (trm.m11 + trm.m21);
        let size_y = font_size * (trm.m12 + trm.m22);
        let font_size = (size_x * size_y).sqrt();
        if self.first_char {
            // As PlainTextOutput.
            if (y - self.last_y).abs() > font_size * 1.5 {
                self.out.push('\n');
            }
            if x < self.last_end && (y - self.last_y).abs() > font_size * 0.5 {
                self.out.push('\n');
            }
            if x > self.last_end + font_size * 0.1 {
                self.out.push(' ');
            }
        } else if x > self.last_end + font_size * INNER_GAP_EMS
            && (y - self.last_y).abs() <= font_size * 0.5
            && !char.chars().all(char::is_whitespace)
            && !self.ends_with_whitespace()
        {
            self.out.push(' ');
        }
        self.out.push_str(char);
        self.first_char = false;
        self.last_y = y;
        self.last_end = x + width * font_size;
        Ok(())
    }

    fn begin_word(&mut self) -> Result<(), OutputError> {
        self.first_char = true;
        Ok(())
    }

    fn end_word(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_line(&mut self) -> Result<(), OutputError> {
        Ok(())
    }
}

/// Text layer of page `number` (1-based); `None` if it cannot be read.
pub fn page_text(doc: &Document, number: u32) -> Option<String> {
    guarded(|| {
        let mut s = String::new();
        let mut output = TextOutput::new(&mut s);
        pdf_extract::output_doc_page(doc, &mut output, number).map(|_| s)
    })
    .ok()?
    .ok()
}

pub fn extract(bytes: &[u8]) -> Result<PdfText, DocsError> {
    let doc = load(bytes)?;
    let pages = (1..=page_count(&doc) as u32)
        .map(|n| page_text(&doc, n))
        .collect();
    Ok(PdfText { pages })
}

/// Whether a page's text layer is too thin to be the real content.
pub fn needs_ocr(text: Option<&str>) -> bool {
    text.map_or(0, |t| t.chars().filter(|c| !c.is_whitespace()).count()) < MIN_TEXT_CHARS
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Builds a small, valid PDF: one page per entry, each line of the
    /// entry as a Helvetica text line. An empty entry gives a page without
    /// text (like a scan).
    pub(crate) fn pdf(pages: &[&str]) -> Vec<u8> {
        let streams: Vec<String> = pages
            .iter()
            .map(|text| {
                let mut stream = String::new();
                if !text.is_empty() {
                    stream.push_str("BT /F1 12 Tf 14 TL 72 760 Td\n");
                    for line in text.lines() {
                        let escaped = line
                            .replace('\\', "\\\\")
                            .replace('(', "\\(")
                            .replace(')', "\\)");
                        stream.push_str(&format!("({escaped}) Tj T*\n"));
                    }
                    stream.push_str("ET\n");
                }
                stream
            })
            .collect();
        pdf_from_streams(&streams)
    }

    /// Builds a small, valid PDF with one page per content stream; the
    /// font `/F1` is Helvetica (WinAnsi).
    pub(crate) fn pdf_from_streams(streams: &[String]) -> Vec<u8> {
        let n = streams.len();
        // Objects: 1 catalog, 2 pages, 3 font, then per page: page + content.
        let mut objects: Vec<String> = Vec::new();
        let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 4 + 2 * i)).collect();
        objects.push("<< /Type /Catalog /Pages 2 0 R >>".into());
        objects.push(format!(
            "<< /Type /Pages /Kids [{}] /Count {n} >>",
            kids.join(" ")
        ));
        objects.push(
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
                .into(),
        );
        for (i, stream) in streams.iter().enumerate() {
            objects.push(format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] \
                 /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                5 + 2 * i
            ));
            objects.push(format!(
                "<< /Length {} >>\nstream\n{stream}endstream",
                stream.len()
            ));
        }
        let mut out = String::from("%PDF-1.4\n");
        let mut offsets = Vec::new();
        for (i, obj) in objects.iter().enumerate() {
            offsets.push(out.len());
            out.push_str(&format!("{} 0 obj\n{obj}\nendobj\n", i + 1));
        }
        let xref = out.len();
        out.push_str(&format!(
            "xref\n0 {}\n0000000000 65535 f \n",
            objects.len() + 1
        ));
        for o in offsets {
            out.push_str(&format!("{o:010} 00000 n \n"));
        }
        out.push_str(&format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        ));
        out.into_bytes()
    }

    const TASK: &str =
        "Aufgabe: Lies eine Zahl n ein und gib n*n aus.\nBeispiel: Eingabe 3 ergibt Ausgabe 9.";

    #[test]
    fn text_layer_per_page() {
        let text = extract(&pdf(&[TASK, "", "kurz"])).unwrap();
        assert_eq!(text.pages.len(), 3);
        let p1 = text.pages[0].as_deref().unwrap();
        assert!(p1.contains("Lies eine Zahl n ein"), "{p1:?}");
        assert!(p1.contains("Eingabe 3 ergibt Ausgabe 9"), "{p1:?}");
        assert!(!needs_ocr(text.pages[0].as_deref()));
        // Empty and nearly empty pages are treated as scans.
        assert!(needs_ocr(text.pages[1].as_deref()));
        assert!(needs_ocr(text.pages[2].as_deref()));
        assert!(needs_ocr(None));
    }

    /// Lines as iOS/macOS (Quartz) writes them: font size 1, scaled by the
    /// text matrix, every glyph with character spacing (`Tc`) that the
    /// next `TJ` number takes back – except at a word gap, which then lies
    /// inside one string (`(:F)`, `(nS)`).
    #[test]
    fn gaps_inside_a_string_become_spaces() {
        let stream = "BT 12 0 0 12 72 700 Tm /F1 1 Tf 0.4 Tc \
             [(H) 400 (i) 400 (n) 400 (w) 400 (e) 400 (i) 400 (s) 400 (:F) 400 (\\374) 400 (r) \
             400 (b) 400 (a) 400 (l) 400 (a) 400 (n) 400 (c) 400 (e)] TJ ET\n\
             BT 12 0 0 12 72 680 Tm /F1 1 Tf 0.4 Tc \
             [(e) 400 (i) 400 (nS) 400 (t) 400 (r) 400 (i) 400 (n) 400 (g)] TJ ET\n\
             BT 12 0 0 12 72 660 Tm /F1 1 Tf 0.4 Tc \
             [(d) 400 (i) 400 (e) -1 (e) 400 (i) 400 (n) 400 (e)] TJ ET\n";
        let text = extract(&pdf_from_streams(&[stream.to_string()])).unwrap();
        let text = text.pages[0].as_deref().unwrap();
        assert!(text.contains("Hinweis: Für"), "{text:?}");
        assert!(text.contains("ein String"), "{text:?}");
        assert!(text.contains("die eine"), "{text:?}");
    }

    /// Ordinary text layers do not change: no spaces inside words, slight
    /// letter spacing stays one word, word spacing (`Tw`) on real spaces
    /// gives no second space, gaps between strings stay spaces.
    #[test]
    fn ordinary_text_keeps_its_spaces() {
        let stream = "BT /F1 12 Tf 72 700 Td (Normaler Text, keine Extras.) Tj ET\n\
             BT /F1 12 Tf 72 680 Td 0.6 Tc (Titel) Tj ET\n\
             BT /F1 12 Tf 72 660 Td 4 Tw (Blocksatz mit Wortabstand) Tj ET\n\
             BT /F1 12 Tf 72 640 Td [(Zwei) -400 (Teile)] TJ ET\n";
        let text = extract(&pdf_from_streams(&[stream.to_string()])).unwrap();
        let lines: Vec<&str> = text.pages[0]
            .as_deref()
            .unwrap()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        assert_eq!(
            lines,
            [
                "Normaler Text, keine Extras.",
                "Titel",
                "Blocksatz mit Wortabstand",
                "Zwei Teile"
            ]
        );
    }

    #[test]
    fn too_many_pages_are_rejected() {
        let pages = vec!["x"; MAX_PAGES + 1];
        let e = extract(&pdf(&pages)).unwrap_err().to_string();
        assert!(e.contains("21 Seiten"), "{e}");
        assert!(extract(&pdf(&vec!["x"; MAX_PAGES])).is_ok());
    }

    #[test]
    fn garbage_gives_german_error() {
        let e = extract(b"%PDF-1.4\nkaputt").unwrap_err().to_string();
        assert!(e.contains("PDF-Datei konnte nicht gelesen werden"), "{e}");
        // Truncated file.
        let full = pdf(&[TASK]);
        let e = extract(&full[..full.len() / 2]).unwrap_err().to_string();
        assert!(e.contains("PDF-Datei"), "{e}");
    }

    #[test]
    fn hostile_pdfs_are_rejected_before_extraction() {
        use crate::docs::pdf_guard::tests::{bomb_pdf, recursive_pdf};
        let e = extract(&recursive_pdf()).unwrap_err().to_string();
        assert!(
            e.starts_with("Das PDF konnte nicht sicher gelesen werden"),
            "{e}"
        );
        // 200 MiB of spaces in a 200 KB file (the real limit is 128 MiB).
        let e = extract(&bomb_pdf(200)).unwrap_err().to_string();
        assert!(e.contains("extrem stark komprimierte Daten"), "{e}");
    }

    #[test]
    fn panics_become_errors() {
        let r: Result<(), String> = guarded(|| panic!("boom"));
        assert_eq!(r.unwrap_err(), "boom");
    }
}
