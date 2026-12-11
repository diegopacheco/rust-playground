use crate::config::Config;
use crate::http::{self, AppState};
use crate::reports::service::ReportService;
use crate::reports::source::FsReportSource;
use crate::shipping::repo::{InMemoryShipments, SequentialIds};
use crate::shipping::service::ShipmentService;
use axum::Router;
use std::sync::Arc;

pub fn state(config: &Config) -> AppState {
    AppState {
        shipments: Arc::new(ShipmentService::new(
            InMemoryShipments::default(),
            SequentialIds::default(),
        )),
        reports: Arc::new(ReportService::new(FsReportSource::new(
            config.reports_dir.clone(),
        ))),
    }
}

pub fn router(state: AppState) -> Router {
    http::routes(state)
}
