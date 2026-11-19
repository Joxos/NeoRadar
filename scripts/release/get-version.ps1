param()

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$cargoToml = Join-Path $root 'Cargo.toml'
if (-not (Test-Path $cargoToml)) {
    throw "Cargo.toml not found: $cargoToml"
}

$text = Get-Content $cargoToml -Raw
$section = [regex]::Match($text, '(?ms)^\[workspace\.package\]\s*(.*?)(?=^\[|\z)')
if (-not $section.Success) {
    throw 'Cargo.toml has no [workspace.package] section.'
}
$versionMatch = [regex]::Match($section.Groups[1].Value, '(?m)^\s*version\s*=\s*"([^"]+)"')
if (-not $versionMatch.Success) {
    throw 'Cargo.toml [workspace.package] has no version field.'
}
$version = $versionMatch.Groups[1].Value
if ($version -notmatch '^\d+\.\d+\.\d+([-.+][0-9A-Za-z.-]+)?$') {
    throw "Cargo.toml workspace version is not a semver: $version"
}
Write-Output $version
