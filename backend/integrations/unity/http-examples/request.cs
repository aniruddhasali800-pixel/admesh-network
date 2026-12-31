using System.Net.Http;
using System.Text;
using System.Threading.Tasks;

// Illustrative only: the endpoint is currently a 501 scaffold response.
var client = new HttpClient();
var body = new StringContent("{\"placement_id\":\"public-placement-id\"}", Encoding.UTF8, "application/json");
var response = await client.PostAsync("https://api.example.invalid/api/v1/ads", body);
