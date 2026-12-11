mod error;
mod handlers;

use crate::reports::service::ReportService;
use crate::reports::source::FsReportSource;
use crate::shipping::repo::{InMemoryShipments, SequentialIds};
use crate::shipping::service::ShipmentService;
use crate::telemetry;
use axum::Router;
use axum::middleware;
use axum::routing::{get, post};
use std::sync::Arc;

pub use error::ApiError;

pub type Shipments = ShipmentService<InMemoryShipments, SequentialIds>;
pub type Reports = ReportService<FsReportSource>;

#[derive(Clone)]
pub struct AppState {
    pub shipments: Arc<Shipments>,
    pub reports: Arc<Reports>,
}

pub fn routes(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(handlers::health))
        .route("/api/quotes", post(handlers::create_quote))
        .route(
            "/api/shipments",
            get(handlers::list_shipments).post(handlers::create_shipment),
        )
        .route(
            "/api/shipments/{id}/events",
            post(handlers::advance_shipment),
        )
        .route("/api/reports/summary", get(handlers::report_summary))
        .route(
            "/api/reports/{project}/coverage",
            get(handlers::report_coverage),
        )
        .route(
            "/api/reports/{project}/complexity",
            get(handlers::report_complexity),
        )
        .route(
            "/api/reports/{project}/tests/{kind}",
            get(handlers::report_tests),
        )
        .layer(middleware::from_fn(telemetry::middleware))
        .with_state(state)
}
