# NeoRadar brand assets

The icon set is original artwork for NeoRadar. It does not reuse the ApeRadar
monkey/captain mascot or any ApeRadar image file. These assets are part of this
repository and covered by its MIT license (Copyright (c) 2026 NeoRadar
contributors).

## Concept

- **N monogram** — the NeoRadar initial, drawn as a single silhouette.
- **Radar scope** — cyan/blue rings and bearing ticks; the amber diagonal is the
  active radar beam. The small amber/cyan dots are contacts.
- **Palette** — matches the app shell: `#0A0E13` background, `#E8EEF6` ivory,
  `#F2B35C` action accent, `#5AA7FF`/`#7DE9F3` ally/radar blue.
- **Small sizes** — `neoradar-mark-small.svg` uses a thicker ring, fewer rings
  and a larger N so the mark survives the 44/50 px Start-menu and taskbar sizes.
- **Wide tile** — the mark plus the `NeoRadar` wordmark and
  `WOWS BATTLE COMPANION` tagline.

## Sources

| File | Purpose |
| --- | --- |
| `neoradar-mark.svg` | Full-detail square mark (310, 150, 128–256 px) |
| `neoradar-mark-small.svg` | Simplified mark (44/50 px, multi-size ICO) |
| `neoradar-wide.svg` | 310×150 wide tile |
| `render-icons.ps1` | Rasterizes the SVGs into the files below |

Generated files:

- `packaging/Assets/Square310x310Logo.png`
- `packaging/Assets/Square150x150Logo.png`
- `packaging/Assets/Square44x44Logo.png`
- `packaging/Assets/StoreLogo.png`
- `packaging/Assets/Wide310x150Logo.png`
- `apps/desktop/src-tauri/icons/icon.ico` (16, 20, 24, 32, 40, 48, 64, 128, 256)

## Regenerate

From the repository root (requires Microsoft Edge and Python + Pillow):

```powershell
pwsh -NoProfile -File .\packaging\brand\render-icons.ps1
```

The script uses headless Edge to render the SVG sources at 1024 px (or 1240×600
for the wide tile), downsamples with Pillow/LANCZOS, and writes the MSIX assets
and the multi-resolution `.ico`. The generated PNG/ICO files are committed, so a
normal build does not need Edge or Pillow.

The wide tile's wordmark uses Segoe UI Variable Display/Segoe UI. The PNG is
static; runtime machines do not need the font.
