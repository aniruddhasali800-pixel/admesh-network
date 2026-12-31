# Deployment notes

Build the API and worker as separate containers. Supply configuration and secrets through deployment environment/secret management. Apply SQL migrations as a controlled release step, not implicitly on every API startup. Add TLS termination, restrictive network egress for scanning, database backups, monitoring, and readiness probes before production. No deployment is performed by this scaffold.
