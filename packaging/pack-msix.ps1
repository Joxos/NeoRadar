param(
    [string]$Version = '0.1.0',
    [string]$Publisher = 'CN=NeoApeRadar Dev',
    [string]$Identity = 'Joxos.NeoApeRadar',
    [string]$CertThumbprint = '',
    [string]$PfxPath = '',
    [string]$PfxPassword = '',
    [string]$TimestampUrl = 'http://timestamp.digicert.com',
    [string]$UpdateBaseUrl = '',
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

$packageVersion = if ($Version -match '^\d+\.\d+\.\d+$') { "$Version.0" } else { $Version }
$staging = Join-Path $PSScriptRoot 'msix-staging'
$outputDir = Join-Path $PSScriptRoot 'msix-output'
$output = Join-Path $outputDir "NeoApeRadar_${packageVersion}_x64.msix"

Remove-Item $staging -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $staging -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $staging 'Assets') -Force | Out-Null
New-Item -ItemType Directory -Path $outputDir -Force | Out-Null

Copy-Item $exe (Join-Path $staging 'neoradar.exe') -Force
Copy-Item (Join-Path $PSScriptRoot 'Assets\*') (Join-Path $staging 'Assets') -Recurse -Force

$manifest = Get-Content (Join-Path $PSScriptRoot 'AppxManifest.xml') -Raw
$manifest = $manifest.Replace('__IDENTITY__', $Identity)
$manifest = $manifest.Replace('__PUBLISHER__', $Publisher)
$manifest = $manifest.Replace('__VERSION__', $packageVersion)
Set-Content -Path (Join-Path $staging 'AppxManifest.xml') -Value $manifest -Encoding UTF8

$makeappx = Find-SdkTool 'makeappx.exe'
& $makeappx pack /d $staging /p $output /o
if ($LASTEXITCODE -ne 0) { throw "makeappx failed with exit code $LASTEXITCODE" }

if (-not $SkipSign) {
    $signtool = Find-SdkTool 'signtool.exe'
    if ($PfxPath) {
        & $signtool sign /fd SHA256 /f $PfxPath /p $PfxPassword /td SHA256 /tr $TimestampUrl $output
    }
    elseif ($CertThumbprint) {
        & $signtool sign /fd SHA256 /sha1 $CertThumbprint /td SHA256 /tr $TimestampUrl $output
    }
    else {
        Write-Warning 'No -PfxPath or -CertThumbprint supplied; the MSIX is unsigned.'
    }
    if ($LASTEXITCODE -ne 0) { throw "signtool failed with exit code $LASTEXITCODE" }
}

if ($UpdateBaseUrl) {
    $msixName = Split-Path $output -Leaf
    $baseUrl = $UpdateBaseUrl.TrimEnd('/')
    $installer = Get-Content (Join-Path $PSScriptRoot 'NeoApeRadar.appinstaller') -Raw
    $installer = $installer.Replace('__BASE_URL__', $baseUrl)
    $installer = $installer.Replace('__VERSION__', $packageVersion)
    $installer = $installer.Replace('__IDENTITY__', $Identity)
    $installer = $installer.Replace('__PUBLISHER__', $Publisher)
    $installer = $installer.Replace('__MSIX_NAME__', $msixName)
    Set-Content -Path (Join-Path $outputDir 'NeoApeRadar.appinstaller') -Value $installer -Encoding UTF8
}

Write-Host "MSIX: $output"
if (Test-Path (Join-Path $outputDir 'NeoApeRadar.appinstaller')) {
    Write-Host "App Installer: $(Join-Path $outputDir 'NeoApeRadar.appinstaller')"
}
