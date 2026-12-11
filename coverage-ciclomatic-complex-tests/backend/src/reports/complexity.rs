use super::coverage::project_relative;
use super::error::ReportError;
use serde::{Deserialize, Serialize};

pub const GATE: u32 = 15;
pub const TARGET: u32 = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FunctionComplexity {
    pub file: String,
    pub line: u32,
    pub name: String,
    pub cyclomatic: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComplexityStats {
    pub functions: usize,
    pub max: u32,
    pub average: f64,
    pub over_target: usize,
    pub over_gate: usize,
    pub target: u32,
    pub gate: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ComplexityReport {
    pub stats: ComplexityStats,
    pub functions: Vec<FunctionComplexity>,
}

#[derive(Deserialize)]
struct ArboristFunction {
    name: String,
    start_line: u32,
    cyclomatic: u32,
}

#[derive(Deserialize)]
struct ArboristFile {
    path: String,
    functions: Vec<ArboristFunction>,
}

#[derive(Deserialize)]
struct OxSpan {
    line: u32,
}

#[derive(Deserialize)]
struct OxLabel {
    span: OxSpan,
}

#[derive(Deserialize)]
struct OxDiagnostic {
    message: String,
    code: String,
    filename: String,
    labels: Vec<OxLabel>,
}

#[derive(Deserialize)]
struct OxReport {
    diagnostics: Vec<OxDiagnostic>,
}

pub fn parse_arborist(raw: &str) -> Result<Vec<FunctionComplexity>, ReportError> {
    let files: Vec<ArboristFile> = serde_json::from_str(raw)?;
    Ok(files
        .into_iter()
        .flat_map(|file| {
            let path = project_relative(&file.path);
            file.functions.into_iter().map(move |f| FunctionComplexity {
                file: path.clone(),
                line: f.start_line,
                name: f.name,
                cyclomatic: f.cyclomatic,
            })
        })
        .collect())
}

fn oxlint_value(message: &str) -> Option<u32> {
    let rest = &message[message.find("complexity of ")? + "complexity of ".len()..];
    rest.split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

fn oxlint_name(message: &str) -> String {
    message
        .split('`')
        .nth(1)
        .filter(|_| message.matches('`').count() >= 2)
        .map_or_else(|| "(anonymous)".to_string(), str::to_string)
}

pub fn parse_oxlint(raw: &str) -> Result<Vec<FunctionComplexity>, ReportError> {
    let report: OxReport = serde_json::from_str(raw)?;
    report
        .diagnostics
        .into_iter()
        .filter(|d| d.code == "eslint(complexity)")
        .map(|d| {
            let cyclomatic = oxlint_value(&d.message)
                .ok_or_else(|| ReportError::Malformed(format!("oxlint: {}", d.message)))?;
            Ok(FunctionComplexity {
                file: project_relative(&format!("/{}", d.filename)),
                line: d.labels.first().map_or(0, |l| l.span.line),
                name: oxlint_name(&d.message),
                cyclomatic,
            })
        })
        .collect()
}

pub fn report(mut functions: Vec<FunctionComplexity>) -> ComplexityReport {
    functions.sort_by(|a, b| {
        b.cyclomatic
            .cmp(&a.cyclomatic)
            .then_with(|| a.file.cmp(&b.file))
            .then(a.line.cmp(&b.line))
    });
    let total: u64 = functions.iter().map(|f| u64::from(f.cyclomatic)).sum();
    let average = if functions.is_empty() {
        0.0
    } else {
        (total as f64 * 100.0 / functions.len() as f64).round() / 100.0
    };
    let stats = ComplexityStats {
        functions: functions.len(),
        max: functions.first().map_or(0, |f| f.cyclomatic),
        average,
        over_target: functions.iter().filter(|f| f.cyclomatic > TARGET).count(),
        over_gate: functions.iter().filter(|f| f.cyclomatic > GATE).count(),
        target: TARGET,
        gate: GATE,
    };
    ComplexityReport { stats, functions }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn function(name: &str, cyclomatic: u32) -> FunctionComplexity {
        FunctionComplexity {
            file: "src/a.rs".into(),
            line: 1,
            name: name.into(),
            cyclomatic,
        }
    }

    #[test]
    fn arborist_functions_keep_file_line_and_cyclomatic_so_the_ui_can_point_at_the_code() {
        let raw = r#"[{"path":"/r/backend/src/x.rs","language":"Rust","functions":[{"name":"a","start_line":4,"end_line":9,"cognitive":5,"cyclomatic":3,"sloc":5,"exceeds_threshold":null}],"file_cognitive":5,"file_cyclomatic":3,"file_sloc":9}]"#;
        assert_eq!(
            parse_arborist(raw),
            Ok(vec![FunctionComplexity {
                file: "src/x.rs".into(),
                line: 4,
                name: "a".into(),
                cyclomatic: 3
            }])
        );
    }

    #[test]
    fn oxlint_messages_give_name_and_value_and_arrows_show_as_anonymous_so_every_function_counts() {
        let raw = r#"{"diagnostics":[
            {"message":"function `f` has a complexity of 12. Maximum allowed is 0.","code":"eslint(complexity)","severity":"error","filename":"src/y.tsx","labels":[{"span":{"offset":7,"length":67,"line":3,"column":8}}]},
            {"message":"function has a complexity of 2. Maximum allowed is 0.","code":"eslint(complexity)","severity":"error","filename":"src/y.tsx","labels":[{"span":{"offset":92,"length":25,"line":9,"column":18}}]},
            {"message":"unused variable","code":"eslint(no-unused-vars)","severity":"error","filename":"src/y.tsx","labels":[]}
        ],"number_of_files":1}"#;
        assert_eq!(
            parse_oxlint(raw),
            Ok(vec![
                FunctionComplexity {
                    file: "src/y.tsx".into(),
                    line: 3,
                    name: "f".into(),
                    cyclomatic: 12
                },
                FunctionComplexity {
                    file: "src/y.tsx".into(),
                    line: 9,
                    name: "(anonymous)".into(),
                    cyclomatic: 2
                },
            ])
        );
    }

    #[test]
    fn an_oxlint_message_without_a_number_fails_loud_so_a_changed_format_is_noticed() {
        let raw = r#"{"diagnostics":[{"message":"function is complex","code":"eslint(complexity)","severity":"error","filename":"src/y.tsx","labels":[]}]}"#;
        assert_eq!(
            parse_oxlint(raw),
            Err(ReportError::Malformed("oxlint: function is complex".into()))
        );
    }

    #[test]
    fn stats_count_functions_over_target_and_gate_so_the_build_verdict_is_visible() {
        let r = report(vec![
            function("low", 2),
            function("gate", 16),
            function("mid", 11),
        ]);
        assert_eq!(
            r.functions
                .iter()
                .map(|f| f.name.as_str())
                .collect::<Vec<_>>(),
            vec!["gate", "mid", "low"]
        );
        assert_eq!(
            r.stats,
            ComplexityStats {
                functions: 3,
                max: 16,
                average: 9.67,
                over_target: 2,
                over_gate: 1,
                target: 10,
                gate: 15
            }
        );
    }

    #[test]
    fn a_function_exactly_at_the_gate_passes_so_the_limit_matches_the_build_script() {
        assert_eq!(report(vec![function("edge", 15)]).stats.over_gate, 0);
    }

    #[test]
    fn an_empty_scan_reports_zero_average_so_the_ui_does_not_show_nan() {
        assert_eq!(report(vec![]).stats.average, 0.0);
    }
}
