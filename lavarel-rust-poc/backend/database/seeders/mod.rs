use laravel::db::seeder;
use laravel::model::create;

use crate::models::Task;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(Task::factory() { title: "Read the Laravel Rust routing guide" }).await?;
    create!(Task::factory() { title: "Write a migration for tasks" }).await?;
    create!(Task::factory().done() { title: "Install the Rust toolchain" }).await?;

    Ok(())
}
