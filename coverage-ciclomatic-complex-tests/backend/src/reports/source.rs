use super::error::ReportError;
use std::future::Future;
use std::path::PathBuf;

pub trait ReportSource: Send + Sync {
    fn read(
        &self,
        relative: &str,
    ) -> impl Future<Output = Result<Option<String>, ReportError>> + Send;
}

pub struct FsReportSource {
    root: PathBuf,
}

impl FsReportSource {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

impl ReportSource for FsReportSource {
    async fn read(&self, relative: &str) -> Result<Option<String>, ReportError> {
        match tokio::fs::read_to_string(self.root.join(relative)).await {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(ReportError::Io(format!("{relative}: {e}"))),
        }
    }
}
