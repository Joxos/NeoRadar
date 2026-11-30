<#
.SYNOPSIS
    One-command release: bump version, generate changelog, build with game
    assets locally, tag, and publish the GitHub Release.

.DESCRIPTION
    The single publish entry point for NeoRadar (see docs/releasing.md).
    Anything that fails aborts the run without leaving a half-published state:
    the release commit is only created after preflight checks pass, and is
    rolled back if the local build fails. The tag is pushed and the GitHub
    Release created only after a successful signed build.

    Steps:
      1. preflight   clean main in sync with origin, gh auth, game path,
                     updater key, local quality gates (fmt/clippy/test/check)
      2. bump        [workspace.package] version in Cargo.toml + Cargo.lock
      3. changelog   conventional commits since the last tag -> CHANGELOG.md
      4. commit      chore(release): vX.Y.Z
      5. build       build-release.ps1: NSIS + minisign signature + latest.json
                     (re-extracts the game asset bundle when WOWS_GAME_PATH is set)
      6. publish     push main, push tag, gh release create with the artifacts

    The tag push triggers nothing: .github/workflows/release.yml is a manual
    fallback lane (workflow_dispatch, prerelease, no game assets) so there is
    exactly one publisher and one artifact truth.

.PARAMETER Bump
    Which semver part to bump: patch, minor or major.

.PARAMETER AllowNoAssets
    Allow publishing without WOWS_GAME_PATH (degraded UI: no icons/texts,
    ship names fall back to #id). Normally a hard error.

.PARAMETER DryRun
    Print the planned version, commit and release notes without writing
    anything.

.EXAMPLE
    pwsh scripts/release/publish.ps1 patch
#>
param(
    [Parameter(Position = 0)]
    [ValidateSet('patch', 'minor', 'major')]
    [string]$Bump = 'patch',
    [switch]$AllowNoAssets,
    [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $root

function Fail($message) { throw $message }

# ---------------------------------------------------------------- preflight
$dirty = git status --porcelain -uno
if ($dirty) { Fail "Working tree is not clean:`n$dirty`nCommit or stash first." }

$branch = git branch --show-current
if ($branch -ne 'main') { Fail "Must publish from 'main', current branch is '$branch'." }

git fetch origin --quiet
if ($LASTEXITCODE -ne 0) { Fail 'git fetch origin failed.' }
$ahead = [int](git rev-list --count 'origin/main..HEAD')
$behind = [int](git rev-list --count 'HEAD..origin/main')
if ($ahead -ne 0) { Fail "$ahead unpushed commit(s) on main; push them first." }
if ($behind -ne 0) { Fail "main is $behind commit(s) behind origin/main; pull first." }

gh auth status *> $null
if ($LASTEXITCODE -ne 0) { Fail 'gh CLI is not authenticated; run: gh auth login' }

$repo = gh repo view --json nameWithOwner -q .nameWithOwner
if (-not $repo) { Fail 'Cannot determine the GitHub repo (gh repo view failed).' }

$gamePath = $env:WOWS_GAME_PATH
if ($gamePath) {
    if (-not (Test-Path $gamePath)) { Fail "WOWS_GAME_PATH points to a missing directory: $gamePath" }
    Write-Host "Game assets  : $gamePath"
}
elseif (-not $AllowNoAssets) {
    Fail "WOWS_GAME_PATH is not set; the release would ship without game assets (empty settlement labels, '#id' ship names). Set it, or pass -AllowNoAssets explicitly."
}
else {
    Write-Warning 'Publishing WITHOUT game assets (-AllowNoAssets); the installer UI degrades to plain text.'
}

$keyPath = Join-Path $env:USERPROFILE '.tauri\neoradar-updater.key'
if (Test-Path $keyPath) {
    Write-Host 'Updater key : found'
}
elseif ($DryRun) {
    Write-Warning "Updater signing key not found: $keyPath (a real publish would abort here)"
}
else {
    Fail "Updater signing key not found: $keyPath`nGenerate one with: pnpm --dir apps/desktop tauri signer generate -w `"$keyPath`""
}

if (-not (Test-Path 'apps\desktop\node_modules')) {
    Write-Host 'Installing frontend dependencies...'
    pnpm --dir apps/desktop install
    if ($LASTEXITCODE -ne 0) { Fail 'pnpm install failed.' }
}

if (-not $DryRun) {
    Write-Host 'Quality gates: fmt, clippy, tests, svelte-check...'
    cargo fmt --all --check
    if ($LASTEXITCODE -ne 0) { Fail 'cargo fmt --check failed.' }
    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { Fail 'cargo clippy failed.' }
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { Fail 'cargo test failed.' }
    pnpm --dir apps/desktop check
    if ($LASTEXITCODE -ne 0) { Fail 'svelte-check failed.' }
}

# ---------------------------------------------------------------- version
$current = & (Join-Path $PSScriptRoot 'get-version.ps1')
if ($current -match '-') { Fail "Current version '$current' is a prerelease; finish it manually in Cargo.toml." }
$parts = $current.Split('.')
if ($parts.Count -ne 3) { Fail "Unexpected workspace version '$current'." }
switch ($Bump) {
    'major' { $parts[0] = [string]([int]$parts[0] + 1); $parts[1] = '0'; $parts[2] = '0' }
    'minor' { $parts[1] = [string]([int]$parts[1] + 1); $parts[2] = '0' }
    'patch' { $parts[2] = [string]([int]$parts[2] + 1) }
}
$next = $parts -join '.'
$tag = "v$next"
if (git tag --list $tag) { Fail "Tag $tag already exists." }
Write-Host "Version      : $current -> $next ($tag)"

# ---------------------------------------------------------------- changelog
$lastTag = git tag --list 'v*' --sort=-v:refname | Select-Object -First 1
$range = if ($lastTag) { "$lastTag..HEAD" } else { 'HEAD' }
$groups = [ordered]@{
    'Features'    = @()
    'Bug Fixes'   = @()
    'Performance' = @()
    'Other'       = @()
}
foreach ($line in (git log --pretty=format:'%h%x09%s' $range)) {
    if (-not $line) { continue }
    $hash, $subject = $line -split "`t", 2
    if ($subject -match '^chore\(release\):') { continue }
    $body = $subject -replace '^[a-z]+(\([^)]*\))?!?:\s*', ''
    $breaking = $subject -match '^[a-z]+(\([^)]*\))?!:'
    $entry = if ($breaking) { "- **BREAKING** $body ($hash)" } else { "- $body ($hash)" }
    if ($subject -match '^feat') { $groups['Features'] += $entry }
    elseif ($subject -match '^fix') { $groups['Bug Fixes'] += $entry }
    elseif ($subject -match '^perf') { $groups['Performance'] += $entry }
    else { $groups['Other'] += $entry }
}
$sections = New-Object System.Text.StringBuilder
[void]$sections.Append("## $tag - $(Get-Date -Format 'yyyy-MM-dd')")
foreach ($key in $groups.Keys) {
    if ($groups[$key].Count -eq 0) { continue }
    [void]$sections.Append("`n`n### $key")
    foreach ($entry in $groups[$key]) { [void]$sections.Append("`n$entry") }
}
$notes = $sections.ToString()
$entryCount = ($groups['Features'].Count + $groups['Bug Fixes'].Count + $groups['Performance'].Count + $groups['Other'].Count)
if ($entryCount -eq 0) { Fail 'No commits since the last tag; nothing to release.' }

if ($DryRun) {
    Write-Host ''
    Write-Host '===== DRY RUN (nothing written) ====='
    Write-Host "release commit : chore(release): $tag  (Cargo.toml, Cargo.lock, CHANGELOG.md)"
    Write-Host "build          : build-release.ps1 -Repo $repo (assets: $(if ($gamePath) { 'yes' } else { 'NO' }))"
    Write-Host "publish        : push main + $tag, gh release create $tag"
    Write-Host ''
    Write-Host '----- release notes -----'
    Write-Host $notes
    return
}

# ---------------------------------------------------------------- write
$cargoToml = Join-Path $root 'Cargo.toml'
$text = [IO.File]::ReadAllText($cargoToml)
$sectionMatch = [regex]::Match($text, '(?ms)^\[workspace\.package\]\s*(.*?)(?=^\[|\z)')
if (-not $sectionMatch.Success) { Fail 'Cargo.toml has no [workspace.package] section.' }
$group = $sectionMatch.Groups[1]
$newSection = [regex]::Replace($group.Value, '(?m)^(\s*version\s*=\s*")[^"]+(")', ('$1' + $next + '$2'))
if ($newSection -eq $group.Value) { Fail 'Version replacement did not change Cargo.toml.' }
$text = $text.Remove($group.Index, $group.Length).Insert($group.Index, $newSection)
[IO.File]::WriteAllText($cargoToml, $text, (New-Object System.Text.UTF8Encoding($false)))

# Refresh Cargo.lock member versions so the release commit is self-contained.
cargo metadata --format-version 1 | Out-Null
if ($LASTEXITCODE -ne 0) { Fail 'cargo metadata failed while refreshing Cargo.lock.' }

$changelogPath = Join-Path $root 'CHANGELOG.md'
$old = if (Test-Path $changelogPath) {
    ([IO.File]::ReadAllText($changelogPath)) -replace '(?m)^# Changelog\s*', ''
}
else {
    ''
}
[IO.File]::WriteAllText($changelogPath, "# Changelog`n`n$notes`n`n$old", (New-Object System.Text.UTF8Encoding($false)))

$commitBefore = git rev-parse HEAD
git add Cargo.toml Cargo.lock CHANGELOG.md
git commit -m "chore(release): $tag"
if ($LASTEXITCODE -ne 0) { Fail 'Release commit failed.' }

# ---------------------------------------------------------------- build
Write-Host ''
Write-Host "Building NeoRadar $tag (NSIS + updater signature + latest.json)..."
try {
    & (Join-Path $PSScriptRoot 'build-release.ps1') -Repo $repo -Notes "NeoRadar $tag"
}
catch {
    git reset --hard $commitBefore | Out-Null
    Fail "Build failed: $($_.Exception.Message)`nThe release commit was rolled back; nothing was published."
}

$bundleDir = Join-Path $root 'target\release\bundle\nsis'
$installer = Get-ChildItem $bundleDir -File -Filter '*-setup.exe' |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1
if (-not $installer) { Fail "No NSIS installer found in $bundleDir." }
$signature = "$($installer.FullName).sig"
$latestJson = Join-Path $bundleDir 'latest.json'
foreach ($artifact in @($signature, $latestJson)) {
    if (-not (Test-Path $artifact)) { Fail "Missing release artifact: $artifact" }
}

# ---------------------------------------------------------------- publish
git push origin main
if ($LASTEXITCODE -ne 0) { Fail 'git push origin main failed; build artifacts are safe under target/, fix the remote and re-run.' }

git tag -a $tag -m "NeoRadar $tag"
git push origin $tag
if ($LASTEXITCODE -ne 0) { Fail "git push origin $tag failed." }

$notesFile = Join-Path $env:TEMP ("neoradar-notes-" + [guid]::NewGuid().ToString('N') + '.md')
[IO.File]::WriteAllText($notesFile, $notes, (New-Object System.Text.UTF8Encoding($false)))
try {
    gh release create $tag $installer.FullName $signature $latestJson `
        --title "NeoRadar $tag" `
        --notes-file $notesFile `
        --verify-tag
    if ($LASTEXITCODE -ne 0) {
        Fail "gh release create failed; upload manually to https://github.com/$repo/releases/edit/$tag :`n  $($installer.FullName)`n  $signature`n  $latestJson"
    }
}
finally {
    Remove-Item $notesFile -Force -ErrorAction SilentlyContinue
}

Write-Host ''
Write-Host "Published : https://github.com/$repo/releases/tag/$tag"
Write-Host "Update    : https://github.com/$repo/releases/latest/download/latest.json"