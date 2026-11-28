param(
    [switch]$Release
)

$ErrorActionPreference = 'Stop'

$profileName = if ($Release) { "release" } else { "wasm-dev" }

Write-Host "==> Building Bevy 3D game client (wasm32-unknown-unknown, profile: $profileName)..." -ForegroundColor Cyan
if ($Release) {
    cargo build --offline --package sba-game --target wasm32-unknown-unknown --release
} else {
    cargo build --offline --package sba-game --target wasm32-unknown-unknown --profile wasm-dev
}
if ($LASTEXITCODE -ne 0) { throw "cargo build sba-game failed with exit code $LASTEXITCODE" }

$wasmInput = "target/wasm32-unknown-unknown/$profileName/sba-game.wasm"
$outDir = "crates/web/public/game"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

Write-Host "==> Running wasm-bindgen on $wasmInput..." -ForegroundColor Cyan
wasm-bindgen --target web --out-dir $outDir --out-name sba_game $wasmInput
if ($LASTEXITCODE -ne 0) { throw "wasm-bindgen failed with exit code $LASTEXITCODE" }

Write-Host "==> Building Leptos web app with Trunk..." -ForegroundColor Cyan
Push-Location crates/web
try {
    if ($Release) {
        trunk build --offline --release
    } else {
        trunk build --offline
    }
    if ($LASTEXITCODE -ne 0) { throw "trunk build failed with exit code $LASTEXITCODE" }
} finally {
    Pop-Location
}

if (-not (Test-Path "crates/web/dist/game/sba_game_bg.wasm")) {
    throw "Expected Bevy WASM artifact crates/web/dist/game/sba_game_bg.wasm was not generated!"
}

Get-ChildItem "crates/web/dist/game" | Select-Object Name, Length
Write-Host "==> WASM bundle ready in crates/web/dist" -ForegroundColor Green
