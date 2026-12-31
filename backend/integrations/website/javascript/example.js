// Illustrative only: endpoint is currently a 501 scaffold response.
const response = await fetch("https://api.example.invalid/api/v1/ads", {
  method: "POST", headers: { "content-type": "application/json" },
  body: JSON.stringify({ placement_id: "public-placement-id" })
});
