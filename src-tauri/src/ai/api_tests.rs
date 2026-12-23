//! Tests for class and method tasks (issue #59): the pure part of the
//! test program branch of the pipeline (`pipeline::generate`).
//!
//! The model writes 3 solutions (classes/methods without a main program)
//! and a few test programs that call them. Every test program runs against
//! every solution that compiled (a matrix); its expected output is the
//! majority's output, never text of the model. A test program that does
//! not compile against the majority of the solutions is discarded, and
//! since 1.2.0-e5 also one on which the solutions that ran it disagree (a
//! different output or a crash): it would only give a 2:1 guess.
//!
//! Confidence (#59): green only with at least [`GREEN_MIN_TESTS`] test
//! program tests, all unanimous, every requested solution compiled (and at
//! least two), and no test program dropped for lack of a majority; yellow
//! with at least one test; red without tests.
//!
//! Since 1.2.0-e5 a solution that does not compile is repaired even if
//! the others compiled ([`repairs_needed`]), and green needs every
//! solution: in the KI-Benchmark (`java-klassen-mehrdatei`, seed 2 in
//! 1.2.0-e3 and -e4) the only solution that compared students by their
//! number lacked an import, and the two others agreed on the same mistake
//! (`HashSet.contains` without `equals`) – green with wrong expected
//! outputs. A test program on which two voters split (dropped) also shows
//! that the solutions behave differently. After the repair the correct
//! solution voted again, but lost 1:2 (1.2.0-e5, seed 2); therefore such a
//! program is now dropped ([`ProgramVote::split`]) instead of taking the
//! majority, and the confidence is at most yellow with a hint to check that
//! behaviour by hand.

use super::api_task::ApiKind;
use super::pipeline::{
    alternatives, majority, valid, Confidence, ConfidenceLevel, GeneratedTest, TestSource,
    MAX_TESTS_PER_OUTPUT,
};
use crate::runner::compare::{normalize_for_match, CompareMode};
use crate::runner::{ProgramOutcome, StepOutput};

/// Test program tests needed for green.
pub const GREEN_MIN_TESTS: usize = 3;

/// Repair round for a class or method task: whenever a solution did not
/// compile. Unlike a program task (`pipeline::repairs_needed`) there are no
/// sheet examples that weed out wrong solutions, so every solution's vote
/// counts; a missing voter lets two solutions with the same mistake decide.
/// Pure.
pub fn repairs_needed(solutions: usize, compiled: usize) -> bool {
    compiled < solutions
}

/// Name of the `k`-th test program test (1-based).
pub fn test_name(k: usize) -> String {
    format!("KI-Testprogramm {k}")
}

/// Result of [`vote_programs`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProgramVote {
    pub tests: Vec<GeneratedTest>,
    /// Per solution: how often it was in the majority.
    pub wins: Vec<usize>,
    /// Programs that did not compile against the majority of the solutions.
    pub discarded: usize,
    /// Programs on which every solution crashed or timed out, or whose
    /// majority printed nothing.
    pub invalid: usize,
    /// Programs without a strict majority.
    pub dropped: usize,
    /// Programs left out because [`MAX_TESTS_PER_OUTPUT`] tests had the
    /// same expected output already.
    pub redundant: usize,
    /// Programs with a majority on which another solution that ran them
    /// printed something else or crashed: dropped (since 1.2.0-e5), at most
    /// yellow.
    pub split: usize,
    /// Programs of a free demo task cut before the first disagreement (see
    /// [`shorter_programs`]): their tests count, at most yellow.
    pub shortened: usize,
    /// Tests on which not every solution voted (the program did not compile
    /// against one of them); the others agreed.
    pub disagreeing: usize,
}

/// Majority vote per test program. `results[i][j]`: test program `j` run
/// against compiled solution `i` (`None`: the solution's run failed as a
/// whole). Every solution that compiled votes. Pure.
pub fn vote_programs(
    mode: &CompareMode,
    programs: &[String],
    results: &[Option<Vec<ProgramOutcome>>],
) -> ProgramVote {
    let voters = results.len();
    let mut v = ProgramVote {
        wins: vec![0; voters],
        ..ProgramVote::default()
    };
    if voters == 0 {
        return v;
    }
    for (j, program) in programs.iter().enumerate() {
        let outcomes: Vec<Option<&ProgramOutcome>> = results
            .iter()
            .map(|r| r.as_ref().and_then(|o| o.get(j)))
            .collect();
        let compiled = outcomes.iter().flatten().filter(|o| o.compiled).count();
        if compiled * 2 <= voters {
            v.discarded += 1;
            continue;
        }
        let outputs: Vec<Option<&StepOutput>> = outcomes
            .iter()
            .map(|o| o.filter(|o| o.compiled).and_then(|o| o.output.as_ref()))
            .collect();
        if outputs.iter().flatten().all(|o| !valid(o)) {
            v.invalid += 1;
            continue;
        }
        let Some((rep, members)) = majority(mode, &outputs) else {
            v.dropped += 1;
            continue;
        };
        if members.len() * 2 <= voters {
            v.dropped += 1;
            continue;
        }
        // Unanimity among the solutions that ran the program (1.2.0-e5): a
        // different output or a crash means the solutions behave
        // differently there, and a majority of solutions from the same
        // model can share a mistake (see the module documentation).
        let ran = outputs.iter().flatten().count();
        if members.len() < ran {
            v.split += 1;
            continue;
        }
        let expected = outputs[rep].map(|o| o.stdout.clone()).unwrap_or_default();
        if normalize_for_match(&expected).is_empty() {
            // Prints nothing: every compiling submission would pass.
            v.invalid += 1;
            continue;
        }
        if v.tests
            .iter()
            .filter(|t| mode.matches(&t.expected, &expected))
            .count()
            >= MAX_TESTS_PER_OUTPUT
        {
            v.redundant += 1;
            continue;
        }
        for &m in &members {
            v.wins[m] += 1;
        }
        let agreement = members.len() as f64 / voters as f64;
        if members.len() < voters {
            v.disagreeing += 1;
        }
        v.tests.push(GeneratedTest {
            name: test_name(v.tests.len() + 1),
            input: String::new(),
            expected,
            source: TestSource::Generated,
            agreement,
            alternatives: alternatives(mode, &outputs, &members),
            program: Some(program.clone()),
        });
    }
    v
}

/// What the confidence of a class or method task rests on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApiEvidence {
    /// Solutions requested and compiled (the compiled ones vote).
    pub solutions: usize,
    pub compiled: usize,
    /// Test programs written by the model (after removing duplicates).
    pub programs: usize,
    pub vote: ProgramVote,
}

/// First words of method names that perform an action (free demo tasks).
const ACTION_PREFIXES: &[&str] = &["sell", "order", "change", "set", "add", "remove"];

/// Makes a one-file Java solution of a free demo task (issue #97) compile
/// whatever visibility the model chose: no top-level type is `public` (one
/// file) and no declaration is `private` (the classes use each other's
/// attributes). Code that compiled behaves the same. Pure.
pub fn open_visibility(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    for line in code.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let indent = &line[..line.len() - trimmed.len()];
        let top_level_type = indent.is_empty()
            && trimmed.starts_with("public ")
            && trimmed
                .split_whitespace()
                .skip(1)
                .find(|w| !matches!(*w, "final" | "abstract"))
                .is_some_and(|w| matches!(w, "class" | "enum" | "record" | "interface"));
        let rest = if top_level_type {
            &trimmed["public ".len()..]
        } else {
            trimmed.strip_prefix("private ").unwrap_or(trimmed)
        };
        out.push_str(indent);
        out.push_str(rest);
    }
    out
}

/// Makes `String sellX(…) { return …; }` of a free demo solution `void` and
/// print the text instead: an action reports its message itself, and the
/// test programs call it as a statement (see [`demo_program`]). Without this
/// the message would silently be missing from the expected output. Pure.
pub fn print_actions(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    // Brace depth inside an action method, 0: outside.
    let mut depth = 0usize;
    for line in code.split_inclusive('\n') {
        let mut line = line.to_string();
        if depth == 0 {
            let declaration = line.trim_end().ends_with('{')
                && line.split_once("String ").is_some_and(|(before, after)| {
                    before
                        .split_whitespace()
                        .all(|w| matches!(w, "public" | "final"))
                        && after
                            .split_once('(')
                            .is_some_and(|(name, _)| is_action(name))
                });
            if !declaration {
                out.push_str(&line);
                continue;
            }
            line = line.replacen("String ", "void ", 1);
        } else if let Some((before, text)) = line.split_once("return ") {
            if let Some((text, after)) = text.rsplit_once(';') {
                line = format!("{before}{{ System.out.println({text}); return; }}{after}");
            }
        }
        let open = line.matches('{').count();
        let close = line.matches('}').count();
        depth = (depth + open).saturating_sub(close);
        out.push_str(&line);
    }
    out
}

/// Adds `import java.util.*;` to a free demo solution: a forgotten import
/// (`Objects`, `List`) would cost the whole solution. Classes of the file win
/// over an import on demand. Pure.
pub fn import_util(code: &str) -> String {
    if code.contains("import java.util.*;") {
        code.to_string()
    } else {
        format!("import java.util.*;\n{code}")
    }
}

/// Everything that is fixed in a free demo solution before it is compiled.
pub fn complete_free_demo(code: &str) -> String {
    import_util(&add_accessors(&print_actions(&open_visibility(code))))
}

/// Adds the getters and setters that the classes of a free demo solution do
/// not declare: the model calls them and forgets to write them, also in the
/// repair. A declared method stays as it is. Pure.
pub fn add_accessors(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut depth = 0usize;
    // Body of the top-level class that is open: its fields and method heads.
    let mut fields: Option<Vec<(bool, String, String)>> = None;
    let mut heads = String::new();
    for line in code.split_inclusive('\n') {
        let trimmed = line.trim();
        if depth == 0 && trimmed.split_whitespace().any(|w| w == "class") {
            fields = Some(Vec::new());
            heads.clear();
        } else if depth == 1 {
            if trimmed.ends_with('{') || trimmed.ends_with('}') {
                heads.push_str(trimmed);
                heads.push('\n');
            } else if let (Some(all), Some(field)) = (fields.as_mut(), field(trimmed)) {
                all.push(field);
            }
        }
        let open = line.matches('{').count();
        let close = line.matches('}').count();
        let next = (depth + open).saturating_sub(close);
        if next == 0 && close > 0 {
            if let Some(all) = fields.take() {
                // Before the closing brace of the class.
                let end = line.rfind('}').unwrap_or(0);
                out.push_str(&line[..end]);
                out.push('\n');
                for (is_final, kind, name) in all {
                    out.push_str(&accessors(&heads, is_final, &kind, &name));
                }
                out.push_str(&line[end..]);
                depth = next;
                continue;
            }
        }
        depth = next;
        out.push_str(line);
    }
    out
}

/// `(final, type, name)` of an instance field declaration.
fn field(line: &str) -> Option<(bool, String, String)> {
    let declaration = line.strip_suffix(';')?;
    let declaration = declaration.split('=').next()?.trim();
    if declaration.contains('(') {
        return None;
    }
    let mut words: Vec<&str> = declaration.split_whitespace().collect();
    let mut is_final = false;
    while let Some(&word) = words.first() {
        match word {
            "private" | "protected" | "public" => {}
            "final" => is_final = true,
            "static" | "abstract" => return None,
            _ => break,
        }
        words.remove(0);
    }
    let name = words.pop()?;
    let kind = words.join(" ");
    let simple = !kind.is_empty() && !kind.ends_with(',');
    simple.then(|| (is_final, kind, name.to_string()))
}

/// The accessors of one field that `heads` does not declare.
fn accessors(heads: &str, is_final: bool, kind: &str, name: &str) -> String {
    // `NAME` becomes `Name`, `priceBuy` becomes `PriceBuy`.
    let rest: String = if name.chars().any(|c| c.is_lowercase()) {
        name.chars().skip(1).collect()
    } else {
        name.chars().skip(1).collect::<String>().to_lowercase()
    };
    let upper: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
    let suffix = format!("{upper}{rest}");
    let declared = |method: &str| heads.contains(&format!(" {method}("));
    let mut out = String::new();
    let getters: &[&str] = if kind == "boolean" {
        &["get", "is"]
    } else {
        &["get"]
    };
    for prefix in getters {
        let method = format!("{prefix}{suffix}");
        if !declared(&method) {
            out.push_str(&format!("    {kind} {method}() {{ return {name}; }}\n"));
        }
    }
    let setter = format!("set{suffix}");
    if !is_final && !declared(&setter) {
        out.push_str(&format!(
            "    void {setter}({kind} value) {{ this.{name} = value; }}\n"
        ));
    }
    out
}

/// A method name that starts with a word of [`ACTION_PREFIXES`].
fn is_action(method: &str) -> bool {
    ACTION_PREFIXES.iter().any(|p| {
        method
            .strip_prefix(p)
            .is_some_and(|r| !r.starts_with(|c: char| c.is_lowercase()))
    })
}

/// `System.out.println(x.changeY(…));` → `x.changeY(…);`: an action prints
/// its message itself, and a submission's `void` method does not compile
/// inside `println`.
fn action_statement(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let call = trimmed
        .strip_prefix("System.out.println(")?
        .strip_suffix(");")?;
    let (object, rest) = call.split_once('.')?;
    let (method, _) = rest.split_once('(')?;
    let identifier = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_');
    let action = is_action(method);
    // The whole argument is one call: it ends with the call's parenthesis.
    (identifier(object) && identifier(method) && action && call.ends_with(')')).then(|| {
        let indent = &line[..line.len() - line.trim_start().len()];
        format!("{indent}{call};")
    })
}

/// `500.0` or `1250.00` → `500.25`, `1250.25` outside texts: a whole amount
/// prints as „500.0“ or „500.00“ depending on the submission, and the values
/// of a free demo task are free anyway. `0.0` stays.
fn unambiguous_amounts(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut quoted = false;
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        if c == '"' && !out.ends_with('\\') {
            quoted = !quoted;
        }
        if !quoted && c == '.' && out.ends_with(|c: char| c.is_ascii_digit()) {
            let zeros = rest[1..].len() - rest[1..].trim_start_matches('0').len();
            let whole = zeros > 0 && !rest[1 + zeros..].starts_with(|c: char| c.is_ascii_digit());
            let digits = out.len() - out.trim_end_matches(|c: char| c.is_ascii_digit()).len();
            if whole && &out[out.len() - digits..] != "0" {
                out.push_str(".25");
                rest = &rest[1 + zeros..];
                continue;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// A test program of a free demo task, made independent of choices the task
/// leaves open (see [`action_statement`], [`unambiguous_amounts`]). Pure.
pub fn demo_program(program: &str) -> String {
    program
        .split('\n')
        .map(|l| unambiguous_amounts(&action_statement(l).unwrap_or_else(|| l.to_string())))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Shorter versions of a Java test program, longest first: cut after every
/// group of `println` lines directly inside `main`. A long program of a free
/// demo task often differs only late (an unspecified message); its start is
/// still a test. Pure.
pub fn shorter_programs(program: &str) -> Vec<String> {
    let lines: Vec<&str> = program.lines().collect();
    let prints = |l: &str| l.trim_start().starts_with("System.out.print");
    let mut depth = 0i32;
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
        // Depth 2: in `main` of the one class, not in a loop or block.
        if depth != 2 || !prints(line) {
            continue;
        }
        let next = lines[i + 1..]
            .iter()
            .map(|l| l.trim())
            .find(|l| !l.is_empty());
        // Nothing is cut off before the closing brace.
        if next.is_some_and(|n| n != "}" && !prints(n)) {
            out.push(format!("{}\n    }}\n}}\n", lines[..=i].join("\n")));
        }
    }
    out.reverse();
    out
}

/// German note naming the kind of task (first reason).
pub fn kind_note(kind: ApiKind, method: Option<&str>) -> String {
    match kind {
        ApiKind::ClassOnly => "Klassen-Aufgabe: Die Testfälle sind Testprogramme, die die \
                               Methoden direkt aufrufen; eine eigene main der Abgabe stört nicht."
            .to_string(),
        ApiKind::MethodDemo => {
            let what = method.map_or("die Methode".to_string(), |m| format!("die Methode {m}"));
            format!(
                "Methoden-Aufgabe: Die Testfälle sind Testprogramme, die {what} direkt aufrufen; \
                 was die main der Abgabe einliest oder ausgibt, spielt dafür keine Rolle."
            )
        }
    }
}

/// Confidence of a class or method task (see the module documentation).
/// Reasons are German; `note` ([`kind_note`]) comes first. Pure.
pub fn decide_api_confidence(e: &ApiEvidence, note: &str) -> Confidence {
    let v = &e.vote;
    let tests = v.tests.len();
    let mut reasons = vec![note.to_string()];
    let level = if e.compiled == 0 {
        reasons.push(format!(
            "Keine der {} Lösungen ließ sich übersetzen – keine Testfälle.",
            e.solutions
        ));
        ConfidenceLevel::Red
    } else if e.programs == 0 {
        reasons.push("Die KI hat keine brauchbaren Testprogramme geschrieben.".into());
        ConfidenceLevel::Red
    } else if tests == 0 {
        reasons.push(format!(
            "Keines der {} Testprogramme ergab eine eindeutige erwartete Ausgabe – keine \
             Testfälle.",
            e.programs
        ));
        ConfidenceLevel::Red
    } else if tests >= GREEN_MIN_TESTS
        && v.disagreeing == 0
        && v.dropped == 0
        && v.split == 0
        && v.shortened == 0
        && e.compiled >= 2
        && e.compiled >= e.solutions
    {
        reasons.push(format!(
            "{tests} Testprogramme; alle {} übersetzten Lösungen lieferten jeweils dieselbe \
             Ausgabe.",
            e.compiled
        ));
        ConfidenceLevel::Green
    } else {
        if tests < GREEN_MIN_TESTS {
            reasons.push(format!(
                "Nur {tests} Testprogramm(e) – für Grün sind mindestens {GREEN_MIN_TESTS} nötig."
            ));
        }
        if v.disagreeing > 0 {
            reasons.push(format!(
                "{} Testprogramm(e) ließen sich nur gegen einen Teil der Lösungen übersetzen \
                 (die übrigen waren sich einig) – bitte prüfen.",
                v.disagreeing
            ));
        }
        if e.compiled < 2 {
            reasons.push(
                "Nur eine Lösung ließ sich übersetzen – die erwarteten Ausgaben sind nicht \
                 unabhängig bestätigt."
                    .into(),
            );
        }
        ConfidenceLevel::Yellow
    };
    if e.compiled > 0 && e.compiled < e.solutions {
        reasons.push(format!(
            "{} von {} Lösungen ließen sich nicht übersetzen{}.",
            e.solutions - e.compiled,
            e.solutions,
            if e.compiled >= 2 && tests > 0 {
                " – ohne sie bestätigen weniger Lösungen die erwarteten Ausgaben, deshalb \
                 höchstens Gelb; bitte prüfen"
            } else {
                ""
            }
        ));
    }
    if v.discarded > 0 {
        reasons.push(format!(
            "{} Testprogramm(e) verworfen (ließen sich gegen die Lösungen nicht übersetzen).",
            v.discarded
        ));
    }
    if v.invalid > 0 {
        reasons.push(format!(
            "{} Testprogramm(e) verworfen (brachen bei allen Lösungen ab oder gaben nichts aus).",
            v.invalid
        ));
    }
    if v.dropped > 0 {
        reasons.push(format!(
            "{} Testprogramm(e) ohne klare Mehrheit verworfen{}.",
            v.dropped,
            if tests > 0 {
                " – dort verhalten sich die Lösungen unterschiedlich, deshalb höchstens Gelb; \
                 bitte prüfen"
            } else {
                ""
            }
        ));
    }
    if v.split > 0 {
        reasons.push(format!(
            "{} Testprogramm(e) verworfen, weil die Lösungen dort verschiedene Ausgaben \
             lieferten oder abbrachen{} – dieses Verhalten der Klassen bitte selbst prüfen \
             (z. B. mit einem eigenen Testprogramm).",
            v.split,
            if tests > 0 {
                ", deshalb höchstens Gelb"
            } else {
                ""
            }
        ));
    }
    if v.shortened > 0 {
        reasons.push(format!(
            "{} Testprogramm(e) vor der ersten Abweichung der Lösungen gekürzt, deshalb \
             höchstens Gelb – das Verhalten danach bitte selbst prüfen.",
            v.shortened
        ));
    }
    if v.redundant > 0 {
        reasons.push(format!(
            "{} Testprogramm(e) mit gleicher Ausgabe weggelassen.",
            v.redundant
        ));
    }
    Confidence { level, reasons }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(stdout: &str, exit: i64) -> StepOutput {
        StepOutput {
            stdout: stdout.into(),
            stderr: String::new(),
            stdout_truncated: false,
            stderr_truncated: false,
            exit_code: Some(exit),
            timed_out: false,
            duration_ms: 1,
        }
    }
    fn ok(stdout: &str) -> ProgramOutcome {
        ProgramOutcome {
            compiled: true,
            compile: None,
            output: Some(out(stdout, 0)),
        }
    }
    fn crash() -> ProgramOutcome {
        ProgramOutcome {
            compiled: true,
            compile: None,
            output: Some(out("", 1)),
        }
    }
    fn no_compile() -> ProgramOutcome {
        ProgramOutcome {
            compiled: false,
            compile: Some(out("error", 1)),
            output: None,
        }
    }
    fn programs(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("p{i}")).collect()
    }
    const MODE: CompareMode = CompareMode::Lines { trim: true };

    #[test]
    fn unanimous_programs_become_tests() {
        let r = vec![ok("inU\n"), ok("olleH\n"), ok("\n")];
        let v = vote_programs(
            &MODE,
            &programs(3),
            &[Some(r.clone()), Some(r.clone()), Some(r)],
        );
        // The program printing nothing is no test.
        assert_eq!(v.tests.len(), 2);
        assert_eq!(v.invalid, 1);
        assert_eq!(v.tests[0].name, "KI-Testprogramm 1");
        assert_eq!(v.tests[0].program.as_deref(), Some("p0"));
        assert_eq!(v.tests[0].input, "");
        assert_eq!(v.tests[1].expected, "olleH\n");
        assert_eq!(v.tests[1].agreement, 1.0);
        assert_eq!(v.wins, vec![2, 2, 2]);
    }

    #[test]
    fn discard_disagree_and_crash() {
        let results = vec![
            Some(vec![
                no_compile(),
                ok("1\n"),
                crash(),
                ok("a\n"),
                no_compile(),
            ]),
            Some(vec![no_compile(), ok("1\n"), crash(), ok("b\n"), ok("x\n")]),
            Some(vec![ok("5\n"), ok("2\n"), crash(), ok("c\n"), ok("x\n")]),
        ];
        let v = vote_programs(&MODE, &programs(5), &results);
        // p0 compiles only once: discarded; p1: 2 of 3 agree, the third
        // printed something else (split, dropped since 1.2.0-e5); p2 crashes
        // everywhere; p3 has no majority; p4 compiles twice and both agree
        // (kept, 2 of 3 voted).
        assert_eq!(v.discarded, 1);
        assert_eq!(v.invalid, 1);
        assert_eq!(v.dropped, 1);
        assert_eq!(v.split, 1);
        assert_eq!(v.tests.len(), 1);
        assert_eq!(v.tests[0].expected, "x\n");
        assert!((v.tests[0].agreement - 2.0 / 3.0).abs() < 1e-9);
        assert!(v.tests[0].alternatives.is_empty());
        assert_eq!(v.disagreeing, 1);
        assert_eq!(v.wins, vec![0, 1, 1]);
        // A crash of one solution is a split as well.
        let results = vec![
            Some(vec![ok("1\n")]),
            Some(vec![ok("1\n")]),
            Some(vec![crash()]),
        ];
        let v = vote_programs(&MODE, &programs(1), &results);
        assert_eq!((v.split, v.tests.len()), (1, 0));
    }

    #[test]
    fn same_output_at_most_three_times() {
        let r = vec![ok("1\n"); 5];
        let v = vote_programs(&MODE, &programs(5), &[Some(r.clone()), Some(r)]);
        assert_eq!(v.tests.len(), MAX_TESTS_PER_OUTPUT);
        assert_eq!(v.redundant, 2);
        assert!(vote_programs(&MODE, &programs(2), &[]).tests.is_empty());
    }

    fn evidence(tests: usize, disagreeing: usize, compiled: usize) -> ApiEvidence {
        let r = vec![ok("1\n"); tests];
        let mut vote = vote_programs(&MODE, &programs(tests), &vec![Some(r); compiled.max(1)]);
        vote.tests.truncate(tests);
        vote.disagreeing = disagreeing;
        ApiEvidence {
            solutions: 3,
            compiled,
            programs: tests.max(1),
            vote,
        }
    }

    #[test]
    fn confidence_rule_of_issue_59() {
        let note = kind_note(ApiKind::ClassOnly, None);
        let mut e = evidence(3, 0, 3);
        e.vote.tests = (0..3)
            .map(|k| GeneratedTest {
                expected: format!("{k}\n"),
                ..e.vote.tests[0].clone()
            })
            .collect();
        let c = decide_api_confidence(&e, &note);
        assert_eq!(c.level, ConfidenceLevel::Green, "{c:?}");
        assert_eq!(c.reasons[0], note);
        // Only 2 tests: yellow.
        let mut two = e.clone();
        two.vote.tests.truncate(2);
        let c = decide_api_confidence(&two, &note);
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert!(c.reasons[1].contains("Nur 2 Testprogramm(e)"), "{c:?}");
        // Disagreement: yellow.
        let mut d = e.clone();
        d.vote.disagreeing = 1;
        assert_eq!(
            decide_api_confidence(&d, &note).level,
            ConfidenceLevel::Yellow
        );
        // Two of three solutions compiled: yellow (1.2.0-e5).
        let mut two_of_three = e.clone();
        two_of_three.compiled = 2;
        let c = decide_api_confidence(&two_of_three, &note);
        assert_eq!(c.level, ConfidenceLevel::Yellow, "{c:?}");
        assert!(
            c.reasons
                .iter()
                .any(|r| r.starts_with("1 von 3 Lösungen") && r.contains("höchstens Gelb")),
            "{c:?}"
        );
        // A program dropped because the solutions split: yellow (1.2.0-e5).
        let mut split = e.clone();
        split.vote.split = 1;
        let c = decide_api_confidence(&split, &note);
        assert_eq!(c.level, ConfidenceLevel::Yellow, "{c:?}");
        assert!(
            c.reasons
                .iter()
                .any(|r| r.starts_with("1 Testprogramm(e) verworfen, weil")
                    && r.contains("höchstens Gelb")),
            "{c:?}"
        );
        // A program dropped without a majority: yellow (1.2.0-e5).
        let mut split = e.clone();
        split.vote.dropped = 1;
        let c = decide_api_confidence(&split, &note);
        assert_eq!(c.level, ConfidenceLevel::Yellow, "{c:?}");
        assert!(
            c.reasons
                .iter()
                .any(|r| r.starts_with("1 Testprogramm(e) ohne klare Mehrheit")
                    && r.contains("höchstens Gelb")),
            "{c:?}"
        );
        // One solution only: yellow.
        let mut one = e.clone();
        one.compiled = 1;
        let c = decide_api_confidence(&one, &note);
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert!(
            c.reasons.iter().any(|r| r.contains("2 von 3 Lösungen")),
            "{c:?}"
        );
        // Nothing usable: red.
        let mut none = e.clone();
        none.vote.tests.clear();
        none.vote.discarded = 2;
        let c = decide_api_confidence(&none, &note);
        assert_eq!(c.level, ConfidenceLevel::Red);
        assert!(c
            .reasons
            .iter()
            .any(|r| r.contains("2 Testprogramm(e) verworfen")));
        let mut nothing = e.clone();
        nothing.compiled = 0;
        assert_eq!(
            decide_api_confidence(&nothing, &note).level,
            ConfidenceLevel::Red
        );
        let mut no_programs = e;
        no_programs.programs = 0;
        no_programs.vote.tests.clear();
        let c = decide_api_confidence(&no_programs, &note);
        assert_eq!(c.level, ConfidenceLevel::Red);
        assert!(c.reasons[1].contains("keine brauchbaren Testprogramme"));
    }

    #[test]
    fn every_failed_solution_is_repaired() {
        assert!(repairs_needed(3, 2));
        assert!(repairs_needed(3, 0));
        assert!(!repairs_needed(3, 3));
        assert!(!repairs_needed(1, 1));
    }

    #[test]
    fn notes_name_the_kind() {
        assert!(kind_note(ApiKind::ClassOnly, None).starts_with("Klassen-Aufgabe"));
        assert!(kind_note(ApiKind::MethodDemo, Some("reverseString"))
            .contains("die Methode reverseString direkt"));
    }

    #[test]
    fn free_demo_solutions_compile_whatever_the_visibility() {
        let code = "public enum P { A }\npublic final class B {\n    private int x;\n    \
                    public String toString() { return \"private \"; }\n}\n";
        assert_eq!(
            open_visibility(code),
            "enum P { A }\nfinal class B {\n    int x;\n    \
             public String toString() { return \"private \"; }\n}\n"
        );
    }

    #[test]
    fn free_demo_programs_call_actions_and_use_unambiguous_amounts() {
        let program = "  System.out.println(p.changeDVD(\"a 1.00\"));\n  \
                       new B(1250.00, 500.0, 0.00, 10.005);\n  System.out.println(p.getCash());\n  \
                       System.out.println(p.settings());";
        assert_eq!(
            demo_program(program),
            "  p.changeDVD(\"a 1.00\");\n  new B(1250.25, 500.25, 0.00, 10.005);\n  \
             System.out.println(p.getCash());\n  System.out.println(p.settings());"
        );
    }

    #[test]
    fn long_programs_are_cut_after_each_group_of_prints() {
        let program =
            "public class CodePrueferTest {\n    public static void main(String[] a) {\n        \
                       A x = new A();\n        System.out.println(x);\n        \
                       System.out.println(x.n());\n\n        x.f();\n        \
                       System.out.println(x);\n        x.g();\n    }\n}\n";
        let cut = shorter_programs(program);
        assert_eq!(cut.len(), 2);
        assert!(cut[0].ends_with("x.f();\n        System.out.println(x);\n    }\n}\n"));
        assert!(cut[1].ends_with("System.out.println(x.n());\n    }\n}\n"));
        assert!(shorter_programs("class T {}").is_empty());
    }

    #[test]
    fn a_shortened_program_keeps_the_result_yellow() {
        let programs = vec!["p1".to_string(), "p2".into(), "p3".into()];
        let results = vec![Some(vec![ok("1"), ok("2"), ok("3")]); 3];
        let mut vote = vote_programs(&CompareMode::default(), &programs, &results);
        vote.shortened = 1;
        let e = ApiEvidence {
            solutions: 3,
            compiled: 3,
            programs: 3,
            vote,
        };
        let c = decide_api_confidence(&e, "n");
        assert_eq!(c.level, ConfidenceLevel::Yellow);
        assert!(c.reasons.iter().any(|r| r.contains("gekürzt")));
    }

    #[test]
    fn free_demo_actions_print_their_message() {
        let code = "class D {\n    public String changeDVD(String t) {\n        if (t == null) {\n            \
                    return \"no\";\n        }\n        return \"to \" + t + \";\";\n    }\n    \
                    public String getTitle() {\n        return t;\n    }\n}\n";
        assert_eq!(
            print_actions(code),
            "class D {\n    public void changeDVD(String t) {\n        if (t == null) {\n            \
             { System.out.println(\"no\"); return; }\n        }\n        \
             { System.out.println(\"to \" + t + \";\"); return; }\n    }\n    \
             public String getTitle() {\n        return t;\n    }\n}\n"
        );
    }

    #[test]
    fn free_demo_solutions_get_the_util_import_once() {
        let code = import_util("class A {}");
        assert_eq!(code, "import java.util.*;\nclass A {}");
        assert_eq!(import_util(&code), code);
    }

    #[test]
    fn free_demo_classes_get_the_missing_accessors() {
        let code = "class A {\n    private final String NAME;\n    int stock = 0;\n    static int n;\n\n    \
                    int getStock() {\n        return stock;\n    }\n}\nenum E {\n    X, Y;\n}\n";
        let out = add_accessors(code);
        assert!(out.contains("String getName() { return NAME; }"));
        assert!(out.contains("void setStock(int value) { this.stock = value; }"));
        assert_eq!(out.matches("getStock()").count(), 1);
        assert!(!out.contains("setName") && !out.contains("getN()"));
        assert!(out.ends_with("}\nenum E {\n    X, Y;\n}\n"));
    }
}
