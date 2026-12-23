# Builds the static site into dist. -Publish pushes it to the gh-pages branch.
param([switch]$Publish)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$repo = 'https://github.com/BrainMcLore/telegram-wishlist.git'

# No local user paths inside the module.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$HOME\.cargo" }
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$PSScriptRoot=src" -join [char]0x1f
try {
    cargo build --release --locked --lib --target wasm32-unknown-unknown
    if ($LASTEXITCODE) { throw 'Build failed' }
} finally {
    Remove-Item Env:CARGO_ENCODED_RUSTFLAGS
}

if (Test-Path dist) { Remove-Item dist -Recurse -Force }
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir dist target\wasm32-unknown-unknown\release\telegram_wishlist.wasm
if ($LASTEXITCODE) { throw 'wasm-bindgen failed: cargo install wasm-bindgen-cli --version =0.2.130 --locked' }
Copy-Item web\* dist
# Files are cached for 10 minutes: a version in every address keeps old and new parts from mixing.
$all = (Get-ChildItem dist -File | Sort-Object Name | Get-FileHash).Hash -join ''
$bytes = [Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($all))
$version = [BitConverter]::ToString($bytes, 0, 5).Replace('-', '').ToLower()
foreach ($file in 'dist\index.html', 'dist\boot.js') {
    $path = Join-Path $PSScriptRoot $file
    $text = [IO.File]::ReadAllText($path) -replace '(style\.css|boot\.js|telegram_wishlist\.js|telegram_wishlist_bg\.wasm)', "`$1?v=$version"
    [IO.File]::WriteAllText($path, $text)
}
New-Item dist\.nojekyll -ItemType File | Out-Null
Get-ChildItem dist -Force | Format-Table Name, Length

if ($Publish) {
    # A separate one-commit repository keeps build output out of the main history.
    $name = git config user.name; $email = git config user.email
    Push-Location dist
    try {
        git init -q -b gh-pages
        git add -A
        git -c "user.name=$name" -c "user.email=$email" commit -q -m 'Publish site'
        git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push -q --force $repo gh-pages
        if ($LASTEXITCODE) { throw 'Publish failed' }
    } finally {
        Pop-Location
        Remove-Item dist\.git -Recurse -Force -ErrorAction SilentlyContinue
    }
}
