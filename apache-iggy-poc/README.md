<img src="docs/iggy-logo.svg" alt="Apache Iggy" width="360">

# Apache Iggy POC

A small Rust command line app that sends shop orders through [Apache Iggy](https://iggy.apache.org/), a persistent message streaming server written in Rust, and reads them back with a group of workers.

It shows four things: ordering per key, sharing work in a consumer group, committing offsets by hand, and resuming after a restart.

## How it works

1. `podman-compose.yml` starts one Iggy server.
2. `produce` creates the stream `shop` and the topic `orders` with 3 partitions, when they are missing.
3. Each order is sent as JSON with the customer as the key. Iggy hashes the key, so one customer always lands in one partition.
4. `consume` joins the group `billing`. Iggy splits the 3 partitions between the workers in the group.
5. The worker reads an order, adds it to its totals, then commits the offset.
6. When no order arrives for 5 seconds the worker prints its totals and leaves the group.

## Architecture

![Architecture](docs/architecture.png)

Source of the diagram: [docs/architecture.svg](docs/architecture.svg). It shows the partitions the four built in customers hash to, and one possible split between two workers.

## Features

* Order per customer: the customer is the message key, so orders of one customer are read in the order they were sent.
* Shared work: start more workers and Iggy splits the partitions between them. With 3 partitions, a fourth worker stays idle.
* At least once delivery: the offset is committed after the order is processed, so a worker that crashes gets the order again instead of losing it.
* Broken orders do not block: a payload that is not a valid order is logged, counted as rejected and committed.
* Data survives a restart: messages and offsets live in a Podman volume, so `stop-all.sh` followed by `start-all.sh` continues where it stopped.

## Stack

* Rust 1.100.1, edition 2024: the language of the app and of Iggy itself.
* `iggy` 0.12.0: the official Rust SDK, the version the Iggy docs pair with server 0.10.0.
* Apache Iggy server 0.10.0: the latest stable image.
* Tokio: the async runtime the SDK needs.
* `futures-util`: the SDK consumer is an async `Stream`, and this crate gives `next()`.
* `serde` and `serde_json`: orders travel as JSON.
* `tracing` and `tracing-subscriber`: structured logs.
* Podman and podman-compose: run the server.

## Contracts

Commands:

| Command | What it does |
|---|---|
| `produce [count]` | Sends `count` orders, 12 by default. Zero, negative numbers and text are refused |
| `consume [worker]` | Joins the group and reads orders. `worker` is only a name for the logs |
| `help` | Prints the usage |

The server address comes from `IGGY_URL`. `scripts/cli.sh` sets it from `scripts/ports.env`.

Message in the topic `orders`:

```json
{"id": 1, "customer": "ana", "cents": 100}
```

| Iggy resource | Name |
|---|---|
| Stream | `shop` |
| Topic | `orders`, 3 partitions, messages never expire |
| Message key | `customer` |
| Consumer group | `billing` |

## Design decisions

| File | Responsibility |
|---|---|
| `src/order.rs` | `Order` and `Ledger`, the totals per customer. Knows nothing about Iggy |
| `src/service.rs` | The produce and consume loops, written against the traits `OrderPublisher` and `OrderSource` |
| `src/broker.rs` | The only file that sends to or reads from Iggy. Implements both traits |
| `src/config.rs` | Reads the environment and the command line |
| `src/telemetry.rs` | Sets up logging once |

* Traits at the boundary: unit tests run the consume loop with a fake source and need no server.
* Commit by hand: SDK 0.12 gives every message a checkpoint. The app commits it only after the order is counted.
* One request per order: simple to follow and prints the partition and offset of each order. Real load should send batches.

Commit after the work is done:

```rust
match serde_json::from_slice::<Order>(&payload) {
    Ok(order) => ledger.accept(order),
    Err(_) => ledger.reject(),
}
source.commit().await?;
```

## How to run

```bash
./scripts/setup.sh
./scripts/build-all.sh
./scripts/start-all.sh
./scripts/cli.sh produce 12
```

Then start two workers, each in its own terminal, within 5 seconds of each other:

```bash
./scripts/cli.sh consume worker-1
./scripts/cli.sh consume worker-2
```

Result of one run, with timestamps removed:

```
shop{role="producer"}: order sent order.id=1 order.customer="ana" order.cents=100 partition=2 offset=0
shop{role="producer"}: order sent order.id=2 order.customer="bob" order.cents=200 partition=2 offset=1
shop{role="producer"}: order sent order.id=3 order.customer="carl" order.cents=300 partition=1 offset=0
...
shop{role="worker-1"}: consumer finished ledger.orders=3 ledger.rejected=0 totals={"carl": 2100}
shop{role="worker-2"}: consumer finished ledger.orders=9 ledger.rejected=0 totals={"ana": 1500, "bob": 1800, "dora": 2400}
```

The username and the password are both `iggy`, for local use only. Set `IGGY_USERNAME` and `IGGY_PASSWORD` before the first start to change them.

`stop-all.sh` keeps the data. To delete it too, run `podman volume rm apache-iggy-poc_iggy-data` after stopping.

### Notes for Podman

* Iggy uses `io_uring`. The compose file sets `seccomp=unconfined` and `label=disable`, because the Podman machine on macOS runs Fedora and the server failed to start without them.
* The web UI is off by default in the server. `IGGY_HTTP_WEB_UI` turns it on.

## Tests

```bash
./scripts/test-all.sh
```

| Kind | Tests | What they prove |
|---|---|---|
| Unit | 5 | Totals per customer, broken orders, a failed commit stops the worker, bad arguments are refused |
| Integration | 3 | On a real Iggy: order per customer, two workers split the orders with no duplicates, only committed orders are skipped after a restart |

The integration tests start Iggy when it is down and stop it again at the end. Each test uses its own stream and deletes it.

## Printscreens

The UI is the web UI that ships inside the Iggy server. The overview tab is left out because it shows details of the host machine.

### Stream

The stream `shop` with its topic `orders`: 12 messages in 3 partitions.

![Stream](printscreens/01-stream.png)

### Topic

The 3 partitions. Partition 0 is empty because none of the four customers hash to it. Partition 1 has the 3 orders of carl, partition 2 has the other 9.

![Topic](printscreens/02-topic.png)

### Messages

The messages of partition 2, newest first. The UI shows the JSON payload as base64.

![Messages](printscreens/03-messages.png)

### Changes

The log of metadata changes in the server: users, sessions, streams, topics and consumer groups.

![Changes](printscreens/04-changes.png)

### Settings

How often the UI refreshes the server state.

![Settings](printscreens/05-settings.png)

## Scripts

All scripts live in `scripts/` and run from any directory of the repository.

| Script | What it does |
|---|---|
| `./scripts/setup.sh` | Checks the tools, pulls the Iggy image and fetches the crates |
| `./scripts/build-all.sh` | Builds the app in release mode |
| `./scripts/start-all.sh` | Starts Iggy, waits until it answers and prints the links |
| `./scripts/status.sh` | Shows every port as UP or DOWN |
| `./scripts/cli.sh` | Runs the app, building it when needed |
| `./scripts/test-all.sh` | Runs every test |
| `./scripts/unit-test.sh` | Runs the unit tests |
| `./scripts/integration-test.sh` | Runs the integration tests against a real Iggy |
| `./scripts/ui.sh` | Opens the Iggy web UI in the browser |
| `./scripts/stop-all.sh` | Stops Iggy and keeps its data |

Ports are declared in `scripts/ports.env`: 8090 for TCP and 3000 for HTTP and the web UI.
