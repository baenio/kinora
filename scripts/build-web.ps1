$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "Rust is not installed. Install it from https://rustup.rs and run this script again."
}

$lock = Get-Content Cargo.lock -Raw
$match = [regex]::Match($lock, 'name = "wasm-bindgen"\r?\nversion = "([^"]+)"')
if (-not $match.Success) { throw "Could not read wasm-bindgen version from Cargo.lock" }
$version = $match.Groups[1].Value
$platform = "x86_64-pc-windows-msvc"
$tools = "target\tools\wasm-bindgen-$version-$platform"
$exe = Join-Path $tools "wasm-bindgen.exe"

if (-not (Test-Path $exe)) {
    Write-Host "Downloading wasm-bindgen $version..."
    New-Item -ItemType Directory -Force "target\tools" | Out-Null
    $url = "https://github.com/rustwasm/wasm-bindgen/releases/download/$version/wasm-bindgen-$version-$platform.tar.gz"
    $archive = "target\tools\wasm-bindgen-$version-$platform.tar.gz"
    Invoke-WebRequest -Uri $url -OutFile $archive -UseBasicParsing
    tar -xzf $archive -C "target\tools"
    Remove-Item $archive
}

rustup target add wasm32-unknown-unknown | Out-Null
Write-Host "Building kinora-web (release)..."
cargo build --release --target wasm32-unknown-unknown -p kinora-web

if (Test-Path apps\web\dist) { Remove-Item -Recurse -Force apps\web\dist }
New-Item -ItemType Directory -Force apps\web\dist\pkg | Out-Null

Write-Host "Running wasm-bindgen..."
& $exe --target web --no-typescript --out-dir apps\web\dist\pkg --out-name kinora_web target\wasm32-unknown-unknown\release\kinora_web.wasm

Copy-Item apps\web\index.html apps\web\dist\index.html
Copy-Item assets\brand\icon.png apps\web\dist\icon.png
Copy-Item assets\brand\favicon.ico apps\web\dist\favicon.ico
Copy-Item assets\brand\favicon-32x32.png apps\web\dist\favicon-32x32.png
Copy-Item assets\brand\apple-touch-icon.png apps\web\dist\apple-touch-icon.png
Copy-Item assets\brand\site.webmanifest apps\web\dist\site.webmanifest
Copy-Item assets\brand\android-chrome-192x192.png apps\web\dist\android-chrome-192x192.png
Copy-Item assets\brand\android-chrome-512x512.png apps\web\dist\android-chrome-512x512.png

Write-Host "Browser build ready: apps\web\dist"
Get-ChildItem apps\web\dist -Recurse -File | Measure-Object -Property Length -Sum |
    ForEach-Object { Write-Host ("{0:N1} MB" -f ($_.Sum / 1MB)) }
