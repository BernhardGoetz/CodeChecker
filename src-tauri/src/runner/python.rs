//! Python programs from several files (modules and packages): which file
//! is started and how. Pure, unit-tested.
//!
//! A start file in the root folder runs as `python -u main.py` (as in
//! 1.1.2). A start file in a sub folder runs as module (`python -u -m
//! app.main`, cwd `/work`): `python app/main.py` would put `/work/app`
//! first on `sys.path`, so `import bank` from the root folder would fail.

/// Name of the start file chosen automatically in the root folder.
pub const DEFAULT_START: &str = "main.py";

/// Module name of a file path: `app/main.py` → `app.main`,
/// `pkg/__init__.py` → `pkg`.
pub fn module_name(path: &str) -> String {
    let stem = path.strip_suffix(".py").unwrap_or(path);
    let stem = stem.strip_suffix("/__init__").unwrap_or(stem);
    stem.replace('/', ".")
}

/// `name` is a valid Python identifier (ASCII subset; paths are ASCII).
fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Whether the file can be imported (every folder and the file name are
/// identifiers): `my-tool.py` or `2tes_blatt/x.py` cannot.
pub fn is_importable(path: &str) -> bool {
    let stem = path.strip_suffix(".py").unwrap_or(path);
    stem.split('/').all(is_identifier)
}

/// Is `path` directly in the root folder?
fn in_root(path: &str) -> bool {
    !path.contains('/')
}

/// Whether the code has a top-level `if __name__ == "__main__":` (also
/// with `'`, swapped operands or parentheses). Comments and lines inside
/// triple-quoted strings do not count.
pub fn has_main_guard(code: &str) -> bool {
    let mut in_triple: Option<&str> = None;
    for line in code.lines() {
        let starts_inside = in_triple.is_some();
        // Track triple-quoted strings across lines (single-line strings and
        // comments cannot span lines).
        let mut rest = line;
        loop {
            match in_triple {
                Some(q) => match rest.find(q) {
                    Some(end) => {
                        rest = &rest[end + 3..];
                        in_triple = None;
                    }
                    None => break,
                },
                None => {
                    let code_part = strip_comment(rest);
                    let next = ["\"\"\"", "'''"]
                        .iter()
                        .filter_map(|q| code_part.find(q).map(|i| (i, *q)))
                        .min();
                    match next {
                        Some((i, q)) => {
                            rest = &rest[i + 3..];
                            in_triple = Some(q);
                        }
                        None => break,
                    }
                }
            }
        }
        if starts_inside || line.starts_with([' ', '\t']) {
            continue;
        }
        let compact: String = strip_comment(line)
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .replace('\'', "\"");
        let cond = compact
            .strip_prefix("if")
            .and_then(|c| c.strip_suffix(':'))
            .map(|c| c.trim_start_matches('(').trim_end_matches(')'));
        if matches!(
            cond,
            Some("__name__==\"__main__\"") | Some("\"__main__\"==__name__")
        ) {
            return true;
        }
    }
    false
}

/// The part of a line before a `#` comment (quotes respected roughly:
/// a `#` inside '…' or "…" is kept).
fn strip_comment(line: &str) -> &str {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match quote {
            Some(q) => {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
            }
            None => match c {
                '#' => return &line[..i],
                '"' | '\'' => quote = Some(c),
                _ => {}
            },
        }
    }
    line
}

/// Start files the user can choose from, in path order: every file with a
/// `__main__` guard and `main.py` in the root folder; if there is none,
/// every file except `__init__.py`.
pub fn start_candidates(files: &[(&str, &str)]) -> Vec<String> {
    let mut out: Vec<String> = files
        .iter()
        .filter(|(p, c)| *p == DEFAULT_START || has_main_guard(c))
        .map(|(p, _)| p.to_string())
        .collect();
    if out.is_empty() {
        out = files
            .iter()
            .filter(|(p, _)| !p.ends_with("__init__.py"))
            .map(|(p, _)| p.to_string())
            .collect();
    }
    out.sort();
    out
}

/// The start file chosen automatically: the only file; else `main.py` in
/// the root folder; else the only file with a `__main__` guard. `None`:
/// the user has to choose.
pub fn auto_start(files: &[(&str, &str)]) -> Option<String> {
    if let [(only, _)] = files {
        return Some(only.to_string());
    }
    if files.iter().any(|(p, _)| *p == DEFAULT_START) {
        return Some(DEFAULT_START.into());
    }
    let guarded: Vec<&str> = files
        .iter()
        .filter(|(_, c)| has_main_guard(c))
        .map(|(p, _)| *p)
        .collect();
    match guarded.as_slice() {
        [one] => Some(one.to_string()),
        _ => None,
    }
}

/// Arguments after `python -u` for the start file `path`: the path in the
/// root folder, `-m <module>` in a sub folder. German error if a start
/// file in a sub folder cannot be imported as module.
pub fn start_args(path: &str) -> Result<Vec<String>, String> {
    if in_root(path) {
        return Ok(vec![path.to_string()]);
    }
    if path.ends_with("/__init__.py") {
        return Err(format!(
            "„{path}“ kann nicht gestartet werden (Package-Datei). Bitte eine andere Startdatei \
             wählen."
        ));
    }
    if !is_importable(path) {
        return Err(format!(
            "Die Startdatei „{path}“ liegt in einem Unterordner und wird als Modul gestartet; \
             dafür dürfen Ordner- und Dateinamen nur Buchstaben, Ziffern und „_“ enthalten und \
             nicht mit einer Ziffer beginnen."
        ));
    }
    Ok(vec!["-m".into(), module_name(path)])
}

/// German warnings for files other modules cannot import.
pub fn warnings(files: &[(&str, &str)]) -> Vec<String> {
    if files.len() < 2 {
        return Vec::new();
    }
    files
        .iter()
        .filter(|(p, _)| !is_importable(p))
        .map(|(p, _)| {
            format!(
                "„{p}“ ist kein gültiger Modulname und kann nicht importiert werden (nur \
                 Buchstaben, Ziffern und „_“, nicht mit einer Ziffer beginnen)."
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_names() {
        assert_eq!(module_name("main.py"), "main");
        assert_eq!(module_name("app/main.py"), "app.main");
        assert_eq!(module_name("a/b/c.py"), "a.b.c");
        assert_eq!(module_name("pkg/__init__.py"), "pkg");
        assert!(is_importable("geometrie/punkt.py"));
        assert!(is_importable("_x/__init__.py"));
        assert!(!is_importable("my-tool.py"));
        assert!(!is_importable("2tes/x.py"));
        assert!(!is_importable("a/v1.2.py"));
    }

    #[test]
    fn main_guard_variants() {
        for yes in [
            "if __name__ == \"__main__\":\n    main()\n",
            "if __name__ == '__main__':\n    main()\n",
            "if '__main__' == __name__:  # start\n    main()\n",
            "if (__name__ == \"__main__\"):\n    main()\n",
            "def f():\n    pass\n\nif __name__==\"__main__\":\n    f()\n",
            "x = '''\ntext\n'''\nif __name__ == \"__main__\":\n    f()\n",
        ] {
            assert!(has_main_guard(yes), "{yes}");
        }
        for no in [
            "print(1)\n",
            "# if __name__ == \"__main__\":\n",
            "def f():\n    if __name__ == \"__main__\":\n        pass\n",
            "x = \"\"\"\nif __name__ == \"__main__\":\n\"\"\"\n",
            "doc = '''a\nif __name__ == '__main__':\nb'''\n",
            "if __name__ == \"main\":\n    pass\n",
        ] {
            assert!(!has_main_guard(no), "{no}");
        }
    }

    #[test]
    fn start_file_rules() {
        let guard = "if __name__ == \"__main__\":\n    run()\n";
        // One file: that one.
        assert_eq!(
            auto_start(&[("rechner.py", "print(1)")]).as_deref(),
            Some("rechner.py")
        );
        // main.py in the root folder wins.
        let files = [
            ("geometrie/punkt.py", guard),
            ("main.py", "x"),
            ("geometrie/__init__.py", ""),
        ];
        assert_eq!(auto_start(&files).as_deref(), Some("main.py"));
        assert_eq!(
            start_candidates(&files),
            vec!["geometrie/punkt.py", "main.py"]
        );
        // Else the only file with a guard.
        let files = [("bank.py", "class Bank: pass"), ("app/start.py", guard)];
        assert_eq!(auto_start(&files).as_deref(), Some("app/start.py"));
        // Two guards: the user chooses.
        let files = [("a.py", guard), ("b.py", guard), ("c.py", "x = 1")];
        assert_eq!(auto_start(&files), None);
        assert_eq!(start_candidates(&files), vec!["a.py", "b.py"]);
        // No guard, no main.py: every module except packages.
        let files = [("b.py", "x"), ("a.py", "y"), ("p/__init__.py", "")];
        assert_eq!(auto_start(&files), None);
        assert_eq!(start_candidates(&files), vec!["a.py", "b.py"]);
    }

    #[test]
    fn start_arguments() {
        assert_eq!(start_args("main.py").unwrap(), vec!["main.py"]);
        assert_eq!(start_args("my-tool.py").unwrap(), vec!["my-tool.py"]);
        assert_eq!(start_args("app/main.py").unwrap(), vec!["-m", "app.main"]);
        assert_eq!(
            start_args("pkg/__main__.py").unwrap(),
            vec!["-m", "pkg.__main__"]
        );
        assert!(start_args("pkg/__init__.py")
            .unwrap_err()
            .contains("Package-Datei"));
        assert!(start_args("my-app/main.py")
            .unwrap_err()
            .contains("als Modul"));
        assert!(warnings(&[("my-tool.py", "")]).is_empty());
        let w = warnings(&[("main.py", ""), ("my-tool.py", "")]);
        assert_eq!(w.len(), 1);
        assert!(w[0].contains("my-tool.py"), "{w:?}");
    }
}
