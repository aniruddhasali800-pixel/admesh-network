# Technical references

- [Clerk manual JWT verification](https://clerk.com/docs/guides/sessions/manual-jwt-verification)
- [Clerk verifyToken reference](https://clerk.com/docs/reference/backend/verify-token)
- [Clerk webhook verification](https://clerk.com/docs/webhooks/overview)
- [Axum documentation](https://docs.rs/axum/latest/axum/)
- [SQLx documentation](https://docs.rs/sqlx/latest/sqlx/)
- [MongoDB Rust driver documentation](https://www.mongodb.com/docs/drivers/rust/current/)
- [Redis Rust client documentation](https://docs.rs/redis/latest/redis/)
- [utoipa documentation](https://docs.rs/utoipa/latest/utoipa/)
- [OpenTelemetry Rust](https://opentelemetry.io/docs/languages/rust/)
- [OWASP SSRF Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Server_Side_Request_Forgery_Prevention_Cheat_Sheet.html)

Clerk's manual verification guide recommends instance-specific JWKS and notes key sizes vary. The code in this scaffold does not yet implement verification.
