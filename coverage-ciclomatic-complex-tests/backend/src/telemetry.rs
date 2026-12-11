use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;
use tracing::{Instrument, Span};

pub const SERVICE_NAME: &str = "parcelhub";
pub const CORRELATION_HEADER: &str = "x-correlation-id";

pub fn init() {
    tracing_subscriber::fmt()
        .json()
        .with_current_span(true)
        .init();
    tracing::info!(service = SERVICE_NAME, "telemetry ready");
}

pub fn correlation_id(incoming: Option<&str>) -> String {
    incoming
        .filter(|value| !value.trim().is_empty())
        .map_or_else(|| uuid::Uuid::new_v4().to_string(), str::to_owned)
}

pub fn request_span(correlation_id: &str, path: &str) -> Span {
    tracing::info_span!(
        "request",
        correlation_id,
        path,
        user_id = tracing::field::Empty,
        service = SERVICE_NAME
    )
}

pub async fn middleware(req: Request, next: Next) -> Response {
    let id = correlation_id(
        req.headers()
            .get(CORRELATION_HEADER)
            .and_then(|v| v.to_str().ok()),
    );
    let span = request_span(&id, req.uri().path());
    let mut res = async move {
        let res = next.run(req).await;
        tracing::info!(status = res.status().as_u16(), "request handled");
        res
    }
    .instrument(span)
    .await;
    if let Ok(value) = HeaderValue::from_str(&id) {
        res.headers_mut().insert(CORRELATION_HEADER, value);
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_incoming_correlation_id_is_kept_so_logs_join_across_services() {
        assert_eq!(correlation_id(Some("abc-123")), "abc-123");
    }

    #[test]
    fn a_blank_correlation_id_gets_a_fresh_uuid_so_every_request_is_traceable() {
        let id = correlation_id(Some("  "));
        assert_eq!((id.len(), id.matches('-').count()), (36, 4));
    }
}
