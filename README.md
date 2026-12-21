# Rust Redis Clone

A lightweight, Redis-inspired in-memory key-value database built from scratch using **Rust** and its standard library.

This project was developed as a hands-on Rust learning project to understand networking, multithreading, shared state, synchronization, file persistence, and graceful shutdown.

## Features

- **CRUD Operations** — Set, retrieve, delete, and check the existence of keys.
- **TCP Server** — Accepts client connections over TCP.
- **Separate CLI Client** — Interact with the server through a command-line interface.
- **Multithreading** — Handles multiple client connections using threads.
- **Concurrent Reads** — Uses `Arc<RwLock<Database>>` to allow multiple simultaneous readers.
- **Thread Management** — Tracks connection threads, cleans up completed threads, and limits active connections.
- **Persistent Storage** — Uses an Append-Only File (AOF) to preserve database changes.
- **Startup Recovery** — Reconstructs database state by replaying persisted commands.
- **Incomplete Record Recovery** — Discards an incomplete final AOF record.
- **Graceful Shutdown** — Handles Ctrl+C, stops accepting connections, and waits for connection threads to finish.

## Tech Stack

- **Language:** Rust
- **Networking:** `std::net` (TCP)
- **Concurrency:** `std::thread`
- **Synchronization:** `Arc`, `RwLock`, `AtomicBool`
- **Persistence:** File I/O with Append-Only File (AOF)
- **Signal Handling:** `ctrlc`

## Project Structure

```text
rust-redis/
├── Cargo.toml
├── Cargo.lock
├── data/
│   └── appendonly.aof
└── src/
    ├── bin/
    │   └── redis-cli.rs
    ├── command.rs
    ├── database.rs
    ├── executer.rs
    ├── main.rs
    ├── parser.rs
    ├── persistence.rs
    └── protocol.rs
```

## Getting Started

### Prerequisites

- Rust
- Cargo

### Installation

Clone the repository:

```bash
git clone https://github.com/hamza-jaffar/rust-redis.git
cd rust-redis
```

Build the project:

```bash
cargo build
```

### Running the Server

Start the Redis clone server:

```bash
cargo run
```

The server listens on:

```text
127.0.0.1:6379
```

### Running the CLI

Open another terminal and execute:

```bash
cargo run --bin redis-cli
```

You can open multiple CLI instances to connect to the same server.

## Supported Commands

| Command  | Description                | Example          |
| -------- | -------------------------- | ---------------- |
| `PING`   | Check server availability  | `PING`           |
| `SET`    | Store a key-value pair     | `SET name Hamza` |
| `GET`    | Retrieve a value           | `GET name`       |
| `DELETE` | Delete a key               | `DELETE name`    |
| `EXISTS` | Check whether a key exists | `EXISTS name`    |
| `HELP`   | Display CLI help           | `HELP`           |
| `EXIT`   | Exit the CLI               | `EXIT`           |

### Example Session

```text
127.0.0.1:6379> PING
PONG

127.0.0.1:6379> SET name Hamza
OK

127.0.0.1:6379> GET name
Hamza

127.0.0.1:6379> EXISTS name
1

127.0.0.1:6379> DELETE name
1

127.0.0.1:6379> GET name
(nil)

127.0.0.1:6379> EXIT
Goodbye.
```

## Persistence

The database uses an Append-Only File (AOF) to persist state-changing operations.

- `SET` and `DELETE` commands are appended to the AOF.
- File data is synchronized before a successful write response is returned.
- On startup, the server replays persisted commands to restore database state.
- Incomplete final records are discarded during recovery.

The persistence file is stored at:

```text
data/appendonly.aof
```

## Architecture

```text
                ┌─────────────────┐
                │    Redis CLI    │
                └────────┬────────┘
                         │ TCP
                         ▼
                ┌─────────────────┐
                │   TCP Server    │
                └────────┬────────┘
                         │
                         ▼
                ┌─────────────────┐
                │ Connection      │
                │ Threads         │
                └────────┬────────┘
                         │
                         ▼
                ┌─────────────────┐
                │  Arc<RwLock>    │
                │    Database     │
                └────────┬────────┘
                         │
                         ▼
                ┌─────────────────┐
                │   Persistence   │
                │      AOF        │
                └─────────────────┘
```

## Learning Outcomes

Through this project, I explored:

- Rust ownership and borrowing.
- Enums and pattern matching.
- Error handling with `Result` and `Option`.
- TCP networking and buffered I/O.
- Threads and shared ownership with `Arc`.
- Synchronization with `Mutex` and `RwLock`.
- Atomic variables and thread coordination.
- File handling and append-only persistence.
- Recovering application state after restart.
- Graceful shutdown and connection lifecycle management.

## Limitations

This is a learning project, not a production-ready Redis replacement.

- It does not implement the RESP protocol.
- It supports a limited set of commands.
- It does not implement Redis data structures or advanced features.
- Persistence is based on a simple append-only command log.
- It does not provide Redis compatibility with standard Redis clients.

## License

MIT License.
