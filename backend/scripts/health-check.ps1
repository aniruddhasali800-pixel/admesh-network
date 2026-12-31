param([string]$BaseUrl = 'http://localhost:8080')
$ErrorActionPreference = 'Stop'
Invoke-RestMethod "$BaseUrl/api/v1/health"
Invoke-RestMethod "$BaseUrl/api/v1/ready"
