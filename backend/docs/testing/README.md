# Testing plan

Use unit tests for pure domain rules, integration tests with isolated PostgreSQL/MongoDB/Redis instances, and API contract tests against generated OpenAPI. Required gates include organization isolation, verified publisher gating, duplicate webhook idempotency, balanced ledger postings, SSRF redirects/DNS rebinding, and provider signature verification. No production credentials or live payment/payout calls belong in tests. Only foundational money/config tests exist at this scaffold stage.
