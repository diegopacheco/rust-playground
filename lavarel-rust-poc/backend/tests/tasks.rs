use app::events::TaskCompleted;
use app::models::Task;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn tasks_are_listed_newest_first_so_fresh_work_shows_on_top(
    app: Application,
) -> laravel::Result<()> {
    let older = Task::factory().create().await?;
    let newer = Task::factory().create().await?;

    app.get("/api/tasks")
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_path("0.id", newer.id)
        .assert_json_path("1.id", older.id);

    Ok(())
}

#[laravel::test]
async fn the_done_filter_hides_finished_or_open_tasks(app: Application) -> laravel::Result<()> {
    let open = Task::factory().create().await?;
    let finished = Task::factory().done().create().await?;

    app.get("/api/tasks?done=false")
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.id", open.id);

    app.get("/api/tasks?done=true")
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.id", finished.id);

    Ok(())
}

#[laravel::test]
async fn a_new_task_starts_open_and_is_saved(app: Application) {
    app.post("/api/tasks")
        .json(json!({ "title": "Ship the POC", "notes": "README too" }))
        .await
        .assert_created()
        .assert_json(json!({ "title": "Ship the POC", "notes": "README too", "done": false }));

    app.assert_database_has("tasks", json!({ "title": "Ship the POC", "done": false }))
        .await;
}

#[laravel::test]
async fn a_client_cannot_create_a_task_already_done(app: Application) {
    app.post("/api/tasks")
        .json(json!({ "title": "Sneaky", "done": true }))
        .await
        .assert_created()
        .assert_json_path("done", false);
}

#[laravel::test]
async fn a_task_without_a_title_is_rejected(app: Application) {
    app.post("/api/tasks")
        .json(json!({ "title": "" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["title"]);

    app.assert_database_count("tasks", 0).await;
}

#[laravel::test]
async fn a_title_longer_than_120_chars_is_rejected(app: Application) {
    app.post("/api/tasks")
        .json(json!({ "title": "x".repeat(121) }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["title"]);
}

#[laravel::test]
async fn completing_a_task_keeps_its_title_and_fires_task_completed(
    app: Application,
) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let events = event::fake();

    app.patch(format!("/api/tasks/{}", task.id))
        .json(json!({ "done": true }))
        .await
        .assert_ok()
        .assert_json_path("done", true)
        .assert_json_path("title", task.title.clone());

    events.assert_dispatched_where::<TaskCompleted>(|event| event.task_id == task.id);

    Ok(())
}

#[laravel::test]
async fn editing_a_finished_task_does_not_fire_task_completed_again(
    app: Application,
) -> laravel::Result<()> {
    let task = Task::factory().done().create().await?;
    let events = event::fake();

    app.patch(format!("/api/tasks/{}", task.id))
        .json(json!({ "title": "Renamed", "done": true }))
        .await
        .assert_ok()
        .assert_json_path("title", "Renamed");

    events.assert_not_dispatched::<TaskCompleted>();

    Ok(())
}

#[laravel::test]
async fn sending_null_notes_clears_them(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    app.patch(format!("/api/tasks/{}", task.id))
        .json(json!({ "notes": "temp" }))
        .await
        .assert_ok();

    app.patch(format!("/api/tasks/{}", task.id))
        .json(json!({ "notes": null }))
        .await
        .assert_ok()
        .assert_json_path("notes", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_missing_task_returns_404(app: Application) {
    app.get("/api/tasks/999999").await.assert_not_found();
    app.delete("/api/tasks/999999").await.assert_not_found();
}

#[laravel::test]
async fn deleting_a_task_removes_it(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.delete(format!("/api/tasks/{}", task.id))
        .await
        .assert_no_content();

    app.assert_database_missing("tasks", json!({ "id": task.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn health_route_answers_for_scripts(app: Application) {
    app.get("/up").await.assert_ok();
}
