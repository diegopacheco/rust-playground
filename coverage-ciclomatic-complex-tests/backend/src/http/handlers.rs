use super::{ApiError, AppState};
use crate::reports::catalog::Project;
use crate::reports::complexity::ComplexityReport;
use crate::reports::coverage::CoverageReport;
use crate::reports::junit::TestRun;
use crate::reports::service::ProjectSummary;
use crate::shipping::quote::{Quote, quote};
use crate::shipping::service::{NewShipment, ShipmentError};
use crate::shipping::shipment::{Event, Shipment, ShipmentId};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub struct EventRequest {
    event: Event,
}

pub async fn health() -> Json<Value> {
    Json(json!({ "status": "up" }))
}

pub async fn create_quote(Json(req): Json<NewShipment>) -> Result<Json<Quote>, ApiError> {
    Ok(Json(
        quote(&req.parcel, req.zone, req.speed).map_err(ShipmentError::from)?,
    ))
}

pub async fn list_shipments(State(state): State<AppState>) -> Json<Vec<Shipment>> {
    Json(state.shipments.list())
}

pub async fn create_shipment(
    State(state): State<AppState>,
    Json(req): Json<NewShipment>,
) -> Result<(StatusCode, Json<Shipment>), ApiError> {
    Ok((StatusCode::CREATED, Json(state.shipments.create(req)?)))
}

pub async fn advance_shipment(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<EventRequest>,
) -> Result<Json<Shipment>, ApiError> {
    Ok(Json(state.shipments.advance(&ShipmentId(id), req.event)?))
}

pub async fn report_summary(
    State(state): State<AppState>,
) -> Result<Json<Vec<ProjectSummary>>, ApiError> {
    Ok(Json(state.reports.summary().await?))
}

pub async fn report_coverage(
    State(state): State<AppState>,
    Path(project): Path<String>,
) -> Result<Json<CoverageReport>, ApiError> {
    Ok(Json(
        state.reports.coverage(Project::parse(&project)?).await?,
    ))
}

pub async fn report_complexity(
    State(state): State<AppState>,
    Path(project): Path<String>,
) -> Result<Json<ComplexityReport>, ApiError> {
    Ok(Json(
        state.reports.complexity(Project::parse(&project)?).await?,
    ))
}

pub async fn report_tests(
    State(state): State<AppState>,
    Path((project, kind)): Path<(String, String)>,
) -> Result<Json<TestRun>, ApiError> {
    let project = Project::parse(&project)?;
    Ok(Json(
        state.reports.tests(project, project.kind(&kind)?).await?,
    ))
}
