<p align="center"><img src="docs/logo.svg" alt="ParcelHub Quality logo" width="96" /></p>

# ParcelHub Quality

ParcelHub is a small parcel shipping service in Rust (quotes and shipment tracking) plus an admin UI in TypeScript that shows the quality data of both projects: line and branch coverage, cyclomatic complexity per function, and test reports split by test type (unit, property based, integration, end to end).

## How it works

1. The scripts in `scripts/` run each test type on its own and write one report file per type into `reports/`.
2. The backend runs on cargo-nextest, which writes JUnit XML. The admin UI runs on Vitest and Playwright, which also write JUnit XML.
3. `coverage-test.sh` runs cargo-llvm-cov with `--branch` on nightly and Vitest with coverage-v8, and fails under 80% lines or 70% branches.
4. `complexity-test.sh` runs arborist on the Rust code and oxlint on the TypeScript code, and fails when a function is over cyclomatic 15.
5. The Rust backend reads `reports/`, parses every format (llvm-cov JSON, Vitest summary, arborist JSON, oxlint JSON, JUnit XML) and serves one typed JSON API.
6. The admin UI calls that API through the Vite proxy and renders the overview, coverage, complexity and test report pages.
7. A report that was never generated shows as "not run". A run with 0 tests shows as failed, never as green.

## Architecture

<p align="center"><img src="docs/architecture.svg" alt="Architecture diagram" /></p>

## Features

* Overview per project: coverage gates, complexity stats and one row per test type, so the build state reads in one screen.
* Coverage page: line and branch totals with the gate marker, and every file sorted worst first, so gaps show on top.
* Complexity page: every function with its cyclomatic number, target 10 and gate 15 levels, so refactoring starts at the worst one.
* Test reports page: per project and per type, filter by result and search by name, so a red test is one click away.
* Gates on every build: line 80%, branch 70%, cyclomatic 15. The scripts fail under the gate like a failing test.
* Shipping API: parcel quotes with volume pricing and express surcharge, and a shipment state machine, so the coverage and complexity numbers measure real logic.
* Correlation id on every request (`X-Correlation-Id`), sent by the UI and echoed by the backend, so logs join across both sides.

## Stack

* Rust 1.100, edition 2024: the backend language, fast and typed.
* Tokio and axum 0.8: async HTTP server.
* serde and serde_json: one JSON setup for the API and the report parsers.
* tracing and tracing-subscriber: JSON logs with a request span.
* cargo-nextest: test runner with JUnit output and filters per test type.
* proptest: property based tests in Rust.
* cargo-llvm-cov on nightly: line and branch coverage.
* arborist-cli: cyclomatic complexity for Rust.
* TypeScript 7, Bun 1.4, Vite 8, React 19.3: the admin UI.
* TanStack Router, Query and Table (v8): routing, server state and sortable tables.
* Vitest 4 with coverage-v8, Testing Library, fast-check: unit, property based and integration tests with branch coverage.
* oxlint: cyclomatic complexity for TypeScript.
* Playwright: end to end tests in a headless browser.

## API

| Method | Path | What it returns |
|---|---|---|
| GET | `/api/health` | `{"status":"up"}` |
| POST | `/api/quotes` | a price for `{parcel, zone, speed}`, 422 when the parcel is invalid |
| GET | `/api/shipments` | every shipment |
| POST | `/api/shipments` | creates a shipment, 201 |
| POST | `/api/shipments/{id}/events` | applies `{"event": "pick_up" \| "depart" \| "deliver" \| "cancel"}`, 409 when the move is not allowed |
| GET | `/api/reports/summary` | per project: coverage totals, complexity stats, totals per test type (null when not run) |
| GET | `/api/reports/{project}/coverage` | totals and every file, worst first |
| GET | `/api/reports/{project}/complexity` | stats and every function, most complex first |
| GET | `/api/reports/{project}/tests/{kind}` | totals and every test case, failed first |

`project` is `backend` or `frontend`. `kind` is `unit`, `property`, `integration`, and `e2e` for the frontend only. Any other value is a 404, so a URL can never read a file outside `reports/`.

Quote request:

```json
{ "parcel": { "weightGrams": 1000, "lengthCm": 10, "widthCm": 10, "heightCm": 10 }, "zone": "national", "speed": "express" }
```

Quote response, money in integer cents:

```json
{ "billableGrams": 1000, "base": 900, "weightCharge": 200, "expressSurcharge": 550, "total": 1650 }
```

## Design decisions

* Report files are the contract between the scripts and the app. Each tool writes its own native format and the backend owns the parsers, so every parser has unit and property tests.
* Test types are split by name and file pattern: Rust property tests live in `mod props` and run with `-E 'test(/::props::/)'`, integration tests live in `backend/tests/`. In the UI, `*.prop.test.ts` and `*.it.test.ts` are separate Vitest projects.
* Branch coverage needs nightly Rust. Only `coverage-test.sh` uses nightly, the build and the app stay on stable in release mode.
* oxlint runs with `max: 0` to list every function and its number, and with `max: 15` as the gate. arborist JSON is read for `cyclomatic`, never its `--threshold` flag, which gates cognitive complexity.
* The JUnit parser is hand written (about 80 lines) instead of an XML library. It handles quoted `>` in names and XML escapes, and a property test round trips random names.
* Absolute paths in reports are cut to `src/...` or `tests/...` before they reach the UI.
* Ports for the services (report source, shipment store, id generator) are traits, so tests use in memory fakes.

## How to run

```bash
./scripts/setup.sh
./scripts/build-all.sh
./scripts/test-all.sh
./scripts/start-all.sh
./scripts/ui.sh
./scripts/stop-all.sh
```

`test-all.sh` writes the reports the UI shows. Run it before `start-all.sh` the first time.

Tests in the last run:

| Project | Type | Tests |
|---|---|---|
| backend | unit | 56 |
| backend | property based | 8 |
| backend | integration | 12 |
| frontend | unit | 35 |
| frontend | property based | 5 |
| frontend | integration | 5 |
| frontend | e2e | 4 |

Coverage in the last run: backend 97.1% lines and 90.0% branches, frontend 94.5% lines and 93.6% branches. Highest cyclomatic complexity: 6 in the backend, 7 in the frontend.

## Printscreens

### Overview

![Overview](printscreens/overview.png)

Both projects side by side. Each card shows lines and branches against the 80% and 70% gates, the complexity stats against target 10 and gate 15, and one row per test type with its result. Each type name links to its test report.

### Coverage

![Coverage](printscreens/coverage.png)

Backend coverage. The totals are on top with the gate marked on the bar. The table lists every file with the least covered first. Files with no branches show `n/a` instead of 0%.

### Complexity

![Complexity](printscreens/complexity.png)

Admin UI complexity from oxlint. Every function is listed with its cyclomatic number, most complex first, with a level of ok, over target or over gate.

### Test reports

![Backend unit tests](printscreens/tests.png)

Backend unit tests from the nextest JUnit report. The buttons filter by result and the search box filters by test or suite name.

![Admin UI e2e tests](printscreens/tests-e2e.png)

Admin UI end to end tests from the Playwright JUnit report.

## Scripts

All scripts live in `scripts/` and run from any directory of the repository.

| Script | What it does |
|---|---|
| `./scripts/setup.sh` | Installs nightly llvm-tools, cargo-nextest, cargo-llvm-cov, arborist, Bun packages and Playwright Chromium |
| `./scripts/build-all.sh` | Builds every part of the app |
| `./scripts/build-backend.sh` | Builds the backend in release mode |
| `./scripts/build-frontend.sh` | Type checks and builds the admin UI |
| `./scripts/start-all.sh` | Starts every service and prints the full link of each one |
| `./scripts/status.sh` | Shows every service port as UP or DOWN |
| `./scripts/test-all.sh` | Runs every test type, coverage and complexity, and prints the tests per type |
| `./scripts/unit-test.sh` | Runs the unit tests of both projects |
| `./scripts/property-test.sh` | Runs the property based tests of both projects |
| `./scripts/integration-test.sh` | Runs the integration tests of both projects |
| `./scripts/e2e-test.sh` | Runs the Playwright tests, starting the app when it is not running |
| `./scripts/coverage-test.sh` | Runs line and branch coverage and fails under 80% lines or 70% branches |
| `./scripts/complexity-test.sh` | Prints the top 10 functions by cyclomatic complexity and fails above 15 |
| `./scripts/ui.sh` | Opens the UI in the browser |
| `./scripts/stop-all.sh` | Stops every service |

Ports are declared in `scripts/ports.env`: backend `http://localhost:8090/api`, admin UI `http://localhost:3090`.
