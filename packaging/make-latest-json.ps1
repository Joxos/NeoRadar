param(
    [Parameter(Mandatory = $true)][string]$Repo,
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$InstallerPath,
    [Parameter(Mandatory = $true)][string]$SignaturePath,
    [string]$OutputPath = '',
    [string]$Notes = 'See the GitHub release notes.'
)

$ErrorActionPreference = 'Stop'
if ($Repo -notmatch '^[^/]+/[^/]+$') {
    throw "Repo must be OWNER/REPO, got '$Repo'."
}
if (-not (Test-Path $InstallerPath)) {
    throw "Installer not found: $InstallerPath"
}
if (-not (Test-Path $SignaturePath)) {
    throw "Updater signature not found: $SignaturePath"
}

$installer = Get-Item $InstallerPath
$signature = (Get-Content $SignaturePath -Raw).Trim()
if (-not $signature) {
    throw "Updater signature is empty: $SignaturePath"
}
$fileName = [uri]::EscapeDataString($installer.Name)
$downloadUrl = "https://github.com/$Repo/releases/download/v$Version/$fileName"
if (-not $OutputPath) {
    $OutputPath = Join-Path $installer.Directory 'latest.json'
}

$manifest = [ordered]@{
    version   = $Version
    notes     = $Notes
    pub_date  = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    platforms = [ordered]@{
        'windows-x86_64' = [ordered]@{
            signature = $signature
            url       = $downloadUrl
        }
    }
}

$json = $manifest | ConvertTo-Json -Depth 8
[IO.File]::WriteAllText($OutputPath, $json, (New-Object System.Text.UTF8Encoding($false)))
Write-Host "Latest manifest: $OutputPath"
Write-Host "Installer: $($installer.FullName)"
Write-Host "Download URL: $downloadUrl"
