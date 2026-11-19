param(
    [string]$Version = '0.1.0',
    [string]$Publisher = 'CN=NeoRadar Dev',
    [string]$Identity = 'Joxos.NeoRadar',
    [string]$CertThumbprint = '',
    [string]$PfxPath = '',
    [string]$PfxPassword = '',
    [string]$TimestampUrl = 'http://timestamp.digicert.com',
    [string]$UpdateBaseUrl = '',
    [switch]$NoTimestamp,
    [switch]$SkipBuild,
    [switch]$SkipSign
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$appDir = Join-Path $root 'apps\desktop'

function Enter-MsvcEnvironment {
    if (Get-Command cl.exe -ErrorAction SilentlyContinue) {
        return
    }
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path $vswhere)) {
        Write-Warning 'VS Installer not found; cargo may fail to link. Run this script from a Developer PowerShell.'
        return
    }
    $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if (-not $vsPath) {
        Write-Warning 'MSVC toolset not found; run this script from a Developer PowerShell.'
        return
    }
    $devShell = Join-Path $vsPath 'Common7\Tools\Launch-VsDevShell.ps1'
    if (Test-Path $devShell) {
        & $devShell -Arch amd64 -HostArch amd64 | Out-Null
    }
}

function Find-SdkTool([string]$name) {
    $binRoot = 'C:\Program Files (x86)\Windows Kits\10\bin'
    $candidate = Get-ChildItem $binRoot -Directory |
        Where-Object { Test-Path (Join-Path $_.FullName "x64\$name") } |
        Sort-Object Name -Descending |
        Select-Object -First 1
    if (-not $candidate) {
        throw "Windows SDK tool $name was not found under $binRoot"
    }
    return Join-Path $candidate.FullName "x64\$name"
}

if ($Version -notmatch '^\d+\.\d+\.\d+(\.\d+)?$') {
    throw "Version must be 3 or 4 numeric parts (e.g. 0.1.0 or 0.1.0.0), got '$Version'."
}
$packageVersion = if ($Version -match '^\d+\.\d+\.\d+$') { "$Version.0" } else { $Version }
foreach ($part in $packageVersion.Split('.')) {
    if ([int]$part -gt 65535) {
        throw "MSIX version part '$part' exceeds 65535 in $packageVersion."
    }
}

$tauriConfigPath = Join-Path $appDir 'src-tauri\tauri.conf.json'
if (Test-Path $tauriConfigPath) {
    $tauriVersion = (Get-Content $tauriConfigPath -Raw | ConvertFrom-Json).version
    $baseVersion = ($packageVersion.Split('.')[0..2] -join '.')
    if ($tauriVersion -ne $baseVersion) {
        Write-Warning "MSIX version $packageVersion does not match tauri.conf.json version $tauriVersion; the UI will still report $tauriVersion."
    }
}

if (-not $SkipBuild) {
    Enter-MsvcEnvironment
    Push-Location $appDir
    try {
        pnpm tauri build --no-bundle
        if ($LASTEXITCODE -ne 0) { throw "tauri build failed with exit code $LASTEXITCODE" }
    }
    finally {
        Pop-Location
    }
}

$exe = Join-Path $root 'target\release\neoradar.exe'
if (-not (Test-Path $exe)) {
    $exe = Join-Path $appDir 'src-tauri\target\release\neoradar.exe'
}
if (-not (Test-Path $exe)) {
    throw "Release executable not found. Looked in $root\target\release and $appDir\src-tauri\target\release"
}

$assets = @(
    'Square310x310Logo.png',
    'Square150x150Logo.png',
    'Square44x44Logo.png',
    'StoreLogo.png',
    'Wide310x150Logo.png'
)
foreach ($asset in $assets) {
    $assetPath = Join-Path $PSScriptRoot "Assets\$asset"
    if (-not (Test-Path $assetPath)) {
        throw "Missing MSIX asset: $assetPath (run packaging\brand\render-icons.ps1)."
    }
}

$staging = Join-Path $PSScriptRoot 'msix-staging'
$outputDir = Join-Path $PSScriptRoot 'msix-output'
$output = Join-Path $outputDir "NeoRadar_${packageVersion}_x64.msix"
$installerPath = Join-Path $outputDir 'NeoRadar.appinstaller'

if ($UpdateBaseUrl -and $UpdateBaseUrl -notmatch '^https://') {
    throw 'UpdateBaseUrl must be an HTTPS URL; App Installer does not update from plain HTTP or file paths.'
}

Remove-Item $staging -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item $installerPath -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $staging -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $staging 'Assets') -Force | Out-Null
New-Item -ItemType Directory -Path $outputDir -Force | Out-Null

Copy-Item $exe (Join-Path $staging 'neoradar.exe') -Force
Copy-Item (Join-Path $PSScriptRoot 'Assets\*.png') (Join-Path $staging 'Assets') -Force

$manifest = Get-Content (Join-Path $PSScriptRoot 'AppxManifest.xml') -Raw
$manifest = $manifest.Replace('__IDENTITY__', $Identity)
$manifest = $manifest.Replace('__PUBLISHER__', $Publisher)
$manifest = $manifest.Replace('__VERSION__', $packageVersion)
if ($manifest -match '__[A-Z_]+__') {
    throw 'AppxManifest.xml still contains an unresolved __PLACEHOLDER__.'
}
Set-Content -Path (Join-Path $staging 'AppxManifest.xml') -Value $manifest -Encoding UTF8

$makeappx = Find-SdkTool 'makeappx.exe'
& $makeappx pack /d $staging /p $output /o
if ($LASTEXITCODE -ne 0) { throw "makeappx failed with exit code $LASTEXITCODE" }

if (-not $SkipSign) {
    $signtool = Find-SdkTool 'signtool.exe'
    $signArgs = @('sign', '/fd', 'SHA256')
    if ($PfxPath) {
        $signArgs += @('/f', $PfxPath, '/p', $PfxPassword)
    }
    elseif ($CertThumbprint) {
        $signArgs += @('/sha1', $CertThumbprint)
    }
    else {
        throw 'No -PfxPath or -CertThumbprint supplied. Use -SkipSign only for a throwaway unsigned package.'
    }
    if (-not $NoTimestamp -and $TimestampUrl) {
        $signArgs += @('/td', 'SHA256', '/tr', $TimestampUrl)
    }
    & $signtool @signArgs $output
    if ($LASTEXITCODE -ne 0) { throw "signtool failed with exit code $LASTEXITCODE" }

    $signature = Get-AuthenticodeSignature $output
    if (-not $signature.SignerCertificate) {
        throw 'The MSIX is not signed.'
    }
    if ($signature.SignerCertificate.Subject -ne $Publisher) {
        throw "Publisher/certificate mismatch: manifest Publisher='$Publisher', signer='$($signature.SignerCertificate.Subject)'."
    }
    if ($signature.Status -ne 'Valid') {
        Write-Warning "MSIX signature status is '$($signature.Status)'. Install requires the certificate in a trusted root; otherwise Add-AppxPackage reports an untrusted chain."
    }
    if (-not $signature.TimeStamperCertificate) {
        Write-Warning 'The MSIX signature has no timestamp. It remains installable only until the signing certificate expires.'
    }
}
else {
    Write-Warning 'Skipping signing; an unsigned MSIX cannot be installed.'
}

if ($UpdateBaseUrl) {
    $msixName = Split-Path $output -Leaf
    $baseUrl = $UpdateBaseUrl.TrimEnd('/')
    $installer = Get-Content (Join-Path $PSScriptRoot 'NeoRadar.appinstaller') -Raw
    $installer = $installer.Replace('__BASE_URL__', $baseUrl)
    $installer = $installer.Replace('__VERSION__', $packageVersion)
    $installer = $installer.Replace('__IDENTITY__', $Identity)
    $installer = $installer.Replace('__PUBLISHER__', $Publisher)
    $installer = $installer.Replace('__MSIX_NAME__', $msixName)
    if ($installer -match '__[A-Z_]+__') {
        throw 'NeoRadar.appinstaller still contains an unresolved __PLACEHOLDER__.'
    }
    Set-Content -Path $installerPath -Value $installer -Encoding UTF8
    Write-Host "App Installer: $installerPath"
}
else {
    Write-Warning 'No -UpdateBaseUrl supplied: no .appinstaller was generated. Double-clicking the .msix installs/updates manually, without an update source.'
}

Write-Host "MSIX: $output"
Write-Host "Identity: $Identity"
Write-Host "Publisher: $Publisher"
Write-Host "Version: $packageVersion"
