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
import io
import struct
import sys
from PIL import Image

full_src, small_src, dst, preview_dst = (
    sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4],
)
sizes = [
    (16, 'small'), (20, 'small'), (24, 'small'), (32, 'small'),
    (40, 'small'), (48, 'small'), (64, 'small'), (128, 'full'), (256, 'full'),
]
frames = []
for size, variant in sizes:
    image = Image.open(full_src if variant == 'full' else small_src).convert('RGBA')
    image = image.resize((size, size), Image.LANCZOS)
    buffer = io.BytesIO()
    image.save(buffer, format='PNG')
    frames.append((size, buffer.getvalue()))

output = bytearray()
output += struct.pack('<HHH', 0, 1, len(frames))
offset = 6 + 16 * len(frames)
entries = bytearray()
for size, payload in frames:
    entries += struct.pack(
        '<BBBBHHII',
        0 if size == 256 else size,
        0 if size == 256 else size,
        0, 0, 1, 32, len(payload), offset,
    )
    offset += len(payload)
output += entries
for _, payload in frames:
    output += payload
with open(dst, 'wb') as handle:
    handle.write(output)

preview = Image.open(small_src).convert('RGBA').resize((64, 64), Image.LANCZOS)
preview.save(preview_dst, format='PNG')
'@ | Set-Content -Path $icoScript -Encoding UTF8

try {
    $fullRender = Join-Path $tmp 'sonar-full.png'
    $smallRender = Join-Path $tmp 'sonar-small.png'
    Render-Svg -SvgPath (Join-Path $brandDir 'neoradar-sonar.svg') -Width 1024 -Height 1024 -OutputPath $fullRender
    Render-Svg -SvgPath (Join-Path $brandDir 'neoradar-sonar-small.svg') -Width 1024 -Height 1024 -OutputPath $smallRender

    $icoPath = Join-Path $iconsDir 'icon.ico'
    $previewPath = Join-Path $root 'apps\desktop\public\app-icon.png'
    & $python $icoScript $fullRender $smallRender $icoPath $previewPath
    if ($LASTEXITCODE -ne 0) { throw "Failed to write $icoPath" }

    "icon   icon.ico  $((Get-Item $icoPath).Length) bytes"
    "icon   app-icon.png  $((Get-Item $previewPath).Length) bytes"
}
finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
