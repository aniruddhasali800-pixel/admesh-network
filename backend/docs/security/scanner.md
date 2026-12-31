# Scanner security design

The scanner must only fetch publisher-authorized public websites. Accept only HTTP/HTTPS URLs; canonicalize and resolve DNS before each connection; reject loopback, RFC1918, link-local, multicast, unspecified, reserved and cloud metadata destinations; pin the validated resolved address for the connection; re-resolve and revalidate every redirect; cap redirects, response bytes, content types, time, depth, and total request count. Protect against DNS rebinding by validating the address actually used for the socket. Use an egress firewall as defense in depth.

Fetch and respect robots.txt and sitemap declarations. Never execute page JavaScript. Store scan snapshots and classification in MongoDB, not finances. Avoid following links outside the registered domain unless specifically authorized. The current scanner is not implemented; the safeguards above are acceptance requirements, not a claim of protection.
