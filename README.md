# Online Deluxe rewrite

A Rust/Skyline rebuild of Online Deluxe for **Super Smash Bros. Ultimate 13.0.5**. One NRO gives Smash
players lower-latency rendering, a small in-game **Player Info** window and the fork's character-select
and network display. No overclocking.

**[Download Online Deluxe 0.10.12](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/tag/v0.10.12).**

0.10.12 fixes a memory error that could cause rare random crashes. Features and settings are as in 0.10.11. [Changelog](CHANGELOG.md)

![The Player Info Settings window: the You row with eye and TV icons, NetLatency and NetProfile](docs/media/settings-window.png)

> Made with the assistance of AI, human-directed and reviewed.

## Install

**Requires Skyline** and Super Smash Bros. Ultimate 13.0.5. **Hardware tested:** the v0.10.9 release ran on
Nintendo Switch across four boots in 8.5 hours with no crash or hang. [Release notes](docs/RELEASE_NOTES_0_10_9.md) ·
[0.10.8 platform and online-play results](docs/RELEASE_NOTES_0_10_8.md).

1. Close Smash. In the Skyline plugins folder, remove the original Online Deluxe, `libssbusync.nro` and `libssbu_pia_manager.nro`. Keep shared plugins used by other mods.
2. Copy `libssbu_online_deluxe_rewrite.nro` to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_online_deluxe_rewrite.nro`. Keep `manifest.json` and `SHA256SUMS.txt` on your computer.

**Update.** Replace the same NRO and keep your settings. **Uninstall.** Remove the rewrite NRO.

To disable diagnostic files, set `logging=off` in
`sd:/ultimate/ssbu_online_deluxe_rewrite/config.ini` before launching Smash,
or use **Window Options → Logging**. Settings still save with logging off.

[Install guide](docs/INSTALL.md) ·
[Earlier releases](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases)

## Controls

Open Player Info anywhere, including menus, character select and matches. Hold **L+R** and tap
**D-pad Down** to open it or advance a page. Hold **ZR** to edit with **Left/Right**. A plain D-pad press,
a taunt or menu navigation never changes a setting.

| Press | Effect |
| --- | --- |
| L+R + Down | Next page: Settings → plugin pages → Performance → Window Options → hidden |
| Up / Down | Select a row |
| ZR + Left / Right | Change the selected value (shown as `< value >`); on You, move the light-blue frame between Stealth, Streamer and OC |
| L+R + X, You selected | Toggle the framed mode: Stealth, Streamer or OC (online/always) |
| L+R + X, NetProfile selected | Toggle Vanilla+; with manual console LLUltra, cycle LLUltra → LLUltra+ → LLUltra++ |
| L+R + X on a plugin's row | Whatever that plugin does with it, if anything (on its P1 row, CPU Pilot steps the CPU level) |
| L+R + X anywhere else | Nothing: it toggles only what is highlighted |

[Full controls](docs/CONTROLS.md) · [Stealth and Streamer icons](docs/privacy-indicators.svg) ·
[Horizon-OC clock (0.8.1)](docs/oc-indicators.svg)

| Page cycle | Edit NetLatency |
| --- | --- |
| <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/59b2f0fae85bf19fcc3235ae4a568591fa63c715" aria-label="L+R+Down cycling Settings, the FX Control companion&#x27;s two pages, Performance and Window Options, then hiding the window" autoplay muted loop playsinline controls></video><br>*Watch the card: it names the page now on screen · 0.10.8*<br>[Open the clip](docs/media/overlay-cycle.mp4) | <video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/17a993208ad05c963f3e606c480bf3806f89abae" aria-label="Selecting NetLatency, then ZR+Right changing Auto to 0 and ZR+Left restoring Auto" autoplay muted loop playsinline controls></video><br>*Watch the card: NetLatency goes from Auto to 0 and back while ZR is held · 0.10.8*<br>[Open the clip](docs/media/settings-edit.mp4) |

## Player Info and companion plugins

On the **You** row, use the [Stealth eye and Streamer TV](docs/CONTROLS.md#settings-page) or
choose when Smash's saved profile applies with the game-aware fork's
[Horizon-OC clock and online-only mode](docs/CONTROLS.md#settings-page).

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/8727335fb8a60bb644b33052422babc11ef344d6" aria-label="L+R+X opening the Stealth eye, ZR+Right framing the TV, L+R+X turning Streamer on and off, then ZR+Left and L+R+X closing the eye again" autoplay muted loop playsinline controls></video>

*Watch the enlarged You row: the eye opens when Stealth turns off, the TV turns green while Streamer is on · 2026-11-28 · 0.10.8*

[Open the clip](docs/media/privacy-shortcuts.mp4)

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/9b5208506330f95b0fc06a5b3f8e5dbc2e5e6e09" aria-label="L+R+X on the framed clock switching to always, where the clock turns white, and back to online, where it is grey" autoplay muted loop playsinline controls></video>

*Watch the enlarged clock: white means OC always, grey means OC online · 2026-11-28 · 0.10.8*

[Open the clip](docs/media/oc-indicator.mp4)

In ordinary matches, the compact **Settings** strip shows ping and input buffer, with
[live game speed](docs/GAME_SPEED.md) in networked battles since [0.10.8](docs/RELEASE_NOTES_0_10_8.md).

![Online 0.10.8 match strip with You, Net, Profile, ping, buffer and Game 100%](docs/media/match-strip-closeup.png)

*[Online match strip](docs/SCREENSHOTS.md).*

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/30bd89137e90de4c307d24e027c812ec0fe8af95" aria-label="Real online game speed near 100%, a 92% peer throttle with the delay-too-low hint, then recovery" autoplay muted loop playsinline controls></video>

*Watch the percentage: below 100% the game runs slower and the strip adds "delay too low" · [2026-11-29 UTC · 0.10.8](docs/MEDIA_PROVENANCE.md#re-shot-online-clips-2026-11-29)*

[Open the clip](docs/media/game-speed.mp4)

The [character-select display](docs/NATIVE_DISPLAY.md) keeps your profile and input buffer alongside
the opponent's settings and coloured ping while their station is live.

The [exported API](docs/PLUGINS.md) and [Rust SDK](sdk/README.md) let other mods add rows or pages, as
[FX Control](https://git.syntaxbyexample.com/intpa/ssbu-fx-control),
[Legal Stages + Loser Counterpick](https://git.syntaxbyexample.com/intpa/elite-stages-counterpick),
[CPU Pilot (ssbu-cpu-pilot)](docs/PLUGINS.md#companion-plugins), and
[TrainingRooms](https://git.syntaxbyexample.com/intpa/TrainingRoomsForUltimate) do.

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/9630b55a396e41aee097f24196726b19dd99dd3d" aria-label="Stepping a Captain Falcon row in FX Control&#x27;s page from On to Off to Reduced and back to On with ZR+Right" autoplay muted loop playsinline controls></video>

*Watch the card: Captain Falcon's effects go Off, Reduced and back On · 2026-11-28 · 0.10.8*

[Open the clip](docs/media/fx-control-edit.mp4)

These are [Eden emulator captures](docs/MEDIA_PROVENANCE.md), with a test-only
[clock stand-in](tools/hoc-standin/README.md) for the Horizon-OC examples.

## Rendering profiles

Vanilla, LessLag, LLUltra and LLDoubles trade buffered frames for latency. **Auto**, on by default, uses
Vanilla in menus, offline matches and Training. Where Auto picks Vanilla, the default **Vanilla+** runs.
Online singles get LessLag on console or LLUltra on emulator. Online matches with more than two fighters
get LLDoubles. See the [profile table](#rendering-profiles) and [measured frames](#measured-input-delay).

[Rendering guide](docs/RENDERING.md) covers Auto's online detection, the cleanup hold (`Vanilla*`) and
DRS.

### Measured input delay

Three trials per profile and phase on 0.5.2 counted frames from synthetic input to the first visible
response in Eden. Earlier builds gave the same normal-phase counts.
[Method and caveats](docs/LATENCY_METHODOLOGY.md) · [Full results](docs/PERFORMANCE.md).

| Profile | Rendering | Input delay | Clips |
| --- | --- | --- | --- |
| Vanilla | **Textures** 3<br>**Presentation** TwoBehind; Vanilla+ (the default) presents at the flush<br>**Console** 1080p, DRS off<br>**Emulator** 1080p, DRS off | **Normal phase** 6, 6, 6<br>**Later phase** 6, 6, 6<br>**Frames saved vs Vanilla** — | **Vanilla, 0.5.2**<br>Down pressed → crouch on screen after **6 frames**<br><video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/ba71b7ab36c30320d8ace69488f999ad322fb14c" aria-label="Vanilla: Down pressed, the fighter crouches on frame 6" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-vanilla-v052.mp4) |
| LessLag | **Textures** 2<br>**Presentation** OneBehind, presents at the flush<br>**Console** 1080p, DRS on<br>**Emulator** 1080p, DRS off | **Normal phase** 3, 3, 3<br>**Later phase** 3, 3, 3<br>**Frames saved vs Vanilla** **3** | **LessLag, 0.5.2**<br>Down pressed → crouch on screen after **3 frames**<br><video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/aae9c2b4bd252c84c7ea45e123fcad23a937a6ca" aria-label="LessLag: Down pressed, the fighter crouches on frame 3" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-lesslag-v052.mp4) |
| LLUltra | **Textures** 2<br>**Presentation** Immediate, earlier flush, presents at the flush<br>**Console** 576p, DRS on; `ultra_resolution` raises it to 720p or 1080p (0.7.0 menu labels: LLUltra+ / LLUltra++)<br>**Emulator** 1080p, DRS off | **Normal phase** 2, 2, 2<br>**Later phase** 2, 3, 3<br>**Frames saved vs Vanilla** **4** normal, **3–4** later | **LLUltra, 0.5.2**<br>Down pressed → crouch on screen after **2 frames**<br><video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/211b76ffe9088e4f2c02ca8c62515ecada5d41e5" aria-label="LLUltra: Down pressed, the fighter crouches on frame 2" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-llultra-v052.mp4)<br><br>**LLUltra, button pressed late in the frame, 0.5.2**<br>Down pressed → crouch on screen after **3 frames**<br><video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/65447ae76114740622756a97983f5c7d94db97ee" aria-label="LLUltra, button pressed late in the frame: Down pressed, the fighter crouches on frame 3" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-llultra-later.mp4) |
| LLDoubles | **Textures** 3<br>**Presentation** OneBehind, presents at the flush<br>**Console** 1080p, DRS on<br>**Emulator** 1080p, DRS on | **Normal phase** 4, 4, 4<br>**Later phase** 4, 4, 5<br>**Frames saved vs Vanilla** **2** normal, **1–2** later | No clip. |

How to read a clip: the big number counts frames from the moment Down is pressed. The red INPUT
badge means Down is pressed, and the yellow dot means the plugin has read the press. The green
frame marked CROUCH is the first one where the fighter reacts. The clips are slowed down so you can
see each frame. They were recorded on version 0.5.2. Films of the 0.10.8 release show the same gaps
between profiles, give or take one frame; they and their measurements are in
[Latency methodology](docs/LATENCY_METHODOLOGY.md#films-0108).

These are emulator captures with simulated button presses, not button-to-screen measurements on a
Switch.

## Settings and troubleshooting

| Where | What to keep or look up |
| --- | --- |
| `sd:/ultimate/ssbu_online_deluxe_rewrite/config.ini` | Created with defaults on first boot. Menu edits save automatically. [Configuration, boot flags and Eden overrides](docs/CONFIGURATION.md). |
| `sd:/ultimate/ssbu_online_deluxe_rewrite/` | Logs: `install.log`, `events.log`, `hang-trace.log`, `renderer-status.txt`, `panic.log`. Keep the exact NRO and its debug bundle when reporting a crash. [Debugging](docs/DEBUGGING.md). |

## Optimizations added by this rewrite

Both optimizations are new in this rewrite and on by default.

[**Dispatcher backoff**](docs/DISPATCHER_BACKOFF.md) (`dispatcher_backoff`) gives other tasks CPU time when the main task finds no work.

![Dispatcher backoff, before and after](docs/media/dispatcher-backoff-before-after.svg)

[**Present at the flush**](docs/RENDERING.md#present-at-the-flush-040) (`early_present`) queues the frame for display as soon as its commands are submitted. See also [how Deluxe LessLag and LLUltra work](docs/LESSLAG_LLULTRA.md).

In Training, **LessLag** works with TrainingRooms v0.5.6 or later to align hitbox shapes, the pinned quiz caption and Tech practice marks with the fighters on screen. With an older TrainingRooms or the Vanilla profile, the overlays draw as before.

![Presenting frame 99 before or after CPU work on frame 100](docs/media/present-at-flush-timeline.svg)

*Conceptual timing diagram, not a measured trace.*

On the console, the character-select hand sweep went from 49.9 to 59.85 fps with the 0.4.0 fix.

The [2026-11-29 Eden emulator captures](docs/EMULATOR_METHOD.md) on 0.10.8 show the mechanism in LessLag during the hand sweep and Pyra's Blazing End in Training, with the [console figure measured separately](docs/RENDERING.md#measured-results).

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/266ea6b4c214cff840301d2ceb9d9327556f0ad3" aria-label="Character select, switches off" autoplay muted loop playsinline controls></video>

*Hand sweep, switches off: the fps card stays between 44 and 50 and the hand moves less smoothly*

[Open the clip](docs/media/toggles-css-off.mp4)

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/1edf7e486713fab55a2db1fc3fe6ebfc821ebf7e" aria-label="Character select, switches on" autoplay muted loop playsinline controls></video>

*Hand sweep, switches on: the fps card reads 59, then 60*

[Open the clip](docs/media/toggles-css-on.mp4)

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/d8212e39036365b1f64f450af209282423207af2" aria-label="Training, switches off" autoplay muted loop playsinline controls></video>

*Blazing End, switches off: the fps card reads 55 to 59*

[Open the clip](docs/media/toggles-effects-off.mp4)

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/4265e38ad9219b349fcd28170bf4d67475a72ad7" aria-label="Training, switches on" autoplay muted loop playsinline controls></video>

*Blazing End, switches on: the fps card stays at 60*

[Open the clip](docs/media/toggles-effects-on.mp4)

## Developer guides

- [Build commands, toolchain and packaging](docs/BUILD.md) · [ImGui dependency](docs/IMGUI_DEPENDENCY.md)
  - `cargo skyline build --release`
- [Opt-in timing captures in the NRO](docs/CAPTURES.md) · [Validation ledger](docs/VALIDATION.md) ·
  [Build, install and console status](docs/STATUS.md)
- [Fork provenance](reference/README.md) · [Deliberate differences](docs/FORK_PARITY.md)

## License

The repository uses the [GNU Affero General Public License v3.0](LICENSE), the same license as upstream
[saad-script/ssbu-online-deluxe](https://github.com/saad-script/ssbu-online-deluxe). Two paths have their
own licenses.

- **`sdk/`.** The original [plugin SDK](sdk/README.md) (`deluxe-plugin-abi`, `deluxe-plugin-sdk` and the
  demo plugin) is original work and uses the [MIT License](sdk/LICENSE). It is not derived from upstream.
- **`patches/imgui-smash/`.** These files modify and build the C++ library of
  [Coolsonickirby/imgui-smash](https://github.com/Coolsonickirby/imgui-smash) (`bb47b205`). They keep its
  [GNU GPL v2](patches/imgui-smash/LICENSE), copied verbatim from `imgui-smash/LICENSE` at `bb47b205`.
