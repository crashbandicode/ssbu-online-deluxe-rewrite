# Media provenance

Where the images in [Screenshots](SCREENSHOTS.md) come from, including their
builds, source intervals and transforms.

**Edited demonstration clips (2026-12-27):** the ten README clips `overlay-cycle.mp4`, `settings-edit.mp4`, `privacy-shortcuts.mp4`, `oc-indicator.mp4`, `game-speed.mp4`, `fx-control-edit.mp4` and the four `toggles-*.mp4` now carry a value card and an enlarged inset drawn afterwards, with each value read from that frame of the film; the untouched films, which the tables below describe, are kept byte for byte as `*-original.mp4`.

## Online match strip (0.10.8 candidate, 2026-11-16 UTC)

**Eden LAN Online Quickplay.** `match-strip-0108-observer.mp4` (published as
`match-strip.mp4` until the [2026-11-29 re-shoot](#re-shot-online-clips-2026-11-29)),
`match-settings-strip.png` and `match-strip-closeup.png` come from one real
cross-PC LAN Online Quickplay match, Smash 13.0.5, with two Sephiroths.
They replace only the canonical match-strip trio. The old
offline trio remains byte-identical under `*-v070-offline` filenames.

- **Captured side:** XPS A, DIAG build `0.10.8-a4411607be20-1794789531`,
  source `a4411607be20a104bd992e0c2428288aa8b5d633`, NRO SHA-256
  `b1eee4062db3b8672d03f788ddf00e9f6965066ab1a2eff9b1faa6632fb929c6`.
- **Peer:** Yoga B, production build `0.10.8-a4411607be20-1794789468`,
  NRO SHA-256
  `0434620d4702b8a36104c3b150f1c8c325893d6d2f327eddf1bcb0de7585a226`.
  The DIAG capture demonstrates its UI; it does not substitute for production
  binary validation.
- **Eden:** released AppImage SHA-256
  `2f315fc4b7d9658afef84f4ba3cb80a3d0b33292eaef66a802ef837222a247b9`.
  Both profiles were muted; the GDB stub and Horizon-OC stand-in were on.
  The stand-in changes no console clock.
- **Source:** retained `runtime-counter-fix-1/evidence-a/out/m-match-a/`
  `media-normal100/`, capture metadata SHA-256
  `6c0c4e01d5c1519a96aef614d50d364c36860d61ac8dfa7f6fb7cc8cf025b947`.
  The source capture-start receipt is 2026-11-16 01:10:50.739152 UTC.
  Pair setup, input/action receipts, actual match reviews and full cleanup
  remain with that run.
- **Timing:** the recorder requested 3 seconds at 10 images/s but returned
  30 frames over 8.198065 seconds, with `timing_warning=true`. This is not a
  10 fps recording. The published GIF uses frames 0000–0012 and frame 0013
  only as its end boundary: source interval 0.286197–3.791105 seconds,
  3.504908 seconds in total. Variable GIF delays follow consecutive source
  timestamps, rounded cumulatively to 10 ms; the encoded length is 3.50 s
  (13 frames, roughly 3.7 captured images/s). Later source frames overlap
  the deliberate 92% throttle and are outside this trim.
- **Pixels:** the source is already 1280×720. The GIF uses only palette
  conversion, with no resizing, interpolation, compositing or repainted UI.
  The full PNG is a byte copy of frame 0010 (2.975024 s, `Game 100%`).
  The close-up is its lossless source-pixel crop `x=65,y=22,w=451,h=27`,
  with no enlargement.
- **Scope:** a real online strip with Opp and Game fields. Displayed values
  are emulator observations, not a Switch benchmark or a latency comparison.
  These assets do not claim a new offline reshoot or the cancelled SD wait
  and rematch validation pair.

| File | Size | Length | SHA-256 |
| --- | --- | --- | --- |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/c786cddfc3c15939d96808a2ecd09c5daae8aed2" aria-label="match-strip-0108-observer.mp4" autoplay muted loop playsinline controls></video> [Open the clip](media/match-strip-0108-observer.mp4) | 1280×720 | 3.50 s | `6eda06b6d1acdf14832e0236baf341f3ee69c34dc9d5990c8a61fc38feb06c48` |
| [match-settings-strip.png](media/match-settings-strip.png) | 1280×720 | still | `0315ca5b992c745069870e6019843cc12ad1b9445d321cfbf77dcbe41648ab5c` |
| [match-strip-closeup.png](media/match-strip-closeup.png) | 451×27 | still | `21dbae648123017e3e6deea2d51d821a3e61519e11a932d322d52853d3009bdc` |

Full source-frame hashes, action receipts, transform script, encoded delays,
output hashes and first/middle/last review pixels are retained in the
operator's evidence directory
`deluxe-gamespeed/match-strip-media-0108/` (`TRIM-ENCODING.json`,
`source/`, `trim_encode.py`, `review-final/`). The initial full-source encode
and its review are retained separately; the final trim is authoritative.

<a id="game-speed-observer"></a>

## Game-speed dip and recovery (same 0.10.8 candidate)

**Eden LAN Online Quickplay.** These additive assets (the clip is kept as
`game-speed-0108-observer.mp4` since the [2026-11-29 re-shoot](#re-shot-online-clips-2026-11-29)) use the same
2026-11-16 UTC paired run, XPS A DIAG build
`0.10.8-a4411607be20-1794789531` and Yoga B production peer identified
above. B was limited to 92%, then restored to 100%. The root reviewer
directly checked GIF first/middle/last as Game 100%, 93% (delay too low),
and 100%; the dip still reads 91% (delay too low).

- **Cuts:** normal100 frames 0004–0012, stable92 frames 0008–0016, then
  recover92 frames 0000–0008, each timed to its next captured frame.
  Setting actions and waits between the cuts are omitted; this is not a
  continuous recording of the speed-limit control action.
- **Encoding:** 1280×720 source geometry, 27 frames over 7.46 s, variable
  delays (maximum encoded cadence about 3.85 images/s). The source request
  for 10 images/s was not achieved. Palette conversion only; no crop,
  resize, interpolation, compositing or UI redraw.
- **Stills:** original PNG bytes from normal frame 0010, dip frame 0010
  and recovered frame 0008 (the GIF’s final frame), all 1280×720.
  The recovered frame was directly reviewed as Game 100%.
- **Evidence:** `deluxe-gamespeed/game-speed-media-0108/ENCODING.json`
  retains every selected frame, timestamp, hash and encoded delay;
  `VISUAL-REVIEW.json` binds the root’s pixel review. A rejected first
  encode that overlapped the next 80% throttle is retained externally.
  Action timestamps are also summarized in
  `match-strip-media-0108/SOURCE-ACTION-TIMELINE.json`.

| File | Length | SHA-256 |
| --- | --- | --- |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/165ffff3866d3792b5613a22f06c80cdeab74e49" aria-label="game-speed-0108-observer.mp4" autoplay muted loop playsinline controls></video> [Open the clip](media/game-speed-0108-observer.mp4) | 7.46 s | `be916ad8232ad1cb34cc40bb5974e89085fcdd99acfbbd46f4bc615805a48bf1` |
| [game-speed-normal.png](media/game-speed-normal.png) | still | `0315ca5b992c745069870e6019843cc12ad1b9445d321cfbf77dcbe41648ab5c` |
| [game-speed-dip.png](media/game-speed-dip.png) | still | `d2a6df8f87a8b7d233ddb8f5488b1a18cb64c736c6dde67fb71692cb6b232c18` |
| [game-speed-recovered.png](media/game-speed-recovered.png) | still | `f0e932d45152b6398ade82a3ff8fb3efd5726033cd209147f20f38025874067e` |

## Re-shot online clips (2026-11-29)

`match-strip.mp4` and `game-speed.mp4` were filmed again with the published
0.10.8 release. Both are cut from one continuous 33-second film of a live LAN
Online Quickplay battle; no UI is redrawn or composited. The clips of the
2026-11-16 diagnostic-build run described above are kept byte for byte as
`match-strip-0108-observer.mp4` and `game-speed-0108-observer.mp4`.

- **Build:** release NRO, build `0.10.8-e7720fd64c92-1794800172`, SHA-256
  `30cb25ddea78b2f14ec4da0c4a0306fb314eed7a4cafc3a29d17beca72770c33`, on both
  consoles. The run pinned that file and the copy in its input folder hashes
  to it. The profile's own plugin folder was removed with the run, so the
  loaded file was not hashed again afterwards.
- **Settings:** the shipped defaults with `platform=emulator` and
  `stealth=false` on both consoles (`config.ini` SHA-256
  `e2145a415625ed83a7660af1430fa73adfca57efbe0ab3f43a63960ac879fe36`).
- **Emulator:** Eden release `4c932bff04`, AppImage SHA-256
  `8693341198859f6ebd3abb860100139359c2283e5e27f57e944936b0a935e643`, muted,
  fullscreen at 1x on a private 1920×1080 display. Two Eden instances on one
  Ubuntu PC, joined through Eden's LAN play. Emulator observations, not a
  Switch benchmark.
- **Run:** `x3-xg-a-yoga-1` (the filmed console) and `x3-xg-b-yoga-1` (the
  peer), Smash 13.0.5. The film was taken from about 03:15:46 to 03:16:19 UTC.
  Two Sephiroths, on the same stage as the 2026-11-16 clips.
- **Other plugins loaded:** on the filmed console the operator's full card
  set of that day: TrainingRooms 0.2.0-rc.16, ARCropolis v4.1.1-patched.4 with
  the card's seven mod folders switched on, Smash Gamepad Overlay 0.5.0, a
  test bridge and 16 other plugins. The peer loads 17 plugins.
- **What was done:** Deluxe's strip is open from the start. The peer's Eden
  speed limit is 100 %, 92 % from film second 7.4 and 100 % again from 20.8,
  read back from the emulator each time. Both fighters get walk, jab and
  shield inputs throughout.
- **What the strip shows,** read in one frame per film second: `Game 100%` up
  to second 9; 94 % and 95 % at seconds 10 and 11; `(delay too low)` from
  second 12 to 22, with readings from 92 % to 97 % and 100 % at seconds 15
  and 17; `Game 100%` with the hint at second 22 and without it from second
  23. Between the sampled frames the field also reads 91 %, as
  `game-speed.mp4` shows about 9.7 s in. The release build logs no speed
  value, so these readings are from the picture only.
- **Capture:** the whole display at 60 frames/s. The film is 33.000 s long
  for a 33 s take (1,980 frames). Its seconds hold 55 to 60 distinct frames;
  the 55 is the first second, which neither clip uses. Eden's own game FPS on
  the filmed console read 59.97 to 60.10 right before and right after the
  take, not during it.
- **Not Deluxe, in frame:** the controller at the bottom centre of
  `match-strip.mp4` is drawn by the Smash Gamepad Overlay plugin.
  `game-speed.mp4` shows the upper left of the screen, where it is not in
  frame. None of the card's stage or fighter mods is in frame.
- **Encoding:** H.264, yuv420p, 60 frames/s, CRF 23, no audio, fast start.
  The film is full range; the clips are converted to limited range.

| File | Length | Film seconds | Frame | Distinct frames per film second | SHA-256 |
| --- | --- | --- | --- | --- | --- |
| `match-strip.mp4` | 6.00 s | 1.0–7.0 | whole screen, reduced to 1280×720 (Lanczos) | 59 60 60 60 60 60 | `fb05e0389da4c4ea98eaa9f70dcf153668b90dd152f2854de78b3f0e9aa3ace4` |
| `game-speed-original.mp4` | 15.00 s | 9.0–24.0 | upper left 1280×720 at the film's own pixels | 60 in seconds 9 to 14, then 59, 57, and 60 in seconds 17 to 23 | `b635e5575a903c0666d40582d59c966ab71cf7bfe0a21582f06402f976a1e020` |

The raw film, its receipts and the review frames are kept outside the
repository in the operator's evidence folder `phase23/refilm/`
(`shared/film-x3/takes/film-x2/` and `film-x2/review-online/`).

<a id="capture-identity"></a>

## Historical offline capture identity

The historical offline UI examples were captured on **2026-10-24** in an
isolated, muted
Eden profile on Ubuntu, running Smash **13.0.5**. They replace the older 0.5.0
UI examples. Four files are from a later session; see
[Horizon-OC indicator media](#horizon-oc-indicator-media-081-candidate-2026-10-27).

- **Deluxe:** the released 0.7.0 NRO, build `0.7.0-9a7f81ce1937-1792670948`,
  tag `v0.7.0`, SHA-256
  `2ff456161c52522c6881956d0ad3a5a037a1a3fc74c8757a1e3a7afe49012cae`.
- **FX Control companion:** the separate
  [FX Control](https://git.syntaxbyexample.com/intpa/ssbu-fx-control) plugin
  supplies the FX Control and Stages pages. This fixture uses its 0.2.1
  development build `0.2.1-0c0d7e62c9d0-dirty-1792682041`, NRO SHA-256
  `8bf2bdb451266feba0e57a6b6996aceaf334b9cf190add0e8219aa9d8e1efdd8`.
- **Eden:** the running binary reports commit
  `10bcd2d849843b146a79c61a21df615e1bdcfcde`, SHA-256
  `64cf47519891440f4a5adfe4d3dfeff180fa4d90b61eb424ee1550e2a3fc3004`. The
  checkout alongside it is a different revision, `39ed41e`, and is not
  substituted for the binary's identity.
- **Fixture settings:**
  - manual **LessLag**, `platform=emulator`, input buffer Auto;
  - `vanilla_plus=false`, so the post-match label reads `Vanilla*` rather than
    the default `Vanilla+*`;
  - Stealth and Streamer initially off;
  - all pages visible, graph performance view, hints on;
  - FX starts and ends with its fighter settings On.

  These are demonstration settings, **not the shipped defaults**.

### Ally recording check

A follow-up isolated Windows run on Ally used the same Deluxe and FX binaries.
Its native GIF recorder captured the Deluxe Settings window in a three-second
sample (29 frames, one dropped; the GIF retains the full three seconds). Those
samples stay in the external evidence: the published close-ups above retain
the sharper Ubuntu source pixels. Copied input macros were not replay-tested.

The Ally executable's SHA-256 is
`45af318c93cbc00a2794421ee884ffbcb9dbec75bbdbdeef27af30d61cd2cbad`.
Its package identity names `289c4684e705bbb3cb25b3a10b5a99b7f5adfb7e`, while
the live status reports `stable`; those identifiers are recorded separately.

## Historical offline scope

The 0.7.0/0.8.1 examples are offline emulator UI demonstrations:

- Displayed FPS and frame times belong to this fixture. They are not a Switch
  benchmark or an input-latency comparison.
- Not demonstrated: the online Opp summary, Auto's online `(Nf)` value and the
  console-only LLUltra resolution cycle.
- The revision-5 plugin status cells, first released in 0.8.0, are not in this
  0.7.0 binary.

No new console run is claimed.

## Historical offline encoding

- **Source and scaling:** the source display is **1920×1080**. Whole-screen
  PNGs and the Training/match GIFs are reduced to **1280×720**.
- **Crops:** window and strip close-ups keep source pixels. Menu GIFs are
  cropped from the private display.
- **Frame rate:** menu GIFs were recorded at **10 images/s**. The encoder
  drops repeated consecutive frames but keeps their display time, so a GIF
  can have fewer frames than its duration suggests.
- **No redrawing:** no UI is redrawn or composited into these captures.

Raw screenshots, recordings, input and status receipts, encoding metadata and
review frames are kept outside the repository in the operator's evidence
directory `deluxe-media-refresh-1024/`.

## Historical offline assets

These examples are shown in [Screenshots](SCREENSHOTS.md). The clips marked 0.10.8
(`overlay-cycle.mp4`, `settings-edit.mp4`, `privacy-shortcuts.mp4`, `oc-indicator.mp4`, `fx-control-edit.mp4`, `training-strip.mp4`) were re-shot on 2026-11-28
([below](#re-shot-clips-0108-release-2026-11-28)); `performance-window-oc.png` comes
from the Horizon-OC stand-in run described [below](#horizon-oc-indicator-media-081-candidate-2026-10-27).

| File | Size | Length | Shows |
| --- | --- | --- | --- |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/c918493de1911c233d0a1837780bf344a518d11b" aria-label="overlay-cycle-original.mp4" autoplay muted loop playsinline controls></video> [Open the clip](media/overlay-cycle-original.mp4) | 1280×720 | 11.5 s | L+R+Down page cycle (0.10.8, main menu) |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/cf51fc31f25f7d325bcdd763a5b8d617f6fa8f42" aria-label="settings-edit-original.mp4" autoplay muted loop playsinline controls></video> [Open the clip](media/settings-edit-original.mp4) | 1280×720 | 9.5 s | ZR-guarded NetLatency edit (0.10.8, Training, with the OC clock) |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/d162d2d44b6a12910d9a55c3b639f47f75ebbf24" aria-label="privacy-shortcuts-original.mp4" autoplay muted loop playsinline controls></video> [Open the clip](media/privacy-shortcuts-original.mp4) | 1280×720 | 13 s | L+R+X on the framed You-row icon: Stealth and Streamer (0.10.8, Training, with the OC clock) |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/53c7961fce22484fcd30027af651cb05f0d0eef2" aria-label="oc-indicator-original.mp4" autoplay muted loop playsinline controls></video> [Open the clip](media/oc-indicator-original.mp4) | 1280×720 | 14 s | L+R+X on the framed clock: always (white) and online (grey) (0.10.8, Training) |
| [performance-window-oc.png](media/performance-window-oc.png) | 300×336 | | Performance close-up, Clock row with `OC online: idle` (0.8.1) |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/f4c35348b2c251117c00f4cefe6ced4be20be067" aria-label="fx-control-edit-original.mp4" autoplay muted loop playsinline controls></video> [Open the clip](media/fx-control-edit-original.mp4) | 1280×720 | 7 s | Companion fighter-row edit (0.10.8 with FX Control 0.3.1, main menu) |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/f2f7673d64ea33b2130a6db235ab7edddf7962bd" aria-label="training-strip.mp4" autoplay muted loop playsinline controls></video> [Open the clip](media/training-strip.mp4) | 1280×720 | 6 s | Training with Settings open (0.10.8, whole screen, with two card mods in frame) |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/a487167ac11c3473f65aaa27468a0c6f079a236b" aria-label="match-strip-v070-offline.mp4" autoplay muted loop playsinline controls></video> [Open the clip](media/match-strip-v070-offline.mp4) | 1280×720 | 6 s | Match with the Settings strip |
| [main-menu.png](media/main-menu.png) | 1280×720 | | Main menu, window hidden |
| [settings-view.png](media/settings-view.png) | 1280×720 | | Settings page |
| [settings-window.png](media/settings-window.png) | 380×154 | | Settings close-up |
| [performance-view.png](media/performance-view.png) | 1280×720 | | Performance page |
| [window-options-window.png](media/window-options-window.png) | 380×174 | | Window Options close-up |
| [streamer-on.png](media/streamer-on.png) | 1280×720 | | Streamer and Stealth on |
| [debug-view.png](media/debug-view.png) | 1280×720 | | Debug on the main menu |
| [debug-window.png](media/debug-window.png) | 300×468 | | Debug close-up |
| [fx-control-view.png](media/fx-control-view.png) | 1280×720 | | Companion FX Control page |
| [fx-control-window.png](media/fx-control-window.png) | 380×258 | | FX Control close-up |
| [fx-stages-window.png](media/fx-stages-window.png) | 380×258 | | Companion Stages close-up |
| [training-css.png](media/training-css.png) | 1280×720 | | Training CSS, `You: LessLag \| Auto` |
| [smash-css-after-training.png](media/smash-css-after-training.png) | 1280×720 | | Ordinary CSS after Training |
| [debug-training.png](media/debug-training.png) | 1280×720 | | Debug in Training |
| [debug-window-training.png](media/debug-window-training.png) | 300×468 | | Training Debug close-up |
| [match-settings-strip-v070-offline.png](media/match-settings-strip-v070-offline.png) | 1280×720 | | Match, Settings strip |
| [match-strip-closeup-v070-offline.png](media/match-strip-closeup-v070-offline.png) | 376×42 | | Strip close-up |
| [match-performance.png](media/match-performance.png) | 1280×720 | | Match, Performance strip |
| [match-debug.png](media/match-debug.png) | 1280×720 | | Debug over the pause menu |
| [results-quit.png](media/results-quit.png) | 1280×720 | | No Contest after Quit |
| [smash-css-after-match.png](media/smash-css-after-match.png) | 1280×720 | | CSS after the match, `You: Vanilla* \| Auto` |

## Re-shot clips (0.10.8 release, 2026-11-28)

These clips replace earlier GIF conversions with films of the published 0.10.8 release.
Each is one continuous take; no UI is redrawn or composited.

- **Build:** release NRO, build `0.10.8-e7720fd64c92-1794800172`, SHA-256
  `30cb25ddea78b2f14ec4da0c4a0306fb314eed7a4cafc3a29d17beca72770c33` (equal to the release's
  `SHA256SUMS.txt`), hashed again in the run's own plugin folder before filming.
- **Emulator:** Eden, the operator's test build `20261117-d34ddcc9b733`, AppImage SHA-256 `e8dcc67326bdee93f1246e2696a5de36619aa4e5b618ab4329bcaec8af5d95bc`, muted,
  fullscreen at 1x on a private 1920×1080 display. Emulator observations, not a Switch benchmark.
- **Runs:** three boots on one Ubuntu PC on 2026-11-28, Smash 13.0.5: `filmx2-a-rc16-yoga-1` (Training, 11:05 to 11:28 UTC), `filmx2-b-rc16-yoga-1` (main menu only, 11:29 to 11:42 UTC) and, for `training-strip.mp4`, `filmx2-c-rc16-yoga-1` (Training, 22:19 to 22:27 UTC).
- **Other plugins loaded:** the operator's test lineup of that day: TrainingRooms 0.2.0-rc.16 (SHA-256 `4202036615033fcc3d80a4a252d6b269ded2677cbe2812442bfeab71fdf0d177`), ARCropolis v4.1.1-patched.4, a test bridge and 17 other plugins, without `libnro_hook`. TrainingRooms' own display panel was switched off for the Training takes. The third boot loads the operator's full card set instead: the same TrainingRooms and ARCropolis, Smash Gamepad Overlay 0.5.0 (SHA-256 `426b010844f51097bcc9160fd35a9d54179c4b2a20f58cf92b67b23f7f6c1fe0`), the test bridge and 16 other plugins, with the card's seven ARCropolis mod folders (585 files) switched on.
- **Horizon-OC:** all three boots load the test-only
  [hoc-standin](../tools/hoc-standin/README.md) (SHA-256
  `d0a3855eb07f056348d5cb7290c9bfe7a72b376d68d2902c0c08c9b030142b99`, built from this repository at
  `7415d81`) with `hoc_oc=online`, so the grey clock is drawn; no clock was changed.
- **Companion:** the two main-menu clips load FX Control 0.3.1 (SHA-256
  `08370081a6d5e4a5e413ad1f5b6abeed962c2b76ce105b97a4658b7cf872bf4b`). The game's own menu reacts to
  the same inputs behind the window: ZR opens and closes its Dashboard, which dims the menu.
- **Capture:** the whole display at 60 frames/s (MJPEG), inputs replayed from timed macros with the
  test bridge off. What Deluxe did in each take is read from its own `events.log` and `config.ini`.
- **Frame:** Deluxe's window is about 380 pixels wide on the 1080p display, so five clips below are a
  1280×720 window of the film at its own pixels (no scaling): the upper right in Training, the upper
  left on the main menu. `training-strip.mp4` is the whole display reduced to 1280×720 (Lanczos).
- **Card mods in frame:** `training-strip.mp4` shows two things that are not Deluxe. Its stage is
  the Cosmic Destination mod in place of Final Destination, and the Smash Gamepad Overlay plugin draws
  the controller at the bottom centre.
- **Encoding:** H.264, yuv420p, 60 frames/s, CRF 23, no audio, fast start.
- **Frame rate:** distinct frames in each second of the film, and the film's length against the
  capture's (1.00 means no frame was late).

| File | Length | Inputs in the take | Source | Frame | Distinct frames per second; length ratio | SHA-256 |
| --- | --- | --- | --- | --- | --- | --- |
| `overlay-cycle-original.mp4` | 11.50 s | L+R+Down from hidden through Settings, FX Control, Stages, Performance, Window Options, hidden | `x2-03-overlay-cycle` of `filmx2-b-rc16-yoga-1`, 0.5–12.0 s | upper left | 60; 1.000 | `24521faa1be7abb6c6869aea2df156395423187ecf5df6ea52e040a3a01cb73b` |
| `settings-edit-original.mp4` | 9.50 s | Down to NetLatency, ZR+Right (Auto to 0), ZR+Left (Auto), Up to You | `x2-02-settings-edit` of `filmx2-a-rc16-yoga-1`, 1.0–10.5 s | upper right | 60 in the cut; 1.003 | `975467c0a61f6e56d584bf1776c1aa085e76f86df83b3b1bef100937233bae1c` |
| `privacy-shortcuts-original.mp4` | 13.00 s | L+R+X (Stealth off), ZR+Right, L+R+X twice (Streamer on, off), ZR+Left, L+R+X (Stealth on) | `x2-05-you-modes` of `filmx2-a-rc16-yoga-1`, 1.0–14.0 s | upper right | 60; 1.002 | `7e2799c0e6b11b3aecda3e514b755a3456ee4ea1826096a923e45c80d77ed091` |
| `oc-indicator-original.mp4` | 14.00 s | ZR+Right twice to the clock, L+R+X (always), L+R+X (online), ZR+Left twice | `x2-06-oc-clock` of `filmx2-a-rc16-yoga-1`, 1.0–15.0 s | upper right | 57 to 60; 1.002 | `579e4edbbded6077da1cd49128fddc65e72446981b1a84fea26fbffd928cf059` |
| `fx-control-edit-original.mp4` | 7.00 s | ZR+Right three times on Captain Falcon: Off, Reduced, On | `x2-04-fx-control-edit` of `filmx2-b-rc16-yoga-1`, 0.5–7.5 s | upper left | 60; 1.001 | `18b579e706d6188b8b5748ea1542634609a8a47fdfa056be0d62cf8fc0b8e18d` |
| `training-strip.mp4` | 6.00 s | none on Deluxe: Settings stays open while Player 1 walks right, jabs twice and walks left | `x2-01-training-strip` of `filmx2-c-rc16-yoga-1`, 1.0–7.0 s | whole screen, reduced | 59 to 60 (60 in the cut); 1.004 | `295ccfb226fdd703fdb0711826948c8b61069d56b17f84f286e41dbc130b3615` |

Raw takes, receipts and review frames are kept outside the repository in the operator's evidence folder `phase23/refilm/film-x2/`.

## Horizon-OC indicator media (0.8.1 candidate, 2026-10-27)

`settings-edit.mp4`, `privacy-shortcuts.mp4`, `oc-indicator.mp4` and
`performance-window-oc.png` replace or extend the 0.7.0 set so the Horizon-OC
clock is visible. The three clips were re-shot on the 0.10.8 release on 2026-11-28
([above](#re-shot-clips-0108-release-2026-11-28)); this section is the provenance of the
PNG and of the earlier clips. Eden cannot run Horizon-OC, so the test-only
[hoc-standin](../tools/hoc-standin/README.md) registered `hoc:clk` and answered
protocol v1; Deluxe's client, gate and drawing are real, no clock was changed,
and the Clock row's MHz is the emulator host's CPU.

- **Emulator:** Eden GIF build `9a5d704c9c` (release AppImage `c3fc1b3c…`),
  muted, fullscreen 1920×1080 on a private headless display, isolated copy of
  the `acceptance-fable` profile (protected files verified unchanged).
- **Plugins:** ARCropolis, Deluxe and the stand-in only. The GIFs use Deluxe
  build `0.8.0-93b4d7c27f56-1793139771`; the Performance close-up uses
  `0.8.0-ac503c0c48e7-1793140514`, which adds only the Performance wrap.
- **Settings:** the 0.7.0 media fixture INI (manual LessLag, emulator, Stealth
  and Streamer off, Vanilla+ off) plus `hoc_oc=online`.
- **Scene:** Training, Link against a CPU Bayonetta. ZR, X, Y and the D-pad
  move only the fighters there, so the crop stays readable; the 0.7.0 clips
  were on the main menu, where ZR opens the sidebar.
- **Capture:** the same timed input jobs as 0.7.0 (`privacy-shortcuts`,
  `settings-edit`) plus `oc-indicator`, 10 s at 10 images/s. Frames are Eden
  window screenshots (the skill's `capture_eden.py` method), because X11 screen
  capture returned only black on this host's headless display. The largest gap
  between frames was 0.28 s.
- **Encoding:** `record-ui-demo` `gif_tool.py frames`, crop `1440,0,480,200`
  (the window sits top right in Training), 10 frames/s, source pixels, 480 wide.

Evidence (receipts, raw frames, review sheets, stand-in and Deluxe logs) is in
the operator's evidence directory `horizon-oc-game-aware-tangent-20261027/eden-media/`.

## Historical media and diagrams

These are kept unchanged and are not part of the 0.7.0 UI session.

- **Latency clips:** the four Sephiroth clips `latency-*-v052.mp4` and
  `latency-llultra-later.mp4`, shown in the README, belong to the 0.5.2
  synthetic-input experiment in [Latency methodology](LATENCY_METHODOLOGY.md).
  The three 0.10.8 screen films `latency-vanilla.mp4`, `latency-lesslag.mp4`
  and `latency-llultra.mp4` are shown in its
  [0.10.8 section](LATENCY_METHODOLOGY.md#films-0108).
- **Feature-toggle comparisons:** the two `toggles-css-perf-*.png` images and
  the four 0.5.3 clips, now named `toggles-*-v053.mp4`, keep their original
  comparison scope in [Emulator method](EMULATOR_METHOD.md). The four current
  `toggles-*.mp4` clips were re-shot on the 0.10.8 release on 2026-11-29; their
  runs, quota, numbers and hashes are in
  [Emulator method](EMULATOR_METHOD.md#re-shot-clips-2026-11-29).
- **Diagrams:** the ten SVGs are conceptual illustrations, used in the
  [README](../README.md), [Controls](CONTROLS.md), [Rendering](RENDERING.md)
  and [LessLag and LLUltra](LESSLAG_LLULTRA.md).
  [privacy-indicators.svg](privacy-indicators.svg) and
  [oc-indicators.svg](oc-indicators.svg) (0.8.1, the Horizon-OC clock) redraw
  source geometry and are **not screenshots**.

None of these retained assets is relabeled as a new Switch measurement.
