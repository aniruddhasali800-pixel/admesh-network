# AdMesh Network Backend

Rust/Axum API for the AdMesh Network React/Vite frontend. The current test setup uses **one backend and MongoDB Atlas**. PostgreSQL and Redis remain optional dependencies in the codebase but are disabled by the test configuration.

## Current implementation status

The MongoDB connection is enabled by `config/app.json`. At startup the API reads `MONGODB_URI`, selects `MONGODB_DATABASE` (default `admesh_network`), checks the connection, and creates the indexes used by the MongoDB repositories.

The following areas have MongoDB-backed handlers already wired:

- Publisher profile and website registration, listing, update and deletion.
- Website verification, placements, scans, integration configuration and public SDK loader.
- Advertiser video-ad metadata: create, list, update, delete and public active-ad listing.
- Video upload and playback endpoints.

Other areas such as full campaign management, analytics, billing, payments, wallets, payouts and conversions are still reserved or return `501 not_implemented`. This is a connected testing foundation, not a complete production ad network.

### Video storage note

Video metadata is saved in MongoDB, but video file bytes are currently stored on the backend's local disk using `AD_VIDEO_STORAGE_DIR`. The local Docker Compose setup uses a persistent named volume. A typical Render filesystem may be ephemeral unless a persistent disk is attached, so do not rely on local-disk uploads surviving a redeploy or instance replacement. MongoDB GridFS or dedicated object storage/CDN should be added before production video hosting.

## Local setup

1. Install stable Rust and Docker Compose.
2. From this directory, copy `.env.example` to `.env`.
3. Set `MONGODB_URI` to your private MongoDB Atlas connection string. Keep it only in the local `.env` file or a hosting provider's secret environment settings.
4. Set `MONGODB_DATABASE=admesh_network`.
5. Start only MongoDB: `docker compose up -d mongodb`.
6. Run the API: `cargo run --bin ad-network-api`.
7. Check `http://localhost:8080/health`, `http://localhost:8080/ready`, and `http://localhost:8080/api-docs/openapi.json`.

For a complete local Docker stack using a local MongoDB container and local video volume, run `docker compose up --build`. That Compose file enables the development header authorizer only for local testing.

## Frontend connection

The frontend uses `VITE_API_BASE_URL` as its single API base URL. The repository does not contain the production Render service URL; set the actual AdMesh API URL in the frontend host's environment settings. Do not use a URL belonging to another Render application.

- Local development: `VITE_API_BASE_URL=http://localhost:8080` (or leave it unset to use the Vite proxy).
- Vercel: set `VITE_API_BASE_URL` to the actual public Render URL for this AdMesh API, with no trailing slash, then redeploy the frontend. The project URL `https://admesh-network.vercel.app` is the frontend, not the API.
- Backend: set `CORS_ALLOWED_ORIGINS` to the exact Vercel production domain and any preview/test domains you intend to use.

### Production video upload requirements

The upload call is a raw `PUT /api/v1/ads/{id}/video` request (not multipart form data), and accepts MP4, WebM, or MOV up to 25 MiB. The frontend must target this AdMesh API, and the backend must allow the frontend origin in CORS. Publisher endpoints require a valid Bearer JWT in production. The current frontend does not yet connect Clerk sessions to these requests, and the backend's JWT verifier is not a Clerk verifier, so production ad creation and upload authentication must be completed before this flow can work with production auth. Development `x-dev-*` headers are intentionally rejected by the production backend.

The frontend no longer falls back to the unrelated YouPI checkout service. A production build without `VITE_API_BASE_URL` now reports a configuration error instead of silently sending AdMesh requests to another project.

## Environment variables

Backend:

- `APP_HOST=0.0.0.0`
- `APP_PORT=8080`
- `APP_ENV=production` for a public deployment
- `MONGODB_URI` (secret; never commit it)
- `MONGODB_DATABASE=admesh_network`
- `CORS_ALLOWED_ORIGINS` (comma-separated exact origins)
- `AD_VIDEO_STORAGE_DIR`
- `MAX_AD_VIDEO_BYTES`

For local testing only, `DEV_PUBLISHER_AUTH=true` may be enabled while `APP_ENV` is not production. Never enable this development header bypass on a public production service. Production publisher routes require a properly configured bearer-token verifier; Clerk verification is not yet complete in this scaffold.

Frontend:

- `VITE_API_BASE_URL` (public API base URL; not a secret)
- `VITE_CLERK_PUBLISHABLE_KEY` (only when the Clerk frontend integration is configured)

## Useful commands

- `cargo fmt --check`
- `cargo check --all-targets`
- `cargo test`
- `cargo clippy --all-targets -- -D warnings`

Do not claim an endpoint is ready unless it has been tested against a running MongoDB instance. No live Atlas connection or deployed Render service is configured by this repository change.
