# Build and run the project

This repository contains the Rust backend, its PostgreSQL database setup, and the project documentation. Follow this guide to build and run those components.

## Requirements

- Rust stable toolchain with Cargo
- Docker with Docker Compose
- Node.js 22.12 or later and npm, for the web client
- JDK 17 and the Android SDK (Android Studio), for the mobile client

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

### Run the campaign tests

The campaign tests also need PostgreSQL (`docker compose up -d postgres`). To run the campaign tests (create, list, access rules, update, delete):

```sh
cargo test -p api --test campaigns
```

To run the invite and membership tests (invites, joining a campaign, members):

```sh
cargo test -p api --test invites
```

To run both at once:

```sh
cargo test -p api --test campaigns --test invites
```

To run a single test, pass its name as a filter:

```sh
cargo test -p api --test campaigns test_delete_campaign
```

To run the web client's campaign page tests, from `web/`:

```sh
npx vitest run src/pages/campaigns.test.tsx
```

## Build and run the web client

The web client lives in `web/`. Start the API first (see above), then:

```sh
cd web
npm ci
npm run dev
```

The Vite dev server proxies every `/api/*` request to the API and strips the `/api` prefix. This keeps the browser on a single origin, which the `SameSite=Lax` session cookie requires because the API has no CORS layer. The proxy target is `http://localhost:8080` by default; set `API_URL` to change it:

```sh
API_URL=http://127.0.0.1:9000 npm run dev
```

Checks for the web client:

```sh
npm run lint        # ESLint
npm run typecheck   # TypeScript
npm run test        # Vitest unit tests
npm run build       # type check and production build
```

The CI workflow runs `npm run lint` and `npm run build`; run `npm run test` yourself before opening a pull request.

## Build and run the mobile client

The mobile client is a Kotlin Multiplatform project in `mobile/` with one module, `composeApp`. It targets Android and iOS (`iosArm64` and `iosSimulatorArm64`) and uses Compose Multiplatform for the UI and Ktor for HTTP.

With the API running on your machine, the app talks to `http://10.0.2.2:8080` on the Android emulator (the emulator's alias for the host machine) and to `http://localhost:8080` on the iOS simulator.

Open the `mobile/` folder in Android Studio and run the `composeApp` configuration, or build from the command line:

```sh
cd mobile
./gradlew :composeApp:assembleDebug
```

The shared code also compiles for iOS (`iosMain`), but the repository does not contain an Xcode host project yet, so the iOS app cannot be launched from here. To run the shared tests and checks, use:

```sh
./gradlew :composeApp:check
```
