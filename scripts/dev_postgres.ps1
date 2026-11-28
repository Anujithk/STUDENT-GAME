param(
    [ValidateSet("start", "stop", "status")]
    [string]$Action = "start",
    [int]$Port = 5432
)

$ErrorActionPreference = "Stop"

$pgBin = "C:\Program Files\PostgreSQL\18\bin"
if (-not (Test-Path $pgBin)) {
    $pgBin = "C:\Program Files\PostgreSQL\17\bin"
}
if (-not (Test-Path $pgBin)) {
    $pgBin = "C:\Program Files\PostgreSQL\16\bin"
}
if (-not (Test-Path $pgBin)) {
    throw "PostgreSQL binaries not found under C:\Program Files\PostgreSQL"
}

$dataDir = Join-Path $PSScriptRoot "..\.local\pgdata"
$logFile = Join-Path $PSScriptRoot "..\.local\postgres.log"

if ($Action -eq "stop") {
    if (Test-Path $dataDir) {
        & "$pgBin\pg_ctl.exe" -D $dataDir stop -m fast
    }
    exit 0
}

if ($Action -eq "status") {
    & "$pgBin\pg_isready.exe" -h 127.0.0.1 -p $Port
    exit $LASTEXITCODE
}

if (-not (Test-Path $dataDir)) {
    New-Item -ItemType Directory -Force -Path (Split-Path $dataDir) | Out-Null
    & "$pgBin\initdb.exe" -D $dataDir -U postgres -A trust -E UTF8 --no-locale
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

$running = $false
& "$pgBin\pg_isready.exe" -h 127.0.0.1 -p $Port 2>$null | Out-Null
if ($LASTEXITCODE -eq 0) {
    $running = $true
}

if (-not $running) {
    & "$pgBin\pg_ctl.exe" -D $dataDir -l $logFile -o "-p $Port -k ." start
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

& "$pgBin\psql.exe" -h 127.0.0.1 -p $Port -U postgres -d postgres -tc "SELECT 1 FROM pg_database WHERE datname = 'student_battle_arena'" | Select-String "1" | Out-Null
if ($LASTEXITCODE -ne 0) {
    & "$pgBin\createdb.exe" -h 127.0.0.1 -p $Port -U postgres student_battle_arena
}

Write-Host "PostgreSQL ready on 127.0.0.1:$Port (database: student_battle_arena)"
