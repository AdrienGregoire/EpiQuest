# Build and run the project

This repository contains the Rust backend, its PostgreSQL database setup, and the project documentation. Follow this guide to build and run those components.

## Requirements

- Rust stable toolchain with Cargo
- Docker with Docker Compose

## Build and run the backend

### Start with Docker Compose

Create a local environment file:

```sh
cp .env.example .env
```

Build the API image and start it with PostgreSQL:

```sh
docker compose up --build
```

Compose waits for PostgreSQL to become healthy before starting the API. The API applies pending database migrations on startup and listens at `http://127.0.0.1:8080` by default.

### Build or run Rust directly

To compile the complete Rust workspace without starting it:

```sh
cargo build --workspace --locked
```

To run the API directly on your machine, start PostgreSQL in Docker first:

```sh
docker compose up -d postgres
cargo run -p api
```

## Test and check the backend

The API integration tests require PostgreSQL. Start it with `docker compose up -d postgres`, then run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

For a focused API integration test, run:

```sh
cargo test -p api --test maps
```
