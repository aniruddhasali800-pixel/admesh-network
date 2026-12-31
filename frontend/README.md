# Northstar Ad Network Frontend

React + Vite single-page app for advertiser, publisher, and platform operations. It is separate from the Rust backend and uses React Router for routes, TanStack Query for server state, and Clerk for identity.

## Local setup

1. Install Node.js and npm.
2. Copy `.env.example` to `.env.local` and add the Clerk publishable key for sign-in.
3. Run `npm install`, then `npm run dev`.
4. Vite proxies `/api` to the backend at `http://localhost:8080` by default.

`npm run build` and `npm run typecheck` validate the frontend. The current pages are a product workspace scaffold. Business APIs are still under development in `../backend`; account data, campaign actions, and financial values are not mocked.

## Security boundary

The Clerk publishable key is public frontend configuration. Never put Clerk secret keys, payment provider credentials, database URLs, or backend secrets in `VITE_*` variables. Frontend route protection improves navigation only; the backend must verify Clerk tokens, current membership, and every permission.

See `FEATURE_CATALOG.md` for the planned product areas and release sequence.
