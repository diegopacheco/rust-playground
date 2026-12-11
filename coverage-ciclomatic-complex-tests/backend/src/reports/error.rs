use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportError {
    UnknownProject(String),
    UnknownKind(String),
    Missing(String),
    Malformed(String),
    Io(String),
}

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReportError::UnknownProject(p) => write!(f, "unknown project {p}"),
            ReportError::UnknownKind(k) => write!(f, "unknown test kind {k}"),
            ReportError::Missing(path) => {
                write!(f, "report {path} not found, run ./scripts/test-all.sh")
            }
            ReportError::Malformed(why) => write!(f, "report is malformed: {why}"),
            ReportError::Io(why) => write!(f, "report could not be read: {why}"),
        }
    }
}

impl std::error::Error for ReportError {}

impl From<serde_json::Error> for ReportError {
    fn from(e: serde_json::Error) -> Self {
        ReportError::Malformed(e.to_string())
    }
}
