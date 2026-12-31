# API scaffold

Prefix: `/api/v1`. JSON errors use `{ "error": { "code", "message", "request_id" } }`. Health is implemented; feature areas are reserved in the router and answer 501 until their typed DTO, authorization, and service layers exist. OpenAPI UI is served at `/docs`.

For state-changing operations, require idempotency keys and bind them to organization and operation. Paginated list endpoints should use opaque cursors and stable ordering. Keep API DTOs separate from database models.
# API documentation

The generated OpenAPI JSON is available at `/api-docs/openapi.json`. A hosted Swagger UI is intentionally not bundled in this scaffold; the contract can be loaded into an API client or a separately hosted documentation viewer.
