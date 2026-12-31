# Database responsibilities

## PostgreSQL

The migration sequence creates Clerk user and organization references, memberships, advertiser/publisher profiles, websites/domains/games/placements, campaigns/creatives/targeting, payment intents and provider transactions, wallet accounts/reservations, double-entry ledger tables, billing, earnings, payouts, invoices, webhook dedupe, notifications, audit, consent, idempotency, and outbox records. UUID primary keys and `timestamptz` audit timestamps are used. Financial values are integer minor units with ISO currency codes.

A ledger transaction is not safe to post until service logic inserts it and all entries in one PostgreSQL transaction, checks currency equality and equal debit/credit sums, and marks it posted atomically. Posted entries must be immutable; corrections use reversal transactions. These posting protections are not implemented by the scaffold yet.

Tenant-scoped repository queries must include the authorized organization ID. Foreign keys alone do not enforce tenant isolation. Add row-level security or comprehensive service/repository tests before exposing business routes.

## MongoDB

Collections and validators are specified under `database/mongodb`. Documents contain no payment or ledger data.

## Redis

Key naming and expiry rules are in `database/redis/cache_keys.md`. Redis is non-authoritative and reconstructible.
