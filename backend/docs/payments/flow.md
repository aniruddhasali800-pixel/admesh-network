# Payments

Payment provider adapters should normalize Stripe, Razorpay, and Cashfree order, capture, refund, chargeback, and failure states. Create a local idempotent payment order before redirecting or invoking provider APIs. Only a verified webhook or server-side provider verification can confirm funds. Store provider event IDs uniquely and process retries idempotently.

Live providers are disabled. No payment integration or live transaction exists in this scaffold. Development uses a future mock adapter.
