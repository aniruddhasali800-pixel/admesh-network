# Email flow

Application email is separate from Clerk authentication mail. Domain events enqueue an outbox record with a dedupe key and template variables. Workers render HTML and plain text, respect user preferences and provider rate limits, retry transient errors, and persist delivery state. Provider adapters should start with a configured Resend or Amazon SES implementation.

No email provider or worker is wired yet. Credentials belong in environment or secret management, never JSON.
