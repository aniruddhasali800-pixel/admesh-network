# Advertising and delivery flow

1. Publisher creates a site or game and placement. The publisher must pass review and domain verification before inventory is eligible.
2. Advertiser creates campaign and creatives, then submits them for moderation.
3. A delivery request validates placement and publisher state, loads eligible campaigns from PostgreSQL-backed indexes, applies targeting and budget gates, and runs the configured auction model.
4. Delivery responds with a creative and delivery ID or an explicit no-fill result. Impression/click capture uses event IDs and delivery eligibility checks.
5. Raw events are not billable by themselves. Validated accounting aggregates become billing and publisher earnings entries through transactional services and the financial ledger.

No matching, auction, event validation, billing, or delivery behavior is implemented yet. Pricing model and auction policy require explicit product decisions and tests.
