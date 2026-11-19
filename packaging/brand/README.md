# NeoRadar brand assets

The icon is original artwork for NeoRadar. It does not reuse the ApeRadar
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
  and a larger N so the mark survives 16–48 px taskbar, installer and shortcut
  sizes.

## Sources

| File | Purpose |
| --- | --- |
| `neoradar-mark.svg` | Full-detail square mark (brand reference / future large art) |
| `neoradar-mark-small.svg` | Simplified mark used for the multi-size application icon |
| `render-icons.ps1` | Rasterizes the small mark into `apps/desktop/src-tauri/icons/icon.ico` |

Generated file:

- `apps/desktop/src-tauri/icons/icon.ico` (16, 20, 24, 32, 40, 48, 64, 128, 256)

Tauri NSIS uses this `.ico` for the installer, shortcuts and the executable; there
are no MSIX tile PNGs in the repository anymore.

## Regenerate

From the repository root (requires Microsoft Edge and Python + Pillow):

```powershell
pwsh -NoProfile -File .\packaging\brand\render-icons.ps1
```

The script uses headless Edge to render `neoradar-mark-small.svg` at 1024 px,
downsamples with Pillow/LANCZOS, and writes the multi-resolution `.ico`. The
generated `.ico` is committed, so a normal build does not need Edge or Pillow.
