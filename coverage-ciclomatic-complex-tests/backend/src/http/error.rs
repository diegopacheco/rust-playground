use crate::reports::error::ReportError;
use crate::shipping::service::ShipmentError;
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

#[derive(Debug)]
pub enum ApiError {
    Shipment(ShipmentError),
    Report(ReportError),
}

impl From<ShipmentError> for ApiError {
    fn from(e: ShipmentError) -> Self {
        ApiError::Shipment(e)
    }
}

impl From<ReportError> for ApiError {
    fn from(e: ReportError) -> Self {
        ApiError::Report(e)
    }
}

fn shipment_status(e: &ShipmentError) -> StatusCode {
    match e {
        ShipmentError::Quote(_) => StatusCode::UNPROCESSABLE_ENTITY,
        ShipmentError::NotFound(_) => StatusCode::NOT_FOUND,
        ShipmentError::Transition(_) => StatusCode::CONFLICT,
    }
}

fn report_status(e: &ReportError) -> StatusCode {
    match e {
        ReportError::UnknownProject(_) | ReportError::UnknownKind(_) | ReportError::Missing(_) => {
            StatusCode::NOT_FOUND
        }
        ReportError::Malformed(_) | ReportError::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            ApiError::Shipment(e) => (shipment_status(e), e.to_string()),
            ApiError::Report(e) => (report_status(e), e.to_string()),
        };
        if status.is_server_error() {
            tracing::error!(%message, "request failed");
        }
        (status, Json(json!({ "error": message }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shipping::quote::QuoteError;

    #[test]
    fn a_broken_report_file_is_a_server_error_so_it_is_logged_and_not_blamed_on_the_caller() {
        assert_eq!(
            report_status(&ReportError::Malformed("x".into())),
            StatusCode::INTERNAL_SERVER_ERROR
        );
        assert_eq!(
            report_status(&ReportError::Io("x".into())),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn a_bad_parcel_is_422_so_clients_know_the_request_body_needs_fixing() {
        assert_eq!(
            shipment_status(&ShipmentError::Quote(QuoteError::EmptyParcel)),
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
}
