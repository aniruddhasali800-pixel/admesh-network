# Integration contract

The website, Unity, and Unreal clients use a central JSON ad request contract. Public placement identifiers are not credentials. Restrict placement, host, game, and rate policy server-side; issue short-lived delivery tokens if needed. Do not ship backend secrets in client apps. The current `/api/v1/ads` route returns 501.

Website example: `integrations/website/javascript/example.js`.
Unity example: `integrations/unity/http-examples/request.cs`.
Unreal example: `integrations/unreal/http-examples/request.cpp`.
