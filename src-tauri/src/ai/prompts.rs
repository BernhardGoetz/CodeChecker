//! Prompts and JSON schemas for the test generation pipeline, and robust
//! extraction of code from model answers. Prompts are English (more
//! reliable with Qwen2.5-Coder); the task text is passed on unchanged.
//!
//! Every step of the test generation starts with the same system prompt
//! ([`COMMON_SYSTEM`]) and the task text ([`shared_prefix`]); the step's
//! rules follow under [`INSTRUCTIONS_HEADING`] ([`task_messages`]). So
//! llama-server takes the shared start from its prompt cache instead of
//! processing the task text again for every step (issue #47).

use serde_json::{json, Value};

use super::llama::ChatMessage;
use crate::runner::template::{
    placeholder_kind, OutputTemplate, PlaceholderKind, MAX_PLACEHOLDERS, MAX_TEMPLATES,
};

/// Upper bound for examples taken from the task sheet.
pub const MAX_EXAMPLES: usize = 5;
/// Upper bound for generated test inputs.
pub const MAX_INPUTS: usize = 10;
/// Longest input/output format description of the structure step.
pub const MAX_FORMAT_CHARS: usize = 300;

/// How a Java solution reads its input (or that it reads none).
fn java_input_rule(no_input: bool) -> &'static str {
    if no_input {
        "The program reads no input: never use `java.util.Scanner`, \
         `java.io.BufferedReader` or System.in."
    } else {
        "Read the input with `java.util.Scanner` or `java.io.BufferedReader` from \
         System.in. Never print a prompt before reading input (no \
         `System.out.print(\"Zahl eingeben: \")`) – prompts would end up in the output."
    }
}

/// How a Python solution reads its input (or that it reads none).
fn python_input_rule(no_input: bool) -> &'static str {
    if no_input {
        "The program reads no input: never call `input()` and never read `sys.stdin`."
    } else {
        "Read the input from standard input (`input()` or `sys.stdin`). Never pass a prompt \
         string to `input()` – prompts would end up in the output."
    }
}

/// `class_name`: Java class named by the task ([`class_name_from_task`]),
/// else `Main`. `no_input`: the task reads no input (fixed values).
fn language_rules(language: &str, class_name: Option<&str>, no_input: bool) -> String {
    let base = match language {
        "java" => {
            let class = class_name.unwrap_or(crate::runner::java::DEFAULT_CLASS);
            format!(
                "Write Java 25. Put everything into `public class {class}` with \
                 `public static void main(String[] args)` (the file is {class}.java), no \
                 package declaration, no other class with a main method, only the standard \
                 library. {}",
                java_input_rule(no_input)
            )
        }
        _ => format!(
            "Write Python 3.15 using only the standard library. {}",
            python_input_rule(no_input)
        ),
    };
    format!("{base} {FIXED_VALUES_RULE}")
}

/// Language part of a multi-file program's solution (1.2.0): every class
/// or module in its own file, one start (Python: `start`, see
/// [`super::multi_file::FileLayout::python_start`]).
fn multi_language_rules(language: &str, no_input: bool, start: &str) -> String {
    let base = match language {
        "java" => format!(
            "Write Java 25, only the standard library. Put every class into its own file named \
             after the class (`public class Punkt` in `Punkt.java`). A class in a package lies \
             in the package's folder and starts with its package declaration (`package bank;` \
             in `bank/Konto.java`); classes of other packages are imported. Exactly one class \
             has `public static void main(String[] args)`. {}",
            java_input_rule(no_input)
        ),
        _ => format!(
            "Write Python 3.15 using only the standard library. Put every module into its own \
             file; a package is a folder with an `__init__.py`. The program starts with \
             `{start}` in the top folder, which imports the other modules (e.g. `from \
             geometrie.punkt import Punkt`){}; the other modules only define classes, \
             functions and constants. {}",
            if start == crate::runner::python::DEFAULT_START {
                ""
            } else {
                " and runs its code under `if __name__ == \"__main__\":`"
            },
            python_input_rule(no_input)
        ),
    };
    format!("{base} {FIXED_VALUES_RULE}")
}

/// Rule for tasks with fixed values (regression „Aufgabe 2.2 Time“: the
/// solutions read the given time from standard input).
pub const FIXED_VALUES_RULE: &str = "If the task gives fixed values (e.g. \"the time is \
15:17:51\", \"assign the values … to the variables …\") and does not ask for input, write \
these values as constants or variable assignments in the code and read nothing from \
standard input.";

/// Well-known JDK classes that task sheets mention ("Verwenden Sie die
/// Klasse Scanner") – never the class to write.
const JDK_CLASSES: &[&str] = &[
    "ArrayList",
    "Arrays",
    "BigDecimal",
    "BigInteger",
    "Boolean",
    "BufferedReader",
    "Character",
    "Collections",
    "Comparable",
    "Comparator",
    "Double",
    "Exception",
    "File",
    "Files",
    "HashMap",
    "HashSet",
    "InputStreamReader",
    "Integer",
    "Iterator",
    "LinkedList",
    "List",
    "LocalDate",
    "LocalDateTime",
    "LocalTime",
    "Long",
    "Map",
    "Math",
    "Object",
    "Optional",
    "Path",
    "Random",
    "Scanner",
    "Set",
    "Stream",
    "String",
    "StringBuilder",
    "System",
    "Thread",
    "TreeMap",
];

/// German nouns that follow "Klasse" without being a class name ("in der
/// Klasse Methoden ergänzen"); only checked for unquoted names.
pub(crate) const GERMAN_NOUNS: &[&str] = &[
    "Attribute",
    "Datei",
    "Eigenschaften",
    "Felder",
    "Instanzen",
    "Konstruktor",
    "Konstruktoren",
    "Methode",
    "Methoden",
    "Objekte",
    "Variablen",
    "Werte",
];

/// A plausible class name: ASCII Java identifier with a capital first
/// letter, not a JDK class.
pub(crate) fn plausible_class(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && name.len() <= 64
        && !JDK_CLASSES.contains(&name)
}

pub(crate) const QUOTES: &[char] = &['`', '"', '\'', '„', '“', '”', '‚', '‘', '’', '»', '«', '*'];

/// The Java class an exercise sheet asks for, e.g. „Öffnen Sie die
/// bereitgestellte Java-Klasse `Time`“ → `Time`. Conservative: recognised
/// are `<Name>.java`, `class <Name>` and „Klasse <Name>“ (also
/// „Java-Klasse“, „Hauptklasse“, with or without quotes), in this order of
/// priority; the name must be a plausible class name. If the strongest
/// pattern yields different names, the result is `None` (→ `Main`). Pure.
pub fn class_name_from_task(task: &str) -> Option<String> {
    let words: Vec<&str> = task.split_whitespace().collect();
    let mut by_file = Vec::new();
    let mut by_class = Vec::new();
    let mut by_klasse = Vec::new();
    for (i, w) in words.iter().enumerate() {
        // `Time.java`, „Time.java“, (Time.java)
        let bare = w.trim_matches(|c: char| QUOTES.contains(&c) || "()[],;:!?".contains(c));
        let bare = bare.strip_suffix('.').unwrap_or(bare);
        if let Some(stem) = bare.strip_suffix(".java") {
            if plausible_class(stem) {
                by_file.push(stem.to_string());
            }
        }
        let Some(next) = words.get(i + 1) else {
            continue;
        };
        let quoted = next.starts_with(QUOTES);
        let name = next
            .trim_start_matches(QUOTES)
            .trim_end_matches(|c: char| QUOTES.contains(&c) || ".,;:!?)({<".contains(c));
        let name = name.strip_suffix(".java").unwrap_or(name);
        if !plausible_class(name) {
            continue;
        }
        if *w == "class" {
            by_class.push(name.to_string());
        } else if w.to_lowercase().ends_with("klasse") && (quoted || !GERMAN_NOUNS.contains(&name))
        {
            by_klasse.push(name.to_string());
        }
    }
    [by_file, by_class, by_klasse]
        .into_iter()
        .find(|names| !names.is_empty())
        .and_then(|names| {
            names
                .iter()
                .all(|n| *n == names[0])
                .then(|| names[0].clone())
        })
}

fn fence(language: &str) -> &'static str {
    match language {
        "java" => "java",
        _ => "python",
    }
}

/// German school grades in comparisons (1.2.0, KI-Benchmark
/// java-klassen-mehrdatei: all three solutions read „4 oder besser“ as
/// `note >= 4`, so the majority vote could not catch it). Only added to the
/// solution prompts of tasks that compare grades ([`compares_grades`]).
pub const GRADE_SCALE_HINT: &str = "German grades (Noten): 1 is the best grade and 5 (or 6) \
the worst, so a better grade is a smaller number. \"4 oder besser\" means grade <= 4, \
\"besser als 3\" means grade < 3, and the best grade is the smallest number.";

/// The task speaks of grades („Note“, „Noten“) and compares them („besser“,
/// „schlechter“, „beste“). Deterministic and narrow, so other tasks keep
/// their prompts byte for byte. Pure, unit-tested.
pub fn compares_grades(task_text: &str) -> bool {
    let grade = task_text.match_indices("Note").any(|(i, _)| {
        task_text[i + 4..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_lowercase() || c == 'n')
    });
    let lower = task_text.to_lowercase();
    grade
        && ["besser", "schlechter", "beste"]
            .iter()
            .any(|w| lower.contains(w))
}

/// [`GRADE_SCALE_HINT`] as the last context line of a solution prompt.
fn push_grade_hint(user: &mut String, task_text: &str) {
    if compares_grades(task_text) {
        user.push_str("\n\n");
        user.push_str(GRADE_SCALE_HINT);
    }
}

fn task_block(task_text: &str) -> String {
    format!("Task (verbatim from the exercise sheet):\n<<<\n{task_text}\n>>>")
}

// --- Shared prompt prefix ---------------------------------------------------

/// System prompt of every step of the test generation (structure,
/// solutions, repairs, inputs): byte-identical, so llama-server can take
/// the system prompt and the task text from its prompt cache instead of
/// processing them again for every step (issue #47). What a step has to
/// do follows the task text under [`INSTRUCTIONS_HEADING`].
pub const COMMON_SYSTEM: &str = "You are an expert programmer and work on programming \
exercises whose programs read from standard input and write to standard output. The user \
message starts with the task text, followed by the instructions for the current step under \
\"### Instructions\". Follow these instructions exactly.";

/// Heading between the shared task text and the instructions of a step.
pub const INSTRUCTIONS_HEADING: &str = "### Instructions";

/// Start of every step's prompt, identical in all steps: [`COMMON_SYSTEM`]
/// and the user message up to and including [`INSTRUCTIONS_HEADING`].
/// Only what follows differs between the steps. Public for the
/// remaining-time estimate (this part comes from the prompt cache).
pub fn shared_prefix(task_text: &str) -> String {
    format!("{}\n\n{INSTRUCTIONS_HEADING}\n", task_block(task_text))
}

/// Separator before a line of a step's context: an empty line after the
/// rules (`rules`: length of the instructions up to the end of the rules),
/// else a line break (format lines stay together).
fn context_separator(user: &str, rules: usize) -> &'static str {
    if user.len() == rules {
        "\n\n"
    } else {
        "\n"
    }
}

/// Messages of a step: [`COMMON_SYSTEM`], then one user message with the
/// [`shared_prefix`] (task text, heading) and the step's `instructions`
/// (rules, then what the step knows besides the task text).
pub fn task_messages(task_text: &str, instructions: &str) -> Vec<ChatMessage> {
    vec![
        ChatMessage::system(COMMON_SYSTEM),
        ChatMessage::user(format!("{}{instructions}", shared_prefix(task_text))),
    ]
}

/// The instructions of a step's messages contain `rules` (e.g.
/// [`STRUCTURE_RULES`], [`INPUTS_RULES`]): which step a request belongs to
/// (tests, benchmark).
pub fn is_step(messages: &[ChatMessage], rules: &str) -> bool {
    messages.first().is_some_and(|m| m.content == COMMON_SYSTEM)
        && messages.get(1).is_some_and(|m| {
            m.content
                .split_once(INSTRUCTIONS_HEADING)
                .is_some_and(|(_, instructions)| instructions.contains(rules))
        })
}

/// Characters of the shared start of every step's prompt ([`COMMON_SYSTEM`]
/// and [`shared_prefix`]), for the remaining-time estimate.
pub fn shared_prefix_chars(task_text: &str) -> usize {
    COMMON_SYSTEM.chars().count() + shared_prefix(task_text).chars().count()
}

// --- Step 1: structure ------------------------------------------------------

/// Instructions of the structure step (until 1.1.1 its system prompt; the
/// rules are unchanged).
pub const STRUCTURE_RULES: &str = "Analyse the programming exercise above. Extract:\n\
- inputFormat: how the input looks (one or two sentences; \"no input\" if the program \
reads nothing),\n\
- readsInput: true if the program reads standard input, false if it reads nothing,\n\
- inputConstraints: the limits the task states for the input (value ranges, sizes, allowed \
values or characters), e.g. \"1 <= n <= 1000, whole numbers\"; an empty string if the task \
states none. Never invent limits,\n\
- outputFormat: what exactly has to be printed (one or two sentences),\n\
- examples: every example input/output pair that is printed in the task text, copied \
character by character. Never invent, compute, complete or reformat examples. If the text \
contains no example, return an empty list. If an example has no input, use an empty \
string. Never put an output template (see below) into examples.\n\
- outputTemplates: output format templates, in which placeholder values stand in for the \
real values (e.g. \"12345678 seconds have passed\" when the task says 12345678 is only a \
placeholder, or \"<n>\"/\"X\"). text: the template copied character by character; \
placeholders: the placeholder tokens exactly as they appear in the text. A template spanning \
several consecutive lines is ONE template; never split it into one template per line. A \
template is not an example. Empty list if there is none. Do not repeat a template in \
examples; keep inputFormat and outputFormat short.\n\
- compareMode: \"float\" if the output contains decimal numbers where tiny rounding \
differences are acceptable, \"tokens\" if only the words/numbers matter and spacing or \
line breaks do not, otherwise \"lines\".\n\
Answer with JSON only.";

pub fn structure_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            // Short descriptions bound runaway answers. Examples and
            // templates stay unbounded: a cut-off one would not be verbatim.
            "inputFormat": { "type": "string", "maxLength": MAX_FORMAT_CHARS },
            "readsInput": { "type": "boolean" },
            "inputConstraints": { "type": "string", "maxLength": MAX_FORMAT_CHARS },
            "outputFormat": { "type": "string", "maxLength": MAX_FORMAT_CHARS },
            "examples": {
                "type": "array",
                "maxItems": MAX_EXAMPLES,
                "items": {
                    "type": "object",
                    "properties": {
                        "input": { "type": "string" },
                        "output": { "type": "string" }
                    },
                    "required": ["input", "output"]
                }
            },
            "outputTemplates": {
                "type": "array",
                "maxItems": MAX_TEMPLATES,
                "items": {
                    "type": "object",
                    "properties": {
                        "text": { "type": "string" },
                        "placeholders": {
                            "type": "array",
                            "maxItems": MAX_PLACEHOLDERS,
                            "items": { "type": "string" }
                        }
                    },
                    "required": ["text", "placeholders"]
                }
            },
            "compareMode": { "type": "string", "enum": ["lines", "tokens", "float"] }
        },
        "required": [
            "inputFormat",
            "readsInput",
            "inputConstraints",
            "outputFormat",
            "examples",
            "outputTemplates",
            "compareMode"
        ]
    })
}

pub fn structure_messages(task_text: &str) -> Vec<ChatMessage> {
    task_messages(task_text, STRUCTURE_RULES)
}

// --- Step 2: solutions ------------------------------------------------------

/// What the solution prompt knows about the task besides its text.
pub struct SolutionContext<'a> {
    pub input_format: &'a str,
    pub output_format: &'a str,
    pub examples: &'a [(String, String)],
    /// Verified output templates (format only, placeholder values).
    pub output_templates: &'a [OutputTemplate],
    /// Java: class named by the task ([`class_name_from_task`]), else `Main`.
    pub class_name: Option<&'a str>,
    /// The task reads no input: the solutions must use the given values.
    pub no_input: bool,
}

pub fn solution_messages(
    task_text: &str,
    language: &str,
    ctx: &SolutionContext,
) -> Vec<ChatMessage> {
    // Until 1.1.1 the system prompt; the rules are unchanged.
    let mut user = format!(
        "Solve the programming exercise with a complete, correct program. {} Print exactly \
         the required output and nothing else (no prompts, no explanations, no extra spaces). \
         Answer with exactly one ```{} code block containing the whole \
         program.{NO_COMMENTS_RULE}{}",
        language_rules(language, ctx.class_name, ctx.no_input),
        fence(language),
        // Only without input: with input it made the solutions worse
        // (KI-Benchmark 1.1.1, „parken“).
        if ctx.no_input { STEPS_RULE } else { "" }
    );
    push_solution_context(&mut user, task_text, ctx);
    push_grade_hint(&mut user, task_text);
    task_messages(task_text, &user)
}

/// The context of a solution prompt after its rules (input/output format,
/// examples, templates), the same for one and for several files.
fn push_solution_context(user: &mut String, task_text: &str, ctx: &SolutionContext) {
    let rules = user.len();
    if ctx.no_input {
        user.push_str(&format!("\n\n{NO_INPUT_NOTE}"));
        let fixed = fixed_values_block(task_text);
        if !fixed.is_empty() {
            user.push_str(&format!("\n\n{fixed}"));
        }
    } else if !ctx.input_format.trim().is_empty() {
        user.push_str(&format!("\n\nInput format: {}", ctx.input_format.trim()));
    }
    if !ctx.output_format.trim().is_empty() {
        let sep = context_separator(user, rules);
        user.push_str(&format!("{sep}Output format: {}", ctx.output_format.trim()));
    }
    for (i, (input, output)) in ctx.examples.iter().enumerate() {
        user.push_str(&format!(
            "\n\nExample {}\nInput:\n```\n{}\n```\nExpected output:\n```\n{}\n```",
            i + 1,
            input.trim_end(),
            output.trim_end()
        ));
    }
    let several = ctx.output_templates.len() > 1;
    if several {
        user.push_str(
            "\n\nThe sheet shows several output format templates. The output consists of one or \
             more of these blocks, in this order.",
        );
    }
    for t in ctx.output_templates {
        let tokens = t
            .placeholders
            .iter()
            .map(|p| format!("`{p}`"))
            .collect::<Vec<_>>()
            .join(", ");
        let print = if several {
            "Print this block in exactly this format where it applies"
        } else {
            "Print exactly this format"
        };
        user.push_str(&format!(
            "\n\nOutput format template (placeholders, not real values). Placeholders: {tokens}. \
             {print}, replace every placeholder by the real value your program computes, and keep \
             all other text unchanged:\n```\n{}\n```",
            t.text.trim_end()
        ));
        for p in &t.placeholders {
            if placeholder_kind(p) == PlaceholderKind::Integer {
                user.push_str(&format!(
                    "\nPlaceholder `{p}` stands for an integer: print it as a whole number \
                     without decimal places."
                ));
            }
        }
    }
}

/// Part of every solution prompt: code only, no comments and no
/// explanations (they made the answers long, up to the token limit; issue
/// #46). Named variables stay welcome: they carry the meaning instead.
pub const NO_COMMENTS_RULE: &str = " Write no comments and no explanations, only code. Keep the \
program short; give intermediate values descriptive variable names instead of commenting them.";

/// Part of the solution system prompt for a task without input: one short
/// label comment per required output line (the only exception to
/// [`NO_COMMENTS_RULE`]), every printed value in its own variable named
/// after its subtask, computed from named variables holding the values of
/// the task. Against solutions that print a variable of another subtask
/// (e.g. the duration instead of the end time). Until 1.1.1 the comment
/// also listed the values used; without any comment two of three solutions
/// of „time“ printed the variable of another subtask (KI-Benchmark
/// 1.1.2-e1), so the label stays.
pub const STEPS_RULE: &str = " Only exception to the comment rule: directly before computing \
each required output line, write one short comment with just its subtask label (e.g. `c)`) \
and what it prints, in at most eight words. Store every value from the task in its own named \
variable, copied exactly as written in the task. Compute every printed value in its own \
variable whose name says which required output line or subtask it answers; do not reuse a \
variable of another subtask unless the task says so.";

/// Heading of [`fixed_values_block`].
pub const FIXED_VALUES_HEADING: &str = "Fixed values stated in the task text (extracted \
automatically, in order of appearance; use exactly these numbers):";

/// Punctuation trimmed from the end of a word.
const TRAILING: &str = ",.;:!?)";

fn trim_trailing(w: &str) -> &str {
    w.trim_end_matches(|c: char| TRAILING.contains(c))
}

/// Time unit of a German word: Uhr, Stunde(n), Minute(n), Sekunde(n).
fn time_unit(w: &str) -> Option<&'static str> {
    match trim_trailing(w).to_lowercase().as_str() {
        "uhr" => Some("o'clock"),
        "stunde" | "stunden" | "std" => Some("hours"),
        "minute" | "minuten" | "min" => Some("minutes"),
        "sekunde" | "sekunden" | "sek" => Some("seconds"),
        _ => None,
    }
}

/// Other units a stated value may carry (lower case).
const OTHER_UNITS: &[&str] = &[
    "km", "m", "cm", "kg", "g", "liter", "euro", "€", "%", "prozent", "grad", "km/h",
];

/// A plain number („15“, „10,5“, „(3“): decimal comma becomes a point.
fn plain_number(w: &str) -> Option<String> {
    let w = trim_trailing(w.trim_start_matches('('));
    let ok = w.chars().next().is_some_and(|c| c.is_ascii_digit())
        && w.chars()
            .all(|c| c.is_ascii_digit() || c == ',' || c == '.')
        && w.chars().filter(|c| *c == ',' || *c == '.').count() <= 1
        && !w.ends_with([',', '.']);
    ok.then(|| w.replace(',', "."))
}

/// Lines of the task without the blocks that follow a line ending with
/// „:“ (output formats, examples, templates: their numbers are placeholders
/// or example values, not given values). Such a block ends at an empty
/// line, an enumerated line („c)“, „2.“) or a line longer than 80 characters
/// (running text).
fn lines_outside_format_blocks(text: &str) -> Vec<&str> {
    let mut kept = Vec::new();
    let mut in_block = false;
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            in_block = false;
            continue;
        }
        // „c) …“, „2. …“: up to two letters or digits, „)“ or „.“, a space.
        let head: Vec<char> = t.chars().take(4).collect();
        let enumerated = (1..=2).any(|k| {
            head.len() > k + 1
                && head[..k].iter().all(|c| c.is_ascii_alphanumeric())
                && matches!(head[k], ')' | '.')
                && head[k + 1].is_whitespace()
        });
        if in_block && (t.chars().count() > 80 || enumerated) {
            in_block = false;
        }
        if !in_block {
            kept.push(t);
        }
        if t.ends_with(':') {
            in_block = true;
        }
    }
    kept
}

/// Values the task text states, found by rules (no model): runs of number
/// plus time unit („15 Uhr, 17 Minuten und 51 Sekunden“, also a single
/// „437 Minuten“), joined by commas or „und“, and other numbers with a unit
/// (km, kg, Euro, %, …). Format and example blocks are skipped (see
/// [`lines_outside_format_blocks`]). Empty if nothing was found.
///
/// The 7B model read „15 Uhr, 17 Minuten und 51 Sekunden“ as 17:51:00 in
/// every solution alike, which no majority vote can correct (KI-Benchmark
/// 1.1.1); given as numbers, the values are copied correctly.
pub fn fixed_values_block(text: &str) -> String {
    let kept = lines_outside_format_blocks(text).join("\n");
    let words: Vec<&str> = kept.split_whitespace().collect();
    let mut lines: Vec<String> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        // A run of number + time unit, each unit at most once.
        let mut j = i;
        let mut parts: Vec<(String, &str)> = Vec::new();
        while let (Some(n), Some(u)) = (
            words.get(j).and_then(|w| plain_number(w)),
            words.get(j + 1).and_then(|w| time_unit(w)),
        ) {
            if parts.iter().any(|p| p.1 == u) {
                break;
            }
            parts.push((n, u));
            j += 2;
            if words.get(j) == Some(&"und") {
                j += 1;
            }
        }
        if !parts.is_empty() {
            let quote = trim_trailing(&words[i..j].join(" ")).to_string();
            let quote = quote.strip_suffix(" und").unwrap_or(&quote).to_string();
            let desc = parts
                .iter()
                .map(|(n, u)| match *u {
                    "o'clock" => format!("hours = {n}"),
                    u => format!("{u} = {n}"),
                })
                .collect::<Vec<_>>()
                .join(", ");
            let clock = match parts.as_slice() {
                [(h, "o'clock"), (m, "minutes"), (s, "seconds")] => {
                    format!(" (clock time {h:0>2}:{m:0>2}:{s:0>2})")
                }
                _ => String::new(),
            };
            lines.push(format!("- \"{quote}\": {desc}{clock}"));
            i = j;
            continue;
        }
        if let (Some(n), Some(unit)) = (plain_number(words[i]), words.get(i + 1)) {
            let unit = trim_trailing(unit);
            if OTHER_UNITS.contains(&unit.to_lowercase().as_str()) {
                lines.push(format!(
                    "- \"{} {unit}\": {n} {}",
                    trim_trailing(words[i]),
                    unit.to_lowercase()
                ));
                i += 2;
                continue;
            }
        }
        i += 1;
    }
    if lines.is_empty() {
        return String::new();
    }
    format!("{FIXED_VALUES_HEADING}\n{}", lines.join("\n"))
}

/// Start of a solution answer (written into the prompt): the model
/// continues inside the code block.
pub fn code_prefill(language: &str) -> String {
    format!("```{}\n", fence(language))
}

/// Generation stops at the closing fence: nothing after the code.
pub const CODE_STOP: &str = "\n```";

/// How a solution answer is written: one code block (every task until
/// 1.1.2 and every single-file task) or one code block per file (a task
/// asking for several files, see [`super::multi_file`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SolutionFormat {
    #[default]
    Single,
    Files,
}

/// The answer sentence of a follow-up: `what` is „complete corrected
/// program“ or „complete program“.
fn answer_sentence(format: SolutionFormat, language: &str, what: &str) -> String {
    match format {
        SolutionFormat::Single => format!(
            "Answer with the {what} in exactly one ```{} code block.",
            fence(language)
        ),
        SolutionFormat::Files => format!(
            "Answer with all files of the {what}, one ```{} code block per file, each starting \
             with its `{} File:` line.",
            fence(language),
            comment_marker(language)
        ),
    }
}

/// Follow-up after a failed compile: the previous answer plus the
/// compiler message (truncated).
pub fn repair_messages(
    conversation: Vec<ChatMessage>,
    previous_answer: &str,
    compiler_output: &str,
    language: &str,
) -> Vec<ChatMessage> {
    repair_messages_in(
        conversation,
        previous_answer,
        compiler_output,
        language,
        SolutionFormat::Single,
    )
}

/// [`repair_messages`] for an answer in `format`.
pub fn repair_messages_in(
    mut conversation: Vec<ChatMessage>,
    previous_answer: &str,
    compiler_output: &str,
    language: &str,
    format: SolutionFormat,
) -> Vec<ChatMessage> {
    let mut errors: String = compiler_output.chars().take(2000).collect();
    if errors.trim().is_empty() {
        errors = "(no compiler message)".into();
    }
    conversation.push(ChatMessage::assistant(previous_answer));
    conversation.push(ChatMessage::user(format!(
        "The program does not compile:\n```\n{}\n```\nFix the error. {}",
        errors.trim_end(),
        answer_sentence(format, language, "complete corrected program")
    )));
    conversation
}

/// Longest error excerpt in [`runtime_repair_messages_in`] (characters, the
/// end of the message: Python and Java name the error in the last lines).
pub const RUNTIME_ERROR_CHARS: usize = 1500;

/// Follow-up after a program compiled but stopped with an error that does
/// not depend on the input (`NameError`, missing import, class not found –
/// see `pipeline::startup_error`) on every example: the previous answer
/// plus the end of the error message (German meaning: „Das Programm
/// bricht mit diesem Fehler ab, bei jeder Eingabe; behebe den Fehler“).
pub fn runtime_repair_messages_in(
    mut conversation: Vec<ChatMessage>,
    previous_answer: &str,
    error_output: &str,
    language: &str,
    format: SolutionFormat,
) -> Vec<ChatMessage> {
    let chars: Vec<char> = error_output.trim().chars().collect();
    let error: String = chars[chars.len().saturating_sub(RUNTIME_ERROR_CHARS)..]
        .iter()
        .collect();
    let error = if error.trim().is_empty() {
        "(no error message)".to_string()
    } else {
        error
    };
    conversation.push(ChatMessage::assistant(previous_answer));
    conversation.push(ChatMessage::user(format!(
        "The program compiles, but it stops with this error before it does its work, \
         whatever the input:\n```\n{}\n```\nFix the error. {}",
        error.trim_end(),
        answer_sentence(format, language, "complete corrected program")
    )));
    conversation
}

/// Repair hint for a solution answer cut off at the token limit (German
/// meaning: „Die Antwort war zu lang; schreibe das Programm kürzer“).
pub const TRUNCATED_REPAIR: &str = "The answer was too long and was cut off before the program \
was complete. Write the program shorter: no comments, no explanations, no unused code.";

/// Follow-up after a solution answer was cut off at the token limit: the
/// cut-off answer plus [`TRUNCATED_REPAIR`] (it was not compiled).
pub fn truncated_repair_messages(
    conversation: Vec<ChatMessage>,
    previous_answer: &str,
    language: &str,
) -> Vec<ChatMessage> {
    truncated_repair_messages_in(
        conversation,
        previous_answer,
        language,
        SolutionFormat::Single,
    )
}

/// [`truncated_repair_messages`] for an answer in `format`.
pub fn truncated_repair_messages_in(
    mut conversation: Vec<ChatMessage>,
    previous_answer: &str,
    language: &str,
    format: SolutionFormat,
) -> Vec<ChatMessage> {
    conversation.push(ChatMessage::assistant(previous_answer));
    conversation.push(ChatMessage::user(format!(
        "{TRUNCATED_REPAIR} {}",
        answer_sentence(format, language, "complete program")
    )));
    conversation
}

/// Part of the solution prompt for a task without input.
pub const NO_INPUT_NOTE: &str = "This program reads no input. Use the values given in the task \
as constants in the code; do not read anything from standard input.";

/// Repair hint for a solution that read input although the task reads
/// none (German meaning: „Die Aufgabe liest keine Eingabe; verwende die
/// vorgegebenen Werte“).
pub const NO_INPUT_REPAIR: &str = "The program reads input, but the task reads no input: it \
crashed, waited for input or printed something different when run without input. Use the \
values given in the task as constants in the code and remove every read from standard input.";

/// Follow-up after a solution read input although the task reads none.
pub fn no_input_repair_messages(
    conversation: Vec<ChatMessage>,
    previous_answer: &str,
    language: &str,
) -> Vec<ChatMessage> {
    no_input_repair_messages_in(
        conversation,
        previous_answer,
        language,
        SolutionFormat::Single,
    )
}

/// [`no_input_repair_messages`] for an answer in `format`.
pub fn no_input_repair_messages_in(
    mut conversation: Vec<ChatMessage>,
    previous_answer: &str,
    language: &str,
    format: SolutionFormat,
) -> Vec<ChatMessage> {
    conversation.push(ChatMessage::assistant(previous_answer));
    conversation.push(ChatMessage::user(format!(
        "{NO_INPUT_REPAIR} {}",
        answer_sentence(format, language, "complete corrected program")
    )));
    conversation
}

/// Repair of a solution that ignores its input although the task reads
/// some (regression 1.1.2, „backwards“: every solution printed
/// `reverseString("Uni")` for every input).
pub const INPUT_IGNORED_REPAIR: &str = "The program ignores its input: it printed the same \
output for different inputs. Values in the task text are only examples. Read the input from \
standard input and compute the output from it as the task describes; never hard-code the \
example values.";

/// Follow-up after a solution printed the same for different inputs;
/// `samples`: inputs with the program's output (shown to the model).
pub fn input_ignored_repair_messages(
    conversation: Vec<ChatMessage>,
    previous_answer: &str,
    language: &str,
    samples: &[(String, String)],
) -> Vec<ChatMessage> {
    input_ignored_repair_messages_in(
        conversation,
        previous_answer,
        language,
        samples,
        SolutionFormat::Single,
    )
}

/// [`input_ignored_repair_messages`] for an answer in `format`.
pub fn input_ignored_repair_messages_in(
    mut conversation: Vec<ChatMessage>,
    previous_answer: &str,
    language: &str,
    samples: &[(String, String)],
    format: SolutionFormat,
) -> Vec<ChatMessage> {
    conversation.push(ChatMessage::assistant(previous_answer));
    let mut text = INPUT_IGNORED_REPAIR.to_string();
    for (input, output) in samples {
        text.push_str(&format!(
            "\n\nInput:\n```\n{}\n```\nOutput of your program:\n```\n{}\n```",
            input.trim_end(),
            output.trim_end()
        ));
    }
    text.push_str(&format!(
        "\n\n{}",
        answer_sentence(format, language, "complete corrected program")
    ));
    conversation.push(ChatMessage::user(text));
    conversation
}

// --- Several files (1.2.0) ---------------------------------------------------

/// Comment marker of the file header line.
fn comment_marker(language: &str) -> &'static str {
    match language {
        "java" => "//",
        _ => "#",
    }
}

/// Answer format of a multi-file solution (see [`super::multi_file::extract_files`]).
pub fn files_rule(language: &str) -> String {
    let example = match language {
        "java" => "// File: bank/Konto.java",
        _ => "# File: geometrie/punkt.py",
    };
    format!(
        "The solution consists of several files. Answer with one ```{} code block per file and \
         nothing else. The first line of every code block is a comment with the file's path, \
         e.g. `{example}` (this header line does not count as a comment); paths are \
         relative, with `/` between folders and only letters, digits, `_`, `-` and `.`.",
        fence(language)
    )
}

/// Start of a multi-file answer: the model continues with the first path.
pub fn files_prefill(language: &str) -> String {
    format!(
        "```{}\n{} File: ",
        fence(language),
        comment_marker(language)
    )
}

/// What the task names about its files, as context lines (after the rules).
fn push_layout(user: &mut String, language: &str, layout: &super::multi_file::FileLayout) {
    let list = |names: &[String]| {
        names
            .iter()
            .map(|n| format!("`{n}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut lines: Vec<String> = Vec::new();
    if !layout.files.is_empty() {
        lines.push(format!("Files named by the task: {}", list(&layout.files)));
    }
    if !layout.packages.is_empty() {
        lines.push(format!(
            "Packages named by the task: {}",
            list(&layout.packages)
        ));
    }
    if !layout.units.is_empty() {
        lines.push(match language {
            "java" => format!(
                "Classes that go into files of their own: {}",
                list(&layout.units)
            ),
            _ => format!("Modules named by the task: {}", list(&layout.units)),
        });
    }
    if !lines.is_empty() {
        user.push_str(&format!("\n\n{}", lines.join("\n")));
    }
}

/// Messages of a solution for a program task that asks for several files
/// (same shared prefix as every step; context as in [`solution_messages`],
/// plus what the task names about the files).
pub fn multi_solution_messages(
    task_text: &str,
    language: &str,
    ctx: &SolutionContext,
    layout: &super::multi_file::FileLayout,
) -> Vec<ChatMessage> {
    let mut user = format!(
        "Solve the programming exercise with a complete, correct program. {} Print exactly \
         the required output and nothing else (no prompts, no explanations, no extra spaces). \
         {}{NO_COMMENTS_RULE}{}",
        multi_language_rules(language, ctx.no_input, &layout.python_start()),
        files_rule(language),
        if ctx.no_input { STEPS_RULE } else { "" }
    );
    push_solution_context(&mut user, task_text, ctx);
    push_layout(&mut user, language, layout);
    push_grade_hint(&mut user, task_text);
    task_messages(task_text, &user)
}

// --- Step 5: test inputs ----------------------------------------------------

/// Instructions of the inputs step (until 1.1.1 its system prompt; the
/// rules are unchanged).
pub const INPUTS_RULES: &str = "Write test inputs for programs that solve the programming \
exercise above. Produce up to 10 different inputs that are valid according to the \
task and its input format: typical cases and edge cases (smallest and largest allowed \
values, boundaries, special cases mentioned in the task). Every input must respect the \
input limits; edge cases only inside the limits. Never write inputs the task does not \
require the program to handle (invalid or malformed input) unless the task says what the \
program has to do with them. Prefer inputs that lead to different outputs over many inputs \
with the same output. Each input is the complete text given to the program on standard \
input, with line breaks as \\n. Only inputs, never outputs. Answer with JSON only.";

/// Follow-up when every test input was really an output (see
/// `pipeline::looks_like_output`): `line` is a line of such an "input" that
/// the program prints.
pub fn inputs_are_outputs(line: &str) -> String {
    format!(
        "These are not inputs: they contain text that the program prints (\"{line}\"). An \
         input is only the text a user types on standard input while the program runs (for \
         example a single number), never the program's output. Write the test inputs again. \
         Answer with JSON only."
    )
}

/// The inputs conversation with the previous answer (`previous`, the JSON
/// the model wrote) and the follow-up [`inputs_are_outputs`].
pub fn inputs_retry_messages(
    mut messages: Vec<ChatMessage>,
    previous: &str,
    line: &str,
) -> Vec<ChatMessage> {
    messages.push(ChatMessage::assistant(previous));
    messages.push(ChatMessage::user(inputs_are_outputs(line)));
    messages
}

pub fn inputs_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "inputs": {
                "type": "array",
                "maxItems": MAX_INPUTS,
                "items": { "type": "string" }
            }
        },
        "required": ["inputs"]
    })
}

/// What the inputs prompt knows about the task besides its text.
#[derive(Debug, Clone, Copy, Default)]
pub struct InputsContext<'a> {
    pub input_format: &'a str,
    pub output_format: &'a str,
    /// Limits for the input stated by the task (`inputConstraints`).
    pub constraints: &'a str,
    /// Verified example pairs of the sheet (input, output verbatim from the
    /// sheet – never from the model), at most [`MAX_EXAMPLES`].
    pub examples: &'a [(String, String)],
    /// Further known inputs without an output (e.g. existing tests).
    pub known_inputs: &'a [String],
}

pub fn inputs_messages(task_text: &str, ctx: &InputsContext) -> Vec<ChatMessage> {
    let mut user = INPUTS_RULES.to_string();
    let rules = user.len();
    if !ctx.input_format.trim().is_empty() {
        user.push_str(&format!("\n\nInput format: {}", ctx.input_format.trim()));
    }
    if !ctx.output_format.trim().is_empty() {
        let sep = context_separator(&user, rules);
        user.push_str(&format!("{sep}Output format: {}", ctx.output_format.trim()));
    }
    if !ctx.constraints.trim().is_empty() {
        let sep = context_separator(&user, rules);
        user.push_str(&format!(
            "{sep}Input limits (every input must respect them): {}",
            ctx.constraints.trim()
        ));
    }
    let examples = &ctx.examples[..ctx.examples.len().min(MAX_EXAMPLES)];
    if !examples.is_empty() {
        user.push_str(
            "\n\nExamples from the sheet (input and expected output; do not repeat them):",
        );
        for (i, (input, output)) in examples.iter().enumerate() {
            user.push_str(&format!(
                "\n\nExample {}\nInput:\n```\n{}\n```\nExpected output:\n```\n{}\n```",
                i + 1,
                input.trim_end(),
                output.trim_end()
            ));
        }
    }
    if !ctx.known_inputs.is_empty() {
        user.push_str("\n\nKnown inputs (do not repeat them):");
        for e in ctx.known_inputs {
            user.push_str(&format!("\n```\n{}\n```", e.trim_end()));
        }
    }
    task_messages(task_text, &user)
}

// --- Class and method tasks: solutions and test programs (issue #59) -------

/// Upper bound for test programs per test generation.
pub const MAX_TEST_PROGRAMS: usize = 6;
/// Test programs requested from the model per request.
pub const TEST_PROGRAMS_REQUESTED: usize = 5;

/// What the prompts of a class or method task know besides its text.
#[derive(Debug, Clone, Copy, Default)]
pub struct ApiContext<'a> {
    /// The class the task is about (`super::api_task::api_class_name`).
    pub class_name: Option<&'a str>,
    /// Signatures and member names stated in the task
    /// (`super::api_task::signature_hints`).
    pub signatures: &'a [String],
    /// Several classes with a freely designed demo `main`
    /// (`super::api_task::free_demo_class_task`): adds
    /// [`FREE_DEMO_SOLUTION_RULES`] / [`FREE_DEMO_PROGRAM_RULES`].
    pub free_demo: bool,
}

/// Extra rules of a solution of a task with a free demo `main` (issue #97).
/// Without them the 7B model hid attributes other classes read (compile
/// errors) and returned the messages of actions instead of printing them,
/// so the solutions never agreed on the classes that change state.
pub const FREE_DEMO_SOLUTION_RULES: &str = "Do not write the demonstration program (`Main`) the \
task describes, only the other classes and enums. Name the attributes exactly as the task writes \
them. Declare every method that changes something (sell…, order…, change…, add…, remove…) as \
`void` and let it print its message with `System.out.println`, never `return` the text, even \
where the task says the method gives the text back; only getters, equals and toString return values. Copy every text of the \
task's output formats exactly, with its punctuation (a full stop at the end of a line belongs \
to the text) and its line breaks. First write a getter \
for every attribute of every class. Where the task states no message for a case, change \
nothing and print nothing. Join numbers to texts with `+`, without rounding or format strings.";

/// Java part of [`FREE_DEMO_SOLUTION_RULES`] (the visibility is fixed after
/// the answer, see `super::api_tests::open_visibility`).
const FREE_DEMO_JAVA_RULES: &str = "Write Java 25, only the standard library, no package \
declaration. Put all classes and enums into one file.";

/// Added to the compiler errors of such a solution: the model calls getters
/// that no class has and repeats that in the repair.
pub const FREE_DEMO_REPAIR: &str = "\nDefine every method that you call, also each getter.";

/// Extra rules of the test programs of such a task: small programs (one
/// split drops a whole program) with values and cases that have one right
/// output, however a submission formats it.
pub const FREE_DEMO_PROGRAM_RULES: &str = "Keep every test program small: create the objects, \
call one or two methods, then print the results with getters. Test the methods that change state \
in several of the programs. Unless a program tests a special case whose output the task states, \
give every object enough stock, money or capacity for the calls to succeed. Print a whole object \
at most once, as the last line. Use only decimal values ending in .25 or .75 (e.g. 12.25 or \
500.75).";

/// Instructions of a solution of a class or method task (the solutions'
/// counterpart of [`TEST_PROGRAM_RULES`]); followed by the language part.
pub const API_SOLUTION_RULES: &str = "Solve the programming exercise above by implementing \
exactly the classes and methods it asks for, with exactly the names, parameter types and \
return types stated in the task. The code is not run as a program: test programs call the \
methods directly. Do not write a main method, do not read input and print nothing unless the \
task says so; methods return their results as the task describes. Return texts given in the \
task exactly as written, in the format of the task's examples.";

fn api_language_rules(language: &str, class_name: Option<&str>) -> String {
    match language {
        "java" => {
            let class = class_name.unwrap_or(crate::runner::java::DEFAULT_CLASS);
            format!(
                "Write Java 25. Put the code into `public class {class}` (the file is \
                 {class}.java); further classes the task asks for go into the same file without \
                 `public`. No package declaration, only the standard library."
            )
        }
        _ => "Write Python 3.15 using only the standard library. Define the classes and \
              functions at module level with exactly the names from the task (keep names like \
              `reverseString` as they are); a static method or a method of a program becomes a \
              module-level function. No code at module level besides the definitions."
            .to_string(),
    }
}

/// Signatures and class name as context lines (after the rules).
fn api_context_lines(user: &mut String, ctx: &ApiContext) {
    if let Some(c) = ctx.class_name {
        user.push_str(&format!("\n\nClass named by the task: {c}"));
    }
    if !ctx.signatures.is_empty() {
        let sep = if ctx.class_name.is_some() {
            "\n"
        } else {
            "\n\n"
        };
        user.push_str(&format!(
            "{sep}Signatures and names stated in the task: {}",
            ctx.signatures
                .iter()
                .map(|s| format!("`{s}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
}

/// Messages of a solution of a class or method task (same shared prefix as
/// every step). The answer is one code block (see [`code_prefill`]).
pub fn api_solution_messages(
    task_text: &str,
    language: &str,
    ctx: &ApiContext,
) -> Vec<ChatMessage> {
    let rules = match (ctx.free_demo, language) {
        (false, _) => api_language_rules(language, ctx.class_name),
        (true, "java") => format!("{FREE_DEMO_SOLUTION_RULES} {FREE_DEMO_JAVA_RULES}"),
        (true, _) => format!(
            "{FREE_DEMO_SOLUTION_RULES} {}",
            api_language_rules(language, None)
        ),
    };
    let mut user = format!(
        "{API_SOLUTION_RULES} {rules} Answer with exactly one ```{} code block containing the \
         whole code.{NO_COMMENTS_RULE}",
        fence(language)
    );
    api_context_lines(&mut user, ctx);
    push_grade_hint(&mut user, task_text);
    task_messages(task_text, &user)
}

/// Language part of a multi-file class or method solution (1.2.0).
fn api_multi_language_rules(language: &str) -> &'static str {
    match language {
        "java" => {
            "Write Java 25, only the standard library. Put every class into its own file named \
             after the class (`public class Student` in `Student.java`); a class in a package \
             lies in the package's folder and starts with its package declaration, and classes \
             of other packages are imported."
        }
        _ => {
            "Write Python 3.15 using only the standard library. Put every module into its own \
             file (a package is a folder with an `__init__.py`) and define the classes and \
             functions at module level with exactly the names from the task. No code at module \
             level besides the definitions and imports."
        }
    }
}

/// Messages of a class or method solution that asks for several files
/// (same shared prefix as every step).
pub fn api_multi_solution_messages(
    task_text: &str,
    language: &str,
    ctx: &ApiContext,
    layout: &super::multi_file::FileLayout,
) -> Vec<ChatMessage> {
    let mut user = format!(
        "{API_SOLUTION_RULES} {} {}{NO_COMMENTS_RULE}",
        api_multi_language_rules(language),
        files_rule(language)
    );
    api_context_lines(&mut user, ctx);
    push_layout(&mut user, language, layout);
    push_grade_hint(&mut user, task_text);
    task_messages(task_text, &user)
}

/// Instructions of the test program step: the model writes programs that
/// call the methods, never expected outputs (they come from running the
/// solutions).
pub const TEST_PROGRAM_RULES: &str = "Write test programs for solutions of the programming \
exercise above. The solutions implement the classes and methods the task asks for; each test \
program calls them directly and prints what they return. Write 5 short, independent test \
programs. Use fixed values only (no input, no randomness, no time or date). Call only the \
constructors and methods the task names, with the parameter types the task states. Print the \
result of every call on its own line, one print per line; for a method without a result, \
print a getter afterwards. Together the test programs cover typical cases and every special \
case the task mentions (e.g. invalid values, not enough money, an empty text). Never print \
expected values, labels or explanations, only what the methods return. Never define the \
task's classes or methods again.";

fn test_program_language_rules(language: &str) -> &'static str {
    match language {
        "java" => {
            "Java: each test program is a complete `public class CodePrueferTest` with \
                   `public static void main(String[] args)`, without package declaration; the \
                   solution's classes are in the same package (no import needed). Print with \
                   `System.out.println`. Answer with one ```java code block per test program and \
                   nothing else."
        }
        _ => {
            "Python: each test program is a short script; the solution's classes and functions \
              are already defined (do not import or define them). Print with `print`. Answer \
              with one ```python code block per test program and nothing else."
        }
    }
}

/// Messages of the test program step (same shared prefix as every step).
pub fn test_program_messages(
    task_text: &str,
    language: &str,
    ctx: &ApiContext,
) -> Vec<ChatMessage> {
    let mut user = format!(
        "{TEST_PROGRAM_RULES} {}",
        test_program_language_rules(language)
    );
    if ctx.free_demo {
        user.push(' ');
        user.push_str(FREE_DEMO_PROGRAM_RULES);
    }
    api_context_lines(&mut user, ctx);
    task_messages(task_text, &user)
}

/// Follow-up when too few test programs were usable (German meaning:
/// „Schreibe 3 weitere, andere Testprogramme“).
pub const MORE_PROGRAMS: &str = "Write 3 more test programs, different from the ones above, \
following the same rules.";

/// The test program conversation plus [`MORE_PROGRAMS`].
pub fn more_programs_messages(
    mut conversation: Vec<ChatMessage>,
    previous_answer: &str,
    language: &str,
) -> Vec<ChatMessage> {
    conversation.push(ChatMessage::assistant(previous_answer));
    conversation.push(ChatMessage::user(format!(
        "{MORE_PROGRAMS} {}",
        test_program_language_rules(language)
    )));
    conversation
}

/// The test programs of a model answer: every complete code block of the
/// language (an unclosed last block – answer cut off – is dropped), empty
/// and repeated ones left out, at most [`MAX_TEST_PROGRAMS`].
pub fn extract_blocks(answer: &str, language: &str) -> Vec<String> {
    let tags: &[&str] = match language {
        "java" => &["java"],
        _ => &["python", "py", "python3"],
    };
    let mut out: Vec<String> = Vec::new();
    for b in fenced_blocks(answer) {
        let tagged = tags.contains(&b.info.to_ascii_lowercase().as_str());
        let untagged_code = b.info.is_empty()
            && match language {
                "java" => b.body.contains(';'),
                _ => b.body.contains("print("),
            };
        if !b.closed || !(tagged || untagged_code) {
            continue;
        }
        let code = b.body.trim_matches('\n');
        if code.trim().is_empty() {
            continue;
        }
        let code = format!("{code}\n");
        let key: String = code.split_whitespace().collect();
        if out
            .iter()
            .any(|o| o.split_whitespace().collect::<String>() == key)
        {
            continue;
        }
        out.push(code);
        if out.len() == MAX_TEST_PROGRAMS {
            break;
        }
    }
    out
}

// --- Code extraction --------------------------------------------------------

struct Block<'a> {
    info: &'a str,
    body: String,
    /// The closing fence was found (an answer cut off leaves it open).
    closed: bool,
}

/// Fenced blocks (```info … ```); an unclosed last block (answer cut off)
/// runs to the end.
fn fenced_blocks(text: &str) -> Vec<Block<'_>> {
    let mut blocks = Vec::new();
    let mut current: Option<(&str, Vec<&str>)> = None;
    for line in text.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("```") {
            match current.take() {
                Some((info, lines)) => blocks.push(Block {
                    info,
                    body: lines.join("\n"),
                    closed: true,
                }),
                None => current = Some((rest.trim(), Vec::new())),
            }
        } else if let Some((_, lines)) = current.as_mut() {
            lines.push(line);
        }
    }
    if let Some((info, lines)) = current {
        blocks.push(Block {
            info,
            body: lines.join("\n"),
            closed: false,
        });
    }
    blocks
}

fn looks_like_code(text: &str, language: &str) -> bool {
    match language {
        "java" => text.contains("class ") && text.contains("main"),
        _ => ["print(", "input(", "def ", "import ", "sys.stdin"]
            .iter()
            .any(|k| text.contains(k)),
    }
}

/// Extracts the program from a model answer: a fenced block tagged with the
/// language (else any fenced block that looks like code, the longest wins);
/// without fences the whole answer if it looks like code.
pub fn extract_code(answer: &str, language: &str) -> Option<String> {
    let tags: &[&str] = match language {
        "java" => &["java"],
        _ => &["python", "py", "python3"],
    };
    let blocks = fenced_blocks(answer);
    let pick = |pred: &dyn Fn(&Block) -> bool| {
        blocks
            .iter()
            .filter(|b| pred(b) && !b.body.trim().is_empty())
            .max_by_key(|b| b.body.len())
            .map(|b| b.body.clone())
    };
    let code = pick(&|b| tags.contains(&b.info.to_ascii_lowercase().as_str()))
        .or_else(|| pick(&|b| looks_like_code(&b.body, language)))
        .or_else(|| {
            (blocks.is_empty() && looks_like_code(answer, language)).then(|| answer.to_string())
        })?;
    let code = code.trim_matches('\n').to_string();
    (!code.trim().is_empty()).then(|| format!("{code}\n"))
}

#[cfg(test)]
/// Task sheet „Aufgabe 2.2 – Time“, verbatim (KI-Benchmark 1.1.1).
pub(crate) const TIME_SHEET: &str = "Aufgabe 2.2 - Time:
a) Öffnen Sie die bereitgestellte Java-Klasse Time.
b) Legen Sie Variablen mit den Namen hour, minute und second an. Weisen Sie den Variablen die Werte für 15 Uhr, 10 Minuten und 30 Sekunden zu. Das ist eine fiktive Startzeit.
c) Lassen Sie das Programm nun berechnen, wie viele Sekunden seit Mitternacht vergangen sind und geben Sie die Antwort in dem folgenden Format aus:
12345678 seconds have passed since midnight.
d) Berechnen und geben Sie in der nächsten Zeile aus, wie viele Sekunden der Tag noch übrig hat. Das Ausgabeformat ist:
12345678 seconds are left until midnight.
e) Erstellen Sie nun drei Variablen, welche die fiktive Zeit 15 Uhr, 17 Minuten und 51 Sekunden repräsentieren. Lassen Sie das Programm berechnen, wie viel Zeit von der fiktiven Startzeit bis zu der fiktiven aktuellen Zeit vergangen ist. Geben Sie die Antwort in der nächsten Zeile nach dem folgenden Format aus.
Since I started with the task 12345678 seconds have passed.
Beachten Sie, dass die Änderungen in den Teilaufgaben a) bis e) die vorherigen Ausgabeergebnisse und Ausgaben nicht verändern dürfen. Am Ende von Aufgabe 2.2 muss Ihr Programm drei Ausgaben haben. Die Ausgabe sollte folgendermaßen aussehen:
12345678 seconds have passed since midnight.
12345678 seconds are left until midnight.
Since I started with the task 12345678 seconds have passed.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::llama::Role;

    #[test]
    fn extracts_tagged_block() {
        let a = "Hier die Lösung:\n```python\nn = int(input())\nprint(n * 2)\n```\nFertig.";
        assert_eq!(
            extract_code(a, "python").unwrap(),
            "n = int(input())\nprint(n * 2)\n"
        );
    }

    #[test]
    fn prefers_language_block_over_others() {
        let a = "```text\nInput: 5\n```\n```java\npublic class Main { public static void main(String[] a) {} }\n```";
        assert!(extract_code(a, "java")
            .unwrap()
            .starts_with("public class Main"));
        // Python answer with an untagged block and a shell snippet.
        let a = "```\npython main.py\n```\n```\nimport sys\nprint(sum(map(int, sys.stdin.read().split())))\n```";
        assert!(extract_code(a, "python").unwrap().starts_with("import sys"));
    }

    #[test]
    fn handles_unclosed_fence_and_no_fence() {
        let a = "```python\nprint(input())";
        assert_eq!(extract_code(a, "python").unwrap(), "print(input())\n");
        assert_eq!(
            extract_code("print(int(input()) + 1)", "python").unwrap(),
            "print(int(input()) + 1)\n"
        );
        assert_eq!(extract_code("Ich weiß es nicht.", "python"), None);
        assert_eq!(extract_code("```python\n\n```", "python"), None);
        assert_eq!(extract_code("```\nhello\n```", "java"), None);
    }

    #[test]
    fn keeps_indentation() {
        let a = "```py\ndef f(x):\n    return x\n\nprint(f(1))\n```";
        assert_eq!(
            extract_code(a, "python").unwrap(),
            "def f(x):\n    return x\n\nprint(f(1))\n"
        );
    }

    /// All prompts of single-file tasks as text (solutions, repairs, test
    /// programs), for [`single_file_prompts_are_unchanged`].
    fn single_file_prompt_texts() -> String {
        const TASK: &str = "Die Startzeit ist 15 Uhr, 10 Minuten und 30 Sekunden.\nGib die \
            Sekunden seit Mitternacht aus:\n12345678 seconds have passed since midnight.";
        let examples = [("3\n".to_string(), "6\n".to_string())];
        let templates = [OutputTemplate {
            text: "12345678 seconds have passed since midnight.".into(),
            placeholders: vec!["12345678".into()],
        }];
        let signatures = ["deposit(double amount)".to_string()];
        let mut all: Vec<(String, Vec<ChatMessage>)> = Vec::new();
        for lang in ["python", "java"] {
            for no_input in [false, true] {
                for (class_name, tpl) in [(None, &templates[..0]), (Some("Time"), &templates[..])] {
                    let ctx = SolutionContext {
                        input_format: "zwei Zahlen",
                        output_format: "eine Zahl",
                        examples: &examples,
                        output_templates: tpl,
                        class_name,
                        no_input,
                    };
                    let m = solution_messages(TASK, lang, &ctx);
                    let tag = format!("{lang} no_input={no_input} class={class_name:?}");
                    all.push((
                        format!("repair {tag}"),
                        repair_messages(m.clone(), "```\nx\n```", "err", lang),
                    ));
                    all.push((
                        format!("truncated {tag}"),
                        truncated_repair_messages(m.clone(), "```\nx", lang),
                    ));
                    all.push((
                        format!("no input {tag}"),
                        no_input_repair_messages(m.clone(), "```\nx\n```", lang),
                    ));
                    all.push((
                        format!("input ignored {tag}"),
                        input_ignored_repair_messages(
                            m.clone(),
                            "```\nx\n```",
                            lang,
                            &[("1".into(), "2".into())],
                        ),
                    ));
                    all.push((format!("solution {tag}"), m));
                }
            }
            for ctx in [
                ApiContext::default(),
                ApiContext {
                    free_demo: false,
                    class_name: Some("BankAccount"),
                    signatures: &signatures,
                },
            ] {
                let tag = format!("{lang} class={:?}", ctx.class_name);
                all.push((
                    format!("api solution {tag}"),
                    api_solution_messages(TASK, lang, &ctx),
                ));
                let p = test_program_messages(TASK, lang, &ctx);
                all.push((
                    format!("more programs {tag}"),
                    more_programs_messages(p.clone(), "```\nx\n```", lang),
                ));
                all.push((format!("test programs {tag}"), p));
            }
            all.push((
                format!("prefill {lang}"),
                vec![ChatMessage::assistant(code_prefill(lang))],
            ));
        }
        let mut out = String::new();
        for (name, messages) in all {
            out.push_str(&format!("===== {name}\n"));
            // A follow-up repeats its conversation: only what it adds.
            let skip = if messages.len() > 2 { 2 } else { 0 };
            for m in messages.into_iter().skip(skip) {
                out.push_str(&format!("--- {:?}\n{}\n", m.role, m.content));
            }
        }
        out
    }

    /// Single-file tasks keep their prompts byte for byte (1.2.0, multiple
    /// files must not change them). `CODE_PRUEFER_BLESS=1` rewrites the
    /// snapshot after an intended change.
    #[test]
    fn single_file_prompts_are_unchanged() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/ai/testdata/single_file_prompts.txt");
        let now = single_file_prompt_texts();
        if std::env::var("CODE_PRUEFER_BLESS").is_ok() {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &now).unwrap();
        }
        let before = std::fs::read_to_string(&path).unwrap();
        assert!(
            before == now,
            "Prompts für Einzeldatei-Aufgaben haben sich geändert"
        );
    }

    /// Issue #47: every step starts with the same system prompt and the same
    /// task text, byte for byte (llama-server takes this part from its
    /// prompt cache); only the instructions after the heading differ.
    #[test]
    fn all_steps_share_the_same_prefix() {
        let task = TIME_SHEET;
        let prefix = shared_prefix(task);
        assert!(prefix.starts_with("Task (verbatim from the exercise sheet):\n<<<\n"));
        assert!(prefix.ends_with(&format!(">>>\n\n{INSTRUCTIONS_HEADING}\n")));
        let examples = [("3\n".to_string(), "6\n".to_string())];
        let mut steps: Vec<(&str, Vec<ChatMessage>)> =
            vec![("structure", structure_messages(task))];
        for lang in ["python", "java"] {
            for no_input in [false, true] {
                let ctx = SolutionContext {
                    input_format: "zwei Zahlen",
                    output_format: "eine Zahl",
                    examples: &examples,
                    output_templates: &[],
                    class_name: Some("Time"),
                    no_input,
                };
                let m = solution_messages(task, lang, &ctx);
                steps.push((
                    "repair",
                    repair_messages(m.clone(), "```\nx\n```", "err", lang),
                ));
                steps.push((
                    "truncated",
                    truncated_repair_messages(m.clone(), "```\nx", lang),
                ));
                steps.push((
                    "no input",
                    no_input_repair_messages(m.clone(), "```\nx\n```", lang),
                ));
                steps.push(("solution", m));
            }
        }
        steps.push((
            "inputs",
            inputs_messages(
                task,
                &InputsContext {
                    input_format: "n",
                    output_format: "2n",
                    constraints: "1 <= n",
                    examples: &examples,
                    known_inputs: &["4".into()],
                },
            ),
        ));
        steps.push(("inputs", inputs_messages(task, &InputsContext::default())));
        // Class and method tasks (issue #59): solutions, their repairs and
        // the test programs share the same prefix.
        let signatures = ["deposit(double amount)".to_string()];
        for lang in ["python", "java"] {
            for ctx in [
                ApiContext::default(),
                ApiContext {
                    free_demo: false,
                    class_name: Some("BankAccount"),
                    signatures: &signatures,
                },
            ] {
                let m = api_solution_messages(task, lang, &ctx);
                steps.push((
                    "api repair",
                    repair_messages(m.clone(), "```\nx\n```", "err", lang),
                ));
                steps.push((
                    "api truncated",
                    truncated_repair_messages(m.clone(), "```\nx", lang),
                ));
                steps.push(("api solution", m));
                let p = test_program_messages(task, lang, &ctx);
                steps.push((
                    "more programs",
                    more_programs_messages(p.clone(), "```java\nx\n```", lang),
                ));
                steps.push(("test programs", p));
            }
        }
        // Several files (1.2.0): solutions, their repairs, class solutions.
        let layout = super::super::multi_file::FileLayout {
            files: vec!["bank/Konto.java".into()],
            packages: vec!["bank".into()],
            units: vec!["Konto".into()],
            own_files: true,
            start_file: None,
        };
        let files = SolutionFormat::Files;
        for lang in ["python", "java"] {
            for no_input in [false, true] {
                let ctx = SolutionContext {
                    input_format: "zwei Zahlen",
                    output_format: "eine Zahl",
                    examples: &examples,
                    output_templates: &[],
                    class_name: None,
                    no_input,
                };
                let m = multi_solution_messages(task, lang, &ctx, &layout);
                steps.push((
                    "files repair",
                    repair_messages_in(m.clone(), "```\nx\n```", "err", lang, files),
                ));
                steps.push((
                    "files truncated",
                    truncated_repair_messages_in(m.clone(), "```\nx", lang, files),
                ));
                steps.push((
                    "files no input",
                    no_input_repair_messages_in(m.clone(), "```\nx\n```", lang, files),
                ));
                steps.push((
                    "files runtime error",
                    runtime_repair_messages_in(m.clone(), "```\nx\n```", "err", lang, files),
                ));
                steps.push((
                    "files input ignored",
                    input_ignored_repair_messages_in(m.clone(), "```\nx\n```", lang, &[], files),
                ));
                steps.push(("files solution", m));
            }
            let m = api_multi_solution_messages(task, lang, &ApiContext::default(), &layout);
            steps.push((
                "api files repair",
                repair_messages_in(m.clone(), "```\nx\n```", "err", lang, files),
            ));
            steps.push(("api files solution", m));
        }
        for (name, m) in &steps {
            assert_eq!(m[0].role, Role::System, "{name}");
            assert_eq!(m[0].content, COMMON_SYSTEM, "{name}");
            assert_eq!(m[1].role, Role::User, "{name}");
            assert!(m[1].content.starts_with(&prefix), "{name}");
            // The task text appears once, in the prefix.
            assert_eq!(m[1].content.matches(task).count(), 1, "{name}");
            assert_eq!(
                shared_prefix_chars(task),
                COMMON_SYSTEM.chars().count() + prefix.chars().count()
            );
        }
        // The step's rules follow right after the heading.
        assert!(is_step(&structure_messages(task), STRUCTURE_RULES));
        assert!(!is_step(&structure_messages(task), INPUTS_RULES));
        assert!(is_step(
            &inputs_messages(task, &InputsContext::default()),
            INPUTS_RULES
        ));
        // A task text quoting the rules does not make a step.
        let quoting = solution_messages(
            INPUTS_RULES,
            "python",
            &SolutionContext {
                input_format: "",
                output_format: "",
                examples: &[],
                output_templates: &[],
                class_name: None,
                no_input: false,
            },
        );
        assert!(!is_step(&quoting, INPUTS_RULES));
        // Before the prefix there is nothing step-specific in the system
        // prompt.
        for rule in [
            STRUCTURE_RULES,
            INPUTS_RULES,
            NO_COMMENTS_RULE,
            STEPS_RULE,
            FIXED_VALUES_RULE,
            API_SOLUTION_RULES,
            TEST_PROGRAM_RULES,
            MORE_PROGRAMS,
        ] {
            assert!(!COMMON_SYSTEM.contains(rule.trim()));
        }
        // The new steps are recognisable (benchmark) and distinct.
        let p = test_program_messages(task, "java", &ApiContext::default());
        assert!(is_step(&p, TEST_PROGRAM_RULES));
        assert!(!is_step(&p, API_SOLUTION_RULES));
        let a = api_solution_messages(task, "java", &ApiContext::default());
        assert!(is_step(&a, API_SOLUTION_RULES));
        assert!(!is_step(&a, TEST_PROGRAM_RULES));
        assert!(!is_step(&structure_messages(task), TEST_PROGRAM_RULES));
    }

    /// The text of #47's shared prefix stays byte-identical (all earlier
    /// measurements depend on it).
    #[test]
    fn common_system_prompt_is_unchanged() {
        assert_eq!(
            COMMON_SYSTEM,
            "You are an expert programmer and work on programming exercises whose programs read \
             from standard input and write to standard output. The user message starts with the \
             task text, followed by the instructions for the current step under \"### \
             Instructions\". Follow these instructions exactly."
        );
        assert_eq!(
            shared_prefix("T"),
            "Task (verbatim from the exercise sheet):\n<<<\nT\n>>>\n\n### Instructions\n"
        );
    }

    #[test]
    fn api_prompts_name_class_and_signatures() {
        let signatures = [
            "public static String reverseString(String str)".to_string(),
            "getBalance".to_string(),
        ];
        let ctx = ApiContext {
            free_demo: false,
            class_name: Some("Backwards"),
            signatures: &signatures,
        };
        let m = api_solution_messages("T", "java", &ctx);
        let user = &m[1].content;
        assert!(user.contains("`public class Backwards` (the file is Backwards.java)"));
        assert!(user.contains("Do not write a main method"));
        assert!(user.contains(NO_COMMENTS_RULE));
        assert!(
            user.ends_with(
                "Class named by the task: Backwards\nSignatures and names stated in the task: \
             `public static String reverseString(String str)`, `getBalance`"
            ),
            "{user}"
        );
        let m = api_solution_messages("T", "python", &ApiContext::default());
        assert!(m[1].content.contains("module-level function"));
        assert!(!m[1].content.contains("Class named"));
        let m = test_program_messages("T", "java", &ctx);
        assert!(m[1].content.contains("`public class CodePrueferTest`"));
        assert!(m[1].content.contains("Never print expected values"));
        assert!(m[1].content.contains("`getBalance`"));
        let m = test_program_messages("T", "python", &ApiContext::default());
        assert!(m[1]
            .content
            .contains("already defined (do not import or define them)"));
        let more = more_programs_messages(m.clone(), "```python\nprint(1)\n```", "python");
        assert_eq!(more.len(), 4);
        assert!(more[3].content.starts_with(MORE_PROGRAMS));
    }

    #[test]
    fn test_program_blocks() {
        let answer = "```java\npublic class CodePrueferTest { public static void main(String[] a) { System.out.println(1); } }\n```\n\
                      Some text.\n```java\npublic class CodePrueferTest { public static void main(String[] a) { System.out.println(1); } }\n```\n\
                      ```\nSystem.out.println(2);\n```\n```text\nIgnored;\n```\n```java\n\n```\n\
                      ```java\nSystem.out.println(3);";
        let blocks = extract_blocks(answer, "java");
        // Repeated, empty, foreign and unclosed (cut off) blocks are left out.
        assert_eq!(blocks.len(), 2, "{blocks:?}");
        assert!(blocks[0].ends_with("} }\n"));
        assert_eq!(blocks[1], "System.out.println(2);\n");
        let many: String = (0..10)
            .map(|i| format!("```python\nprint({i})\n```\n"))
            .collect();
        assert_eq!(extract_blocks(&many, "python").len(), MAX_TEST_PROGRAMS);
        assert!(extract_blocks("no code", "python").is_empty());
    }

    #[test]
    fn prompts_contain_task_and_rules() {
        let ctx = SolutionContext {
            input_format: "Eine Zahl n",
            output_format: "2n",
            examples: &[("3\n".into(), "6\n".into())],
            output_templates: &[],
            class_name: None,
            no_input: false,
        };
        let m = solution_messages("Verdopple n.", "java", &ctx);
        assert!(m[1].content.contains("public class Main"));
        assert!(m[1].content.contains("```java"));
        assert!(m[1]
            .content
            .contains("Never print a prompt before reading input"));
        assert!(!m[1].content.contains("Never pass a prompt string"));
        assert!(m[1].content.contains("Verdopple n."));
        assert!(m[1].content.contains("Example 1\nInput:\n```\n3\n```"));
        let m = solution_messages("x", "python", &ctx);
        assert!(m[1].content.contains("Never pass a prompt string"));
        let r = repair_messages(m, "```python\nprint(\n```", "SyntaxError: x", "python");
        assert_eq!(r.len(), 4);
        assert!(r[3].content.contains("SyntaxError: x"));
        let i = inputs_messages(
            "x",
            &InputsContext {
                input_format: "n",
                known_inputs: &["3\n".into()],
                ..InputsContext::default()
            },
        );
        assert!(i[1]
            .content
            .contains("Known inputs (do not repeat them):\n```\n3\n```"));
        assert!(!i[1].content.contains("Output format"));
        assert!(!i[1].content.contains("Input limits"));
        assert_eq!(structure_schema()["properties"]["examples"]["maxItems"], 5);
        assert_eq!(
            structure_schema()["properties"]["outputTemplates"]["maxItems"],
            MAX_TEMPLATES
        );
        assert!(STRUCTURE_RULES.contains("Never put an output template"));
        let templates = [OutputTemplate {
            text: "12345678 seconds have passed.".into(),
            placeholders: vec!["12345678".into()],
        }];
        let ctx = SolutionContext {
            input_format: "",
            output_format: "",
            examples: &[],
            output_templates: &templates,
            class_name: None,
            no_input: false,
        };
        let m = solution_messages("t", "python", &ctx);
        assert!(m[1].content.contains("Placeholders: `12345678`"));
        assert!(m[1]
            .content
            .contains("```\n12345678 seconds have passed.\n```"));
        assert!(m[1].content.contains(
            "Placeholder `12345678` stands for an integer: print it as a whole number without \
             decimal places."
        ));
        assert!(STRUCTURE_RULES.contains("never split it into one template per line"));
        assert!(!m[1].content.contains("several output format templates"));
        assert_eq!(
            structure_schema()["properties"]["inputFormat"]["maxLength"],
            MAX_FORMAT_CHARS
        );
        assert!(
            structure_schema()["properties"]["examples"]["items"]["properties"]["output"]
                .get("maxLength")
                .is_none()
        );
        let two = [
            templates[0].clone(),
            OutputTemplate {
                text: "Fertig nach 12345678 s.".into(),
                placeholders: vec!["12345678".into()],
            },
        ];
        let ctx = SolutionContext {
            output_templates: &two,
            ..ctx
        };
        let m = solution_messages("t", "python", &ctx);
        assert!(m[1]
            .content
            .contains("one or more of these blocks, in this order"));
        assert!(!m[1].content.contains("Print exactly this format"));
        assert_eq!(inputs_schema()["properties"]["inputs"]["maxItems"], 10);
    }

    #[test]
    fn no_input_prompt_forbids_reading() {
        let ctx = SolutionContext {
            input_format: "hour minute second",
            output_format: "",
            examples: &[],
            output_templates: &[],
            class_name: Some("Time"),
            no_input: true,
        };
        let m = solution_messages("Aufgabe 2.2 Time", "java", &ctx);
        assert!(m[1].content.contains("never use `java.util.Scanner`"));
        assert!(!m[1].content.contains("Read the input with"));
        assert!(m[1].content.contains(FIXED_VALUES_RULE));
        assert!(m[1].content.contains(NO_INPUT_NOTE));
        // A wrong input format of the model is not passed on.
        assert!(!m[1].content.contains("hour minute second"));
        let m = solution_messages("t", "python", &ctx);
        assert!(m[1].content.contains("never call `input()`"));
        let r = no_input_repair_messages(m.clone(), "```python\nx = input()\n```", "python");
        assert_eq!(r.len(), 4);
        assert!(r[3].content.contains(NO_INPUT_REPAIR));
        assert!(r[3].content.contains("```python"));
        // A solution that ignores its input: the samples are shown.
        let r = input_ignored_repair_messages(
            m.clone(),
            "```java\nclass Main {}\n```",
            "java",
            &[
                ("hello\n".into(), "inU\n".into()),
                ("12345\n".into(), "inU\n".into()),
            ],
        );
        assert_eq!(r.len(), 4);
        assert_eq!(r[..2], m[..]);
        assert!(r[3].content.starts_with(INPUT_IGNORED_REPAIR));
        assert!(r[3]
            .content
            .contains("Input:\n```\nhello\n```\nOutput of your program:\n```\ninU\n```"));
        assert!(r[3].content.contains("12345"));
        assert!(r[3].content.contains("```java code block"));
        // The general rule is part of every solution prompt.
        let ctx = SolutionContext {
            no_input: false,
            ..ctx
        };
        let m = solution_messages("t", "python", &ctx);
        assert!(m[1].content.contains(FIXED_VALUES_RULE));
        assert!(m[1]
            .content
            .contains("Read the input from standard input (`input()`"));
    }

    #[test]
    fn fixed_values_of_the_time_sheet() {
        let b = fixed_values_block(TIME_SHEET);
        assert_eq!(
            b,
            format!(
                "{FIXED_VALUES_HEADING}\n\
                 - \"15 Uhr, 10 Minuten und 30 Sekunden\": hours = 15, minutes = 10, seconds = 30 \
                 (clock time 15:10:30)\n\
                 - \"15 Uhr, 17 Minuten und 51 Sekunden\": hours = 15, minutes = 17, seconds = 51 \
                 (clock time 15:17:51)"
            )
        );
        // The literal sentence on its own: 15:17:51, never 17:51:00.
        let b = fixed_values_block(
            "die fiktive Zeit 15 Uhr, 17 Minuten und 51 Sekunden repräsentieren.",
        );
        assert!(b.contains("hours = 15, minutes = 17, seconds = 51 (clock time 15:17:51)"));
        assert!(!b.contains("17:51:00"));
        // Placeholders of the format lines are not taken.
        assert!(!fixed_values_block(TIME_SHEET).contains("12345678"));
    }

    #[test]
    fn fixed_values_of_other_sheets() {
        let film = "Aufgabe 3 - Film:\nEin Film beginnt um 20 Uhr, 45 Minuten und 10 Sekunden. Er \
                    dauert 2 Stunden, 38 Minuten und 55 Sekunden.\na) Legen Sie Variablen an.\n\
                    b) Berechnen Sie die Dauer des Films in Sekunden und geben Sie sie aus:\n\
                    Der Film dauert 1234 Sekunden.\nc) Geben Sie die Endzeit aus:\n\
                    Der Film endet um hh:mm:ss Uhr.";
        let b = fixed_values_block(film);
        assert!(b.contains(
            "- \"20 Uhr, 45 Minuten und 10 Sekunden\": hours = 20, minutes = 45, seconds = 10 \
             (clock time 20:45:10)"
        ));
        assert!(b.contains(
            "- \"2 Stunden, 38 Minuten und 55 Sekunden\": hours = 2, minutes = 38, seconds = 55"
        ));
        assert!(!b.contains("1234"), "{b}");
        let lauf = "Aufgabe 5 - Lauftraining\nEine Läuferin läuft 10,5 km in 52 Minuten und 30 \
                    Sekunden.\nAusgabeformat:\nGeschwindigkeit: 0.00 km/h\nPace: 0:00 min/km";
        assert_eq!(
            fixed_values_block(lauf),
            format!(
                "{FIXED_VALUES_HEADING}\n- \"10,5 km\": 10.5 km\n\
                 - \"52 Minuten und 30 Sekunden\": minutes = 52, seconds = 30"
            )
        );
        let minuten = "Eine Zugfahrt dauert 437 Minuten. Speichern Sie diesen Wert.\n\
                       Ausgabe (X, Y und Z sind Platzhalter):\nDie Fahrt dauert X Stunden und Y Minuten.";
        assert_eq!(
            fixed_values_block(minuten),
            format!("{FIXED_VALUES_HEADING}\n- \"437 Minuten\": minutes = 437")
        );
        let parken = "Ein Parkhaus berechnet: die erste Stunde kostet 2 Euro, jede weitere \
                      angefangene Stunde 1,50 Euro, höchstens aber 15 Euro pro Tag.\n\
                      Beispiel\nEingabe:\n130\nAusgabe:\nPreis: 5.00 Euro";
        let b = fixed_values_block(parken);
        assert!(
            b.contains("- \"2 Euro\": 2 euro\n- \"1,50 Euro\": 1.50 euro\n- \"15 Euro\": 15 euro")
        );
        assert!(!b.contains("5.00"), "{b}");
    }

    #[test]
    fn fixed_values_need_number_and_unit() {
        for text in [
            "",
            "Lies drei ganze Zahlen ein und gib die größte aus.",
            "Aufgabe 2.2 - Schleifen: Geben Sie die Zahlen von 1 bis 40 aus.",
            "Die erste Stunde kostet extra, jede Minute zählt.",
            "Version 1.2.3 km",
            "Es sind 12345678 seconds.",
            "Seite 5 von 10, Abschnitt 3 Uhrzeit",
            // Format and example lines after a line ending with „:“.
            "Ausgabe:\nDer Film dauert 1234 Sekunden.\nGeschwindigkeit: 0.00 km/h\n5.00 Euro",
            "Beispiel:\n3 Stunden",
        ] {
            assert_eq!(fixed_values_block(text), "", "{text}");
        }
        // The block ends at an empty line or an enumerated line.
        assert!(fixed_values_block("Format:\n1 km\n\nEs sind 5 km.").contains("\"5 km\""));
        assert!(!fixed_values_block("Format:\n1 km\n\nEs sind 5 km.").contains("\"1 km\""));
        assert!(fixed_values_block("Format:\nx\nb) Er läuft 3 km.").contains("\"3 km\""));
    }

    #[test]
    fn steps_rule_and_fixed_values_only_without_input() {
        let ctx = SolutionContext {
            input_format: "",
            output_format: "",
            examples: &[],
            output_templates: &[],
            class_name: Some("Time"),
            no_input: true,
        };
        let m = solution_messages(TIME_SHEET, "java", &ctx);
        assert!(m[1]
            .content
            .contains(&format!("{STEPS_RULE}\n\n{NO_INPUT_NOTE}")));
        let u = &m[1].content;
        let note = u.find(NO_INPUT_NOTE).unwrap();
        let fixed = u.find(FIXED_VALUES_HEADING).unwrap();
        assert!(note < fixed);
        assert!(u.contains("(clock time 15:17:51)"));
        // With input: unchanged (it made the solutions worse there).
        let ctx = SolutionContext {
            no_input: false,
            ..ctx
        };
        let m = solution_messages(TIME_SHEET, "java", &ctx);
        assert!(!m[1].content.contains(STEPS_RULE));
        assert!(!m[1].content.contains(FIXED_VALUES_HEADING));
        // Without input but nothing to extract: no empty heading.
        let ctx = SolutionContext {
            no_input: true,
            ..ctx
        };
        let m = solution_messages("Gib die Zahlen von 1 bis 40 aus.", "python", &ctx);
        assert!(!m[1].content.contains(FIXED_VALUES_HEADING));
        assert!(m[1].content.contains(STEPS_RULE));
    }

    #[test]
    fn solutions_get_no_comments_rule_instead_of_comment_duty() {
        for no_input in [false, true] {
            for lang in ["python", "java"] {
                let ctx = SolutionContext {
                    input_format: "eine Zahl",
                    output_format: "",
                    examples: &[],
                    output_templates: &[],
                    class_name: None,
                    no_input,
                };
                let system = &solution_messages(TIME_SHEET, lang, &ctx)[1].content;
                assert!(system.contains(NO_COMMENTS_RULE), "{system}");
                // The long comment per output line (values used) is gone;
                // without input only a short subtask label stays.
                assert!(
                    !system.contains("the values from the task it uses"),
                    "{system}"
                );
                assert_eq!(system.contains("just its subtask label"), no_input);
                // Named values stay asked for without input.
                assert_eq!(system.contains("own named variable"), no_input);
            }
        }
        assert!(STEPS_RULE.contains("at most eight words"));
        assert!(STEPS_RULE.contains("copied exactly as written in the task"));
        assert!(NO_COMMENTS_RULE.contains("variable names"));
    }

    #[test]
    fn truncated_repair_asks_for_a_shorter_complete_program() {
        let base = vec![ChatMessage::system("s"), ChatMessage::user("u")];
        let r = truncated_repair_messages(
            base,
            "```java
public class Main {",
            "java",
        );
        assert_eq!(r.len(), 4);
        assert_eq!(r[2].content, "```java\npublic class Main {");
        assert!(r[3].content.starts_with(TRUNCATED_REPAIR));
        assert!(r[3].content.contains("too long"));
        assert!(r[3].content.contains("shorter"));
        assert!(r[3].content.ends_with("exactly one ```java code block."));
    }

    #[test]
    fn solution_prompt_uses_class_from_task() {
        let ctx = SolutionContext {
            input_format: "",
            output_format: "",
            examples: &[],
            output_templates: &[],
            class_name: Some("Time"),
            no_input: false,
        };
        let m = solution_messages("Klasse Time", "java", &ctx);
        assert!(m[1].content.contains("`public class Time`"));
        assert!(m[1].content.contains("Time.java"));
        assert!(!m[1].content.contains("class Main"));
        assert!(m[1]
            .content
            .contains("Never print a prompt before reading input"));
        // Python ignores it.
        let m = solution_messages("x", "python", &ctx);
        assert!(!m[1].content.contains("Time"));
    }

    #[test]
    fn class_name_from_task_sheet() {
        let time = "Aufgabe 2: Uhrzeit\nÖffnen Sie die bereitgestellte Java-Klasse `Time`. \
                    Ergänzen Sie die Methode tick(), die die Uhrzeit um eine Sekunde weiterstellt.";
        assert_eq!(class_name_from_task(time).as_deref(), Some("Time"));
        for (text, want) in [
            (
                "Schreiben Sie eine Klasse Time, die eine Uhrzeit speichert.",
                Some("Time"),
            ),
            ("Die Klasse „Bruch“ soll Brüche kürzen.", Some("Bruch")),
            ("Ergänzen Sie die Datei Rechner.java.", Some("Rechner")),
            ("public class Konto {\n  // TODO\n}", Some("Konto")),
            ("Die Hauptklasse heißt Main.", None),
            ("Die Hauptklasse Main liest eine Zahl.", Some("Main")),
            // File name wins over a mentioned helper class.
            ("Klasse Helper hilft. Abgabe: Uhr.java", Some("Uhr")),
            // JDK classes and German nouns are no class names.
            ("Verwenden Sie die Klasse Scanner zum Einlesen.", None),
            ("Lesen Sie mit der Klasse `String` ein.", None),
            (
                "Ergänzen Sie in der Klasse Methoden für die Addition.",
                None,
            ),
            ("Schreiben Sie eine Klasse, die zwei Zahlen addiert.", None),
            ("Die Klassen Time und Date.", None),
            ("Eine klasse x mit kleinem Namen.", None),
            ("Klasse Ühr", None),
            // Contradicting names: no guess.
            ("Klasse Time und Klasse Datum", None),
            ("Lies zwei Zahlen ein und gib die Summe aus.", None),
            ("", None),
        ] {
            assert_eq!(class_name_from_task(text).as_deref(), want, "{text}");
        }
    }

    #[test]
    fn java_code_without_main_class_is_found() {
        let a = "```\npublic class Time { public static void main(String[] a) {} }\n```";
        assert!(extract_code(a, "java")
            .unwrap()
            .starts_with("public class Time"));
    }

    #[test]
    fn inputs_prompt_contains_format_examples_constraints() {
        let examples: Vec<(String, String)> = (1..=7)
            .map(|i| (format!("{i}\n"), format!("{}\n", i * 2)))
            .collect();
        let m = inputs_messages(
            "Verdopple n.",
            &InputsContext {
                input_format: "Eine Zahl n",
                output_format: "Das Doppelte von n",
                constraints: "1 <= n <= 1000",
                examples: &examples,
                known_inputs: &[],
            },
        );
        assert_eq!(m[0].content, COMMON_SYSTEM);
        assert!(m[1].content.contains(INPUTS_RULES));
        let u = &m[1].content;
        assert!(u.contains("Verdopple n."));
        assert!(u.contains("Input format: Eine Zahl n"));
        assert!(u.contains("Output format: Das Doppelte von n"));
        assert!(u.contains("Input limits (every input must respect them): 1 <= n <= 1000"));
        assert!(u.contains("Example 1\nInput:\n```\n1\n```\nExpected output:\n```\n2\n```"));
        // At most MAX_EXAMPLES pairs.
        assert!(u.contains(&format!("Example {MAX_EXAMPLES}\n")));
        assert!(!u.contains(&format!("Example {}\n", MAX_EXAMPLES + 1)));
        assert!(!u.contains("Known inputs"));
        assert!(INPUTS_RULES.contains("respect the input limits"));
        assert!(INPUTS_RULES.contains("Never write inputs the task does not require"));
        assert!(STRUCTURE_RULES.contains("inputConstraints"));
        let schema = structure_schema();
        assert_eq!(
            schema["properties"]["inputConstraints"]["maxLength"],
            MAX_FORMAT_CHARS
        );
        assert!(schema["required"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r == "inputConstraints"));
    }

    #[test]
    fn grade_hint_only_for_tasks_that_compare_grades() {
        let bench =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/ki-bench/tasks");
        let mut hit = Vec::new();
        for e in std::fs::read_dir(bench).unwrap() {
            let path = e.unwrap().path();
            let v: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            if compares_grades(v["text"].as_str().unwrap()) {
                hit.push(v["name"].as_str().unwrap().to_string());
            }
        }
        assert_eq!(hit, vec!["java-klassen-mehrdatei"]);
        assert!(compares_grades("Wie viele Noten sind 4 oder besser?"));
        assert!(compares_grades(
            "int besteNote() gibt die kleinste Note zurück."
        ));
        // Grades without comparison, or no grades.
        assert!(!compares_grades(
            "Lies Punkte und gib die Note als Zahl aus."
        ));
        assert!(!compares_grades("Notebook: die beste Wahl ist besser."));
        let ctx = ApiContext {
            free_demo: false,
            class_name: Some("Notenliste"),
            signatures: &[],
        };
        let m = api_solution_messages("Noten: 4 oder besser zählen.", "java", &ctx);
        assert!(m[1].content.ends_with(GRADE_SCALE_HINT), "{}", m[1].content);
        let m = api_solution_messages("Konto mit Saldo.", "java", &ctx);
        assert!(!m[1].content.contains("German grades"));
    }

    #[test]
    fn multi_file_prompts() {
        let layout = super::super::multi_file::expected_files(
            "Legen Sie die Klasse Konto im Paket `bank` an und die Klasse Main im Paket `app`.",
            "java",
        );
        let ctx = SolutionContext {
            input_format: "Buchungen",
            output_format: "Kontostand",
            examples: &[],
            output_templates: &[],
            class_name: None,
            no_input: false,
        };
        let m = multi_solution_messages("t", "java", &ctx, &layout);
        let user = &m[1].content;
        assert!(user.contains("one ```java code block per file"));
        assert!(user.contains("`// File: bank/Konto.java`"));
        assert!(user.contains("Exactly one class has `public static void main"));
        assert!(!user.contains("no package declaration"));
        assert!(user.contains(NO_COMMENTS_RULE));
        assert!(user.contains("\n\nInput format: Buchungen\nOutput format: Kontostand"));
        assert!(user.ends_with("Packages named by the task: `bank`, `app`"));
        let m = multi_solution_messages("t", "python", &ctx, &layout);
        assert!(m[1].content.contains("`# File: geometrie/punkt.py`"));
        assert!(m[1]
            .content
            .contains("starts with `main.py` in the top folder, which imports"));
        let named = super::super::multi_file::expected_files(
            "Das Hauptprogramm programm.py importiert das Modul `geometrie` (geometrie.py).",
            "python",
        );
        let m2 = multi_solution_messages("t", "python", &ctx, &named);
        assert!(m2[1].content.contains(
            "starts with `programm.py` in the top folder, which imports the other modules (e.g. \
             `from geometrie.punkt import Punkt`) and runs its code under `if __name__ == \
             \"__main__\":`;"
        ));
        assert_eq!(files_prefill("java"), "```java\n// File: ");
        assert_eq!(files_prefill("python"), "```python\n# File: ");
        let r = repair_messages_in(m, "a", "err", "python", SolutionFormat::Files);
        assert!(r[3].content.ends_with(
            "Answer with all files of the complete corrected program, one ```python code block \
             per file, each starting with its `# File:` line."
        ));
        let m = api_multi_solution_messages("t", "java", &ApiContext::default(), &layout);
        assert!(m[1]
            .content
            .starts_with(&format!("{}{API_SOLUTION_RULES}", shared_prefix("t"))));
        assert!(m[1].content.contains("Put every class into its own file"));
    }

    /// Repair after an error that every input hits (1.2.0, py-package:
    /// `NameError: name 'Punkt' is not defined`): the end of the message is
    /// shown, the answer format matches the solution.
    #[test]
    fn runtime_repair_shows_the_end_of_the_error() {
        let m = vec![ChatMessage::system("s"), ChatMessage::user("u")];
        let long = format!(
            "{}\nNameError: name 'Punkt' is not defined\n",
            "Traceback line\n".repeat(200)
        );
        let r = runtime_repair_messages_in(
            m.clone(),
            "```python\nx\n```",
            &long,
            "python",
            SolutionFormat::Files,
        );
        assert_eq!(r.len(), 4);
        assert_eq!(r[2].content, "```python\nx\n```");
        let c = &r[3].content;
        assert!(c.starts_with("The program compiles, but it stops with this error"));
        assert!(
            c.contains("NameError: name 'Punkt' is not defined\n```"),
            "{c}"
        );
        assert!(c.chars().count() < RUNTIME_ERROR_CHARS + 400, "{}", c.len());
        assert!(c.ends_with("each starting with its `# File:` line."));
        let r = runtime_repair_messages_in(m, "a", "  ", "java", SolutionFormat::Single);
        assert!(r[3].content.contains("(no error message)"));
        assert!(r[3].content.ends_with("in exactly one ```java code block."));
    }
}
