use super::error::ReportError;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Project {
    Backend,
    Frontend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TestKind {
    Unit,
    Property,
    Integration,
    E2e,
}

impl Project {
    pub const ALL: [Project; 2] = [Project::Backend, Project::Frontend];

    pub fn slug(self) -> &'static str {
        match self {
            Project::Backend => "backend",
            Project::Frontend => "frontend",
        }
    }

    pub fn parse(raw: &str) -> Result<Project, ReportError> {
        Project::ALL
            .into_iter()
            .find(|p| p.slug() == raw)
            .ok_or_else(|| ReportError::UnknownProject(raw.to_string()))
    }

    pub fn test_kinds(self) -> &'static [TestKind] {
        match self {
            Project::Backend => &[TestKind::Unit, TestKind::Property, TestKind::Integration],
            Project::Frontend => &[
                TestKind::Unit,
                TestKind::Property,
                TestKind::Integration,
                TestKind::E2e,
            ],
        }
    }

    pub fn kind(self, raw: &str) -> Result<TestKind, ReportError> {
        self.test_kinds()
            .iter()
            .copied()
            .find(|k| k.slug() == raw)
            .ok_or_else(|| ReportError::UnknownKind(raw.to_string()))
    }

    pub fn coverage_path(self) -> String {
        format!("{}/coverage.json", self.slug())
    }

    pub fn complexity_path(self) -> String {
        format!("{}/complexity.json", self.slug())
    }

    pub fn tests_path(self, kind: TestKind) -> String {
        format!("{}/tests-{}.xml", self.slug(), kind.slug())
    }
}

impl TestKind {
    pub fn slug(self) -> &'static str {
        match self {
            TestKind::Unit => "unit",
            TestKind::Property => "property",
            TestKind::Integration => "integration",
            TestKind::E2e => "e2e",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backend_has_no_e2e_kind_so_the_ui_never_asks_for_a_report_that_cannot_exist() {
        assert_eq!(
            Project::Backend.kind("e2e"),
            Err(ReportError::UnknownKind("e2e".into()))
        );
        assert_eq!(Project::Frontend.kind("e2e"), Ok(TestKind::E2e));
    }

    #[test]
    fn an_unknown_project_is_refused_so_paths_never_leave_the_reports_folder() {
        assert_eq!(
            Project::parse("../etc"),
            Err(ReportError::UnknownProject("../etc".into()))
        );
        assert_eq!(Project::parse("frontend"), Ok(Project::Frontend));
    }

    #[test]
    fn report_paths_follow_the_layout_the_scripts_write_so_both_sides_agree() {
        assert_eq!(Project::Backend.coverage_path(), "backend/coverage.json");
        assert_eq!(
            Project::Frontend.complexity_path(),
            "frontend/complexity.json"
        );
        assert_eq!(
            Project::Backend.tests_path(TestKind::Property),
            "backend/tests-property.xml"
        );
    }
}
