use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::events::TaskCompleted;
use crate::models::Task;

#[laravel::query]
pub struct TaskFilters {
    pub done: Option<bool>,
}

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct NewTask {
    #[validate(required, max_length(120))]
    pub title: String,
    #[validate(max_length(1000))]
    pub notes: Option<String>,
}

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct EditTask {
    #[validate(required, max_length(120))]
    pub title: Sometimes<String>,
    #[validate(max_length(1000))]
    pub notes: Sometimes<Option<String>>,
    pub done: Sometimes<bool>,
}

pub async fn index(Query(filters): Query<TaskFilters>) -> laravel::Result<Json<Vec<Task>>> {
    let mut query = Task::query().order_by(Task::id.desc());

    if let Some(done) = filters.done {
        query = query.filter(Task::done.eq(done));
    }

    Ok(Json(query.get().await?))
}

pub async fn store(Valid(input): Valid<NewTask>) -> laravel::Result<Created<Task>> {
    let task = create!(Task { ..input }).await?;

    Ok(Created(task))
}

pub async fn show(task: Task) -> Json<Task> {
    Json(task)
}

pub async fn update(mut task: Task, Valid(input): Valid<EditTask>) -> laravel::Result<Json<Task>> {
    let was_done = task.done;

    update!(task { ..input }).await?;

    if task.is_completed_now(was_done) {
        TaskCompleted {
            task_id: task.id,
            title: task.title.clone(),
        }
        .dispatch()
        .await?;
    }

    Ok(Json(task))
}

pub async fn destroy(task: Task) -> laravel::Result<NoContent> {
    task.delete().await?;

    Ok(NoContent)
}
