mod common;

use reqwest::StatusCode;
use serde_json::{Value, json};

async fn get(path: &str) -> (StatusCode, Value) {
    let server = common::start().await;
    let res = server.client.get(server.url(path)).send().await.unwrap();
    (res.status(), res.json().await.unwrap())
}

#[tokio::test]
async fn the_summary_reads_every_report_file_on_disk_so_the_overview_matches_the_last_run() {
    let (status, body) = get("/api/reports/summary").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body[0]["project"], "backend");
    assert_eq!(
        body[0]["coverage"]["lines"],
        json!({ "covered": 85, "total": 100, "percent": 85.0 })
    );
    assert_eq!(body[0]["complexity"]["max"], 7);
    assert_eq!(
        body[0]["tests"][0],
        json!({ "kind": "unit", "totals": { "total": 2, "passed": 1, "failed": 1, "skipped": 0, "seconds": 0.03 } })
    );
}

#[tokio::test]
async fn kinds_that_never_ran_show_null_so_the_ui_says_not_run_instead_of_zero_passed() {
    let (_, body) = get("/api/reports/summary").await;
    assert_eq!(body[1]["project"], "frontend");
    assert_eq!(body[1]["coverage"], Value::Null);
    assert_eq!(
        body[1]["tests"][3],
        json!({ "kind": "e2e", "totals": null })
    );
}

#[tokio::test]
async fn coverage_detail_lists_files_relative_to_the_project_so_no_local_path_leaks() {
    let (_, body) = get("/api/reports/backend/coverage").await;
    assert_eq!(body["files"][0]["file"], "src/shipping/quote.rs");
}

#[tokio::test]
async fn test_detail_lists_failed_cases_first_so_the_red_test_is_seen_at_once() {
    let (status, body) = get("/api/reports/backend/tests/unit").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["cases"][0]["outcome"], "failed");
}

#[tokio::test]
async fn a_report_that_was_never_generated_is_404_with_the_file_name_so_the_user_knows_what_to_run()
{
    let (status, body) = get("/api/reports/frontend/tests/e2e").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        body["error"],
        "report frontend/tests-e2e.xml not found, run ./scripts/test-all.sh"
    );
}

#[tokio::test]
async fn an_unknown_project_or_kind_is_404_so_the_url_cannot_reach_other_files() {
    assert_eq!(
        get("/api/reports/secrets/coverage").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get("/api/reports/backend/tests/e2e").await.0,
        StatusCode::NOT_FOUND
    );
}
