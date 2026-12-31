# Clerk authentication foundation

Clerk owns login and identity. Local records store Clerk subject and organization identifiers, never passwords. The intended request path is bearer token → cached Clerk JWKS lookup by `kid` → fixed allowed signing algorithm → signature, `iss`, `exp` and relevant `nbf` validation → local active-user lookup → current membership and local role/permission check → organization-scoped operation.

Do not treat frontend-selected roles as authorization. Check organization membership in current local state on each protected operation. Clerk token organization claims can reflect a user-selected organization and are not a replacement for current membership authorization. Key rotation requires refreshing JWKS on a missing key ID with bounded cache lifetime and an allow-listed HTTPS JWKS URL.

Clerk webhook processing must verify Svix headers and raw request bytes, persist a unique provider event ID before applying an idempotent sync, and return a retryable failure if persistence/processing fails. The current scaffold has no verifier, webhook signature code, user sync, or auth middleware; routes are explicit 501 placeholders.

Configuration variables are `CLERK_ISSUER`, `CLERK_JWKS_URL`, and `CLERK_WEBHOOK_SECRET`; no secret is placed in JSON. See `references.md` for Clerk's manual JWT and webhook guidance.
