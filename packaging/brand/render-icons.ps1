param(
    [string]$EdgePath = '',
    [string]$PythonPath = ''
)

$ErrorActionPreference = 'Stop'
$brandDir = $PSScriptRoot
$root = Split-Path -Parent (Split-Path -Parent $brandDir)
$iconsDir = Join-Path $root 'apps\desktop\src-tauri\icons'
$tmp = Join-Path $env:TEMP ('neoradar-brand-' + [guid]::NewGuid().ToString('N'))

function Resolve-Edge {
    if ($EdgePath) {
        if (-not (Test-Path $EdgePath)) { throw "Edge not found: $EdgePath" }
        return $EdgePath
    }
    $candidates = @(
        (Join-Path ${env:ProgramFiles(x86)} 'Microsoft\Edge\Application\msedge.exe'),
        (Join-Path $env:ProgramFiles 'Microsoft\Edge\Application\msedge.exe'),
        (Join-Path $env:LOCALAPPDATA 'Microsoft\Edge\Application\msedge.exe')
    )
    foreach ($candidate in $candidates) {
        if (Test-Path $candidate) { return $candidate }
    }
    throw 'Microsoft Edge was not found. Pass -EdgePath.'
}

function Resolve-Python {
    if ($PythonPath) {
        if (-not (Test-Path $PythonPath)) { throw "Python not found: $PythonPath" }
        return $PythonPath
    }
    $command = Get-Command python -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    $fallback = Join-Path $env:LOCALAPPDATA 'Programs\Python\Python313\python.exe'
    if (Test-Path $fallback) { return $fallback }
    throw 'Python with Pillow was not found. Pass -PythonPath.'
}

function Render-Svg {
    param(
        [string]$SvgPath,
        [int]$Width,
        [int]$Height,
        [string]$OutputPath
    )
    $htmlPath = Join-Path (Split-Path -Parent $SvgPath) ('.render-' + [guid]::NewGuid().ToString('N') + '.html')
    $svgName = Split-Path -Leaf $SvgPath
    $html = @"
<!doctype html><meta charset="utf-8"><style>
html,body{margin:0;width:100%;height:100%;background:transparent;overflow:hidden}
img{display:block;width:100vw;height:100vh;object-fit:contain}
</style><img src="$svgName">
"@
    Set-Content -Path $htmlPath -Value $html -Encoding UTF8
    try {
        $profile = Join-Path $tmp ('edge-' + [guid]::NewGuid().ToString('N'))
        & $edge --headless=new --disable-gpu --hide-scrollbars --no-first-run --force-device-scale-factor=1 `
            --window-size="$Width,$Height" --default-background-color=00000000 `
            --user-data-dir="$profile" --screenshot="$OutputPath" ([uri]$htmlPath).AbsoluteUri 2>&1 | Out-Null
        if (-not (Test-Path $OutputPath)) {
            throw "Edge did not produce $OutputPath"
        }
    }
    finally {
        Remove-Item $htmlPath -Force -ErrorAction SilentlyContinue
    }
}

New-Item -ItemType Directory -Force $iconsDir, $tmp | Out-Null
$edge = Resolve-Edge
$python = Resolve-Python

$icoScript = Join-Path $tmp 'make_ico.py'
@'
import sys
from PIL import Image

src, dst = sys.argv[1], sys.argv[2]
image = Image.open(src).convert('RGBA')
sizes = [(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (128, 128), (256, 256)]
image.resize((256, 256), Image.LANCZOS).save(dst, format='ICO', sizes=sizes)
'@ | Set-Content -Path $icoScript -Encoding UTF8

try {
    # NSIS uses the multi-size app icon; the small mark stays readable down to 16 px.
    $smallRender = Join-Path $tmp 'mark-small.png'
    Render-Svg -SvgPath (Join-Path $brandDir 'neoradar-mark-small.svg') -Width 1024 -Height 1024 -OutputPath $smallRender

    $icoPath = Join-Path $iconsDir 'icon.ico'
    & $python $icoScript $smallRender $icoPath
    if ($LASTEXITCODE -ne 0) { throw "Failed to write $icoPath" }

    "icon   icon.ico  $((Get-Item $icoPath).Length) bytes"
}
finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
