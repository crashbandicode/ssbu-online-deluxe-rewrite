# Online Deluxe rewrite

> AI-assisted, human-directed and reviewed.

**[Download Online Deluxe 0.10.8](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/tag/v0.10.8).**
The operator played online on their **Switch** on 2026-11-18 with the
release NRO installed and reported no crashes or desync.

**Tested on:** Super Smash Bros. Ultimate 13.0.5 · Switch firmware 23.5.0 · Atmosphère 1.12.2
[Validation](docs/VALIDATION.md#0108--online-play-on-switch--2026-11-18).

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

**[Previous release 0.10.7 — download NRO and manifest](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/tag/v0.10.7)**
(untested on hardware): no game hook waits on another thread, and no
per-frame hook allocates (the window and the game's banner text use
fixed-capacity buffers).
[0.10.6](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/tag/v0.10.6)
(untested on hardware) keeps game hooks from waiting on other plugins.
Shortcuts no longer collide with TrainingRooms' (no row moves while ZL, ZR, R
or L is held, and the Debug view needs `debug_view=on`), and offline Training
reads as offline.
[0.10.4](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/tag/v0.10.4)
draws opponent names in any language, with the console's own fonts. 0.10.2
treats an Elite Smash or Quickplay stage as online from its stage load.
0.10.0 let Window Options show or hide each plugin's own page on its own (one
row per page, such as FX Control, CPU Pilot or Stages + Counterpick). 0.9.0
put the player modes on the You line (ZR+Left/Right picks Stealth, Streamer
or the overclock clock, L+R+X toggles it), treated waiting-room practice as
Training and used about 300 KiB less memory.
[Status and version history](docs/STATUS.md).

> **Install only this NRO.** It replaces the original Online Deluxe fork,
> SsbuSync and the PIA manager, so remove all three. If SsbuSync is still
> loaded, Deluxe switches its hooks off.
> ImGui is built in, so Deluxe doesn't need `libimgui_smash.nro`. Remove it
> unless another mod needs it: while it's loaded, Deluxe draws with it.
> imgui-smash 1.1.0 has the built-in ImGui's fonts; with older versions names
> outside ASCII show `?`.
> [Install guide](docs/INSTALL.md)

## What it does

### A window you can open anywhere

Hold **L+R** and tap **D-pad Down** to step through the pages; after the last
page the window hides.

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/1ca3eb336855e7e745e487078532c64d602a9567" aria-label="L+R+Down cycling Settings, the FX Control companion&#x27;s two pages, Performance and Window Options, then hiding the window" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/overlay-cycle.mp4)

### Settings that need ZR

Select a row with **Up/Down**, then hold **ZR** and press **Left/Right**. A
plain D-pad press, a taunt or menu navigation never changes a setting.

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/8b6512ecc1b040b3e505d59776f274cf0a640b40" aria-label="Selecting NetLatency, then ZR+Right changing Auto to 0 and ZR+Left restoring Auto" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/settings-edit.mp4)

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

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/781cc85fbb979ef87bfd59a28e33255e6591bc6f" aria-label="0.7.0–0.8.1: ZR+X closing the Stealth eye and ZR+Y turning the Streamer TV green, then both switched off again" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/privacy-shortcuts.mp4)

### Horizon-OC only when online

The clock decides when Smash's saved Horizon-OC profile may apply.

| Mode | Clock |
| --- | --- |
| **always**, as Horizon-OC itself does | White |
| **online** | Green while the profile is applied, grey while it is held back |

In online mode the profile stops 15 s after the last player disconnects unless
one reconnects. Toggle the mode with L+R+X on the framed clock.

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/bcfc21efe244d46c95e7876d512fdb36c08d845e" aria-label="0.8.1: ZR+L3 switching to always, which removed the clock, and back to online, where the grey clock returns" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/oc-indicator.mp4)

These three clips are from Eden with the test-only
[hoc-standin](tools/hoc-standin/README.md) answering for Horizon-OC, offline,
so the clock stays grey; no clock was changed. The two You-row clips show the
retired 0.8.1 chords and have not been re-recorded for 0.9.0.

### A compact strip in matches

In ordinary matches the window becomes a two-row strip at the top left.

![Online 0.10.8 match strip with You, Net, Profile, ping, buffer and Game 100%](docs/media/match-strip-closeup.png)

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/165ffff3866d3792b5613a22f06c80cdeab74e49" aria-label="Real online game speed near 100%, a 92% peer throttle with the delay-too-low hint, then recovery" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/game-speed.mp4)

*2026-11-16 UTC, 0.10.8-a4411607be20-1794789531 diagnostic observer;
Eden LAN Online Quickplay. Three cuts from one pair: normal →
peer speed limit lowered to 92% → restored to 100%. Setup intervals are omitted;
7.46 s at the actual variable capture cadence (about 3.6 frames/s).*
[Media provenance](docs/MEDIA_PROVENANCE.md).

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

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/9667e8a682afba8bed145f5560d602603e048f4f" aria-label="Stepping a Captain Falcon row in FX Control&#x27;s page from On to Off to Reduced and back to On with ZR+Right" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/fx-control-edit.mp4)

[Plugins](docs/PLUGINS.md) explains the API. Also in the NRO:
[dispatcher backoff](docs/DISPATCHER_BACKOFF.md) and opt-in
[timing captures](docs/CAPTURES.md).

*The older menu examples above are offline Eden captures of 0.7.0 with manual LessLag,
`vanilla_plus=false` and the optional FX Control companion. They show the menu,
not Switch performance or FX's gameplay effects. The 0.10.8 match-strip and
game-speed examples are the dated online exceptions above. More in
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

Before and after in Eden under a CPU quota calibrated to the console's
character-select dip (both switches off on the left, on on the right; LessLag,
Performance view open):

| Scene | Both off (upstream behaviour) | Both on |
| --- | --- | --- |
| Character select, hand sweep | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/de4760145c0103ddb85ea0c729a103cced77d002" aria-label="Character select, switches off" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-css-off.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/78609076e61c82c325394e141042f80c75ba7f51" aria-label="Character select, switches on" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-css-on.mp4) |
| Training, LessLag, Pyra Blazing End | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/9a7b063b5337cefdd4eb3f7660d4d7584976bb82" aria-label="Training, switches off" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-effects-off.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/119b99ccfdd7ce13074b28ac3f2aa71554d977fd" aria-label="Training, switches on" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-effects-on.mp4) |

The console went from 49.9 to 59.85 fps on the hand sweep with the 0.4.0 fix.
Emulator clips show the mechanism, not console numbers; the quota, the clip
procedure and the measured values are in
[Mimicking the Switch in Eden](docs/EMULATOR_METHOD.md) and the console results
in [Rendering profiles](docs/RENDERING.md#measured-results).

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

| Vanilla: 6 frames | LessLag: 3 frames | LLUltra: 2 frames | LLUltra, late press: 3 frames |
| --- | --- | --- | --- |
| <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/ba71b7ab36c30320d8ace69488f999ad322fb14c" aria-label="Vanilla input to crouch" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-vanilla.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/aae9c2b4bd252c84c7ea45e123fcad23a937a6ca" aria-label="LessLag input to crouch" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-lesslag.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/211b76ffe9088e4f2c02ca8c62515ecada5d41e5" aria-label="LLUltra input to crouch" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-llultra.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/65447ae76114740622756a97983f5c7d94db97ee" aria-label="LLUltra input to crouch, input late in the frame" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-llultra-later.mp4) |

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
