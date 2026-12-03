# Online Deluxe rewrite

A Rust/Skyline rebuild of Online Deluxe for **Super Smash Bros. Ultimate 13.0.5**. One NRO gives Smash
players lower-latency rendering, a small in-game **Player Info** window and the fork's character-select
and network display. No overclocking.

**[Download Online Deluxe 0.10.8](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/tag/v0.10.8).**

![The Player Info Settings window: the You row with eye and TV icons, NetLatency and NetProfile](docs/media/settings-window.png)

> Made with the assistance of AI, human-directed and reviewed.

## Install

**Requires Skyline.** Tested on Super Smash Bros. Ultimate 13.0.5 · Switch firmware 23.5.0 · Atmosphère
1.12.2. On 2026-11-18 the operator played online on their Switch with the release NRO and reported no
crashes or desync. [Release requirements and platform tests](docs/RELEASE_NOTES_0_10_8.md).

1. Close Smash. In the Skyline plugins folder, remove the original Online Deluxe, `libssbusync.nro` and `libssbu_pia_manager.nro`. Keep shared plugins used by other mods.
2. Copy `libssbu_online_deluxe_rewrite.nro` to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_online_deluxe_rewrite.nro`. Keep `manifest.json` and `SHA256SUMS.txt` on your computer.

**Update.** Replace the same NRO and keep your settings. **Uninstall.** Remove the rewrite NRO.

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
| <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/c918493de1911c233d0a1837780bf344a518d11b" aria-label="L+R+Down cycling Settings, the FX Control companion&#x27;s two pages, Performance and Window Options, then hiding the window" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/overlay-cycle.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/cf51fc31f25f7d325bcdd763a5b8d617f6fa8f42" aria-label="Selecting NetLatency, then ZR+Right changing Auto to 0 and ZR+Left restoring Auto" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/settings-edit.mp4) |

## Player Info and companion plugins

- **Stealth, Streamer and OC.** On the **You** row, the Stealth eye closes and the Streamer TV turns green
  when enabled. The frame and toggle work in the window and match strip. ZR+X, ZR+Y and ZR+L3 were removed
  in 0.9.0. [Player modes and shortcut history](docs/CONTROLS.md#settings-page).
- **Horizon-OC only when online.** With the game-aware Horizon-OC fork, choose when Smash's saved profile
  may apply. **`always`** follows Horizon-OC's usual behavior (white clock). **`online`** shows green
  while the profile is applied and grey while held back. In online mode the profile stops 15 s after the
  last player disconnects unless one reconnects. [Clock states](docs/CONTROLS.md#settings-page).
- **Compact match strip and live game speed.** In ordinary matches Player Info becomes a two-row strip at
  the top left. Since 0.10.8, the **Settings** strip shows live game speed beside ping and input buffer, with brief
  hints for sustained slowdown or observed freezes. It shows how quickly native elapsed match time advances in
  networked battles, including Sudden Death, and stays out of Training and offline play.
  [Release notes](docs/RELEASE_NOTES_0_10_8.md) · [How it is measured](docs/GAME_SPEED.md).
- **Character-select status.** The fork's status line keeps your profile and input buffer, plus the
  opponent's settings and coloured ping while their station is live.
  [Native character-select and arena display](docs/NATIVE_DISPLAY.md).

| Stealth and Streamer | Horizon-OC clock |
| --- | --- |
| <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/d162d2d44b6a12910d9a55c3b639f47f75ebbf24" aria-label="L+R+X opening the Stealth eye, ZR+Right framing the TV, L+R+X turning Streamer on and off, then ZR+Left and L+R+X closing the eye again" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/privacy-shortcuts.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/53c7961fce22484fcd30027af651cb05f0d0eef2" aria-label="L+R+X on the framed clock switching to always, where the clock turns white, and back to online, where it is grey" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/oc-indicator.mp4) |

*Settings edit, privacy shortcuts and OC indicator are from offline Eden with the 0.10.8 release and the
test-only [hoc-standin](tools/hoc-standin/README.md). The clock stays grey in online mode. No clock was
changed.*

![Online 0.10.8 match strip with You, Net, Profile, ping, buffer and Game 100%](docs/media/match-strip-closeup.png)

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/ff8c0e8a5e88b6524f97072b8476d5bc9521350d" aria-label="Real online game speed near 100%, a 92% peer throttle with the delay-too-low hint, then recovery" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/game-speed.mp4)

*Eden LAN Online Quickplay, 2026-11-29 UTC, 0.10.8 release (build 0.10.8-e7720fd64c92-1794800172).
Continuous 15 s film at 60 frames/s, upper left at source pixels. Normal → peer speed limit lowered to 92%
→ restored to 100%. The release logs no speed value, so the readings are from the strip.*
[Media provenance](docs/MEDIA_PROVENANCE.md#re-shot-online-clips-2026-11-29).

Other mods can add rows or a whole page through the [exported API](docs/PLUGINS.md) and
[Rust SDK](sdk/README.md).

| Separate plugin | What it adds |
| --- | --- |
| [FX Control](https://git.syntaxbyexample.com/intpa/ssbu-fx-control) | Turns down visual effects for ten fighters and eleven stages. Pages **FX Control** and **Stages**. |
| [Legal Stages + Loser Counterpick](https://git.syntaxbyexample.com/intpa/elite-stages-counterpick) | **Stages + Counterpick** limits the stage pool to the ones you check. Its optional counterpick gives the loser their highest-ranked eligible stage in an accepted online 1v1 rematch under your Preferred Rules. |
| CPU Pilot (ssbu-cpu-pilot) | **CPU Pilot** hands P1 to the game's own CPU and back. |
| [TrainingRooms](https://git.syntaxbyexample.com/intpa/TrainingRoomsForUltimate) | Adds **Replay capture** to the shared **Plugins** page. |

<video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/f4c35348b2c251117c00f4cefe6ced4be20be067" aria-label="Stepping a Captain Falcon row in FX Control&#x27;s page from On to Off to Reduced and back to On with ZR+Right" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/fx-control-edit.mp4)

*The menu clips show offline Eden, Deluxe 0.10.8. The overlay cycle and FX Control edits use FX Control
0.3.1. See [Screenshots](docs/SCREENSHOTS.md) for the 1280×720 crops and
[Media provenance](docs/MEDIA_PROVENANCE.md) for the sources and Switch performance caveat.*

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
| Vanilla | **Textures** 3<br>**Presentation** TwoBehind; Vanilla+ (the default) presents at the flush<br>**Console** 1080p, DRS off<br>**Emulator** 1080p, DRS off | **Normal phase** 6, 6, 6<br>**Later phase** 6, 6, 6<br>**Frames saved vs Vanilla** — | **Plain Vanilla, 0.10.8**<br>`D` 3, cue + 10<br><video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/a0dd819fc3efd0337d3251db81137a5e1a2f3363" aria-label="Vanilla first visible Down to first visible crouch" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-vanilla.mp4) |
| LessLag | **Textures** 2<br>**Presentation** OneBehind, presents at the flush<br>**Console** 1080p, DRS on<br>**Emulator** 1080p, DRS off | **Normal phase** 3, 3, 3<br>**Later phase** 3, 3, 3<br>**Frames saved vs Vanilla** **3** | **LessLag, 0.10.8**<br>`D` 0, cue + 7<br><video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/35db4f00b32390e276ee7962c2f9d5c3e2885776" aria-label="LessLag first visible Down to first visible crouch" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-lesslag.mp4) |
| LLUltra | **Textures** 2<br>**Presentation** Immediate, earlier flush, presents at the flush<br>**Console** 576p, DRS on; `ultra_resolution` raises it to 720p or 1080p (0.7.0 menu labels: LLUltra+ / LLUltra++)<br>**Emulator** 1080p, DRS off | **Normal phase** 2, 2, 2<br>**Later phase** 2, 3, 3<br>**Frames saved vs Vanilla** **4** normal, **3–4** later | **LLUltra, 0.10.8**<br>`D` 0, cue + 6<br><video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/2f8c5f45ad1eb5a554015ca548ec0ca2c9c72f35" aria-label="LLUltra first visible Down to first visible crouch" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-llultra.mp4)<br><br>**LLUltra, late press, 0.5.2**<br>3 frames<br><video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/65447ae76114740622756a97983f5c7d94db97ee" aria-label="LLUltra input to crouch, input late in the frame" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/latency-llultra-later.mp4) |
| LLDoubles | **Textures** 3<br>**Presentation** OneBehind, presents at the flush<br>**Console** 1080p, DRS on<br>**Emulator** 1080p, DRS on | **Normal phase** 4, 4, 4<br>**Later phase** 4, 4, 5<br>**Frames saved vs Vanilla** **2** normal, **1–2** later | No clip. |

The first three clips are 60 frames/s films of the 0.10.8 release (2026-11-29), with each film frame
held for half a second. `D` counts present intervals from the first visible Down marker to the first
visible crouch. Cue offsets count film frames from the test cue to the first crouch and are indications
only because the cue-to-injection time is unknown. The fourth clip is the 0.5.2 capture.
[What the films measure](docs/LATENCY_METHODOLOGY.md#films-0108).

These are emulator captures with synthetic input, not Switch input-to-photon measurements.

## Settings and troubleshooting

| Where | What to keep or look up |
| --- | --- |
| `sd:/ultimate/ssbu_online_deluxe_rewrite/config.ini` | Created with defaults on first boot. Menu edits save automatically. [Configuration, boot flags and Eden overrides](docs/CONFIGURATION.md). |
| `sd:/ultimate/ssbu_online_deluxe_rewrite/` | Logs: `install.log`, `events.log`, `hang-trace.log`, `renderer-status.txt`, `panic.log`. Keep the exact NRO and its debug bundle when reporting a crash. [Debugging](docs/DEBUGGING.md). |

## Optimizations added by this rewrite

- **Dispatcher backoff** (`dispatcher_backoff`) gives other tasks CPU time when the main task finds no
  work. Locks and checks stay as they are.
  [How it works and the 2026-10-25 Switch report](docs/DISPATCHER_BACKOFF.md).
- **Present at the flush** (`early_present`) queues the frame for display as soon as its commands are
  submitted. Both switches default on and are new to the rewrite.
  [How it works](docs/RENDERING.md#present-at-the-flush-040) ·
  [How Deluxe LessLag and LLUltra work](docs/LESSLAG_LLULTRA.md).

![Dispatcher backoff, before and after](docs/media/dispatcher-backoff-before-after.svg)

![Presenting frame 99 before or after CPU work on frame 100](docs/media/present-at-flush-timeline.svg)

Conceptual timing diagram, not a measured trace.

*Eden A/B, 0.10.8 release, 2026-11-29. A 160 % CPU quota was chosen to reproduce the console's
character-select dip. LessLag, Performance view open.*

| Scene | Both off (upstream behaviour) | Both on |
| --- | --- | --- |
| Character select, hand sweep | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/792a07e07b1c7be24834c0defcaa679e63b4f43b" aria-label="Character select, switches off" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-css-off.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/c0cbb96ee8390c1649d7336c6332f442950f6011" aria-label="Character select, switches on" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-css-on.mp4) |
| Training, LessLag, Pyra Blazing End | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/1c10ad9c9957a5f8da5a98fe74f32119768eb683" aria-label="Training, switches off" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-effects-off.mp4) | <video src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/83f5036f6331bdc9f2a64012dab9fba48ad85ee3" aria-label="Training, switches on" autoplay muted loop playsinline controls></video> [Open the clip](docs/media/toggles-effects-on.mp4) |

The console went from 49.9 to 59.85 fps on the hand sweep with the 0.4.0 fix. In these Eden clips the hand
sweep runs at 45 to 51 frames a second with both switches off and at 60 with them on. Blazing End differs
by a few frames at most (56 to 59 against 59 to 60). The Training controller is the Smash Gamepad Overlay
plugin. [Eden quota, clip procedures and measurements](docs/EMULATOR_METHOD.md) ·
[Console results](docs/RENDERING.md#measured-results).

## Developer guides

- [Build commands, toolchain and packaging](docs/BUILD.md) · [ImGui dependency](docs/IMGUI_DEPENDENCY.md)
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
