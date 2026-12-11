use super::error::ReportError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Metric {
    pub covered: u64,
    pub total: u64,
    pub percent: Option<f64>,
}

impl Metric {
    pub fn new(covered: u64, total: u64) -> Self {
        let percent =
            (total > 0).then(|| (covered as f64 * 10_000.0 / total as f64).round() / 100.0);
        Self {
            covered,
            total,
            percent,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileCoverage {
    pub file: String,
    pub lines: Metric,
    pub branches: Metric,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CoverageReport {
    pub lines: Metric,
    pub branches: Metric,
    pub files: Vec<FileCoverage>,
}

#[derive(Deserialize)]
struct LlvmCount {
    count: u64,
    covered: u64,
}

#[derive(Deserialize)]
struct LlvmSummary {
    lines: LlvmCount,
    branches: LlvmCount,
}

#[derive(Deserialize)]
struct LlvmFile {
    filename: String,
    summary: LlvmSummary,
}

#[derive(Deserialize)]
struct LlvmData {
    files: Vec<LlvmFile>,
    totals: LlvmSummary,
}

#[derive(Deserialize)]
struct LlvmExport {
    data: Vec<LlvmData>,
}

#[derive(Deserialize)]
struct VitestCount {
    total: u64,
    covered: u64,
}

#[derive(Deserialize)]
struct VitestEntry {
    lines: VitestCount,
    branches: VitestCount,
}

const PROJECT_ROOTS: [&str; 3] = ["/src/", "/tests/", "/e2e/"];

pub fn project_relative(path: &str) -> String {
    PROJECT_ROOTS
        .iter()
        .filter_map(|root| path.find(root))
        .min()
        .map(|at| path[at + 1..].to_string())
        .unwrap_or_else(|| path.rsplit('/').next().unwrap_or(path).to_string())
}

fn sorted(lines: Metric, branches: Metric, mut files: Vec<FileCoverage>) -> CoverageReport {
    files.sort_by(|a, b| {
        let pa = a.lines.percent.unwrap_or(100.0);
        let pb = b.lines.percent.unwrap_or(100.0);
        pa.total_cmp(&pb).then_with(|| a.file.cmp(&b.file))
    });
    CoverageReport {
        lines,
        branches,
        files,
    }
}

pub fn parse_llvm_cov(raw: &str) -> Result<CoverageReport, ReportError> {
    let export: LlvmExport = serde_json::from_str(raw)?;
    let data = export
        .data
        .into_iter()
        .next()
        .ok_or_else(|| ReportError::Malformed("llvm-cov: empty data".into()))?;
    let files = data
        .files
        .into_iter()
        .map(|f| FileCoverage {
            file: project_relative(&f.filename),
            lines: Metric::new(f.summary.lines.covered, f.summary.lines.count),
            branches: Metric::new(f.summary.branches.covered, f.summary.branches.count),
        })
        .collect();
    let totals = data.totals;
    Ok(sorted(
        Metric::new(totals.lines.covered, totals.lines.count),
        Metric::new(totals.branches.covered, totals.branches.count),
        files,
    ))
}

pub fn parse_vitest(raw: &str) -> Result<CoverageReport, ReportError> {
    let mut entries: BTreeMap<String, VitestEntry> = serde_json::from_str(raw)?;
    let total = entries
        .remove("total")
        .ok_or_else(|| ReportError::Malformed("vitest: no total".into()))?;
    let files = entries
        .into_iter()
        .map(|(path, e)| FileCoverage {
            file: project_relative(&path),
            lines: Metric::new(e.lines.covered, e.lines.total),
            branches: Metric::new(e.branches.covered, e.branches.total),
        })
        .collect();
    Ok(sorted(
        Metric::new(total.lines.covered, total.lines.total),
        Metric::new(total.branches.covered, total.branches.total),
        files,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LLVM: &str = r#"{"data":[{"files":[
        {"filename":"/home/u/app/backend/src/a.rs","summary":{"lines":{"count":10,"covered":9,"percent":90.0},"branches":{"count":4,"covered":2,"percent":50.0}}},
        {"filename":"/home/u/app/backend/src/b.rs","summary":{"lines":{"count":3,"covered":1,"percent":33.3},"branches":{"count":0,"covered":0,"percent":0.0}}}
    ],"totals":{"lines":{"count":13,"covered":10,"percent":76.9},"branches":{"count":4,"covered":2,"percent":50.0}}}],"type":"llvm.coverage.json.export","version":"3.0.1"}"#;

    const VITEST: &str = r#"{
        "total":{"lines":{"total":20,"covered":18,"skipped":0,"pct":90},"branches":{"total":10,"covered":7,"skipped":0,"pct":70}},
        "/home/u/app/frontend/src/lib/http.ts":{"lines":{"total":20,"covered":18,"skipped":0,"pct":90},"branches":{"total":10,"covered":7,"skipped":0,"pct":70}}
    }"#;

    #[test]
    fn llvm_totals_and_files_are_read_with_the_worst_file_first_so_gaps_show_on_top() {
        let report = parse_llvm_cov(LLVM).unwrap();
        assert_eq!(
            (report.lines, report.branches),
            (Metric::new(10, 13), Metric::new(2, 4))
        );
        assert_eq!(
            report
                .files
                .iter()
                .map(|f| f.file.as_str())
                .collect::<Vec<_>>(),
            vec!["src/b.rs", "src/a.rs"]
        );
    }

    #[test]
    fn a_file_without_branches_has_no_branch_percent_so_it_is_not_shown_as_zero_covered() {
        let report = parse_llvm_cov(LLVM).unwrap();
        assert_eq!(report.files[0].branches.percent, None);
    }

    #[test]
    fn vitest_summary_drops_the_total_key_from_the_file_list_so_totals_are_not_counted_twice() {
        let report = parse_vitest(VITEST).unwrap();
        assert_eq!(report.lines.percent, Some(90.0));
        assert_eq!(
            report
                .files
                .iter()
                .map(|f| f.file.as_str())
                .collect::<Vec<_>>(),
            vec!["src/lib/http.ts"]
        );
    }

    #[test]
    fn percents_are_rounded_to_two_decimals_so_the_ui_shows_stable_numbers() {
        assert_eq!(Metric::new(2, 3).percent, Some(66.67));
    }

    #[test]
    fn absolute_paths_are_cut_to_the_project_so_no_home_folder_leaks_into_the_ui() {
        assert_eq!(
            project_relative("/Users/x/repo/backend/tests/api.rs"),
            "tests/api.rs"
        );
        assert_eq!(
            project_relative("/Users/x/repo/backend/build.rs"),
            "build.rs"
        );
    }

    #[test]
    fn broken_reports_fail_loud_so_a_bad_run_is_not_shown_as_empty_coverage() {
        assert_eq!(
            parse_llvm_cov(r#"{"data":[]}"#),
            Err(ReportError::Malformed("llvm-cov: empty data".into()))
        );
        assert_eq!(
            parse_vitest("{}"),
            Err(ReportError::Malformed("vitest: no total".into()))
        );
        assert!(matches!(
            parse_vitest("nope"),
            Err(ReportError::Malformed(_))
        ));
    }
}
