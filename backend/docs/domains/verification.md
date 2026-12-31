# Domain verification flow

Register the publisher-owned website and normalized hostname, generate a high-entropy challenge, store only a protected representation, and return DNS TXT and HTTP-file instructions. Verification checks the exact expected challenge over a bounded DNS/HTTP operation, records evidence and time, and associates the verified domain with its publisher. Restrict challenge attempts, expire challenges, and audit changes. Never accept a client-provided `verified` flag.

Verification is not implemented yet. It must be built with the SSRF protections in `../security/scanner.md`.
