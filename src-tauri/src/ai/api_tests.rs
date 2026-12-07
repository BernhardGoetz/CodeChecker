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
}
