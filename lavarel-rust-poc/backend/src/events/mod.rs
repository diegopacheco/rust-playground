use laravel::event::Event;

#[derive(Event)]
pub struct TaskCompleted {
    pub task_id: u64,
    pub title: String,
}
