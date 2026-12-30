//! Deterministic check, without the model, whether a task only asks for a
//! class (attributes, constructors, methods) without a main program, e.g.
//! „Aufgabe 6.2 BankAccount“: „Erstellen Sie die Klasse BankAccount …
//! Implementieren Sie die Methoden deposit und withdraw …“ – nothing is
//! read, nothing is printed, the methods return values.
//!
//! Such a task has no stdin → stdout behaviour the test generation could
//! check: the solutions would have to invent a `main`, and its output would
//! become the "truth". Until class tests exist (issue #59, planned for
//! 1.2.0) the pipeline reports this honestly instead (see
//! [`super::pipeline::Unsupported::ApiTask`]).
//!
//! Conservative: a task is class-only if it names a class **and** members
//! (method, constructor, getter/setter, attribute) **and** has no hint of a
//! program (main program, „Programm“), of reading input (see
//! [`super::no_input::has_input_hint`]) or of printing output. A task that
//! asks for methods *and* a program (e.g. „Schreiben Sie das Programm
//! Backwards. Dieses Programm enthält die Methode …“) is no class-only
//! task.
//!
//! Such a task is a *method task with a demo program* (see
//! [`method_demo_task`]) if it asks for a method that returns a value, speaks
//! of a program, but asks for no console input or output: the tests then
//! assume an input/output behaviour (e.g. „read a line, print it reversed“)
//! the text does not ask for. The pipeline still generates tests, but never
//! shows more than yellow, with a note naming the method.

use super::no_input;

/// Parts of words that name a class.
const CLASS_PARTS: &[&str] = &["klasse", "class"];

/// Parts of words that name members of a class.
const MEMBER_PARTS: &[&str] = &[
    "methode",
    "method",
    "konstruktor",
    "constructor",
    "getter",
    "setter",
    "attribut",
    "attribute",
    "instanzvariable",
    "instance variable",
];

/// Whole words that hint at a program with a main method.
const PROGRAM_WORDS: &[&str] = &[
    "programm",
    "programms",
    "hauptprogramm",
    "testprogramm",
    "program",
    "programs",
    "main",
    "hauptmethode",
    "konsolenprogramm",
    "konsolenanwendung",
];

/// Parts of words that hint at printing output.
const OUTPUT_PARTS: &[&str] = &[
    "ausgabe",
    "ausgeb",
    "ausgegeb",
    "auszugeb",
    "system.out",
    "println",
    "printf",
    "print(",
    "stdout",
    "konsole",
    "bildschirm",
    "output",
    "prints",
    "display",
];

/// Whole words that hint at printing output („Gib … aus“, "print").
const OUTPUT_WORDS: &[&str] = &["gib", "print", "drucke", "anzeigen"];

fn words(lower: &str) -> Vec<&str> {
    lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Whether the text hints at printing output. Pure.
pub fn has_output_hint(text: &str) -> bool {
    let lower = text.to_lowercase();
    if OUTPUT_PARTS.iter().any(|p| lower.contains(p)) {
        return true;
    }
    let w = words(&lower);
    // „Geben Sie die Sekunden … aus“: a form of „geben“ and a separate „aus“.
    let geben = w
        .iter()
        .any(|x| matches!(*x, "geben" | "gebe" | "gibt" | "gebt"));
    w.iter().any(|x| OUTPUT_WORDS.contains(x)) || (geben && w.contains(&"aus"))
}

/// Whether the text asks for a program (main program, „Programm“). Pure.
pub fn has_program_hint(text: &str) -> bool {
    let lower = text.to_lowercase();
    words(&lower).iter().any(|w| PROGRAM_WORDS.contains(w))
}

/// The task asks only for a class with members, without a main program,
/// input or output (see the module documentation). Pure.
pub fn class_only_task(text: &str) -> bool {
    let lower = text.to_lowercase();
    CLASS_PARTS.iter().any(|p| lower.contains(p))
        && MEMBER_PARTS.iter().any(|p| lower.contains(p))
        && !has_program_hint(text)
        && !no_input::has_input_hint(text)
        && !has_output_hint(text)
}

/// Phrases that leave the values of a demonstration `main` to the student
/// (lower case): „Erstellen Sie mehrere Instanzen von …“.
const FREE_DEMO_PHRASES: &[&str] = &[
    "mehrere instanzen",
    "mehrere objekte",
    "einige instanzen",
    "einige objekte",
    "verschiedene instanzen",
    "verschiedene objekte",
    "several instances",
    "several objects",
    "some instances",
    "some objects",
];

/// Places of console **output**: „in der Konsole wird … ausgegeben“ would
/// otherwise count as console input („konsole“).
const OUTPUT_PLACES: &[&str] = &[
    "in der konsole",
    "auf der konsole",
    "auf die konsole",
    "in die konsole",
];

/// The task asks for classes with members, reads no input and leaves the
/// values of the demonstration `main` open (issue #97, „Main: Erstellen Sie
/// mehrere Instanzen von Product …“). Every solution invents other values,
/// so the outputs of a `main` can never agree; test programs call the
/// classes directly instead. Pure.
pub fn free_demo_class_task(text: &str) -> bool {
    // Line breaks and double spaces of a PDF do not split a phrase.
    let mut lower = text
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for p in OUTPUT_PLACES {
        lower = lower.replace(p, " ");
    }
    CLASS_PARTS.iter().any(|p| lower.contains(p))
        && MEMBER_PARTS.iter().any(|p| lower.contains(p))
        && FREE_DEMO_PHRASES.iter().any(|p| lower.contains(p))
        && !has_console_input_hint(&lower)
}

/// Parts of words that name a method or function.
const METHOD_PARTS: &[&str] = &["method", "funktion", "function"];

/// Parts of words that say a method returns a value („zurückliefern“,
/// „zurückgibt“, „Rückgabewert“, "returns").
const RETURN_PARTS: &[&str] = &[
    "zurückliefer",
    "zurückgeliefert",
    "zurückzuliefer",
    "zurückgeb",
    "zurückgib",
    "zurückgegeb",
    "zurückzugeb",
    "rückgabe",
    "return",
];

/// Phrases with „Eingabe“/"input" that name a method parameter, not console
/// input („die einen String als Eingabeparameter erhält“).
const PARAMETER_PHRASES: &[&str] = &[
    "eingabeparameter",
    "eingabe-parameter",
    "input parameter",
    "input-parameter",
    "input argument",
];

/// Words directly before „(“ that are no method name.
const NOT_A_METHOD: &[&str] = &[
    "if", "for", "while", "switch", "catch", "return", "new", "main", "print", "println", "printf",
    "format", "input", "len", "str", "int",
];

/// Whether the text asks for console input; a method's „Eingabeparameter“
/// is no console input. Pure.
pub fn has_console_input_hint(text: &str) -> bool {
    let mut lower = text.to_lowercase();
    for p in PARAMETER_PHRASES {
        lower = lower.replace(p, " ");
    }
    no_input::has_input_hint(&lower)
}

/// The name of the method the text asks for: the first word directly
/// followed by „(“ that starts with a lower-case letter and is no keyword
/// (`public static String reverseString(String str)` → `reverseString`).
/// Pure.
pub fn method_name(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let starts = (c.is_ascii_alphabetic() || c == '_')
            && (i == 0
                || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_' || chars[i - 1] == '.'));
        if !starts {
            i += 1;
            continue;
        }
        let begin = i;
        while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
            i += 1;
        }
        let word: String = chars[begin..i].iter().collect();
        if chars.get(i) == Some(&'(')
            && word.starts_with(|c: char| c.is_ascii_lowercase())
            && !NOT_A_METHOD.contains(&word.as_str())
        {
            return Some(word);
        }
    }
    None
}

/// A method task with a demo program: the text asks for a method that
/// returns a value **and** speaks of a program, but asks neither for
/// console input (see [`has_console_input_hint`]) nor for printed output
/// (see [`has_output_hint`]), and it is no class-only task. Example:
/// „Schreiben Sie das Programm Backwards. Dieses Programm enthält die
/// Methode public static String reverseString(String str) … würde z.B.
/// “inU” zurückliefern.“ Returns the method's name if it can be found
/// (`Some(None)`: a method task without a recognisable name), `None` for
/// every other task. Pure.
pub fn method_demo_task(text: &str) -> Option<Option<String>> {
    let lower = text.to_lowercase();
    let is = METHOD_PARTS.iter().any(|p| lower.contains(p))
        && RETURN_PARTS.iter().any(|p| lower.contains(p))
        && has_program_hint(text)
        && !has_console_input_hint(text)
        && !has_output_hint(text)
        && !class_only_task(text);
    is.then(|| method_name(text))
}

/// Kind of a task whose tests call classes and methods directly (test
/// programs, issue #59) instead of feeding stdin to a main program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKind {
    /// Only classes with members, no main program (see [`class_only_task`]),
    /// or with a freely designed demo `main` (see [`free_demo_class_task`]).
    ClassOnly,
    /// A method plus a program, without console input/output (see
    /// [`method_demo_task`]).
    MethodDemo,
}

/// The task's tests are test programs (see [`ApiKind`]); `None` for a
/// normal program task (stdin → stdout). Deterministic, no model. Pure.
pub fn api_task_kind(text: &str) -> Option<ApiKind> {
    if class_only_task(text) || free_demo_class_task(text) {
        Some(ApiKind::ClassOnly)
    } else if method_demo_task(text).is_some() {
        Some(ApiKind::MethodDemo)
    } else {
        None
    }
}

/// Java keywords and types that may stand before a method name in a
/// signature (`public static String reverseString(String str)`).
const SIGNATURE_WORDS: &[&str] = &[
    "public",
    "private",
    "protected",
    "static",
    "final",
    "abstract",
    "synchronized",
    "void",
    "int",
    "long",
    "short",
    "byte",
    "double",
    "float",
    "boolean",
    "char",
];

/// A word of a declaration before the method name: a modifier, a primitive
/// type or a type name (capital first letter, generics/arrays allowed).
fn declaration_word(w: &str) -> bool {
    SIGNATURE_WORDS.contains(&w)
        || (w.starts_with(|c: char| c.is_ascii_uppercase())
            && w.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_<>[],.".contains(c)))
}

/// A parameter list of a declaration (`double amount`, `String str, int
/// n`, empty): only type and name per parameter, no literal values (a call
/// like `reverseString(“Uni”)` is an example, not a signature).
fn parameter_list(params: &str) -> bool {
    let p = params.trim();
    p.is_empty()
        || p.split(',').all(|param| {
            let words: Vec<&str> = param.split_whitespace().collect();
            words.len() >= 2
                && words.iter().all(|w| {
                    w.chars()
                        .all(|c| c.is_ascii_alphanumeric() || "_<>[].".contains(c))
                        && !w.starts_with(|c: char| c.is_ascii_digit())
                })
        })
}

/// Signatures and member names the task text states literally, in order
/// of appearance: declarations with typed parameters (`public static String
/// reverseString(String str)`, `deposit(double amount)`) and getter/setter
/// names (`getOwnerName`). Calls with values (`reverseString(“Uni”)`) are
/// examples and left out. For the prompts of test programs and class
/// solutions. Pure.
pub fn signature_hints(text: &str) -> Vec<String> {
    let mut out: Vec<(String, String)> = Vec::new();
    let add = |out: &mut Vec<(String, String)>, name: &str, hint: String| {
        match out.iter_mut().find(|(n, _)| n == name) {
            // A full declaration wins over a bare name.
            Some((_, h)) if hint.len() > h.len() => *h = hint,
            Some(_) => {}
            None => out.push((name.to_string(), hint)),
        }
    };
    for line in text.lines() {
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            let starts = (c.is_ascii_alphabetic() || c == '_')
                && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_'));
            if !starts {
                i += 1;
                continue;
            }
            let begin = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[begin..i].iter().collect();
            let lower_start = word.starts_with(|c: char| c.is_ascii_lowercase());
            if chars.get(i) == Some(&'(') && lower_start && !NOT_A_METHOD.contains(&word.as_str()) {
                let Some(close) = chars[i..].iter().position(|&c| c == ')') else {
                    continue;
                };
                let params: String = chars[i + 1..i + close].iter().collect();
                if !parameter_list(&params) {
                    continue;
                }
                // Modifiers and return type directly before the name.
                let before: String = chars[..begin].iter().collect();
                // The return type right before the name, modifiers before it.
                let prefix: Vec<&str> = before
                    .split_whitespace()
                    .rev()
                    .enumerate()
                    .take_while(|(k, w)| {
                        if *k == 0 {
                            declaration_word(w)
                        } else {
                            SIGNATURE_WORDS.contains(w)
                        }
                    })
                    .map(|(_, w)| w)
                    .collect();
                let mut decl: Vec<&str> = prefix.into_iter().rev().collect();
                // „Methode deposit(double amount)“: no type before the name.
                if decl
                    .iter()
                    .all(|w| w.starts_with(|c: char| c.is_ascii_uppercase()))
                    && !decl.contains(&"String")
                {
                    decl.clear();
                }
                let sig = format!(
                    "{}{word}({})",
                    decl.iter().map(|w| format!("{w} ")).collect::<String>(),
                    params.trim()
                );
                add(&mut out, &word, sig);
                continue;
            }
            let accessor = ["get", "set", "is"].iter().any(|p| {
                word.strip_prefix(p)
                    .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase()))
            });
            if accessor {
                add(&mut out, &word, word.clone());
            }
        }
    }
    out.into_iter().map(|(_, h)| h).collect()
}

/// The class a class or method task is about: the Java class named by the
/// task ([`super::prompts::class_name_from_task`]), else the name after
/// „Programm“/"program" („Schreiben Sie das Programm Backwards“ →
/// `Backwards`). Pure.
pub fn api_class_name(text: &str) -> Option<String> {
    if let Some(c) = super::prompts::class_name_from_task(text) {
        return Some(c);
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let names: Vec<String> = words
        .windows(2)
        .filter(|w| matches!(w[0].to_lowercase().as_str(), "programm" | "program"))
        .map(|w| {
            w[1].trim_matches(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .to_string()
        })
        .filter(|n| {
            n.starts_with(|c: char| c.is_ascii_uppercase())
                && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && n.len() <= 64
        })
        .collect();
    match names.as_slice() {
        [first, rest @ ..] if rest.iter().all(|n| n == first) => Some(first.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rebuilt, anonymous sheet in the shape of issue #97: classes with
    /// members, console output by the methods, a `main` with free values.
    const FREE_DEMO: &str = "Aufgabe (Bibliothek)\n\
        Implementieren Sie die folgenden Klassen und Methoden.\n\
        Book: getTitle(): Gibt den Titel zurück.\n\
        Library: lend(Book book): In der Konsole wird folgendes ausgegeben:\n\
        Lent <title>.\n\
        Main\n\
        • Erstellen Sie mehrere\n\
        Instanzen von Book und simulieren Sie Ausleihen am 14.12.2026.";

    #[test]
    fn class_task_with_a_free_demo_main_gets_test_programs() {
        assert!(!class_only_task(FREE_DEMO));
        assert!(free_demo_class_task(FREE_DEMO));
        assert_eq!(api_task_kind(FREE_DEMO), Some(ApiKind::ClassOnly));
        // Console input or fixed demo values: still a program task.
        let input = format!("{FREE_DEMO} Lesen Sie den Titel über die Tastatur ein.");
        assert!(!free_demo_class_task(&input));
        let fixed = FREE_DEMO.replace("mehrere\nInstanzen", "eine Instanz");
        assert_ne!(fixed, FREE_DEMO);
        assert_eq!(api_task_kind(&fixed), None);
    }

    /// Aufgabe 6.3 Backwards (OOP, Hausaufgabenblatt 6), verbatim.
    const BACKWARDS: &str = "Aufgabe 6.3 (Backwards)\n\
        Schreiben Sie das Programm Backwards. Dieses Programm enthält die Methode \
        public static String reverseString(String str), die einen String als \
        Eingabeparameter erhält. Die Methode soll die darin enthaltene Buchstabenfolge \
        umkehren und in einen String speichern, der der Rückgabewert der Methode ist. Der \
        Aufruf von reverseString(“Uni”) würde z.B. “inU” zurückliefern.\n\
        Laden Sie Ihren Quellcode auf den DevCheck hoch.";

    const TIME: &str = "Aufgabe 2.2 Time\n\
        Schreiben Sie eine Klasse Time. Die aktuelle Uhrzeit ist 15:17:51.\n\
        a) Speichern Sie Stunde, Minute und Sekunde in Variablen.\n\
        b) Geben Sie die Sekunden seit Mitternacht in folgendem Format aus:\n\
        12345678 seconds have passed since midnight.";

    #[test]
    fn bank_account_is_class_only() {
        assert!(class_only_task(no_input::tests::BANK_ACCOUNT));
    }

    #[test]
    fn backwards_is_a_program() {
        // „Schreiben Sie das Programm Backwards“: methods plus a program.
        assert!(has_program_hint(BACKWARDS));
        assert!(!class_only_task(BACKWARDS));
    }

    #[test]
    fn classes_with_output_or_input_are_programs() {
        assert!(!class_only_task(TIME));
        for t in [
            "Schreiben Sie eine Klasse Punkt mit der Methode abstand. Lies zwei Punkte ein.",
            "Erstellen Sie die Klasse Kreis mit einer Methode flaeche und geben Sie die Fläche \
             für r = 2 aus.",
            "Erstellen Sie die Klasse Zaehler mit der Methode erhoehen. Testen Sie sie in einer \
             main-Methode.",
            "Write a class Counter with a method increment and print the result.",
            "Erstellen Sie die Klasse Konto mit der Methode einzahlen. Die Ausgabe soll so \
             aussehen: Kontostand: 5",
        ] {
            assert!(!class_only_task(t), "{t}");
        }
    }

    #[test]
    fn backwards_is_a_method_demo_task() {
        assert!(!has_console_input_hint(BACKWARDS));
        assert!(!has_output_hint(BACKWARDS));
        assert_eq!(
            method_demo_task(BACKWARDS),
            Some(Some("reverseString".to_string()))
        );
    }

    #[test]
    fn class_and_io_tasks_are_no_method_demo_tasks() {
        // Class only: stays an API task.
        assert!(method_demo_task(no_input::tests::BANK_ACCOUNT).is_none());
        // „Geben Sie … aus“: a normal program.
        assert!(method_demo_task(TIME).is_none());
        for t in [
            // Method plus console input.
            "Schreiben Sie das Programm Backwards mit der Methode public static String              reverseString(String str), die den umgekehrten String zurückgibt. Das Programm              liest eine Zeile über die Konsole ein und gibt sie umgekehrt aus.",
            "Schreiben Sie ein Programm mit der Methode int doppelt(int n), die 2·n              zurückliefert. Verwenden Sie einen Scanner für die Eingabe.",
            "Write a program with a method square(int x) that returns x*x. The user enters x.",
            // Method plus output.
            "Schreiben Sie ein Programm mit der Methode summe(int a, int b), die die Summe              zurückgibt, und geben Sie summe(2, 3) aus.",
            "Write a program with a function square(x) that returns x*x and print square(4).",
            // No return value / no program.
            "Schreiben Sie eine Methode, die zwei Zahlen addiert.",
            "Schreiben Sie die Methode max(int a, int b), die das Maximum zurückgibt.",
            "Lies eine ganze Zahl n und gib 2·n aus.",
        ] {
            assert!(method_demo_task(t).is_none(), "{t}");
        }
    }

    #[test]
    fn method_demo_tasks_without_signature() {
        assert_eq!(
            method_demo_task(
                "Schreiben Sie ein Programm mit einer Funktion, die die Quersumme einer Zahl                  zurückgibt."
            ),
            Some(None)
        );
        assert_eq!(
            method_demo_task(
                "Write a program with a method isPrime(int n) that returns true if n is prime."
            ),
            Some(Some("isPrime".to_string()))
        );
    }

    #[test]
    fn method_names() {
        assert_eq!(
            method_name("Aufgabe 6.3 (Backwards) die Methode foo(int x)"),
            Some("foo".into())
        );
        assert_eq!(method_name("if (x) main(args) System.out.println(x)"), None);
        assert_eq!(method_name("keine Klammern"), None);
    }

    #[test]
    fn plain_programs_are_no_class_tasks() {
        for t in [
            "Lies eine ganze Zahl n und gib 2·n aus.",
            "Note aus Punktzahl\n\nLies eine ganze Punktzahl zwischen 0 und 100 und gib die \
             Note als Zahl aus.",
            "Schreiben Sie eine Methode, die zwei Zahlen addiert.",
        ] {
            assert!(!class_only_task(t), "{t}");
        }
    }

    #[test]
    fn english_class_tasks_are_recognised() {
        assert!(class_only_task(
            "Write a class Stack with the methods push(int x), pop() and isEmpty(). pop() \
             returns the removed value."
        ));
        assert!(class_only_task(
            "Implementieren Sie die Klasse Bruch mit einem Konstruktor Bruch(int z, int n) und \
             der Methode kuerzen(), die den gekürzten Bruch zurückgibt."
        ));
    }

    /// Every task text of the KI-Benchmark: only bankaccount, py-bankkonto,
    /// java-klassen-mehrdatei and backwards are class/method tasks; every
    /// program task stays a program task.
    #[test]
    fn benchmark_tasks_keep_their_kind() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/ki-bench/tasks");
        let mut seen = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|x| x != "json") {
                continue;
            }
            let task: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let name = task["name"].as_str().unwrap();
            let kind = api_task_kind(task["text"].as_str().unwrap());
            let expected = match name {
                "bankaccount" | "py-bankkonto" | "java-klassen-mehrdatei" => {
                    Some(ApiKind::ClassOnly)
                }
                "backwards" => Some(ApiKind::MethodDemo),
                _ => None,
            };
            assert_eq!(kind, expected, "{name}");
            seen += 1;
        }
        assert!(seen >= 11, "{seen}");
        assert_eq!(api_task_kind(BACKWARDS), Some(ApiKind::MethodDemo));
        assert_eq!(api_task_kind(TIME), None);
        // „Lies n ein … verwende die Methode isPrime“: a program task.
        assert_eq!(
            api_task_kind(
                "Lies eine Zahl n ein und gib aus, ob sie eine Primzahl ist. Verwende dafür die \
                 Methode boolean isPrime(int n), die true zurückgibt, wenn n prim ist."
            ),
            None
        );
    }

    #[test]
    fn signatures_from_the_task_text() {
        assert_eq!(
            signature_hints(BACKWARDS),
            vec!["public static String reverseString(String str)"]
        );
        assert_eq!(
            signature_hints(no_input::tests::BANK_ACCOUNT),
            vec![
                "getOwnerName",
                "setOwnerName",
                "getBalance",
                "deposit(double amount)",
                "withdraw(double amount)"
            ]
        );
        assert_eq!(
            signature_hints("Implementieren Sie die Klasse Bruch mit einem Konstruktor Bruch(int z, int n) und der Methode int kuerzen(), sowie boolean isEmpty()."),
            vec!["int kuerzen()", "boolean isEmpty()"]
        );
        // Calls with values are examples, not signatures.
        assert!(signature_hints("Der Aufruf foo(3) liefert 4, bar(\"x\") liefert y.").is_empty());
        assert!(signature_hints(TIME).is_empty());
    }

    #[test]
    fn class_names_of_api_tasks() {
        assert_eq!(api_class_name(BACKWARDS).as_deref(), Some("Backwards"));
        assert_eq!(
            api_class_name(no_input::tests::BANK_ACCOUNT).as_deref(),
            Some("BankAccount")
        );
        assert_eq!(
            api_class_name("Schreiben Sie eine Methode, die zwei Zahlen addiert."),
            None
        );
        assert_eq!(
            api_class_name("Schreiben Sie das Programm A. Das Programm B ruft es auf."),
            None
        );
    }
}
