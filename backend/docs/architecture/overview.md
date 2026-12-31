# Architecture overview

Axum provides the HTTP boundary. `api/routes` owns routing and DTOs; `modules` owns domain capabilities; `infrastructure` owns database/provider adapters. Shared state is explicitly passed through Axum. The API and worker are separate binaries.

## Request path

HTTP request → request ID/access tracing middleware (planned) → versioned route → auth and organization authorization (planned) → typed DTO validation (planned) → domain service (planned) → repository/adapter. The current runnable paths are health and readiness only.

## Data boundaries

- PostgreSQL: organization references, campaigns, wallet and ledger records, invoices, payout requests, audit, idempotency, webhook dedupe, and durable outbox.
- MongoDB: website pages, scan snapshots, classification records, and scanner history.
- Redis: ephemeral cache, pacing, rate limits, verification state, and queue acceleration. It never owns money state.
- S3-compatible object storage: creative assets and generated reports, behind an adapter.

## Runtime behavior

`config/app.json` is loaded at startup. Adapter connections are disabled by default and enabled in config. Readiness reports only dependencies configured for this process. The worker currently starts and waits for shutdown; outbox claiming, retry, and dispatch are future work.

See [schema](../database/schema.md), [auth flow](../authentication/clerk.md), [scanner security](../security/scanner.md), and [API](../api/README.md).
