# Monitoring plan

Export API availability, latency, status counts, database probes, Redis connectivity, outbox depth, worker retry counts, email/webhook failures, ad requests, and fill rate. Keep application/access/security/financial audit records separate. Trace IDs should correlate API and worker activity. Never include bearer tokens, payment credentials, or unnecessary personal data in logs.

Prometheus, Grafana, and Loki directories are reserved; no exporters or dashboards are configured.
