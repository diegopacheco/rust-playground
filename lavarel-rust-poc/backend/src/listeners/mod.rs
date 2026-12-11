use laravel::event::{Event, listener};

use crate::events::TaskCompleted;

#[listener]
pub async fn log_completed_task(event: Event<TaskCompleted>) {
    tracing::info!(task_id = event.task_id, title = %event.title, "task completed");
}
