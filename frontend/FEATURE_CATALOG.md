# Feature catalog

This frontend is a dashboard for an independent digital advertising network. Advertisers fund and manage campaigns. Publishers provide website and game inventory. The platform reviews accounts and ads, tracks validated delivery, and reconciles billing and publisher revenue. Website, Unity, and Unreal inventory are the initial product focus. Movie, TV, and streaming placements are later expansion areas.

## Advertiser workspace

- Business profile and organization/team management.
- Advertiser onboarding, account review status, and access roles.
- Campaign groups and campaign creation/editing.
- Campaign lifecycle: draft, submit, approve, schedule, activate, pause, resume, complete, reject, or suspend.
- Campaign total budget, daily cap, schedule, currency, and reservation status.
- Creative library: upload registration, image/banner variants, dimensions, previews, revisions, landing pages, and review status.
- Targeting by category/context, keywords, language, geography, compatible device, website, game, and placement.
- Exclusions for publishers, placements, categories, and brand-safety restrictions.
- Campaign delivery status, spend, impressions, clicks, conversions, and performance reports.
- Advertiser wallet, available funds, reserved campaign funds, deposits, transactions, refunds, and low-balance notices.
- Billing periods, invoices, credit notes, tax details, and downloadable reports.

## Publisher workspace

- Publisher business profile, onboarding, review status, team membership, and permissions.
- Website registration and domain association.
- Domain ownership verification instructions and state for DNS TXT or an HTTP file.
- Website scan requests, progress, history, discovered sitemaps, page metadata, languages, categories, and scan errors.
- Approved site placement setup, format, size, placement status, and integration snippets.
- Game registration for Unity and Unreal, environment/status, and placement configuration.
- Delivery diagnostics: requests, fill, impressions, clicks, invalid traffic flags, and placement health.
- Earnings views separating pending, approved, held, and withdrawable amounts.
- Payout requests, status history, failures, compliance holds, and transaction records.
- Publisher reports by website, game, placement, campaign, period, and revenue.

## Delivery and measurement

- Shared ad-request contract for websites, Unity, and Unreal.
- Lightweight JSON responses with a creative, landing page, delivery ID, and no-fill state.
- Impression, click, and conversion events with server-validated delivery IDs and duplicate detection.
- Campaign and placement attribution, fill rate, and privacy-minimized analytics.
- Event quality indicators and invalid-traffic review queues.

The frontend must never set final billable amounts or directly claim that a payment succeeded. Server-validated events and the PostgreSQL ledger determine financial outcomes.

## Platform operations

- Advertiser and publisher review queues.
- Website, domain, game, placement, creative, and landing-page moderation.
- Account approval, suspension, appeal, and dispute handling.
- Human review of high-risk fraud or content decisions.
- Audit history, security notices, webhook status, and operational health.
- Configurable prohibited content and brand-safety categories.
- Data export, deletion requests, consent records, and retention actions.
- Platform reports for network growth, delivery, billing, earnings, and payout operations.

## Shared workspace capabilities

- Clerk sign-up, sign-in, session UI, and organization switching.
- Local application roles and permission-aware navigation.
- Notifications and email preference controls.
- Search, filtering, pagination, empty states, loading states, and actionable errors.
- Accessible forms, responsive layouts, and clear status timelines.
- API correlation IDs and safe support diagnostics.

## Suggested release order

1. Identity-aware shell, organization onboarding, user profile, and permission-aware navigation.
2. Publisher website registration, domain verification, scan status, and placements.
3. Advertiser campaigns, creative submission, targeting, and campaign review.
4. Website ad request, no-fill handling, and validated impression/click capture.
5. Unity/Unreal game inventory and shared delivery integration.
6. Wallet, billing, ledger-backed earnings, invoices, and controlled payout workflows.
7. Analytics, fraud indicators, disputes, moderation, and compliance operations.

## Current state

Navigation, visual shell, sign-in/sign-up components, feature catalog, and page foundations are present. The backend currently implements health/readiness and exposes explicit `501` placeholders for business routes. The pages do not invent account or financial data. Each feature becomes live only after its API contract, authorization, and backend behavior are implemented and verified.
