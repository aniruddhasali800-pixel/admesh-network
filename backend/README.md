# Advertising Network Backend

Rust/Axum backend scaffold for a first release covering websites, Unity games, and Unreal games. The React application is a separate project and is not included here.

## Current status

The API starts with `/api/v1/health`, `/api/v1/ready`, and generated OpenAPI JSON at `/api-docs/openapi.json`. Other API areas are reserved and return an explicit `501 not_implemented`. PostgreSQL, MongoDB, and Redis connection setup is configuration gated. Payment, payout, Clerk verification/webhooks, scanning, ad selection, and financial posting are not production features yet.

PostgreSQL is the intended source of truth for identity references, tenancy, campaign and financial state. MongoDB is reserved for scan documents. Redis is a cache/coordination layer. Financial amounts use integer minor units. The ledger migration establishes entries and transaction identity; application posting rules and database-enforced balanced posting still need implementation.

## Local setup

1. Install stable Rust and Docker Compose.
2. Copy `.env.example` to `.env` and set private values only in the local environment.
3. Start dependencies with `docker compose up -d postgres mongodb redis`.
4. Start the API with `cargo run --bin ad-network-api` from this directory.
5. Check `http://localhost:8080/api/v1/health` and load `http://localhost:8080/api-docs/openapi.json` in an API client.

The default config leaves all dependencies disabled. Set `infrastructure.*` in `config/app.json` to true to require the corresponding environment URL. Do not enable Clerk/payment/email providers until their adapters and credentials are deliberately configured.

## Useful commands

- `cargo fmt --check`
- `cargo check --all-targets`
- `cargo test`
- `cargo clippy --all-targets -- -D warnings`
- `cargo run --bin ad-network-worker`

`cargo test` currently covers only foundational domain behavior. See `docs/testing/README.md` for the staged plan.

## Configuration

Non-secret defaults live in `config/*.json`. Private provider credentials belong in environment variables or a managed secret store. No `.env` is tracked. `APP_CONFIG`, `APP_HOST`, and `APP_PORT` are supported by the current loader. Other variables are consumed only by enabled connection adapters.

## Architecture and security

See `docs/architecture/overview.md`, `docs/security/scanner.md`, `docs/authentication/clerk.md`, and `docs/database/schema.md`. This scaffold does not claim production readiness, verified Clerk auth, live payment processing, durable worker execution, or effective fraud detection.

