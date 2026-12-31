param([string]$Destination = './backups')
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Destination | Out-Null
Write-Error 'Configure encrypted pg_dump and object-store backup targets before running backups.'
