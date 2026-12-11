use super::catalog::{Project, TestKind};
use super::complexity::{self, ComplexityReport, ComplexityStats};
use super::coverage::{self, CoverageReport, Metric};
use super::error::ReportError;
use super::junit::{self, TestRun, TestTotals};
use super::source::ReportSource;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CoverageTotals {
    pub lines: Metric,
    pub branches: Metric,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KindSummary {
    pub kind: TestKind,
    pub totals: Option<TestTotals>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProjectSummary {
    pub project: Project,
    pub coverage: Option<CoverageTotals>,
    pub complexity: Option<ComplexityStats>,
    pub tests: Vec<KindSummary>,
}

pub struct ReportService<S: ReportSource> {
    source: S,
}

fn optional<T>(result: Result<T, ReportError>) -> Result<Option<T>, ReportError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(ReportError::Missing(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

impl<S: ReportSource> ReportService<S> {
    pub fn new(source: S) -> Self {
        Self { source }
    }

    async fn require(&self, path: String) -> Result<String, ReportError> {
        self.source
            .read(&path)
            .await?
            .ok_or(ReportError::Missing(path))
    }

    pub async fn coverage(&self, project: Project) -> Result<CoverageReport, ReportError> {
        let raw = self.require(project.coverage_path()).await?;
        match project {
            Project::Backend => coverage::parse_llvm_cov(&raw),
            Project::Frontend => coverage::parse_vitest(&raw),
        }
    }

    pub async fn complexity(&self, project: Project) -> Result<ComplexityReport, ReportError> {
        let raw = self.require(project.complexity_path()).await?;
        let functions = match project {
            Project::Backend => complexity::parse_arborist(&raw)?,
            Project::Frontend => complexity::parse_oxlint(&raw)?,
        };
        Ok(complexity::report(functions))
    }

    pub async fn tests(&self, project: Project, kind: TestKind) -> Result<TestRun, ReportError> {
        let raw = self.require(project.tests_path(kind)).await?;
        Ok(junit::run(kind, junit::parse_junit(&raw)?))
    }

    async fn project_summary(&self, project: Project) -> Result<ProjectSummary, ReportError> {
        let coverage = optional(self.coverage(project).await)?.map(|c| CoverageTotals {
            lines: c.lines,
            branches: c.branches,
        });
        let complexity = optional(self.complexity(project).await)?.map(|c| c.stats);
        let mut tests = Vec::new();
        for kind in project.test_kinds() {
            let totals = optional(self.tests(project, *kind).await)?.map(|r| r.totals);
            tests.push(KindSummary {
                kind: *kind,
                totals,
            });
        }
        Ok(ProjectSummary {
            project,
            coverage,
            complexity,
            tests,
        })
    }

    pub async fn summary(&self) -> Result<Vec<ProjectSummary>, ReportError> {
        let mut summaries = Vec::new();
        for project in Project::ALL {
            summaries.push(self.project_summary(project).await?);
        }
        Ok(summaries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct InMemoryReports(HashMap<&'static str, &'static str>);

    impl ReportSource for InMemoryReports {
        async fn read(&self, relative: &str) -> Result<Option<String>, ReportError> {
            Ok(self.0.get(relative).map(|s| (*s).to_string()))
        }
    }

    struct BrokenDisk;

    impl ReportSource for BrokenDisk {
        async fn read(&self, relative: &str) -> Result<Option<String>, ReportError> {
            Err(ReportError::Io(format!("{relative}: permission denied")))
        }
    }

    fn reports(files: &[(&'static str, &'static str)]) -> ReportService<InMemoryReports> {
        ReportService::new(InMemoryReports(files.iter().copied().collect()))
    }

    const JUNIT: &str = r#"<testsuite><testcase name="a" time="0.5"/><testcase name="b" time="0.25"><failure/></testcase></testsuite>"#;

    #[tokio::test]
    async fn a_project_with_no_reports_yet_has_empty_slots_so_the_ui_can_say_not_run() {
        let summary = reports(&[]).summary().await.unwrap();
        assert_eq!(summary[1].coverage, None);
        assert_eq!(summary[1].complexity, None);
        assert_eq!(
            summary[1]
                .tests
                .iter()
                .map(|t| (t.kind, t.totals.is_none()))
                .collect::<Vec<_>>(),
            vec![
                (TestKind::Unit, true),
                (TestKind::Property, true),
                (TestKind::Integration, true),
                (TestKind::E2e, true)
            ]
        );
    }

    #[tokio::test]
    async fn present_test_reports_are_counted_per_kind_so_each_kind_has_its_own_numbers() {
        let summary = reports(&[("backend/tests-unit.xml", JUNIT)])
            .summary()
            .await
            .unwrap();
        assert_eq!(
            summary[0].tests[0].totals,
            Some(TestTotals {
                total: 2,
                passed: 1,
                failed: 1,
                skipped: 0,
                seconds: 0.75
            })
        );
        assert_eq!(summary[0].tests[1].totals, None);
    }

    #[tokio::test]
    async fn the_frontend_coverage_is_read_with_the_vitest_parser_so_each_tool_gets_its_format() {
        let vitest =
            r#"{"total":{"lines":{"total":4,"covered":4},"branches":{"total":2,"covered":1}}}"#;
        let report = reports(&[("frontend/coverage.json", vitest)])
            .coverage(Project::Frontend)
            .await
            .unwrap();
        assert_eq!(
            (report.lines.percent, report.branches.percent),
            (Some(100.0), Some(50.0))
        );
    }

    #[tokio::test]
    async fn the_frontend_complexity_is_read_from_oxlint_so_arrow_functions_are_included() {
        let ox = r#"{"diagnostics":[{"message":"function has a complexity of 4. Maximum allowed is 0.","code":"eslint(complexity)","filename":"src/a.ts","labels":[{"span":{"line":2}}]}]}"#;
        let report = reports(&[("frontend/complexity.json", ox)])
            .complexity(Project::Frontend)
            .await
            .unwrap();
        assert_eq!(report.stats.max, 4);
    }

    #[tokio::test]
    async fn a_missing_detail_report_names_the_file_so_the_user_knows_what_to_run() {
        assert_eq!(
            reports(&[]).tests(Project::Backend, TestKind::Unit).await,
            Err(ReportError::Missing("backend/tests-unit.xml".into()))
        );
    }

    #[tokio::test]
    async fn a_corrupt_report_fails_the_summary_so_bad_data_is_never_shown_as_not_run() {
        let result = reports(&[("backend/complexity.json", "{")]).summary().await;
        assert!(matches!(result, Err(ReportError::Malformed(_))));
    }

    #[tokio::test]
    async fn a_disk_error_is_passed_up_so_the_api_answers_500_instead_of_empty_data() {
        assert_eq!(
            ReportService::new(BrokenDisk)
                .coverage(Project::Backend)
                .await,
            Err(ReportError::Io(
                "backend/coverage.json: permission denied".into()
            ))
        );
    }
}
