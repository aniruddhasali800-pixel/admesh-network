# Redis conventions

Prefix keys with `adnet:{environment}:`. Use explicit versioned key names. Never put payment or ledger authority in Redis.

- `cache:v1:{scope}:{id}`: short-lived cache; expire within minutes.
- `ratelimit:v1:{route}:{subject}:{window}`: fixed window, expire at window end.
- `pacing:v1:{campaign_id}:{period}`: short TTL counter; reconcile against PostgreSQL spend state.
- `verify:v1:{domain_id}:{nonce_id}`: short-lived challenge state; PostgreSQL remains audit record.
- `queue:v1:{queue_name}`: dispatch acceleration only; durable job source is PostgreSQL outbox.
