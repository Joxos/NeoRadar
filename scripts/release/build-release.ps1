param(
    [Parameter(Mandatory = $true)][string]$Repo,
    [string]$PrivateKeyPath = '',
    [string]$PasswordFile = '',
    [string]$Notes = 'See the GitHub release notes.'
)

$ErrorActionPreference = 'Stop'
if ($Repo -notmatch '^[^/]+/[^/]+$') {
    throw "Repo must be OWNER/REPO, got '$Repo'."
}

$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$appDir = Join-Path $root 'apps\desktop'
$keyDir = Join-Path $env:USERPROFILE '.tauri'

if (-not $PrivateKeyPath) {
    $PrivateKeyPath = if ($env:TAURI_SIGNING_PRIVATE_KEY_PATH) {
        $env:TAURI_SIGNING_PRIVATE_KEY_PATH
    }
    else {
        Join-Path $keyDir 'neoradar-updater.key'
    }
}
if (-not $PasswordFile) {
    $PasswordFile = Join-Path $keyDir 'neoradar-updater.password'
}
if (-not (Test-Path $PrivateKeyPath)) {
    throw "Updater private key not found: $PrivateKeyPath. Generate one with: pnpm tauri signer generate -w `"$PrivateKeyPath`""
}

$env:TAURI_SIGNING_PRIVATE_KEY_PATH = (Resolve-Path $PrivateKeyPath).Path
$env:TAURI_SIGNING_PRIVATE_KEY = [IO.File]::ReadAllText((Resolve-Path $PrivateKeyPath).Path)
if (Test-Path $PasswordFile) {
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = (Get-Content $PasswordFile -Raw).Trim()
}
elseif (-not $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD) {
    Write-Warning "No updater private-key password found ($PasswordFile); the key may be unencrypted."
}

# Extract the game-asset bundle that ships inside the app (Tauri resource
# `game-assets/`). The bundle is generated data and never committed; without a
# game install the release ships no game assets and the UI degrades to plain
# text and `#id` ship names.
if ($env:WOWS_GAME_PATH) {
    Push-Location $root
    try {
        cargo run -p neoradar-asset-extractor
        if ($LASTEXITCODE -ne 0) {
            throw "neoradar-asset-extractor failed with exit code $LASTEXITCODE"
        }
    }
    finally {
        Pop-Location
    }
}
else {
    Write-Warning 'WOWS_GAME_PATH is not set; the release will not contain game assets (icons/texts missing).'
}

$endpoint = "https://github.com/$Repo/releases/latest/download/latest.json"
$configPath = Join-Path $env:TEMP ('neoradar-updater-' + [guid]::NewGuid().ToString('N') + '.json')
$config = @{
    bundle = @{
        createUpdaterArtifacts = $true
    }
    plugins = @{
        updater = @{
            endpoints = @($endpoint)
        }
    }
} | ConvertTo-Json -Depth 6 -Compress
[IO.File]::WriteAllText($configPath, $config, (New-Object System.Text.UTF8Encoding($false)))

try {
    Push-Location $appDir
    try {
        pnpm tauri build --config $configPath
        if ($LASTEXITCODE -ne 0) {
            throw "tauri build failed with exit code $LASTEXITCODE"
        }
    }
    finally {
        Pop-Location
    }
}
finally {
    Remove-Item $configPath -Force -ErrorAction SilentlyContinue
}

$version = & (Join-Path $PSScriptRoot 'get-version.ps1')
$bundleDir = Join-Path $root 'target\release\bundle\nsis'
if (-not (Test-Path $bundleDir)) {
    throw "NSIS bundle directory not found: $bundleDir"
}

$installer = Get-ChildItem $bundleDir -File -Filter '*-setup.exe' |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1
if (-not $installer) {
    # Tauri can also emit a zipped updater artifact instead of the setup exe.
    $installer = Get-ChildItem $bundleDir -File -Filter '*.nsis.zip' |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
}
if (-not $installer) {
    throw "No NSIS installer or updater archive found in $bundleDir"
}

$signature = "$($installer.FullName).sig"
if (-not (Test-Path $signature)) {
    $signature = Get-ChildItem $bundleDir -File -Filter '*.sig' |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1 -ExpandProperty FullName
}
if (-not $signature -or -not (Test-Path $signature)) {
    throw "No updater signature found next to $($installer.FullName). Set TAURI_SIGNING_PRIVATE_KEY_PATH/PASSWORD and rebuild."
}

$latest = Join-Path $bundleDir 'latest.json'
& (Join-Path $PSScriptRoot 'make-latest-json.ps1') `
    -Repo $Repo `
    -Version $version `
    -InstallerPath $installer.FullName `
    -SignaturePath $signature `
    -OutputPath $latest `
    -Notes $Notes

Write-Host ''
Write-Host "Upload these to the GitHub release (tag v$version):"
Write-Host "  $($installer.FullName)"
Write-Host "  $signature"
Write-Host "  $latest"
