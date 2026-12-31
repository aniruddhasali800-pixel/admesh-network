# Redis queue conventions

Use `queue:v1:{queue_name}` only as an acceleration/coordination layer. A worker claims durable PostgreSQL outbox rows with locking, publishes/dispatches idempotently, and marks completion. Retry with bounded exponential backoff and dead-letter visibility in PostgreSQL. Redis loss must not lose business operations.
