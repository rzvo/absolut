# Absolut Port v0.1.0

First Absolut release: an Arabic RTL port built on the Vodka lineage, with the Absolut
(dark + Absolut blue) identity, the redesigned F10 menu, and working mouse
control everywhere.

## Downloads

- **Port (required, complete)**: `absolut-port-v0.1.0.zip` — `absolut-launcher.exe` +
  `absolut.exe` + the frame-generation installer (`absolut-silent.exe`, injected
  automatically on first Play) + runtime folders. One download is all you need:
  unzip fully into one folder, open the launcher, pick your game folder, press
  Play (Arabic UI: «لعب»). The original standalone 9yyv Frame Generator is
  unchanged and remains available as-is for the previous port.
- `absolut-win64.zip` — auto-update asset (downloaded by the launcher itself
  via the update banner; not a manual download).
- `SHA256SUMS.txt` — checksums for the assets above.

SHA-256:

```
4c63f03e3878e9a877407ccab54e95daac382890b7dd01428d8c5caad27ebe68  absolut-port-v0.1.0.zip
83e1b24b930b4b2a0840f0122634bdc361dba9ebbb75039b3abcc7ccc22a0f53  absolut-win64.zip (auto-update asset)
77fcb12ed37d8994010ad89cf5c39d5b85e5703c2d9452a26f23cf0f22b97435  Absolut Generate.exe
```

## Highlights

- **Map mouse fixed**: wheel zooms and drag pans the pause/full map through
  the game's own map camera (two build-specific blockers found and fixed).
- **F10 redesign**: floating panel at ~92% of the screen, title row with a
  centered Restart Game pill, Picture/Untested/Controls pill tabs
  (Left/Right + Enter, or click), Absolut-blue identity shared with F9 —
  the two panels sit side by side without overlapping.
- **DLAA on Series S too**: the launcher no longer hides Native/DLAA on
  Series S; the engine still gates it on enlarged render pools and falls
  back to Quality when they are not ready.
- **Reflex 2 Frame Warp**: `nvngx_latewarp.dll` (v310.7.0, from THE FINALS
  via Steam) ships in `streamline/`; enable it in F10 → Picture. Off by
  default (experimental) and measured working ("Reflex 2 ready" in F9).
- **RTX 20/30 frame generation**: the installer mirrors the proven dynamic
  DLSS-G configuration (`InterpolationCount=auto`, `DynamicMFG=auto`);
  GTX cards fall back to FSR FG.
- **Updates**: the launcher checks for a new release at startup and shows a
  banner; Update downloads `absolut-win64.zip`, verifies its SHA-256, and
  restarts. Your settings and saves are preserved. Stop now also closes
  the game after an in-game Restart Game, with no console flashes.
- **8 GB cards**: frame generation above 2x saturates VRAM (black flicker on
  logos/foliage, `eWarnOutOfVRAM` warnings) — measured on an RTX 4060;
  2x is the safe ceiling there.
- Frame-rate cap up to 240, optional intro skip (off by default), nominal
  VRAM display (8GB/12GB…).

## Credits

Built on the Vodka lineage — foundation credit to Skuza and Vodka.
Frame-generation layer built on OptiScaler (GPL-3.0). See `NOTICE.md`.
