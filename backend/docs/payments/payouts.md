# Publisher payout flow

Payout request checks publisher approval, cleared earnings, currency, thresholds, compliance holds and idempotency. A human or configured policy approves the request. The provider operation uses a server-side idempotency key; a verified callback/reconciliation moves the payout state. Ledger entries reserve and settle funds. Failure returns funds through a reversing entry. This scaffold does not invoke payouts.
