# Online Deluxe rewrite

> AI-assisted, human-directed and reviewed.

**[Download Online Deluxe 0.10.8](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/tag/v0.10.8).**
The operator played online on their **Switch** on 2026-11-18 with the
release NRO installed and reported no crashes or desync.

**Tested on:** Super Smash Bros. Ultimate 13.0.5 · Switch firmware 23.5.0 · Atmosphère 1.12.2
[Release requirements and platform tests](docs/RELEASE_NOTES_0_10_8.md).

A Rust/Skyline rebuild of Online Deluxe for **Super Smash Bros. Ultimate
13.0.5**, shipped as **one NRO**: lower-latency rendering, a small in-game
Player Info window and the fork's character-select and network display. No
overclocking.

**0.10.8 adds live game speed** beside ping and input buffer in the Settings
match strip. It shows how quickly native elapsed match time advances, with
brief hints for sustained slowdown or observed freezes. It covers networked
battles, including Sudden Death, and stays out of Training and offline play.
[Release notes](docs/RELEASE_NOTES_0_10_8.md) · [How it is measured](docs/GAME_SPEED.md).

![The Player Info Settings window: the You row with eye and TV icons, NetLatency and NetProfile](docs/media/settings-window.png)

## Install

1. Close Smash. In the Skyline plugins folder, remove the original Online Deluxe, `libssbusync.nro` and `libssbu_pia_manager.nro`. Keep shared plugins used by other mods.
2. Copy `libssbu_online_deluxe_rewrite.nro` to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_online_deluxe_rewrite.nro`. Keep `manifest.json` and `SHA256SUMS.txt` on your computer.

**Update.** Replace the same NRO and keep your settings. **Uninstall.** Remove the rewrite NRO.

[Install guide](docs/INSTALL.md) · [Earlier releases](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases)

## What it does

### A window you can open anywhere

Hold **L+R** and tap **D-pad Down** to step through the pages; after the last
page the window hides.

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/c918493de1911c233d0a1837780bf344a518d11b" aria-label="L+R+Down cycling Settings, the FX Control companion&#x27;s two pages, Performance and Window Options, then hiding the window" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/overlay-cycle.mp4)

### Settings that need ZR

Select a row with **Up/Down**, then hold **ZR** and press **Left/Right**. A
plain D-pad press, a taunt or menu navigation never changes a setting.

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/cf51fc31f25f7d325bcdd763a5b8d617f6fa8f42" aria-label="Selecting NetLatency, then ZR+Right changing Auto to 0 and ZR+Left restoring Auto" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/settings-edit.mp4)

### Stealth, Streamer and OC on the You row

The You row carries three player-mode icons: the Stealth eye, the Streamer TV
and, with the game-aware Horizon-OC fork, a clock.

1. Select **You**.
2. Hold **ZR** and press **Left/Right** to move the light-blue frame between
   the icons.
3. Press **L+R+X** to toggle the framed one.

The eye closes and the TV turns green when they are on. This works in the
window and in the match strip. ZR+X, ZR+Y and ZR+L3 were removed in 0.9.0;
ZR+L3 had been triggering by accident in online matches.

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/d162d2d44b6a12910d9a55c3b639f47f75ebbf24" aria-label="L+R+X opening the Stealth eye, ZR+Right framing the TV, L+R+X turning Streamer on and off, then ZR+Left and L+R+X closing the eye again" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/privacy-shortcuts.mp4)

### Horizon-OC only when online

The clock decides when Smash's saved Horizon-OC profile may apply.

| Mode | Clock |
| --- | --- |
| **always**, as Horizon-OC itself does | White |
| **online** | Green while the profile is applied, grey while it is held back |

In online mode the profile stops 15 s after the last player disconnects unless
one reconnects. Toggle the mode with L+R+X on the framed clock.

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/53c7961fce22484fcd30027af651cb05f0d0eef2" aria-label="L+R+X on the framed clock switching to always, where the clock turns white, and back to online, where it is grey" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/oc-indicator.mp4)

These three clips are from Eden with the 0.10.8 release and the test-only
[hoc-standin](tools/hoc-standin/README.md) answering for Horizon-OC, offline,
so in online mode the clock stays grey; no clock was changed.

### A compact strip in matches

In ordinary matches the window becomes a two-row strip at the top left.

![Online 0.10.8 match strip with You, Net, Profile, ping, buffer and Game 100%](docs/media/match-strip-closeup.png)

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/ff8c0e8a5e88b6524f97072b8476d5bc9521350d" aria-label="Real online game speed near 100%, a 92% peer throttle with the delay-too-low hint, then recovery" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/game-speed.mp4)

*2026-11-29 UTC, 0.10.8 release (build 0.10.8-e7720fd64c92-1794800172);
Eden LAN Online Quickplay. One continuous 15 s film at 60 frames/s, the upper
left of the screen at its own pixels: normal → peer speed limit lowered to
92% → restored to 100%. The release build logs no speed value; the
percentages are what the strip shows.*
[Media provenance](docs/MEDIA_PROVENANCE.md#re-shot-online-clips-2026-11-29).

On character select, the fork's status line keeps your profile and input
buffer, plus the opponent's settings and coloured ping while their station is
live. [Native display](docs/NATIVE_DISPLAY.md)

### Lower-latency rendering

Vanilla, LessLag, LLUltra and LLDoubles trade buffered frames for latency.
**Auto**, on by default, picks one per scene; where it picks Vanilla, the
default **Vanilla+** runs. See the
[profile table](#rendering-profiles) and the
[measured frames](#measured-input-delay).

### Plugin pages

Other mods can add rows or a whole page through the exported API and
[Rust SDK](sdk/README.md). Separate plugins that do:

- [FX Control](https://git.syntaxbyexample.com/intpa/ssbu-fx-control) turns
  down visual effects for ten fighters and eleven stages. Pages
  **FX Control** and **Stages**.
- [Legal Stages + Loser Counterpick](https://git.syntaxbyexample.com/intpa/elite-stages-counterpick)
  limits the stages the game may pick to the ones you check. Its optional
  counterpick makes an accepted online 1v1 rematch, under *your* Preferred
  Rules, go to the loser's highest-ranked eligible stage. Page
  **Stages + Counterpick**.
- CPU Pilot (ssbu-cpu-pilot) hands P1 to the game's own CPU and back. Page
  **CPU Pilot**.
- [TrainingRooms](https://git.syntaxbyexample.com/intpa/TrainingRoomsForUltimate)
  adds a **Replay capture** row to the shared **Plugins** page.

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/f4c35348b2c251117c00f4cefe6ced4be20be067" aria-label="Stepping a Captain Falcon row in FX Control&#x27;s page from On to Off to Reduced and back to On with ZR+Right" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/fx-control-edit.mp4)

[Plugins](docs/PLUGINS.md) explains the API. Also in the NRO:
[dispatcher backoff](docs/DISPATCHER_BACKOFF.md) and opt-in
[timing captures](docs/CAPTURES.md).

*The overlay cycle and FX Control edits show the upper-left 1280×720 of the main menu
in Deluxe 0.10.8 with FX Control 0.3.1. The three Training settings clips show the
upper-right 1280×720; Player 1 stands at its left edge, mostly outside the frame.
These are offline Eden captures: they show the menu, not Switch performance. More in
[Screenshots](docs/SCREENSHOTS.md); sources in
[Media provenance](docs/MEDIA_PROVENANCE.md).*

## Optimizations added by this rewrite

Two things the original Online Deluxe does not do; both have an INI switch
(`dispatcher_backoff`, `early_present`, default on). Basics first:
[How Deluxe LessLag and LLUltra work](docs/LESSLAG_LLULTRA.md).

**Dispatcher backoff.** When the main CPU task keeps finding no work it can do,
the rewrite lets it sleep briefly, with growing pauses up to a small limit, so
other tasks get the core. Locks and checks stay as they are.
The operator saw the same benefit on the Switch (2026-10-25); the measured
numbers are from Eden. [How it works](docs/DISPATCHER_BACKOFF.md).

![Dispatcher backoff, before and after](docs/media/dispatcher-backoff-before-after.svg)

**Present at the flush.** The game asked for a frame to be shown only after the
next frame's CPU update, which could miss a refresh. The rewrite queues the
presentation as soon as the frame's commands are submitted. It does not make
frames faster to compute; it gives the display more time to show them on
schedule. [How it works](docs/RENDERING.md#present-at-the-flush-040).

![Presenting frame 99 before or after CPU work on frame 100](docs/media/present-at-flush-timeline.svg)

Conceptual timing diagram, not a measured trace.

Before and after in Eden under a 160 % CPU quota, chosen to reproduce the
console's character-select dip (both switches off on the left, on on the right;
LessLag, Performance view open). The clips show the 0.10.8 release, filmed on
2026-11-29:

| Scene | Both off (upstream behaviour) | Both on |
| --- | --- | --- |
| Character select, hand sweep | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/792a07e07b1c7be24834c0defcaa679e63b4f43b" aria-label="Character select, switches off" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-css-off.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/c0cbb96ee8390c1649d7336c6332f442950f6011" aria-label="Character select, switches on" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-css-on.mp4) |
| Training, LessLag, Pyra Blazing End | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/1c10ad9c9957a5f8da5a98fe74f32119768eb683" aria-label="Training, switches off" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-effects-off.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/83f5036f6331bdc9f2a64012dab9fba48ad85ee3" aria-label="Training, switches on" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-effects-on.mp4) |

The console went from 49.9 to 59.85 fps on the hand sweep with the 0.4.0 fix.
Emulator clips show the mechanism, not console numbers. In these clips the hand
sweep runs at 45 to 51 frames a second with the switches off and at 60 with
them on; Blazing End differs by a few frames at most (56 to 59 against 59 to
60). The controller at the bottom of the Training clips is the Smash Gamepad
Overlay plugin, not Deluxe. The quota, both clip procedures and the measured
values are in [Mimicking the Switch in Eden](docs/EMULATOR_METHOD.md) and the
console results in [Rendering profiles](docs/RENDERING.md#measured-results).

## Controls

| Press | Effect |
| --- | --- |
| L+R + Down | Next page: Settings → plugin pages → Performance → Window Options → hidden |
| Up / Down | Select a row |
| ZR + Left / Right | Change the selected value (shown as `< value >`); on You, move the light-blue frame between Stealth, Streamer and OC |
| L+R + X, You selected | Toggle the framed mode: Stealth, Streamer or OC (online/always) |
| L+R + X, NetProfile selected | Toggle Vanilla+; with manual console LLUltra, cycle LLUltra → LLUltra+ → LLUltra++ |
| L+R + X on a plugin's row | Whatever that plugin does with it, if anything (on its P1 row, CPU Pilot steps the CPU level) |
| L+R + X anywhere else | Nothing: it toggles only what is highlighted |

Everything else is in [Controls](docs/CONTROLS.md); the You-row icons are drawn in
[privacy-indicators.svg](docs/privacy-indicators.svg), and the Horizon-OC
clock that follows them (0.8.1) in
[oc-indicators.svg](docs/oc-indicators.svg).

## Rendering profiles

| Profile | Textures | Presentation | Console | Emulator |
| --- | --- | --- | --- | --- |
| Vanilla | 3 | TwoBehind; Vanilla+ (the default) presents at the flush | 1080p, DRS off | 1080p, DRS off |
| LessLag | 2 | OneBehind, presents at the flush | 1080p, DRS on | 1080p, DRS off |
| LLUltra | 2 | Immediate, earlier flush, presents at the flush | 576p, DRS on; `ultra_resolution` raises it to 720p or 1080p (0.7.0 menu labels: LLUltra+ / LLUltra++) | 1080p, DRS off |
| LLDoubles | 3 | OneBehind, presents at the flush | 1080p, DRS on | 1080p, DRS on |

Auto uses Vanilla in menus, offline matches and Training; online singles get
LessLag on console or LLUltra on emulator; online matches with more than two
fighters get LLDoubles. How Auto recognises an online match, the cleanup hold
(`Vanilla*`) and DRS are in [Rendering profiles](docs/RENDERING.md).

### Measured input delay

Captured frames from a synthetic input to the first visible response in Eden,
three trials per cell, on the 0.5.2 build (the earlier builds gave the same
normal-phase counts):

| Profile | Normal phase | Later phase | Frames saved vs Vanilla |
| --- | --- | --- | --- |
| Vanilla | 6, 6, 6 | 6, 6, 6 | — |
| LessLag | 3, 3, 3 | 3, 3, 3 | **3** |
| LLUltra | 2, 2, 2 | 2, 3, 3 | **4** normal, **3–4** later |
| LLDoubles | 4, 4, 4 | 4, 4, 5 | **2** normal, **1–2** later |

The first three clips below are 60 frames/s films of the 0.10.8 release
(2026-11-29), each film frame held for half a second. A screen film cannot
show the moment the input was sent, so they do not re-measure the counts
above. Measuring `R` and `M` requires the input injection moment. `D` counts
present intervals from the first visible Down marker to the first visible crouch. In these three
trials `D` is 3 for plain Vanilla, 0 for LessLag and 0 for LLUltra. The crouch is
10, 7 and 6 film frames after the test's cue; that is an indication only,
because the time from the cue to input injection is unknown. The fourth clip
is the 0.5.2 capture.
[What the films measure](docs/LATENCY_METHODOLOGY.md#films-0108).

| Plain Vanilla, 0.10.8: `D` 3, cue + 10 | LessLag, 0.10.8: `D` 0, cue + 7 | LLUltra, 0.10.8: `D` 0, cue + 6 | LLUltra, late press, 0.5.2: 3 frames |
| --- | --- | --- | --- |
| <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/a0dd819fc3efd0337d3251db81137a5e1a2f3363" aria-label="Vanilla first visible Down to first visible crouch" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-vanilla.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/35db4f00b32390e276ee7962c2f9d5c3e2885776" aria-label="LessLag first visible Down to first visible crouch" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-lesslag.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/2f8c5f45ad1eb5a554015ca548ec0ca2c9c72f35" aria-label="LLUltra first visible Down to first visible crouch" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-llultra.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/65447ae76114740622756a97983f5c7d94db97ee" aria-label="LLUltra input to crouch, input late in the frame" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-llultra-later.mp4) |

These are emulator captures with synthetic input, not Switch input-to-photon
measurements. Method, every trial and the caveats:
[LATENCY_METHODOLOGY.md](docs/LATENCY_METHODOLOGY.md); full results:
[PERFORMANCE.md](docs/PERFORMANCE.md).

## Configuration

`sd:/ultimate/ssbu_online_deluxe_rewrite/config.ini`, created with defaults on
first boot; menu edits are saved automatically. Keys, boot flags and the Eden
overrides are in [Configuration](docs/CONFIGURATION.md).

## Diagnostics

Logs live under `sd:/ultimate/ssbu_online_deluxe_rewrite/` (`install.log`,
`events.log`, `hang-trace.log`, `renderer-status.txt`, `panic.log`). Keep the
exact NRO and its debug bundle when reporting a crash. Event codes, log
formats, bisection flags and the Eden test lifecycle are in
[Debugging](docs/DEBUGGING.md).

## Build

```powershell
cargo clippy --all-targets -- -D warnings
cargo build --no-default-features
cargo test
cargo skyline clippy -- -- -D warnings
/usr/bin/pwsh -NoLogo -NoProfile -NonInteractive -Command '& ./tools/Build.ps1 -Package'
```

Toolchain, native dependency and release steps: [Build](docs/BUILD.md).

## Documentation

| Topic | Document |
| --- | --- |
| Install, coexistence with other plugins, rollback | [INSTALL.md](docs/INSTALL.md) |
| Controls and the settings rows | [CONTROLS.md](docs/CONTROLS.md) |
| Screenshots and GIFs | [SCREENSHOTS.md](docs/SCREENSHOTS.md) |
| Media builds, encoding and scope | [MEDIA_PROVENANCE.md](docs/MEDIA_PROVENANCE.md) |
| Rendering profiles, Auto, present-at-flush, measured results | [RENDERING.md](docs/RENDERING.md) |
| Mimicking the Switch in Eden (CPU quota bias for clips and A/B runs) | [EMULATOR_METHOD.md](docs/EMULATOR_METHOD.md) |
| Native character-select and arena display | [NATIVE_DISPLAY.md](docs/NATIVE_DISPLAY.md) |
| Dispatcher backoff | [DISPATCHER_BACKOFF.md](docs/DISPATCHER_BACKOFF.md) |
| How another plugin plugs in (menu rows, or its own ImGui windows) | [PLUGINS.md](docs/PLUGINS.md), [sdk/README.md](sdk/README.md) |
| Timing captures | [CAPTURES.md](docs/CAPTURES.md) |
| Configuration keys and boot flags | [CONFIGURATION.md](docs/CONFIGURATION.md) |
| Logs, event codes, crash diagnosis, Eden test lifecycle | [DEBUGGING.md](docs/DEBUGGING.md) |
| Performance measurement method and results | [PERFORMANCE.md](docs/PERFORMANCE.md), [LATENCY_METHODOLOGY.md](docs/LATENCY_METHODOLOGY.md) |
| Build, toolchain, release | [BUILD.md](docs/BUILD.md), [IMGUI_DEPENDENCY.md](docs/IMGUI_DEPENDENCY.md) |
| Validation ledger (every build, install and console result) | [VALIDATION.md](docs/VALIDATION.md), [STATUS.md](docs/STATUS.md) |
| Fork provenance and deliberate differences | [reference/README.md](reference/README.md), [FORK_PARITY.md](docs/FORK_PARITY.md) |

## License

This repository is licensed under the GNU Affero General Public License v3.0 ([LICENSE](LICENSE)), the same
license as upstream [saad-script/ssbu-online-deluxe](https://github.com/saad-script/ssbu-online-deluxe).

Exceptions, **not** covered by `LICENSE`:

- **`sdk/`:** the plugin SDK in [`sdk/`](sdk/README.md) (`deluxe-plugin-abi`, `deluxe-plugin-sdk` and the demo
  plugin) is original work and is not derived from upstream. It is licensed under the MIT License
  ([sdk/LICENSE](sdk/LICENSE)).
- **`patches/imgui-smash/`:** these files modify, and build, the C++ library of
  [Coolsonickirby/imgui-smash](https://github.com/Coolsonickirby/imgui-smash) (`bb47b205`). They keep
  imgui-smash's license, the GNU GPL v2 ([patches/imgui-smash/LICENSE](patches/imgui-smash/LICENSE), copied
  verbatim from `imgui-smash/LICENSE` at `bb47b205`).
