# NeoRadar brand assets

The icon is original artwork for NeoRadar. It does not reuse the ApeRadar
monkey/captain mascot or any ApeRadar image file. These assets are part of this
repository and covered by its MIT license (Copyright (c) 2026 NeoRadar
contributors).

## Concept: Sonar

The selected mark is a sonar/bearing scope rather than a letter:

- a dotted outer bearing ring and two range rings;
- a cyan sweep beam from the central diamond;
- an amber target bracket and target dot;
- red/cyan contacts for hostile and neutral returns;
- a small bottom bearing tick.

The central diamond is also used, reduced, in the app title bar.

## Sources

| File | Purpose |
| --- | --- |
| `neoradar-sonar.svg` | Full-detail 1024 px sonar scope used for 128/256 px icon frames |
| `neoradar-sonar-small.svg` | Higher-contrast, simplified scope used for 16–64 px icon frames |
| `render-icons.ps1` | Renders both SVGs and assembles the multi-resolution ICO |

Generated file:

- `apps/desktop/src-tauri/icons/icon.ico` (16, 20, 24, 32, 40, 48, 64, 128, 256)
- `apps/desktop/public/app-icon.png` (64 px preview used by the title bar; same artwork as the small ICO frames)

Tauri NSIS uses this `.ico` for the installer, shortcuts and the executable.
There are no MSIX tile PNGs in the repository.

## Regenerate

From the repository root (requires Microsoft Edge and Python + Pillow):

```powershell
pwsh -NoProfile -File .\assets\brand\render-icons.ps1
```

The script renders the two SVG variants at 1024 px, resizes them with
Pillow/LANCZOS, and writes a mixed-frame ICO: the simplified mark for
16–64 px and the full mark for 128/256 px. The generated `.ico` is committed, so
a normal build does not need Edge or Pillow.
