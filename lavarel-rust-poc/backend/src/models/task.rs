use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub notes: Option<String>,
    #[default]
    pub done: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Task {
    pub fn is_completed_now(&self, was_done: bool) -> bool {
        completes(was_done, self.done)
    }
}

fn completes(was_done: bool, is_done: bool) -> bool {
    is_done && !was_done
}

#[cfg(test)]
mod tests {
    use super::completes;

    #[test]
    fn only_the_open_to_done_change_counts_as_completion() {
        assert!(completes(false, true));
        assert!(!completes(true, true));
        assert!(!completes(false, false));
        assert!(!completes(true, false));
    }
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            title: fake.sentence(),
            notes: None::<String>,
        })
    }

    pub fn done(self) -> Self {
        self.state(|task, _| task.done(true))
    }
}
