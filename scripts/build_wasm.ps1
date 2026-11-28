param(
    [switch]$Release
)

$ErrorActionPreference = "Stop"

$profileFlag = if ($Release) { "--release" } else { "" }
$targetSubdir = if ($Release) { "release" } else { "debug" }

Write-Host "1/2 Building Bevy 3D arena (sba-game) for wasm32-unknown-unknown ($targetSubdir)..."
if ($Release) {
    cargo build --offline -p sba-game --target wasm32-unknown-unknown --release
} else {
    cargo build --offline -p sba-game --target wasm32-unknown-unknown
}
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force -Path "crates/web/public/game" | Out-Null
wasm-bindgen --target web --no-typescript --out-dir "crates/web/public/game" --out-name "sba_game" "target/wasm32-unknown-unknown/$targetSubdir/sba-game.wasm"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "2/2 Building Leptos website (sba-web) with Trunk..."
Push-Location "crates/web"
try {
    if ($Release) {
        trunk build --release
    } else {
        trunk build
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}

Write-Host "WASM build complete! Output in crates/web/dist"
