# Absolut Port v1.0.1

Update release: pause-map drag calibrated to follow the hand 1:1, edge pan
removed. Easiest update:
open the launcher from 1.0.0 — it banners "update available", one click
downloads, verifies the signed checksum, replaces itself, and restarts.
Manual download below works too. `v1.0.0` and `v0.1.0` stay up as-is.

## Downloads

- **Port (required, complete)**: `absolut-port-v1.0.1.zip` — `absolut-launcher.exe` +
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
cfd53bfd1709859df762db6fa0851708b6427aa408fa92c50a7a559577c2b6b1  absolut-port-v1.0.1.zip
982a23504da58e09376b850774b9e2f91e3e8373f2cb7ea8d4d22ee7481775be  absolut-win64.zip (auto-update asset)
```

## What's fixed in 1.0.1

- **Map drag calibrated**: left-click drag on the pause map now pans with
  the hand at ~1:1 and the map stays where you leave it. Measured live on
  this build: the ray-cast delta panned ~0px at the inherited scale while
  the raw pixel delta overshot ~3x, so drag uses the scaled pixel delta
  (567px hand drag -> ~560px pan at city zoom).
- **Edge pan removed**: pushing the mouse to a map edge no longer keeps
  the camera travelling. The map only moves while you drag with the left
  (or middle) button.
- **Mods & arabization stay external**: Absolut ships no built-in mod menu
  or arabization — install Oden / the arabization with their own
  installers into this port folder (see README). Verified live that they
  coexist with the built-in frame generation (FG active with the Oden and
  arabic loaders present). The 9yyv Generate tool (separate download)
  recognizes `absolut.exe` natively and leaves `absolut-fg\` untouched.
- Also includes everything from 1.0.0: RTX 20/30 dynamic FG fix, map
  cursor follow, ultrawide settling, first-run injection wait, streaming
  pressure fix, and signed auto-update.

## Credits

Frame-generation layer built on OptiScaler (GPL-3.0). See `NOTICE.md`.
