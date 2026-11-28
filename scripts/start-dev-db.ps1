$ErrorActionPreference = 'Stop'

$pgBin = "C:\Program Files\PostgreSQL\18\bin"
$pgData = ".local\pgdata"
$pgLog = ".local\pg.log"

if (-not (Test-Path "$pgData\PG_VERSION")) {
    New-Item -ItemType Directory -Force -Path ".local" | Out-Null
    & "$pgBin\initdb.exe" -D $pgData -U postgres -A trust --encoding=UTF8 | Out-Null
    Add-Content -Path "$pgData\postgresql.conf" -Value "`nunix_socket_directories = ''`nport = 55432`nlisten_addresses = '127.0.0.1'"
}

& "$pgBin\pg_isready.exe" -h 127.0.0.1 -p 55432 | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Host "==> Starting project-local PostgreSQL 18 on 127.0.0.1:55432..." -ForegroundColor Cyan
    & "$pgBin\pg_ctl.exe" -D $pgData -l $pgLog start
    if ($LASTEXITCODE -ne 0) { throw "Failed to start local PostgreSQL cluster" }
} else {
    Write-Host "==> Project-local PostgreSQL 18 already running on 127.0.0.1:55432" -ForegroundColor Green
}

$ErrorActionPreference = 'Continue'
& "$pgBin\createdb.exe" -h 127.0.0.1 -p 55432 -U postgres student_battle_arena 2>$null
$ErrorActionPreference = 'Stop'
Write-Host "==> Database 'student_battle_arena' ready at postgres://postgres@127.0.0.1:55432/student_battle_arena" -ForegroundColor Green
