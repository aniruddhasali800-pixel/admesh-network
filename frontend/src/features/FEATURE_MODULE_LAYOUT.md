# Feature modules

Every product capability lives under its own directory. Keep the following responsibilities inside that feature:

- `api/`: endpoint adapters and API DTO mapping. Use `src/lib/api-client.ts` for HTTP and request IDs/errors.
- `components/`: feature-specific UI. General buttons, fields, tables, and status visuals go in `src/components`.
- `hooks/`: TanStack Query keys and mutations; invalidate only the related feature queries.
- `pages/`: route-level views for that capability.
- `schemas/`: client-side form validation. Backend validation and authorization remain authoritative.
- `types/`: feature models and public DTO types. Never expose Rust database models as frontend contracts.
- `feature.ts`, `index.ts`, `README.md`: feature identity, public exports, and implementation boundary.

Features: authentication, organizations, advertisers, publishers, websites, domains, scanner, games, placements, campaigns, creatives, targeting, delivery, tracking, payments, wallets, billing, invoices, ledger, earnings, payouts, notifications, analytics, reports, moderation, fraud, audit, compliance, support, admin, onboarding, and settings.
