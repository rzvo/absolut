# Absolut Port v1.0.2

Update release: save-transfer confirmations now use neutral wording.
Easiest update: open the launcher from 1.0.1 — it banners "update
available", one click downloads, verifies the signed checksum, replaces
itself, and restarts. Manual download below works too. `v1.0.1`,
`v1.0.0`, and `v0.1.0` stay up as-is.

## Downloads

- **Port (required, complete)**: `absolut-port-v1.0.2.zip` — `absolut-launcher.exe` +
  `absolut.exe` + the frame-generation installer (`absolut-silent.exe`, injected
  automatically on first Play) + runtime folders. One download is all you need:
  unzip fully into one folder, open the launcher, pick your game folder, press
  Play (Arabic UI: «لعب»). The original standalone 9yyv Frame Generator remains
  available as-is for the previous port.
- `absolut-win64.zip` — auto-update asset (downloaded by the launcher itself
  via the update banner; not a manual download).
- `SHA256SUMS.txt` — signed checksum manifest (Absolut publisher signature).

SHA-256:

```
d75f5174b05f727b37f63a0ec369ccd3a17288316c73d8f90d2cda979322cba5  absolut-port-v1.0.2.zip
8f4316ad15a8122033cfd97628e7f392311d67aa42c0b7b3c47614d4dcbb8a5f  absolut-win64.zip (auto-update asset)
```

## What's fixed in 1.0.2

- **Saves import wording fixed**: save-transfer confirmations now use
  neutral wording. Import behavior is unchanged: the source folder is
  left untouched, the chosen saves are copied over, and any current
  saves are first moved to a `saves-backup-<time>` folder beside them.
- Also includes everything from 1.0.1: pause-map drag calibrated to
  follow the hand 1:1 (stays where you leave it), edge pan removed
  (the map only moves while dragging with the left or middle button),
  and mods/arabization staying external — install them with their own
  installers into this port folder (see README); verified live that
  they coexist with the built-in frame generation.
- Also includes everything from 1.0.0: RTX 20/30 dynamic FG fix, map
  cursor follow, ultrawide settling, first-run injection wait, streaming
  pressure fix, and signed auto-update.

## Credits

Frame-generation layer built on OptiScaler (GPL-3.0). See `NOTICE.md`.
