{% raw %}
# Configuration

Settings are created at:

```text
sd:/ultimate/ssbu_online_deluxe_rewrite/config.ini
```

Set `logging=off` to disable Deluxe's diagnostic files, including events,
install, hang traces, panic reports, renderer status, fighter ticks, match
logs, timing captures and coverage files. The default is `logging=on`.
You can also switch it in **Window Options → Logging**. Existing files stay
on the card. Menu changes still save to `config.ini` with logging off.

Default configuration:

```ini
# Online Deluxe settings
version=1
input_buffer=auto
render_mode=vanilla
auto_profile=true
platform=console
stealth=true
logging=on
streamer=false
drs_moves=none
drs_adaptive=false
drs_adaptive_threshold_ms=17.5
drs_adaptive_trigger_frames=6
drs_adaptive_release_frames=90
ultra_resolution=576
hide_pages=none
perf_view=graph
early_present=true
dispatcher_backoff=true
vanilla_plus=true
hints=true
```

| Key | Values | Meaning |
| --- | --- | --- |
| `input_buffer` | `auto`, `0`–`25` | The game's online input buffer (NetLatency) |
| `render_mode` | `vanilla`, `lesslag`, `llultra`, `lldoubles` (also the restart-only experiments `lesslag_core`, `doubles_core`) | Saved manual profile; see [Rendering profiles](RENDERING.md) |
| `auto_profile` | `true`, `false` | Let the scene choose the profile |
| `platform` | `console`, `emulator` | Selects the Auto table and resolution policy. Since 0.8.1 it also selects how the Horizon-OC client asks sm whether `hoc:clk` exists: TIPC on a console (the only framing Atmosphère accepts for that query), CMIF on an emulator (Eden's TIPC answer is always "absent"; see [hoc-standin](../tools/hoc-standin/README.md)) |
| `stealth` | `true`, `false` | Suppress the recognition beacon and settings payload. The peer settings exchange (the peer's announced settings on the Settings page's Opp line; the Peer row before 0.6.0) needs Stealth Off on both peers, and the value is latched per connection, so start a new online session after changing it |
| `streamer` | `true`, `false` | Hide remote identities and restore the original native styles |
| `drs_moves` | `none`, `all`, or comma-separated move names (below) | 0.5.2 experiment: lower the internal resolution one level while a named move's status is active; see [Rendering profiles](RENDERING.md) |
| `drs_adaptive` | `true`, `false` | 0.5.2 experiment: lower the resolution one level after a run of presents slower than the threshold, restore after a run within budget |
| `drs_adaptive_threshold_ms` | `10.00`–`40.00` (up to two decimals) | Present interval that counts as a late frame; 16.67 is one vblank, the default 17.5 allows about 0.8 ms of jitter |
| `drs_adaptive_trigger_frames` | `1`–`60` | Consecutive late presents before the resolution drops (default 6, one tenth of a second) |
| `drs_adaptive_release_frames` | `1`–`600` | Consecutive presents within budget before the resolution is restored (default 90, 1.5 s) |
| `ultra_resolution` | `576`, `720`, `1080` | Console LLUltra's base resolution (default `576`, the fork's choice). The 0.7.0 compact menu folds the former UltraRes row into one **NetProfile** stop: LLUltra / LLUltra+ / LLUltra++ mean 576p / 720p / 1080p. Left/Right leaves that stop in either direction and remembers the resolution; entering it recalls the saved value. While manual console LLUltra is selected, **L+R+X** with NetProfile highlighted cycles 576 → 720 → 1080 → 576 in place ([Controls](CONTROLS.md)). Existing INI files need no migration: `render_mode=llultra` and this key remain separate. `1080` is offered for overclocked consoles because the operator reports 720p held 60 under Horizon OC (statement, no capture). DRS still steps down from the base; emulator and other console profiles ignore the key. Other numbers are refused. See [Rendering profiles](RENDERING.md) |
| `hide_pages` | `none`, or a comma list of `plugins`, `own_pages`, `performance` | 0.5.3: pages the window chord skips. `plugins,performance` makes the cycle Settings → each plugin's own page → Window Options → hidden, so a measurement session reaches the first own page (for example FX Control) in one tap. Settings and Window Options are always in the cycle. Since 0.6.0 they are rows of the **Window Options** page (until 0.5.7 they were Settings rows), which toggle them live; Debug keeps its own chord (since 0.10.5 only with `debug_view=on`). `own_pages` hides every plugin's own page at once: since 0.10.0 no row writes it (each own page has its own row, see `hide_plugin_pages`), a file that has it keeps all own pages hidden, and the first own-page row edited replaces it with one `hide_plugin_pages` id per own page. See [Controls](CONTROLS.md) |
| `hide_plugin_pages` | `none`, or a comma list of plugin ids | 0.10.0: the own pages the window chord skips, one by one, by the id the plugin registered (`fx_control`, `ssbu_cpu_pilot`, `stages_counterpick`); the rest of the own pages stay in the cycle. Each own page's **Window Options** row (titled with the plugin's label) toggles its id live. Ids are sorted on save; an id whose plugin is not installed is kept, so its page stays hidden if the plugin comes back. Written only while an id is listed, so the default file above stays loadable by older builds; an older build rejects a file that contains the key and starts with defaults |
| `early_present` | `true`, `false` | 0.5.3: present the acquired image at the flush that submitted it, the 0.4.0 fix for the two-image profiles' character-select stall (LessLag; LLUltra and LLDoubles since 0.5.2). `false` keeps the game's own present order everywhere, which is what upstream does. Read at start. The before/after is shown in [Optimizations added by this rewrite](../README.md#optimizations-added-by-this-rewrite) |
| `vanilla_plus` | `true`, `false` | 0.5.6: Vanilla+. With it on (the default) the Vanilla profile keeps the game's own three-image swap chain but presents the acquired image at the flush that carried that frame's last submission, one CPU update earlier than the game presents it, as the render-opts profiles do (see [Vanilla+](RENDERING.md#vanilla-056)). `render_mode` defaults to `vanilla` and `auto_profile` to `true`, so the shipped default is Vanilla+, and Auto's Vanilla choice outside matches is Vanilla+ too. The NetProfile row, the strip and the native banner read `Vanilla+` (`Vanilla+*` in the cleanup hold, `Auto:Van+` in Auto) while it is on and plain `Vanilla` when off. Toggled live by **L+R+X** with NetProfile highlighted ([Controls](CONTROLS.md); only there since 0.9.0), which saves it, except while manual console LLUltra is selected: that chord cycles `ultra_resolution` instead and leaves this flag unchanged. An external edit needs a restart. `early_present=false` still disables every early present, Vanilla+ included. The peer exchange still announces Vanilla. The first console boot (0.5.6) counted `early_present_mismatches=0` over 89,500 presents; the visual, chord and latency checks are owed ([Status](STATUS.md)) |
| `dispatcher_backoff` | `true`, `false` | 0.5.3: let the dispatcher idle-backoff hook sleep ([Dispatcher backoff](DISPATCHER_BACKOFF.md)). `false` leaves the hook installed but asleep, so the game spins as upstream does; the Performance row **Backoff** reads `Off (ini)`. Read at start. The `DISABLE_BACKOFF` flag still skips the install entirely |
| `perf_view` | `graph`, `number` | 0.5.3: the frame-time block at the bottom of the vertical Performance and Debug pages as the 180-sample plot (default) or the mean as text, which is less draw work while measuring; also the row **PerfView**, which is on the Window Options page since 0.6.0 (until 0.5.7 a Settings row). Since 0.6.0 the Settings page has no plot, only the one-line performance footer, so the key does not affect it. The compact match strip is text either way |
| `hints` | `true`, `false` | The dim chord hints under Settings and Window Options (since 0.9.0 the You-row mode chord, ZR+Left/Right then L+R+X; 0.7.0–0.8.1 named ZR+X Stealth / ZR+Y Streamer, and ZR+L3 OC with the fork). Default `true`; an older file without the key keeps the hints. The Window Options **Hints** row toggles it live; an external edit needs a restart. A pending Stealth reconnect notice remains visible with hints off. See [Controls](CONTROLS.md) |
| `hoc_oc` | `always`, `online` | 0.8.1: when Horizon-OC may apply Smash's saved profile. Needs the game-aware hoc-clk fork; stock Horizon-OC ignores it and shows no You-line clock to toggle. `always` (the default, and a missing key) is Horizon-OC's own behavior. `online` holds the profile back, using Horizon-OC's own global profile or stock clocks instead, except while the game is connected to another player (Pia RTT samples, internet or local wireless) and for 15 s after the last sample. The profile itself is never read or written by Deluxe, and no clock value is sent. Written only when `online`, so the default file above stays loadable by older builds; an older build resets a file that contains `hoc_oc=online`. Toggled live by **L+R+X** with the You line's clock framed (0.9.0; **ZR+L3** on Settings in 0.8.1) ([Controls](CONTROLS.md)) |
| `debug_view` | `on`, `off` | 0.10.5 (not released yet; 0.10.4 has no such key, and its Debug chords always work): the developer Debug view. `off` (the default, and a missing key) makes L+R+Plus and L+R+Minus do nothing in Deluxe, and Plus or Minus held with L+R+Down a plain page step, so they leave TrainingRooms' Minus menu shortcut, the game's Plus pause and the replay Quit (L+R+A+Plus) alone. `on` restores the Debug view and its timing-capture chord; even then it never opens or closes while A is held. Timing captures still start from the `CAPTURE_*` flags below. Written only when `on`, so the default file stays loadable by older builds; an older build resets a file that contains `debug_view=on`. Read at start |

Legacy keys that earlier builds wrote are read and ignored, so an existing file
is not reset: `effects` and `effects_scope` (FX moved to ssbu-fx-control in
0.5.0), `fps_boost` and `peer_observer` (both features removed on 2026-10-17).
The next save drops them.

## Dynamic-resolution experiment (0.5.2)

Both keys are off by default and only act where dynamic resolution is on,
that is under console LessLag and LLUltra and under LLDoubles on both
platforms (Vanilla, and LessLag and LLUltra on an emulator, ignore them).
Neither needs smashline. The move table reads
the fighter kind and status the Main hook already samples; the adaptive
trigger reads the present intervals the renderer already counts. The
Performance page and the Debug view show both (`DRS moves`, `DRS adaptive`) and `renderer-status.txt`
carries the settings and the push/pop counters; every edge is event code 108.

Move names for `drs_moves`: `falcon_punch`, `pyra_side_b`, `pyra_neutral_b`,
`pyra_up_b`, `mythra_specials`, `palutena_explosive_flame`,
`ness_pk_thunder`, `lucas_pk_thunder`, `kirby_hammer`, `byleth_specials`,
`inkling_roller`. Example:

```ini
drs_moves=pyra_side_b,pyra_neutral_b,kirby_hammer
drs_adaptive=true
drs_adaptive_threshold_ms=17.5
```

Use the explicit `platform=emulator` setting in Eden. The
[Eden test configuration](../config/eden-test.ini) contains that override.

`effects` and `effects_scope` are ignored since 0.5.0. Character FX is the
separate [FX Control](https://git.syntaxbyexample.com/intpa/ssbu-fx-control)
plugin, and its settings belong to `sd:/ultimate/ssbu_fx_control/config.ini`.
A 0.4.x file that still has the two keys loads with every other setting
intact; the next menu edit saves the file without them. Neither plugin copies
the old values into the FX Control file.

Menu edits apply live and are written by the background thread within about
half a second. External INI edits require restarting Smash. `config.previous.ini`
retains the previous valid configuration for recovery. An explicit
`stealth=false` stays false; missing Stealth settings default to true.

## Boot flags

Empty files in the same directory, read once at boot:

| File | Effect |
| --- | --- |
| `CAPTURE_CSS` | Arm a 30 s capture on every character-select entry ([Captures](CAPTURES.md)) |
| `CAPTURE_MATCH` | Record every match ([Captures](CAPTURES.md)) |
| `CAPTURE_TIMING` | Not a flag: write a label into it to start one capture |
| `DISABLE_BACKOFF`, `DISABLE_NATIVE`, `DISABLE_MENU`, `DISABLE_SCENE`, `DISABLE_BUFFER`, `DISABLE_RENDERER`, `DISABLE_PIA`, `DISABLE_HOC` | Bisection switches; see [Debugging](DEBUGGING.md). `DISABLE_FX` is ignored since 0.5.0 |
| `DISABLE_LESSLAG_FIELDS`, `PROBE_RENDER_POLL` | Renderer probes, not settings: the first skips LessLag's three flush stores, the second keeps the game's own render-poll wait where a profile would skip it |

{% endraw %}
