# Tasks on Laravel Rust

A full-stack proof of concept: a task board with a **Laravel Rust** backend (Rust 2024 edition, `laravel-rust` 0.3) and a **React 19 + TanStack** frontend built with Bun, Vite 8 and TypeScript 7.

You can add tasks, add notes behind a toggle, mark tasks done with an optimistic checkbox, filter by All / To do / Finished, edit, and delete. Every change goes through a JSON API served by Laravel Rust and stored in SQLite.

## How it works

1. The browser loads the built React app from `frontend/dist` (served by `vite preview` on port 5180).
2. TanStack Router maps `/` (board, `?show=all|open|done`) and `/tasks/$taskId` (edit page).
3. TanStack Query calls the backend through one HTTP client (`frontend/src/http.ts`) that adds `X-Correlation-Id` to every call.
4. The Laravel Rust binary (`backend/target/release/lavarel-rust-poc serve`) runs Axum on Tokio on port 8000 and answers `/api/*` with CORS enabled.
5. `resource!(tasks)` in `backend/src/routes/api.rs` maps REST verbs to the functions in `backend/src/http/handlers/tasks.rs`.
6. Handlers get typed input (`Valid<NewTask>`, `Query<TaskFilters>`, route model binding `task: Task`); bad input never reaches the handler and comes back as `422` JSON.
7. The `Task` model (`backend/src/models/task.rs`) reads and writes SQLite with compile-time checked columns.
8. When a task flips from open to done, the handler dispatches `TaskCompleted` and the `#[listener]` logs it.

## Architecture

![Architecture](docs/architecture.png)

Source of the diagram: [docs/architecture.svg](docs/architecture.svg).

## Features

* Task list newest first: fresh work shows on top.
* Filter All / To do / Finished: the filter is a URL search param, so the view survives a reload and can be shared.
* Add a task with optional notes: notes stay hidden behind "+ Add notes" so the common case is one field.
* Optimistic done toggle: the checkbox flips at once, rolls back and shows an error if the backend fails.
* Edit and delete a task: partial updates only touch the fields sent.
* Validation on both sides: the UI blocks empty or too long titles, the backend enforces the same rules and returns field errors.
* Missing task shows a clear 404 panel instead of a blank page.
* Skeleton rows while loading: the layout never jumps to a blank spinner.
* `TaskCompleted` event: side effects of finishing a task live in a listener, not in the handler.

## Laravel Rust features used and how they work

[Laravel Rust](https://laravel.com/rust) is Laravel rebuilt in Rust on top of Axum and Tokio. It keeps Laravel names and conventions (routes, handlers, models, migrations, validation, events, seeders, factories, an artisan-like CLI) but everything is typed and checked by the Rust compiler. This POC uses the crate directly with `default-features = false` and the `database-sqlite` feature, so there is no Inertia and no PostgreSQL server needed.

| Feature | Where | How it works |
|---|---|---|
| Application builder | `backend/src/app.rs` | `Application::configure()` registers migrations and routing (`.api(...)` mounts routes under `/api`, `.health("/up")` adds a health page). `main.rs` calls `app::configure().run()`, which also gives the binary its CLI. |
| Built-in CLI | `backend/target/release/lavarel-rust-poc` | The same binary runs `serve`, `migrate`, `db:seed`, `route:list`, `make:migration`, `queue:work` and more. The `laravel` CLI is only a wrapper around this. |
| Resource routes | `backend/src/routes/api.rs` | `resource!(tasks).except([Action::Create, Action::Edit])` looks at the public functions in the `tasks` module and registers `GET /tasks`, `POST /tasks`, `GET/PATCH/PUT/DELETE /tasks/{task}`. |
| Route model binding | `backend/src/http/handlers/tasks.rs` | A handler argument `task: Task` loads the row for `{task}`. If it does not exist the framework answers `404` and the handler never runs. |
| Typed validation | `NewTask`, `EditTask` | `#[laravel::input(fills = Task)]` plus `#[validate(required, max_length(120))]` on fields. `Valid<T>` runs the rules before the handler and returns `422` with `{"message", "errors": {"title": [...]}}`. `#[validate(anyone)]` declares who may submit; leaving it out does not compile. |
| Mass assignment protection | `fills = Task` | `create!(Task { ..input })` only fills fields declared on the input struct, so a client sending `"done": true` on create is ignored. A test proves it. |
| Partial updates | `Sometimes<T>` | A field left out of a PATCH is `Missing` and keeps its column value; `Sometimes<Option<String>>` lets `"notes": null` clear the column. |
| Query strings | `Query<TaskFilters>` | `#[laravel::query]` struct with `done: Option<bool>`; bad values fall back to `None` instead of failing the page. |
| Models with typed columns | `backend/src/models/task.rs` | `#[model]` maps the struct to the `tasks` table and generates `Task::id`, `Task::done` column handles. `Task::done.eq(done)` with the wrong type fails at compile time. `#[default]` marks DB defaults. |
| Factories | `TaskFactory` | `#[factory(Task)]` with a `definition` using `Faker` and a `done()` state, used by tests and the seeder. |
| Migrations compiled into the binary | `backend/database/migrations` | `laravel::db::migrations!` compiles every migration file into the binary; `build.rs` rebuilds when one is added. Migrations are forward-only and run in a transaction. |
| Seeders | `backend/database/seeders/mod.rs` | `#[seeder(default, without_events)]` creates 3 starter tasks with `db:seed`. |
| Config sections | `backend/src/config/` | `#[config::section]` functions build typed config: the SQLite connection and CORS (`api/*`, any origin) so the separate UI on another port can call the API. |
| Responses | handlers | `Json(..)`, `Created(task)` for `201`, `NoContent` for `204`. Models implement `Serialize`. |
| Events and listeners | `backend/src/events`, `backend/src/listeners` | `#[derive(Event)] TaskCompleted`, `.dispatch().await` in the handler. `#[listener]` functions are found at boot, no manual registration. The log line carries the request id, method and route. |
| Request logging and tracing | built in | Every request is logged with method, status, path and time; listener logs run inside the request span. |
| Testing | `backend/tests/tasks.rs`, `backend/src/testing.rs` | `#[laravel::test]` gives each test an isolated `Application` and an isolated in-memory SQLite database (`refresh_database()`), no server boot. Requests go through the real router, validation and model binding. `event::fake()` records events, `assert_database_has/missing/count` check rows. |

### Laravel Rust code, short tour

```rust
pub fn routes(route: &mut Router) {
    resource!(tasks).except([Action::Create, Action::Edit]);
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

pub async fn update(mut task: Task, Valid(input): Valid<EditTask>) -> laravel::Result<Json<Task>> {
    let was_done = task.done;

    update!(task { ..input }).await?;

    if task.is_completed_now(was_done) {
        TaskCompleted { task_id: task.id, title: task.title.clone() }.dispatch().await?;
    }

    Ok(Json(task))
}
```

```rust
#[laravel::test]
async fn completing_a_task_keeps_its_title_and_fires_task_completed(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let events = event::fake();

    app.patch(format!("/api/tasks/{}", task.id))
        .json(json!({ "done": true }))
        .await
        .assert_ok()
        .assert_json_path("title", task.title.clone());

    events.assert_dispatched_where::<TaskCompleted>(|event| event.task_id == task.id);
    Ok(())
}
```

## Stack

* Rust 1.100, edition 2024: required by the request, and Laravel Rust needs Rust 1.99 or later.
* Laravel Rust 0.3 (`laravel-rust` crate, SQLite feature only): the framework under test, smallest feature set that runs.
* SQLite: a real SQL database with no server to install.
* Bun 1.4: installs packages and runs the frontend tests.
* Vite 8: dev server, production build and `preview` server for the UI.
* TypeScript 7 (strict): typed API parsing and routes.
* React 19.3: UI components.
* TanStack Router 1.x: file based routes with typed params and search params.
* TanStack Query 5.x: server state, cache, optimistic updates.
* TanStack Form 1.x: form state and validation.
* TanStack Table 9.x: the task table.

## API

Base URL: `http://localhost:8000/api`. Every request and response is JSON. Send `Accept: application/json`.

| Method | Path | Body | Success | Errors |
|---|---|---|---|---|
| GET | `/tasks` | none, optional `?done=true` or `?done=false` | `200` list, newest first | |
| POST | `/tasks` | `{"title": "...", "notes": "..." or null}` | `201` task | `422` field errors |
| GET | `/tasks/{id}` | none | `200` task | `404` |
| PATCH / PUT | `/tasks/{id}` | any of `title`, `notes`, `done` | `200` task | `404`, `422` |
| DELETE | `/tasks/{id}` | none | `204` | `404` |
| GET | `/version` | none | `200` `{"laravel": "0.3.0"}` | |
| GET | `/up` (no `/api` prefix) | none | `200` health page | |

Task:

```json
{ "id": 1, "title": "Write a migration for tasks", "notes": null, "done": false,
  "created_at": "2026-12-11T16:42:09.469927Z", "updated_at": "2026-12-11T16:42:09.469927Z" }
```

Validation error (`422`):

```json
{ "message": "The title field is required.", "errors": { "title": ["The title field is required."] } }
```

## Design decisions

* Separate SPA instead of Inertia: the request asked for a UI on the TS stack (TanStack Router and Query), so the backend is a pure JSON API and Inertia is turned off with `default-features = false`.
* No repository trait: Laravel Rust models already sit behind the framework's own test database isolation, and the framework guide asks for direct model queries. Tests use a real SQLite database instead of a fake.
* The completion rule (`open` to `done` only) lives in one function in `backend/src/models/task.rs` and has a unit test, so re-saving a finished task never fires `TaskCompleted` twice.
* Validation limits are written twice (Rust input struct and `frontend/src/features/tasks/types.ts`) so the UI can answer without a round trip; the backend stays the source of truth and its `422` errors are shown under the field.
* The frontend parses every response with type guards (`parseTask`) instead of trusting `as` casts.
* One HTTP client, one logger and one config module in the frontend; the logger and the client share the correlation id.

## Tests

| Kind | Where | Count |
|---|---|---|
| Backend unit | `backend/src/models/task.rs` | 1 |
| Backend HTTP feature (integration) | `backend/tests/tasks.rs` | 12 |
| Frontend unit | `frontend/src/features/tasks/*.test.ts` | 14 |

Run them all with `./scripts/test-all.sh`. It prints how many tests ran per suite and fails when a suite runs 0 tests.

## Run it

Needs Rust 1.99+ (with cargo), Bun 1.4 and sqlite3.

```bash
./scripts/setup.sh
./scripts/build-all.sh
./scripts/start-all.sh
./scripts/ui.sh
./scripts/stop-all.sh
```

## Printscreens

All tasks. Seeded tasks, newest first, the finished one is struck through.

![All tasks](printscreens/01-all-tasks.png)

Client validation. Clicking "Add task" with an empty title shows the error without calling the backend.

![Validation](printscreens/02-validation.png)

New task with notes. "+ Add notes" opens the optional notes field.

![New task with notes](printscreens/03-new-task-with-notes.png)

Finished filter. After ticking "Write a migration for tasks", the Finished tab lists both done tasks. The backend logged `task completed` for it.

![Finished filter](printscreens/04-finished-filter.png)

To do filter. Only open tasks, served by `GET /api/tasks?done=false`.

![To do filter](printscreens/05-todo-filter.png)

Edit task. Title changed and saved with a PATCH, the notes stayed as they were.

![Edit task](printscreens/06-edit-task.png)

Missing task. `/tasks/999999` gets a `404` from route model binding and the page shows it.

![Missing task](printscreens/07-missing-task.png)

## Scripts

All scripts live in `scripts/` and run from any directory of the repository.

| Script | What it does |
|---|---|
| `./scripts/setup.sh` | Installs dependencies, builds the backend, runs migrations, seeds a new database |
| `./scripts/build-all.sh` | Builds every part of the app |
| `./scripts/build-backend.sh` | Builds the backend in release mode |
| `./scripts/build-frontend.sh` | Builds the frontend against the backend URL |
| `./scripts/start-all.sh` | Runs migrations, starts every service and prints the full link of each one |
| `./scripts/status.sh` | Shows every service port as UP or DOWN |
| `./scripts/test-all.sh` | Runs every test suite |
| `./scripts/unit-test.sh` | Runs the backend and frontend unit tests |
| `./scripts/integration-test.sh` | Runs the backend HTTP feature tests |
| `./scripts/ui.sh` | Opens the UI in the browser |
| `./scripts/stop-all.sh` | Stops every service |
| `./scripts/sql-console.sh` | Opens a sqlite3 console on the database |

Ports are declared in `scripts/ports.env` (backend 8000, frontend 5180).

```bash
./scripts/setup.sh
./scripts/build-all.sh
./scripts/start-all.sh
./scripts/status.sh
./scripts/ui.sh
./scripts/stop-all.sh
```
