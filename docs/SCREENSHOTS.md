# Screenshots

A short visual tour of the Deluxe window. The two online clips (match strip and game speed)
were filmed on **2026-11-29 UTC** with the 0.10.8 release
(`0.10.8-e7720fd64c92-1794800172`) in a real paired LAN Online Quickplay match in
**Eden**, at 60 frames/s. The online stills were captured on 2026-11-16 UTC with the
diagnostic build `0.10.8-a4411607be20-1794789531` in an earlier match of the same kind.
None of this is an FPS benchmark.

Six offline clips show Deluxe 0.10.8. The Training clip is the whole screen reduced to
1280×720; the other five are 1280×720 crops. Overlay cycle and FX Control
show the upper-left corner of the main menu. NetLatency, privacy shortcuts and the
OC indicator show the upper-right corner in Training; Player 1 stands at its left
edge, mostly outside the frame. The remaining offline stills
are older captures, most from 0.7.0 on 2026-10-24, with demonstration settings
(manual LessLag, `platform=emulator`, `vanilla_plus=false`).
The Performance clock still comes from the 0.8.1-candidate session. The original
offline match-strip trio is preserved below. Builds, encoding and scope are
in [Media provenance](MEDIA_PROVENANCE.md); every control is in
[Controls](CONTROLS.md).

## Open and cycle the window

The window has a few pages, and one chord steps through them.

1. Hold **L+R** and tap **D-pad Down** to open Settings.
2. Keep L+R held and tap Down again for each next page: Settings → FX Control →
   Stages → Performance → Window Options → hidden.
3. Debug is separate: **L+R+Plus** (or Minus) opens and hides it. Since
   0.10.5 (not released yet) only with `debug_view=on` in `config.ini`; it is
   off by default.

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/c918493de1911c233d0a1837780bf344a518d11b" aria-label="Cycling the window pages with L+R+Down" autoplay muted loop playsinline controls></video> [Open the clip](media/overlay-cycle.mp4)

FX Control and Stages are pages of the companion plugin, not Deluxe; without a
plugin the cycle is Settings → Performance → Window Options → hidden.

## Change a setting

Values change only while **ZR** is held, so a stray D-pad press, a taunt or menu
navigation cannot change a setting.

1. On Settings, press **Down** to select NetLatency.
2. Hold **ZR** and press **Right**: Auto becomes `< 0 >`.
3. Hold **ZR** and press **Left** to restore Auto; release ZR, then **Up**
   returns to You (since 0.10.5 Up and Down move nothing while ZR, ZL, L or R
   is held).

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/cf51fc31f25f7d325bcdd763a5b8d617f6fa8f42" aria-label="Editing NetLatency with the ZR guard" autoplay muted loop playsinline controls></video> [Open the clip](media/settings-edit.mp4)

Inputs also reach the game: in Training ZR shields and Up/Down taunt. The clip
shows the upper right of the screen at its own pixels; Player 1 stands at its
left edge, mostly outside the frame. The grey clock after the privacy icons is
there because the Horizon-OC stand-in is loaded (see below); the clip is from
the 0.10.8 release.

## Stealth, Streamer and OC

The player modes are icons on the You row. Since 0.9.0 one control serves all
of them:

1. Select **You**, the first Settings row.
2. Hold **ZR** and press **Left/Right** to move the light-blue frame to the
   eye (Stealth), the TV (Streamer) or, with the Horizon-OC fork, the clock.
3. Press **L+R+X** to toggle the framed mode. The eye closes for Stealth and
   the TV screen turns green for Streamer. Press it again to turn it off.

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/d162d2d44b6a12910d9a55c3b639f47f75ebbf24" aria-label="L+R+X toggling the framed You-row icon: Stealth off, Streamer on and off, Stealth on" autoplay muted loop playsinline controls></video> [Open the clip](media/privacy-shortcuts.mp4)

This offline Training clip is from the 0.10.8 release. It shows the saved icon
states only. It does not test network suppression or reconnect behavior.

## Horizon-OC only when online

With the game-aware Horizon-OC fork the clock after the privacy icons is the
third player mode.

- Frame it and press **L+R+X** to switch `hoc_oc` between `online` and `always`.
- In `online` mode the clock is grey while the saved profile is held back
  (offline here) and green while it is applied.
- In `always` it is white with a hub (since 0.9.0; 0.8.1 drew no clock in
  `always`).

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/53c7961fce22484fcd30027af651cb05f0d0eef2" aria-label="Switching the Horizon-OC mode with L+R+X on the framed clock" autoplay muted loop playsinline controls></video> [Open the clip](media/oc-indicator.mp4)

The clip is from the 0.10.8 release, offline in Training.

The Performance page's **Clock** row ends with the same state, wrapped to a
second line:

![Performance page Clock row reading OC online: idle](media/performance-window-oc.png)

These are Eden captures with the test-only
[hoc-standin](../tools/hoc-standin/README.md) answering protocol v1 in place of
Horizon-OC: Deluxe's real client, gate and drawing, but no clock is changed and
the MHz figure is the emulator host's CPU, not a console. The green state needs
a connected player and is not shown.

## Edit a plugin page

A plugin NRO can add its own page, edited with the same ZR guard.

1. With FX Control installed, press **L+R+Down** from Settings to reach its page.
2. Select a fighter row (here Captain Falcon).
3. Hold **ZR** and tap **Right** for each step: On → Off → Reduced → On. The All row
   reads `Unavailable` while fighter settings differ.

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/f4c35348b2c251117c00f4cefe6ced4be20be067" aria-label="Editing a companion fighter setting" autoplay muted loop playsinline controls></video> [Open the clip](media/fx-control-edit.mp4)

This shows the menu edits, not their gameplay effects. See [Plugins](PLUGINS.md).

## Training and matches

Training keeps the vertical window at the upper right. In an ordinary match,
Settings becomes a two-row strip at the top left: You with the privacy icons,
Net and Profile, then the live timing values and bar. During an online match,
the strip also shows the Opp summary and Game speed percentage.

![Online match strip with Game 100% at source-pixel size](media/match-strip-closeup.png)

2026-11-16 UTC · build `0.10.8-a4411607be20-1794789531` ·
Eden LAN Online Quickplay. This is the XPS DIAG observer in the paired match;
the Yoga peer ran the production build from the same source commit.

| | |
| --- | --- |
| ![Training character select with the native status line](media/training-css.png) <br> After Training the native status line reads `You: LessLag \| Auto`. | ![Character select after quitting a match](media/smash-css-after-match.png) <br> After quitting a match it reads `You: Vanilla* \| Auto`: the cleanup hold runs Vanilla for the saved manual LessLag. With the shipped `vanilla_plus=true` the label is `Vanilla+*`. |

The online still above shows `Game 100%`. The historical offline screenshots
below retain their original labels and do not demonstrate online Game speed.

## Live online Game speed

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/ff8c0e8a5e88b6524f97072b8476d5bc9521350d" aria-label="Live online Game speed: normal, delay dip, recovered" autoplay muted loop playsinline controls></video> [Open the clip](media/game-speed.mp4)

2026-11-29 UTC · 0.10.8 release, build `0.10.8-e7720fd64c92-1794800172` ·
Eden LAN Online Quickplay. The real paired match shows normal speed,
a dip while the other peer is limited to 92%, and recovery after restoring
100%, in one continuous 15-second film at 60 frames/s. The clip is the upper
left of the screen at its own pixels. The strip leaves `Game 100%` within the
first second. During the dip it shows `(delay too low)` and readings including
92% and 91%. In the last second it shows `Game 100%` without the hint. The
three stills below are from the 2026-11-16 diagnostic-build run
([provenance](MEDIA_PROVENANCE.md#game-speed-observer)).

| Normal | Dip | Recovered |
| --- | --- | --- |
| ![Game 100%](media/game-speed-normal.png) | ![Game 91%, delay too low](media/game-speed-dip.png) | ![Game 100% after recovery](media/game-speed-recovered.png) |

## More screenshots

### Window pages

| | |
| --- | --- |
| ![Settings page on the main menu](media/settings-view.png) <br> Settings: You, NetLatency, NetProfile, the performance footer and hints. No peer, so no Opp row. | ![Settings window close-up](media/settings-window.png) <br> The selected You row with the eye and TV icons; Status is folded into NetProfile. |
| ![Performance page](media/performance-view.png) <br> Performance: resolution, DRS, backoff, memory, clock and the frame-time plot. | ![Window Options close-up](media/window-options-window.png) <br> Window Options: page visibility, PerfView and Hints. |
| ![Debug view on the main menu](media/debug-view.png) <br> Debug on the main menu: build `9a7f81ce1937`, Timing Idle, capture flags off. | ![Debug window close-up](media/debug-window.png) <br> The same Debug table at source-pixel size. |
| ![Streamer enabled](media/streamer-on.png) <br> Streamer on (green TV); Stealth is also on in this intermediate frame. | ![Main menu with the window hidden](media/main-menu.png) <br> The main menu with the window hidden. |

### Companion pages

| | |
| --- | --- |
| ![FX Control page](media/fx-control-view.png) <br> The companion's FX Control page follows Settings. | ![FX Control close-up](media/fx-control-window.png) <br> Scope, All and fighter rows; longer lists use `...` markers. |
| ![Stages page close-up](media/fx-stages-window.png) <br> The companion's Stages page (background visuals). | |

### Training

| | |
| --- | --- |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/f2f7673d64ea33b2130a6db235ab7edddf7962bd" aria-label="Training with the Settings window" autoplay muted loop playsinline controls></video> [Open the clip](media/training-strip.mp4) <br> Six seconds of Training on the 0.10.8 release, with NetProfile on Auto; the window stays vertical. Two things in the frame are not Deluxe: the nebula stage is the Cosmic Destination mod in place of Final Destination, and the controller at the bottom is the Smash Gamepad Overlay plugin. | ![Regular character select after Training](media/smash-css-after-training.png) <br> In the older 0.7.0 capture, the next ordinary character select also reads `You: LessLag \| Auto`. |
| ![Debug view during Training](media/debug-training.png) <br> Debug in Training (Steve against CPU Kazuya) moves to the right. | ![Training Debug close-up](media/debug-window-training.png) <br> Source-pixel crop of that Debug window. |

### Match

| | |
| --- | --- |
| ![Online match with the Settings strip](media/match-settings-strip.png) <br> Real paired Quickplay: two Sephiroths, Opp summary and `Game 100%`. | <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/4f50eff78914f45301097cf5a5fa34b1d1dc18f8" aria-label="Online match with the Settings strip, animated" autoplay muted loop playsinline controls></video> [Open the clip](media/match-strip.mp4) <br> 6 seconds at 60 frames/s, the whole screen reduced to 1280 pixels wide. 2026-11-29 UTC, 0.10.8 release (build `0.10.8-e7720fd64c92-1794800172`); Eden LAN Online Quickplay, two Sephiroths. The controller at the bottom centre is the Smash Gamepad Overlay plugin, not Deluxe. |
| ![Match with the Performance strip](media/match-performance.png) <br> Performance uses the compact strip too. | ![Debug table over the pause menu](media/match-debug.png) <br> Debug stays a vertical table; L+R+Plus also opens the game's pause menu. |
| ![No Contest after quitting](media/results-quit.png) <br> Results after Quit and Yes: No Contest, not a completed match. | |

### Archived offline match strip (0.7.0)

| | |
| --- | --- |
| ![Archived offline Settings strip](media/match-settings-strip-v070-offline.png) <br> 2026-10-24: Pyra against CPU Mario on Hollow Bastion, manual LessLag. | <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/a487167ac11c3473f65aaa27468a0c6f079a236b" aria-label="Archived offline match strip, animated" autoplay muted loop playsinline controls></video> [Open the clip](media/match-strip-v070-offline.mp4) <br> Original six-second offline clip. |
| ![Archived offline strip close-up](media/match-strip-closeup-v070-offline.png) <br> Original source-pixel close-up, without an online peer. | |

Older measurement clips and diagrams keep their original scope; see
[Media provenance](MEDIA_PROVENANCE.md#historical-media-and-diagrams).
