# Absolut changelog

## 1.0.2

- **Saves import wording fixed**: save-transfer confirmations now use neutral wording. Import behavior is unchanged: the source folder is left untouched, the chosen saves are copied over, and any current saves are first moved to a `saves-backup-<time>` folder beside them.

## 1.0.1

- **Map drag calibrated**: left-click drag now pans the pause map with the hand at ~1:1 (measured live on this build). The ray-cast delta panned ~0px at Darner's scale and the raw pixel delta overshot ~3x, so drag uses the scaled pixel delta; the map stays where you leave it after release.
- **Edge pan removed**: pushing the mouse to a map edge no longer keeps the camera travelling. The map only moves while you drag with the left (or middle) button.
- **Mods & arabization stay external**: Absolut ships no built-in mod menu or arabization. Install Oden / the arabization with their own installers into this port folder (see README); verified live that they coexist with the built-in frame generation.

## 1.0.0

- **Frame generation fixed on RTX 20/30 cards**: the installer now enables true dynamic MFG (`[XeFG] DynamicMFG=true`) with your chosen multiplier as the ceiling. Previous builds wrote the DynamicMFG keys to the wrong section (silently ignored) and used `auto` values that resolve to the defaults (2x / dynamic off), so FG never came up at high multipliers on those cards. GTX cards keep the FSR FG route.
- **Map drag direction fixed**: dragging the pause map now follows the hand (right pans right, up pans up). This build's plane/heading signs inverted both delta paths, so the applied delta is negated; the edge pan uses the same corrected sign.
- **Ultrawide settling fixed**: the host no longer decides before the VI-Ultrawide patches have landed and falls back to a listed 16:9 size (black bars on 21:9/32:9). Settling now waits (bounded) for the patcher to write or declare failure, and unsupported builds fail fast with a clear `uw:` log line instead of timing out silently.
- **Map cursor follow fixed**: the mouse cursor ring on the pause map no longer stays pinned to the centre. The follow is now applied when the map update exits, after the title's own pad-cursor update, instead of at entry where it was overwritten every frame (drag and wheel zoom were unaffected and kept working). Dragging with the left (or middle) button still pans 1:1, and pushing the cursor to a map edge now keeps the camera travelling that way.
- **First-run injection wait**: the launcher now waits for the silent installer's completion marker before starting the engine (its bootloader exits instantly while the child installs in the background, which previously left fresh downloads without frame generation on the first launch).
- **Streaming pressure**: far streamed textures are no longer thinned when the card is merely over its (non-streamed) target while the streamed pool itself has room and nothing was refused — needless mip swaps that showed as flicker on some materials. Card pressure now counts only with the pool near-full, and lowering is no longer held back by card usage alone.
- **Signed auto-update fixed**: releases are now signed with the Absolut publisher key (the launcher previously embedded the upstream publisher key and could never verify Absolut releases). The signed manifest header is `# Absolut rzvo/absolut vX`. Note: 0.1.0 builds verify with the old key, so update to 1.0.0 manually once (one download from the release page); updates.verify normally from 1.0.0 onward.
- Version bump 0.1.0 -> 1.0.0 (engine and launcher).

Earlier version numbers belong to the upstream foundation. See the historical notes in the research archive.
