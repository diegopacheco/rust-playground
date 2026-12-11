mod common;

use reqwest::StatusCode;
use serde_json::{Value, json};

fn parcel_request(weight: u32, zone: &str, speed: &str) -> Value {
    json!({ "parcel": { "weightGrams": weight, "lengthCm": 10, "widthCm": 10, "heightCm": 10 }, "zone": zone, "speed": speed })
}

#[tokio::test]
async fn a_quote_over_http_uses_camel_case_and_integer_cents_so_the_ui_never_does_float_math() {
    let server = common::start().await;
    let res = server
        .client
        .post(server.url("/api/quotes"))
        .json(&parcel_request(1000, "national", "express"))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.json::<Value>().await.unwrap(),
        json!({ "billableGrams": 1000, "base": 900, "weightCharge": 200, "expressSurcharge": 550, "total": 1650 })
    );
}

#[tokio::test]
async fn an_overweight_parcel_answers_422_with_the_limit_so_the_caller_can_fix_it() {
    let server = common::start().await;
    let res = server
        .client
        .post(server.url("/api/quotes"))
        .json(&parcel_request(40_000, "local", "standard"))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        res.json::<Value>().await.unwrap(),
        json!({ "error": "parcel is over the 30000 grams limit" })
    );
}

#[tokio::test]
async fn a_shipment_travels_from_created_to_delivered_through_the_api_so_tracking_works_end_to_end()
{
    let server = common::start().await;
    let created: Value = server
        .client
        .post(server.url("/api/shipments"))
        .json(&parcel_request(500, "local", "standard"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = created["id"].as_str().unwrap().to_string();
    for event in ["pick_up", "depart", "deliver"] {
        let res = server
            .client
            .post(server.url(&format!("/api/shipments/{id}/events")))
            .json(&json!({ "event": event }))
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }
    let listed: Value = server
        .client
        .get(server.url("/api/shipments"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        listed[0]["history"],
        json!(["created", "picked_up", "in_transit", "delivered"])
    );
}

#[tokio::test]
async fn cancelling_a_delivered_shipment_answers_409_so_closed_records_stay_closed() {
    let server = common::start().await;
    let created: Value = server
        .client
        .post(server.url("/api/shipments"))
        .json(&parcel_request(500, "local", "standard"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = created["id"].as_str().unwrap();
    for event in ["pick_up", "depart", "deliver"] {
        server
            .client
            .post(server.url(&format!("/api/shipments/{id}/events")))
            .json(&json!({ "event": event }))
            .send()
            .await
            .unwrap();
    }
    let res = server
        .client
        .post(server.url(&format!("/api/shipments/{id}/events")))
        .json(&json!({ "event": "cancel" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn an_unknown_shipment_answers_404_so_typos_are_not_silently_accepted() {
    let server = common::start().await;
    let res = server
        .client
        .post(server.url("/api/shipments/SHP-424242/events"))
        .json(&json!({ "event": "pick_up" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_correlation_id_sent_by_the_caller_comes_back_so_logs_can_be_joined() {
    let server = common::start().await;
    let res = server
        .client
        .get(server.url("/api/health"))
        .header("X-Correlation-Id", "trace-77")
        .send()
        .await
        .unwrap();
    assert_eq!(res.headers()["x-correlation-id"], "trace-77");
}
