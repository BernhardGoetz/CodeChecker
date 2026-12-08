//! Understandable German messages when a test program does not fit the
//! submission (issue #59): from `javac` errors („cannot find symbol …
//! method deposit(int) … location: variable a of type BankAccount“) and
//! from Python tracebacks raised in the test program itself
//! (`AttributeError`, `NameError`, `TypeError` of a call). Pure,
//! unit-tested with real compiler and interpreter texts.

/// Value after `key` in a javac detail line (`  symbol:   method x(int)`).
fn detail<'a>(lines: &[&'a str], key: &str) -> Option<&'a str> {
    lines
        .iter()
        .map(|l| l.trim())
        .find_map(|l| l.strip_prefix(key))
        .map(str::trim)
}

/// The type in a javac `location:` value: `variable a of type BankAccount`
/// → `BankAccount`, `class Backwards` → `Backwards`.
fn location_type(location: &str) -> &str {
    if let Some((_, t)) = location.rsplit_once(" of type ") {
        return t.trim();
    }
    location
        .strip_prefix("class ")
        .or_else(|| location.strip_prefix("interface "))
        .unwrap_or(location)
        .trim()
}

/// Shortens `bank.BankAccount` to `BankAccount` for messages.
fn simple(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// German messages for the errors in `javac` output (each error once).
pub fn java(stderr: &str) -> Vec<String> {
    let lines: Vec<&str> = stderr.lines().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let Some((_, msg)) = lines[i].split_once(": error: ") else {
            i += 1;
            continue;
        };
        let msg = msg.trim();
        // Detail lines up to the next error.
        let end = (i + 1..lines.len())
            .find(|&k| lines[k].contains(": error: "))
            .unwrap_or(lines.len());
        let details = &lines[i + 1..end];
        if let Some(text) = java_message(msg, details) {
            if !out.contains(&text) {
                out.push(text);
            }
        }
        i = end;
    }
    out
}

fn java_message(msg: &str, details: &[&str]) -> Option<String> {
    if msg == "cannot find symbol" {
        let symbol = detail(details, "symbol:")?;
        let location = detail(details, "location:").map(location_type);
        if let Some(m) = symbol.strip_prefix("method ") {
            return Some(match location {
                Some(t) if t != super::test_program::JAVA_CLASS => format!(
                    "Methode {m} fehlt in {} oder hat eine andere Signatur.",
                    simple(t)
                ),
                _ => format!("Methode {m} nicht gefunden – heißt sie anders?"),
            });
        }
        if let Some(c) = symbol.strip_prefix("class ") {
            return Some(format!(
                "Klasse {c} nicht gefunden – heißt die Klasse anders (Groß-/Kleinschreibung)?"
            ));
        }
        if let Some(v) = symbol.strip_prefix("variable ") {
            return Some(match location {
                Some(t) if t != super::test_program::JAVA_CLASS => format!(
                    "{v} fehlt in {} (Attribut oder Konstante) oder heißt anders.",
                    simple(t)
                ),
                _ => format!("{v} nicht gefunden – fehlt eine Klasse oder heißt sie anders?"),
            });
        }
        return None;
    }
    if let Some(rest) = msg.strip_prefix("constructor ") {
        // constructor X in class X cannot be applied to given types;
        let class = rest.split_whitespace().next()?;
        let found = detail(details, "found:").unwrap_or("");
        let required = detail(details, "required:").unwrap_or("");
        return Some(format!(
            "Konstruktor {class}({}) fehlt in {class} oder hat andere Parameter (vorhanden: \
             {class}({})).",
            args(found),
            args(required)
        ));
    }
    if let Some(rest) = msg.strip_prefix("no suitable constructor found for ") {
        let (class, list) = split_call(rest);
        return Some(format!(
            "Konstruktor {class}({list}) fehlt in {class} oder hat andere Parameter."
        ));
    }
    if let Some(rest) = msg.strip_prefix("method ") {
        // method deposit in class BankAccount cannot be applied to given types;
        let mut words = rest.split_whitespace();
        let name = words.next()?;
        let class = rest
            .split_once(" in class ")
            .and_then(|(_, r)| r.split_whitespace().next())
            .unwrap_or("der Klasse");
        let found = detail(details, "found:").unwrap_or("");
        let required = detail(details, "required:").unwrap_or("");
        return Some(format!(
            "Methode {name}({}) fehlt in {} oder hat andere Parameter (vorhanden: {name}({})).",
            args(found),
            simple(class),
            args(required)
        ));
    }
    if let Some(rest) = msg.strip_prefix("no suitable method found for ") {
        let (name, list) = split_call(rest);
        return Some(format!(
            "Methode {name}({list}) fehlt oder hat andere Parameter."
        ));
    }
    if let Some(rest) = msg.strip_prefix("non-static method ") {
        let m = rest.split(" cannot").next().unwrap_or(rest);
        return Some(format!(
            "Methode {m} ist nicht static, wird vom Testprogramm aber über den Klassennamen \
             aufgerufen (laut Aufgabe static?)."
        ));
    }
    if let Some((what, owner)) = msg.split_once(" has private access in ") {
        return Some(format!(
            "{what} ist in {} private und kann nicht aufgerufen werden.",
            owner.trim()
        ));
    }
    if let Some((class, pkg)) = msg.split_once(" is not public in ") {
        let pkg = pkg.split(';').next().unwrap_or(pkg).trim();
        return Some(format!(
            "Klasse {class} ist im Paket {pkg} nicht public und kann von außen nicht benutzt \
             werden."
        ));
    }
    if let Some(rest) = msg.strip_prefix("reference to ") {
        let name = rest.split_whitespace().next().unwrap_or(rest);
        return Some(format!(
            "Den Namen {name} gibt es in mehreren Paketen der Abgabe – das Testprogramm kann ihn \
             nicht eindeutig zuordnen."
        ));
    }
    if let Some(rest) = msg.strip_prefix("incompatible types: ") {
        if let Some((from, to)) = rest.split_once(" cannot be converted to ") {
            return Some(format!(
                "Rückgabetyp passt nicht: {} statt {} (andere Signatur als in der Aufgabe?).",
                from.trim(),
                to.trim()
            ));
        }
        return Some(format!("Typen passen nicht: {rest}."));
    }
    if msg.starts_with("'void' type not allowed here") {
        return Some(
            "Eine Methode gibt nichts zurück (void), das Testprogramm erwartet aber einen \
             Rückgabewert."
                .into(),
        );
    }
    None
}

/// `deposit(int,int)` → (`deposit`, `int, int`).
fn split_call(call: &str) -> (&str, String) {
    let call = call.trim();
    match call.split_once('(') {
        Some((name, rest)) => (name, args(rest.trim_end_matches(')'))),
        None => (call, String::new()),
    }
}

/// javac argument lists (`String,double`, `no arguments`) as Java text.
fn args(list: &str) -> String {
    let l = list.trim();
    if l.is_empty() || l == "no arguments" {
        String::new()
    } else {
        l.split(',').map(str::trim).collect::<Vec<_>>().join(", ")
    }
}

/// German message for a Python traceback whose last frame is in the test
/// program (`program_path`): the program does not fit the submission. An
/// error raised inside the submission's own code is a normal runtime
/// error (`None`).
pub fn python(stderr: &str, program_path: &str) -> Option<String> {
    let lines: Vec<&str> = stderr.lines().collect();
    let last_frame = lines
        .iter()
        .rev()
        .find(|l| l.trim_start().starts_with("File \""))?;
    let file = last_frame
        .trim_start()
        .strip_prefix("File \"")?
        .split('"')
        .next()?;
    if file != program_path {
        return None;
    }
    let last = lines.iter().rev().find(|l| {
        let t = l.trim();
        !t.is_empty() && !t.starts_with('^') && !t.starts_with('~') && !l.starts_with(' ')
    })?;
    let (kind, msg) = last.split_once(": ")?;
    let quoted = |s: &str| -> Vec<String> {
        s.split('\'')
            .enumerate()
            .filter(|(i, _)| i % 2 == 1)
            .map(|(_, p)| p.to_string())
            .collect()
    };
    match kind.trim() {
        "NameError" => {
            let name = quoted(msg).into_iter().next()?;
            Some(format!(
                "Klasse oder Funktion „{name}“ nicht gefunden – heißt sie anders \
                 (Groß-/Kleinschreibung)?"
            ))
        }
        "AttributeError" => {
            let q = quoted(msg);
            let (owner, attr) = match q.as_slice() {
                [owner, attr, ..] => (owner.clone(), attr.clone()),
                _ => return None,
            };
            Some(format!(
                "„{attr}“ fehlt in {owner} (Methode oder Attribut) oder heißt anders."
            ))
        }
        "TypeError"
            if [
                "positional argument",
                "takes no arguments",
                "unexpected keyword argument",
                "required keyword",
            ]
            .iter()
            .any(|p| msg.contains(p)) =>
        {
            let call = msg
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches("()");
            Some(match call.strip_suffix(".__init__") {
                Some(class) => format!(
                    "Der Konstruktor von {class} hat in der Abgabe andere Parameter (Python: {msg})."
                ),
                None => format!(
                    "Der Aufruf von {call} passt nicht zur Signatur in der Abgabe (Python: {msg})."
                ),
            })
        }
        "ModuleNotFoundError" | "ImportError" => Some(format!(
            "Das Testprogramm kann etwas nicht importieren ({msg}) – heißt die Klasse oder das \
             Modul anders?"
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = "/work/.code-pruefer/t1/CodePrueferTest.java";

    fn javac(errors: &str) -> String {
        format!("{errors}\n1 error\n")
    }

    #[test]
    fn missing_method_on_object() {
        let s = javac(&format!(
            "{T}:4: error: cannot find symbol\n        System.out.println(a.deposit(100));\n                            ^\n  symbol:   method deposit(int)\n  location: variable a of type BankAccount"
        ));
        assert_eq!(
            java(&s),
            vec!["Methode deposit(int) fehlt in BankAccount oder hat eine andere Signatur."]
        );
    }

    #[test]
    fn missing_static_method_and_class() {
        let s = format!(
            "{T}:3: error: cannot find symbol\n        System.out.println(Backwards.reverse(\"Uni\"));\n                                    ^\n  symbol:   method reverse(String)\n  location: class Backwards\n{T}:4: error: cannot find symbol\n        Konto k = new Konto();\n        ^\n  symbol:   class Konto\n  location: class CodePrueferTest\n{T}:4: error: cannot find symbol\n        Konto k = new Konto();\n                      ^\n  symbol:   class Konto\n  location: class CodePrueferTest\n3 errors\n"
        );
        assert_eq!(
            java(&s),
            vec![
                "Methode reverse(String) fehlt in Backwards oder hat eine andere Signatur.",
                "Klasse Konto nicht gefunden – heißt die Klasse anders (Groß-/Kleinschreibung)?"
            ]
        );
    }

    #[test]
    fn constructor_and_method_arguments() {
        let s = javac(&format!(
            "{T}:3: error: constructor BankAccount in class BankAccount cannot be applied to given types;\n        BankAccount a = new BankAccount(\"Max\");\n                        ^\n  required: no arguments\n  found:    String\n  reason: actual and formal argument lists differ in length"
        ));
        assert_eq!(
            java(&s),
            vec!["Konstruktor BankAccount(String) fehlt in BankAccount oder hat andere Parameter (vorhanden: BankAccount())."]
        );
        let s = javac(&format!(
            "{T}:4: error: method deposit in class BankAccount cannot be applied to given types;\n        a.deposit(1, 2);\n         ^\n  required: double\n  found:    int,int\n  reason: actual and formal argument lists differ in length"
        ));
        assert_eq!(
            java(&s),
            vec!["Methode deposit(int, int) fehlt in BankAccount oder hat andere Parameter (vorhanden: deposit(double))."]
        );
        let s = javac(&format!(
            "{T}:3: error: no suitable constructor found for BankAccount(String,int)\n  constructor BankAccount.BankAccount() is not applicable"
        ));
        assert_eq!(
            java(&s),
            vec!["Konstruktor BankAccount(String, int) fehlt in BankAccount oder hat andere Parameter."]
        );
    }

    #[test]
    fn other_javac_errors() {
        for (err, needle) in [
            ("non-static method reverseString(String) cannot be referenced from a static context", "nicht static"),
            ("balance has private access in BankAccount", "private"),
            ("BankAccount is not public in bank; cannot be accessed from outside package", "Paket bank nicht public"),
            ("reference to Util is ambiguous", "mehreren Paketen"),
            ("incompatible types: void cannot be converted to String", "void statt String"),
            ("'void' type not allowed here", "void"),
        ] {
            let m = java(&javac(&format!("{T}:3: error: {err}\n  x\n  ^")));
            assert_eq!(m.len(), 1, "{err}");
            assert!(m[0].contains(needle), "{err}: {m:?}");
        }
        assert!(java(&javac(&format!("{T}:3: error: ';' expected"))).is_empty());
        assert!(java("").is_empty());
    }

    const P: &str = "/work/.code-pruefer/t1.py";

    fn traceback(frames: &[&str], last: &str) -> String {
        let mut s = String::from("Traceback (most recent call last):\n");
        s.push_str("  File \"/work/.code-pruefer/loader.py\", line 120, in <module>\n    main()\n");
        for f in frames {
            s.push_str(&format!(
                "  File \"{f}\", line 3, in <module>\n    x\n    ^^^\n"
            ));
        }
        s.push_str(last);
        s.push('\n');
        s
    }

    #[test]
    fn python_errors_in_the_test_program() {
        let s = traceback(
            &[P],
            "AttributeError: 'BankAccount' object has no attribute 'deposit'",
        );
        assert_eq!(
            python(&s, P).unwrap(),
            "„deposit“ fehlt in BankAccount (Methode oder Attribut) oder heißt anders."
        );
        let s = traceback(&[P], "AttributeError: type object 'Backwards' has no attribute 'reverse_string'. Did you mean: 'reverseString'?");
        assert!(python(&s, P)
            .unwrap()
            .contains("„reverse_string“ fehlt in Backwards"));
        let s = traceback(&[P], "NameError: name 'BankAccount' is not defined");
        assert!(python(&s, P)
            .unwrap()
            .contains("„BankAccount“ nicht gefunden"));
        let s = traceback(
            &[P],
            "TypeError: BankAccount.deposit() takes 1 positional argument but 2 were given",
        );
        let m = python(&s, P).unwrap();
        assert!(
            m.starts_with("Der Aufruf von BankAccount.deposit passt nicht"),
            "{m}"
        );
        let s = traceback(
            &[P],
            "TypeError: BankAccount.__init__() missing 1 required positional argument: 'owner'",
        );
        assert!(python(&s, P)
            .unwrap()
            .starts_with("Der Konstruktor von BankAccount hat"));
    }

    #[test]
    fn python_errors_in_the_submission_are_runtime_errors() {
        let s = traceback(
            &[P, "/work/main.py"],
            "AttributeError: 'BankAccount' object has no attribute 'balanc'",
        );
        assert_eq!(python(&s, P), None);
        let s = traceback(&[P], "ZeroDivisionError: division by zero");
        assert_eq!(python(&s, P), None);
        let s = traceback(
            &[P],
            "TypeError: unsupported operand type(s) for +: 'int' and 'str'",
        );
        assert_eq!(python(&s, P), None);
        assert_eq!(python("", P), None);
    }
}
