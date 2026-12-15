# Absolut Port v1.0.0

Update release: frame generation on RTX 20/30 cards fixed, map cursor
follow and drag direction fixed, ultrawide settling fixed, and signed
auto-update now works with the Absolut publisher key. `v0.1.0` stays up
as-is.

## Downloads

- **Port (required, complete)**: `absolut-port-v1.0.0.zip` — `absolut-launcher.exe` +
  `absolut.exe` + the frame-generation installer (`absolut-silent.exe`, injected
  automatically on first Play) + runtime folders. One download is all you need:
  unzip fully into one folder, open the launcher, pick your game folder, press
  Play (Arabic UI: «لعب»). The original standalone 9yyv Frame Generator is
  unchanged and remains available as-is for the previous port.
- `absolut-win64.zip` — auto-update asset (downloaded by the launcher itself
  via the update banner; not a manual download).
- `SHA256SUMS.txt` — signed checksum manifest (Absolut publisher signature).

SHA-256:

```
57c9519ed1d35c8c67290a10aeb529009043272268ac4b5c6efd9bb660c01f07  absolut-port-v1.0.0.zip
0b89f681f3d753fa3f1e00117581a595cb37e71dfdf5d1c5bbb8e602199dbc89  absolut-win64.zip (auto-update asset)
```

## What's fixed in 1.0.0

- **RTX 20/30 frame generation**: the installer now enables true dynamic MFG
  (`[XeFG] DynamicMFG=true`) with your chosen multiplier as the ceiling.
  Earlier builds wrote the DynamicMFG keys to the wrong section (silently
  ignored) and used `auto` values that resolve to 2x / dynamic off, so FG
  never came up at high multipliers on those cards. GTX cards fall back to
  FSR FG.
- **Map cursor and drag direction**: the mouse ring on the pause map now
  follows the mouse (applied on update exit, after the title's own
  pad-cursor update), drag follows the hand in the correct direction
  (right pans right, up pans up — this build's signs inverted both delta
  paths), and pushing the cursor to a map edge keeps the camera travelling
  that way.
- **Ultrawide settling**: the host no longer decides before the VI-Ultrawide
  patches land and falls back to a listed 16:9 size with black bars.
  Settling now waits (bounded) for the patcher to write or declare failure,
  and unsupported builds fail fast with a clear `uw:` log line. If your build
  is still pillarboxed, check the log: an unsupported game version can be
  allowed with `ignore_gamever = true` in `ultrawide\uw-options.ini` (every
  patch byte is still verified first).
- **First-run injection wait**: fixed frame generation missing on fresh
  downloads. The silent installer's bootloader exits instantly while its
  child keeps installing in the background, so the launcher used to start
  the engine before `dxgi.dll` landed. It now waits for the installer's own
  completion marker (bounded) before launching.
- **Streaming pressure**: far streamed textures are no longer thinned when
  the card is merely over its (non-streamed) target while the streamed pool
  itself has room and nothing was refused — needless mip swaps that showed
  as flicker on some cloth/pole/roof materials.
- **Absolut Menu (F7)**: our own quick menu, toggled from the launcher
  before you play (أدوات Absolut cluster: المود منيو / التعريب). It opens
  with F7 in our black/blue identity, separate from F10 settings, and is
  completely inert when the launcher toggle is off.
- **تعريب Absolut**: an in-port arabization section (Play tab): scope
  (off / menus only / dialogues only / both), font (seven bundled OFL
  Arabic families, each previewed in its own font), and font size. Menus
  scope applies to the launcher UI immediately; the choice is also passed
  to the engine for its surfaces.
- **Mods & arabization install location**: loaders (Oden, arabization) must be
  installed into the Absolut port folder beside `absolut.exe` — native mods go
  in `mods\` there, and the Oden/arabization installers should get the Absolut
  folder. Installing only into the game folder does not load, because the host
  searches its own folder first.
- **Signed auto-update**: releases are signed with the Absolut publisher key
  and verified by the launcher before anything is replaced (the 0.1.0 build
  embedded the upstream publisher key, so it cannot verify Absolut releases —
  update to 1.0.0 manually once; verification works normally from 1.0.0 on).
- Also includes everything from 0.1.0: map wheel zoom/drag, the redesigned
  F10 menu, DLAA on Series S, Reflex 2 Frame Warp, the 8 GB VRAM guidance
  (2x ceiling), and the silent Stop sweep.

## Credits

Built on the Vodka lineage — foundation credit to Skuza and Vodka.
Frame-generation layer built on OptiScaler (GPL-3.0). See `NOTICE.md`.
