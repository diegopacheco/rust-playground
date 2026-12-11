use super::catalog::TestKind;
use super::error::ReportError;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Passed,
    Failed,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TestCase {
    pub name: String,
    pub suite: String,
    pub seconds: f64,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TestTotals {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TestRun {
    pub kind: TestKind,
    pub totals: TestTotals,
    pub cases: Vec<TestCase>,
}

const OPEN: &str = "<testcase";
const CLOSE: &str = "</testcase>";

fn tag_end(text: &str) -> Option<usize> {
    let mut quoted = false;
    text.char_indices().find_map(|(i, c)| {
        quoted ^= c == '"';
        (c == '>' && !quoted).then_some(i)
    })
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn attribute(head: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=\"");
    let start = head
        .match_indices(&needle)
        .find(|(i, _)| head[..*i].ends_with(char::is_whitespace))
        .map(|(i, _)| i + needle.len())?;
    let len = head[start..].find('"')?;
    Some(unescape(&head[start..start + len]))
}

fn outcome(body: &str) -> Outcome {
    if body.contains("<failure") || body.contains("<error") {
        Outcome::Failed
    } else if body.contains("<skipped") {
        Outcome::Skipped
    } else {
        Outcome::Passed
    }
}

fn malformed(why: &str) -> ReportError {
    ReportError::Malformed(format!("junit: {why}"))
}

fn split_case(after_open: &str) -> Result<(&str, &str, &str), ReportError> {
    let end = tag_end(after_open).ok_or_else(|| malformed("unclosed <testcase"))?;
    let head = &after_open[..end];
    let tail = &after_open[end + 1..];
    if head.ends_with('/') {
        return Ok((head, "", tail));
    }
    let close = tail
        .find(CLOSE)
        .ok_or_else(|| malformed("missing </testcase>"))?;
    Ok((head, &tail[..close], &tail[close + CLOSE.len()..]))
}

pub fn parse_junit(xml: &str) -> Result<Vec<TestCase>, ReportError> {
    if !xml.contains("<testsuite") {
        return Err(malformed("no <testsuite>"));
    }
    let mut cases = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find(OPEN) {
        let (head, body, tail) = split_case(&rest[start + OPEN.len()..])?;
        cases.push(TestCase {
            name: attribute(head, "name").unwrap_or_default(),
            suite: attribute(head, "classname").unwrap_or_default(),
            seconds: attribute(head, "time")
                .and_then(|t| t.parse().ok())
                .unwrap_or(0.0),
            outcome: outcome(body),
        });
        rest = tail;
    }
    Ok(cases)
}

fn count(cases: &[TestCase], wanted: Outcome) -> usize {
    cases.iter().filter(|c| c.outcome == wanted).count()
}

pub fn run(kind: TestKind, mut cases: Vec<TestCase>) -> TestRun {
    cases.sort_by_key(|c| c.outcome != Outcome::Failed);
    let seconds = (cases.iter().map(|c| c.seconds).sum::<f64>() * 1000.0).round() / 1000.0;
    let totals = TestTotals {
        total: cases.len(),
        passed: count(&cases, Outcome::Passed),
        failed: count(&cases, Outcome::Failed),
        skipped: count(&cases, Outcome::Skipped),
        seconds,
    };
    TestRun {
        kind,
        totals,
        cases,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEXTEST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuites name="nextest-run" tests="3" failures="1" errors="0">
  <testsuite name="parcelhub" tests="3">
    <testcase name="shipping::quote::tests::a" classname="parcelhub" timestamp="2026-12-11T10:00:00Z" time="0.010"/>
    <testcase name="shipping::quote::tests::b" classname="parcelhub" time="0.020"><failure type="test failure">assertion failed</failure><system-err>x</system-err></testcase>
    <testcase name="skip &amp; &quot;me&quot;" classname="parcelhub" time="0"><skipped/></testcase>
  </testsuite>
</testsuites>"#;

    #[test]
    fn nextest_junit_gives_each_case_with_its_outcome_so_the_ui_can_list_failures() {
        let cases = parse_junit(NEXTEST).unwrap();
        assert_eq!(
            cases
                .iter()
                .map(|c| (c.name.as_str(), c.outcome))
                .collect::<Vec<_>>(),
            vec![
                ("shipping::quote::tests::a", Outcome::Passed),
                ("shipping::quote::tests::b", Outcome::Failed),
                ("skip & \"me\"", Outcome::Skipped),
            ]
        );
    }

    #[test]
    fn a_greater_than_sign_inside_a_test_name_does_not_cut_the_tag_so_vitest_names_survive() {
        let xml = r#"<testsuite><testcase classname="src/a.test.ts" name="parse > keeps cents" time="0.004"></testcase></testsuite>"#;
        assert_eq!(parse_junit(xml).unwrap()[0].name, "parse > keeps cents");
    }

    #[test]
    fn classname_is_not_mistaken_for_name_so_suites_and_tests_stay_apart() {
        let xml = r#"<testsuite><testcase classname="suite" name="case"/></testsuite>"#;
        let case = &parse_junit(xml).unwrap()[0];
        assert_eq!((case.suite.as_str(), case.name.as_str()), ("suite", "case"));
    }

    #[test]
    fn errors_count_as_failures_so_a_crashing_test_is_never_shown_green() {
        let xml =
            r#"<testsuite><testcase name="boom"><error message="panic"/></testcase></testsuite>"#;
        assert_eq!(parse_junit(xml).unwrap()[0].outcome, Outcome::Failed);
    }

    #[test]
    fn files_that_are_not_junit_or_are_cut_fail_loud_so_a_broken_run_is_visible() {
        assert_eq!(
            parse_junit("<html/>"),
            Err(ReportError::Malformed("junit: no <testsuite>".into()))
        );
        assert_eq!(
            parse_junit("<testsuite><testcase name=\"a\""),
            Err(ReportError::Malformed("junit: unclosed <testcase".into()))
        );
        assert_eq!(
            parse_junit("<testsuite><testcase name=\"a\">"),
            Err(ReportError::Malformed("junit: missing </testcase>".into()))
        );
    }

    #[test]
    fn totals_count_each_outcome_and_list_failures_first_so_the_red_ones_are_on_top() {
        let r = run(TestKind::Unit, parse_junit(NEXTEST).unwrap());
        assert_eq!(
            r.totals,
            TestTotals {
                total: 3,
                passed: 1,
                failed: 1,
                skipped: 1,
                seconds: 0.03
            }
        );
        assert_eq!(r.cases[0].outcome, Outcome::Failed);
    }

    mod props {
        use super::super::*;
        use proptest::prelude::*;

        fn escape(text: &str) -> String {
            text.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
        }

        fn outcome() -> impl Strategy<Value = Outcome> {
            prop_oneof![
                Just(Outcome::Passed),
                Just(Outcome::Failed),
                Just(Outcome::Skipped)
            ]
        }

        fn body(o: Outcome) -> &'static str {
            match o {
                Outcome::Passed => "",
                Outcome::Failed => "<failure/>",
                Outcome::Skipped => "<skipped/>",
            }
        }

        proptest! {
            #[test]
            fn any_escaped_name_and_outcome_round_trips_so_no_test_is_lost_or_renamed(cases in prop::collection::vec(("\\PC{0,30}", outcome()), 0..20)) {
                let xml = format!(
                    "<testsuite>{}</testsuite>",
                    cases.iter().map(|(n, o)| format!("<testcase name=\"{}\" classname=\"s\">{}</testcase>", escape(n), body(*o))).collect::<String>()
                );
                let parsed = parse_junit(&xml).unwrap();
                prop_assert_eq!(parsed.iter().map(|c| (c.name.clone(), c.outcome)).collect::<Vec<_>>(), cases);
            }

            #[test]
            fn passed_failed_and_skipped_always_add_up_to_the_total_so_counts_are_never_vacuous(outcomes in prop::collection::vec(outcome(), 0..50)) {
                let cases = outcomes.iter().map(|o| TestCase { name: "t".into(), suite: "s".into(), seconds: 0.0, outcome: *o }).collect();
                let t = run(TestKind::Unit, cases).totals;
                prop_assert_eq!(t.passed + t.failed + t.skipped, t.total);
                prop_assert_eq!(t.total, outcomes.len());
            }
        }
    }
}
