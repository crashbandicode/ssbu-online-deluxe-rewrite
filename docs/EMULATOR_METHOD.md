{% raw %}
# Mimicking the Switch in Eden

Eden on a desktop CPU does not show the frame drops the console shows. The
emulator's per-frame CPU work is a fraction of the 16.7 ms budget, so a
two-image profile never misses a refresh and the character-select stall, the
move drops and the effect of the dispatcher backoff are invisible. To make an
emulator clip or capture say something about the console, the emulator has to
be **biased** until its CPU budget per frame resembles the console's. This
page records how that is done for this project's clips and A/B runs.

## What the Switch experiences

From the console captures in [validation](VALIDATION.md) and the move ledger:

- The CPU is four Cortex-A57 cores at 1020 MHz (the Performance row **Clock**
  and the `# clock=` capture header record it since 0.5.3). The main thread's
  frame update is about 10 ms at idle in Training and 13.7 ms on the
  character select (16.3 ms while the hand moves); moves such as Kirby Hammer
  or Blazing End pushed the LLUltra work p90 to 12–16.5 ms in the 2026-10-15
  captures.
- The GPU at 576p takes 3.4–5.3 ms per frame under LLUltra; LessLag and
  Vanilla pipeline it behind the next frame's CPU work.
- A two-image profile (LessLag, LLUltra) has no third buffer to absorb a late
  present. If the frame's CPU work plus the present lands after the vblank,
  the next acquire waits a whole refresh: the exact 33 ms frames of the
  2026-10-14 console captures (character select at 49.9 fps before 0.4.0).
- The game's dispatcher spins on empty queues while a worker finishes a job;
  on the character select that is about 5 ms of every main-thread frame. With
  CPU to spare it costs nothing; without, it is the margin that makes the
  present late.

## What the bias is

A **CPU quota on Eden's systemd unit**, with a short period so the throttling
is felt inside every frame rather than once per 100 ms:

```powershell
systemctl --user set-property <eden unit> CPUQuota=120% CPUQuotaPeriodSec=5ms
```

`120 %` means the whole Eden process tree may use 1.2 cores' worth of time in
each 5 ms period. Eden's guest CPU thread then runs at a cadence close to the
console's, and the two-image stall reappears on the character select. The
settings this project has used:

| Quota | Period | Used for | Result |
| --- | --- | --- | --- |
| 175 % | 5 ms | Dispatcher backoff A/B/A on the character select, LessLag (0.3.1); the calibrated before/after clips (2026-10-16) | 52 → 59 fps with the hook, 18 % less CPU per frame; Vanilla and LLDoubles stayed at 60 |
| 120 % | 5 ms | FX Control effect campaign (2026-10-15); first before/after clip attempt | far harsher than the console (35 fps on the character select with both switches off); every FX mode sits at the quota's ceiling, so On/Off/Reduced compare by worst interval |
| none | — | latency trials, control runs | 60 fps everywhere; the stall does not appear |

### Calibrating the quota to the console

The quota is a dial, so it was swept against the console's two known
numbers for the character-select hand sweep: **49.9 fps** before the
present-at-flush fix and **59.85 fps** after it. One Eden run, build
`0.5.3-d10fce5eeb59`, LessLag, both switches off, the same 20 s hand sweep
at each step, three `game_fps` samples and the Performance view's FPS row:

| Quota | `game_fps` samples | FPS row |
| --- | --- | --- |
| 175 % | 50.0 · 51.0 · 52.0 | 52 |
| 160 % | 46.9 · 45.1 · 47.3 | 46 |
| 150 % | 40.9 · 43.9 · 40.0 | 43 |
| 140 % | 38.0 · 38.0 · 34.8 | 38 |
| 130 % | 32.9 · 31.0 · 36.1 | 35 |
| 120 % (first attempt) | 34.0 | 35 |

**175 %** is the calibrated value: the off state lands on the console's
49.9, and with both switches on the same quota gives 60.0 on the character
select (console 59.85) and 60.0 in Training with Pyra's Blazing End. The
off state in Training read 52–57 fps at 175 %. The quota is applied after
the run starts (the unit name is in the launcher's `run.json`), kept
identical for the "before" and "after" state of an A/B, and written into the
notes of the run. The calibration holds for this host (Yoga, Intel Lunar
Lake) and this Eden build; another machine needs its own sweep against the
same two console numbers.

## What the bias does and does not reproduce

- It reproduces the **CPU-side** budget: frame update time against the
  16.7 ms vblank, the dispatcher spin, the present position in the frame.
  Those are what dispatcher backoff and present-at-flush act on, so an A/B
  under quota is a fair test of their mechanism.
- It does **not** reproduce the console GPU (the desktop GPU finishes a 1080p
  frame in a fraction of the Switch's 576p time), memory bandwidth, the
  Horizon scheduler or thermal behaviour. Emulator frame rates are therefore
  not console numbers; a quota that gives 52 fps in Eden says nothing about
  the console's 49.9 except that the same mechanism is at work.
- Eden's own frame pacing adds noise. Clips use the Performance view's own
  fps line (the plugin's render-callback count, the same measurement as on
  the console), not Eden's status bar.

## Procedure used for the clips

1. Private display (headless weston + Xwayland, `tools/PrivateDisplay.ps1`),
   isolated Eden profile, the build under test staged in its `sdmc`, Vulkan,
   docked 1080p, speed limit 100 %, no Eden frame-rate or resolution tweaks.
2. Deluxe `config.ini`: `platform=emulator`, `render_mode=lesslag`,
   `auto_profile=false`, then the switch under test
   (`early_present=false` / `dispatcher_backoff=false` for the "before"
   clip, both `true` for "after"). The INI is read at start, so each state
   is its own Eden run.
3. Launch, apply the quota, load the game, open the Deluxe window on the
   **Performance** view and leave it open: the fps line and the `Backoff`
   row are part of the clip.
4. Record 6 s at 12 fps, **1280 px wide**, through the emulator's own GIF
   recorder (game frames, not a desktop capture): character select with the
   hand sweeping the roster; Training on the Training stage, LessLag, Pyra's
   Blazing End at a stopped CPU. The published clip is then composed from
   that recording (`compose_gifs.py` in the evidence kit): the frame is
   downscaled to 640 px with Lanczos, the Deluxe Performance panel is cut
   from the full-resolution frame and pasted over its own position at 2×, and
   every frame is quantized against one palette for the whole clip. The
   recorder's own 640 px GIFs (first attempt) were too coarse to read the
   panel.
5. Copy `renderer-status.txt` after each clip (`early_presents`,
   `early_present_skips`, `clock`), the Performance view's `Backoff` row (it
   is not in that file) and the recorder's frame and drop counts into the run
   notes.

These clips are kept as `docs/media/toggles-*-v053.mp4`
([character select, off](media/toggles-css-off-v053.mp4),
[character select, on](media/toggles-css-on-v053.mp4),
[Training, off](media/toggles-effects-off-v053.mp4),
[Training, on](media/toggles-effects-on-v053.mp4)); the run notes and the exact
quota are in the evidence root beside the captures. The current
`toggles-*.mp4` clips are the
[2026-11-29 re-shoot](#re-shot-clips-2026-11-29) on 0.10.8, at a quota of 160 %.

## Result of the 2026-10-16 clips (calibrated, 175 %)

Build `0.5.3-d10fce5eeb59`, quota 175 % / 5 ms for both states, LessLag,
docked 1080p, Eden GIF build on the private display, Terry as the Training
CPU in both runs. `game_fps` is Eden's own counter sampled right after each
6 s clip; the Performance view in the clip agrees within a frame or two.

| Scene | Switches off | Switches on | Console |
| --- | --- | --- | --- |
| Character select, hand sweep | 50–53 fps during the sweep (52.8 after the clip), Backoff `Off (ini)`, `early_presents=0` | 60.0 fps, Backoff 2 782/s 50 µs, `early_presents=4228` (one per present) | 49.9 → 59.85 |
| Training, Pyra Blazing End at a stopped CPU | 52.0 fps, `Off (ini)`, 0 | 59.0 fps, 1 398/s 50 µs, 12 568 | 60 with the switches on |

The recorder reported 72 / 73 / 73 / 73 frames and no dropped frame over the
four clips. A first attempt at 120 % gave 35 / 58 fps on the character select
and 29 / 52 in Training: the same direction, but an off state far harsher than
the console, which is what the calibration sweep above corrects.

Caveat for every emulator run: the **Clock** row and the `# clock=` header
read the host CPU (about 4.2 GHz here, reported as `oc`); they mean
something only on the console.

## Re-shot clips (2026-11-29)

The four `toggles-*.mp4` clips in the README were filmed again with the
published 0.10.8 release on 2026-11-29 (times in UTC). They replace the
2026-10-16 clips, which stay as `toggles-*-v053.mp4` with the results above.
LessLag, Performance view open. The two comparison states are
**Both off (upstream behaviour)** and **Both on**.

This re-shoot differs from the procedure above in these points:

- **Build:** release NRO, build `0.10.8-e7720fd64c92-1794800172`, SHA-256
  `30cb25ddea78b2f14ec4da0c4a0306fb314eed7a4cafc3a29d17beca72770c33`, hashed in
  each run's own plugin folder before filming.
- **Emulator:** Eden release `4c932bff04`, AppImage SHA-256
  `8693341198859f6ebd3abb860100139359c2283e5e27f57e944936b0a935e643`, muted,
  fullscreen at 1x on a private 1920×1080 display, on the same Yoga.
- **Quota:** 160 % with a 5 ms period on the run's own Eden unit, the same for
  both states, read back from systemd before each take. It was calibrated
  again for this re-shoot; the sweep is below.
- **Runs:** two Eden runs, Smash 13.0.5: `filmx2-f-rc16-yoga-1` (both switches
  `false`, 01:09 to 01:45) and `filmx2-g-rc16-yoga-1` (both `true`, 01:46 to
  01:58). Each `config.ini` was pinned before the start and read back before
  each take: `render_mode=lesslag`, `auto_profile=false` and the two switches.
- **Other plugins loaded:** the operator's full card set of that day:
  TrainingRooms 0.2.0-rc.16, ARCropolis v4.1.1-patched.4 with the card's seven
  mod folders switched on, Smash Gamepad Overlay 0.5.0, a test bridge, the
  test-only [hoc-standin](../tools/hoc-standin/README.md) and 16 other plugins.
- **Hand sweep:** a stick macro of 6.6 s without buttons: the hand goes to the
  upper left corner, down into the roster, then left and right across its
  upper rows. Before the measurements, an unfilmed pass with a still every
  second checked that the hand stays over the roster.
- **Fighters:** Training on the Training stage, Pyra against a standing CPU
  Kazuya (Terry in October). Player 1 was set to Pyra through TrainingRooms'
  fighter setting after Training was entered; the game's roster was read back
  as Pyra and Kazuya before and after each Training take. Kazuya wears a
  different costume in the two runs.
- **Warm-up:** Blazing End was played twice before each Training film started.
  In two earlier runs of this re-shoot at 175 %, which are not published, the
  first pass after a start dipped further than the next one (41 against 52
  distinct frames with the switches off, 48 against 60 with them on).
- **Capture:** the whole display at 60 frames/s (MJPEG), inputs sent with the
  test bridge off. Each clip is one continuous take, the whole frame reduced
  to 1280×720 (Lanczos), H.264, yuv420p, 60 frames/s, CRF 23, no audio.
  Nothing is pasted or enlarged, unlike the composed October clips.
- **Not Deluxe, in frame:** the controller at the bottom centre of the two
  Training clips is drawn by the Smash Gamepad Overlay plugin.

### Quota for the re-shoot: 160 %

175 % no longer reproduces the console's dip in this set-up. In run
`filmx2-f-rc16-yoga-1`, with both switches off, the hand sweep was played at
several quotas and Eden's `game_fps` was read once a second during each
sweep. The first two readings of a sweep are left out (the hand is on its way
to the corner).

| Quota | Sweeps | Readings | Median | Range |
| --- | --- | --- | --- | --- |
| 175 % | 1 | 5 | 56 | 55–59 |
| 165 % | 1 | 5 | 55 | 50–56 |
| 155 % | 1 | 5 | 50 | 48–53.7 |
| 155 %, repeated | 1 | 6 | 48 | 47–50.1 |
| 160 % | 3 | 18 | 49.0 | 45–53 |
| 155 % | 3 | 18 | 47.0 | 41–52 |
| 160 %, right before the takes | 3 | 16 | 50.0 | 47–55 |

The aim was a reading inside 50 to 53, as in October. Single sweeps scatter
by several frames a second, and the step from 165 % (55) to 160 % (49) jumps
over that range. **160 %** was taken as the measured value nearest the
console's 49.9.

The same quota buys more frames now than in October's sweep above: 175 %
read 50 to 52 then and reads 56 here; 160 % read 45 to 47 then and reads 49
to 50 here. The Eden build, the Deluxe build, the other plugins loaded and
the sweep's path all differ from October. The newer Eden release is the
expected cause; which of them moved the value was not measured.

### The four clips

The fighter-select films are 13 s and the Training films 12 s. "Distinct
frames" counts the different pictures among the film's 60 per second; a film
length equal to the take length means the capture itself delivered every
frame on time. `game_fps` is Eden's own counter, read during the take. The
Backoff row is read in one frame of each clip.

| File | Length | Film seconds in the clip | Distinct frames in each film second | Film length / take length | Eden `game_fps` during the take | Backoff row | SHA-256 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `toggles-css-off-original.mp4` | 9.50 s | 0.5–10.0 | 48 45 50 49 49 51 49 48 49 45 50 45 47 | 1.003 | once a second from 1.0 s to 9.0 s: 48 46 50 49 49 51 49 48 49; 47 at 10.5 s | `Off (ini)` | `7295e100afd8f623d77ab91fb8cbdb0d57430af0a6eba866a964f7fdd91d5d47` |
| `toggles-css-on-original.mp4` | 9.50 s | 0.5–10.0 | 60 in all thirteen | 1.002 | 56 at 1.0 s; once a second from 2.0 s to 7.0 s: 60 60 60 59.9 60.1 60; 60 at 8.5 s | `2184/s 50 us` | `b10796269cee0263b457ed367e45d9a6baac324d59d608184cbe5f15fa11765b` |
| `toggles-effects-off-original.mp4` | 6.45 s | 0.50–6.95 | 58 59 56 59 58 58 59 57 59 60 59 59 | 1.002 | 13 readings from 1.0 s to 7.6 s: 54 59 57.9 55.9 57.1 60 59 58 57 57 58 60 59 | `Off (ini)` | `9e437f6b5eface5e5e874874bcb6c95ebe2b596038ee8639ed9306ef7a72312a` |
| `toggles-effects-on-original.mp4` | 7.50 s | 0.5–8.0 | 60 60 60 60 60 59 60 60 60 60 60 60 | 1.002 | 13 readings from 1.0 s to 7.6 s: 59 60 60 60 60.1 60 60 60 60 59 59 60 60 | `1216/s 50 us` | `49e0780499dc0dda69c8cbc50cc88baa7bfced9cb0415f981970d8762dcd4d02` |

What these clips show, and what they do not:

- **Hand sweep:** 45 to 51 distinct frames a second with both switches off
  and 60 with both on. The console went from 49.9 to 59.85.
- **Blazing End:** 56 to 59 with the switches off and 59 to 60 with them on.
  Once the move has been played, the Training scene differs by a few frames
  at most at this quota. That is a smaller difference than in the October
  pair (52.0 against 59.0 at 175 %).
- **The two Training clips are not the same scene frame for frame.** With the
  switches off the sword stops short of Kazuya and his damage stays at
  32.3 %. With them on the second throw hits him (35.8 % to 45.7 %) and the
  camera widens. He stood at a different distance after each run's warm-up.
- **One take per clip.** No take of these two runs was discarded.
- `renderer-status.txt` was not copied in these runs, so `early_presents` is
  not reported for them.

Raw takes, receipts and review frames are kept outside the repository in the
operator's evidence folder `phase23/refilm/film-x2/`.

{% endraw %}
