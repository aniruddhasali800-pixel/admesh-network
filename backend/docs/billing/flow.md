# Billing and ledger

Reserve campaign funds using a transaction that records the wallet reservation and balanced ledger movement. Release unused reservations only after campaign close reconciliation. Billable spend must derive from validated backend events and explicit pricing rules, not a client amount. Invoice and credit-note records point to immutable billing data.

Ledger postings use one currency per transaction, integer minor units, unique idempotency keys, and equal debit/credit totals. Posting must be atomic. Correct posted records with reversals. Wallet reads should derive from ledger balances or a transactionally maintained projection; never edit a balance without the matching ledger entry.

The schema is present; posting services, provider reconciliation, taxes, invoicing and payout controls remain unimplemented.
