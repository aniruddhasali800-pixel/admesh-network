# Unity integration

Use UnityWebRequest to POST JSON to the shared ad delivery contract. Treat placement identifiers as public and restrict them server-side; do not ship private keys in game builds. Responses and endpoint behavior are not live yet. A future implementation should use a short-lived delivery token and handle no-fill responses.
