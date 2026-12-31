param([switch]$WithDocker)
$ErrorActionPreference = 'Stop'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Install stable Rust first.' }
if ($WithDocker) { docker compose up -d postgres mongodb redis }
