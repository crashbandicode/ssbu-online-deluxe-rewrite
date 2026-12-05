{% raw %}
# imgui-smash dependency (embedded host)

The global overlay embeds the imgui-smash NVN backend in this NRO and uses it
when no standalone imgui-smash host is loaded. A standalone host is
`libimgui_smash.nro`, or another NRO that carries the same exports, as the
original Elite Legal Stages NRO did. When its exports match the pinned ImGui
19263 layout, this NRO borrows that context and does not start a second
backend. Legal Stages + Loser Counterpick, which replaces the original Elite
plugin, links no ImGui; it adds a page to Deluxe's window through the plugin
API ([Plugins](PLUGINS.md)). There is
no `imgui-api` crate and no `Layout::Draw` hook. The active backend interposes
`nvnBootstrapLoader` and draws inside the `nvnQueueSubmitCommands` wrapper, so
the overlay is available in every scene.

## Pinned artifact and sources

Since 0.3.8 the backend is built from the operator's Forgejo fork, which
carries the former local renderer patch as a commit plus the memory trims and
font work below. That work was done on the fork's `deluxe`,
`unicode-shared-font` and `sparse-codepoint-index` branches. All three were
merged into the fork's `main` on 2026-11-13 and deleted; the commits keep
their hashes. The 0.10.9 pin is included in the fork’s [v1.3.0 release](https://git.syntaxbyexample.com/intpa/imgui-smash/releases/tag/v1.3.0).
The note in the pinned manifest records its publication state at build time. The compiled archive stays in the ignored
`target/native/imgui/` directory.

| Item | Value |
|---|---|
| Static archive | `libimgui_smash.a`, 15,121,360 bytes |
| SHA-256 | `5f895b8b406a559a0315cc23a359b4804958265511d3abc0dbe6cd85ddbac305` |
| Source | `https://git.syntaxbyexample.com/intpa/imgui-smash`, archive source commit `8afc0d1a43600e9172c874dc1af9e8bcff3080f7` |
| Upstream | `Coolsonickirby/imgui-smash` at `bb47b205ed0be2fb864269ee2d37fc886b81221e`, the fork's base |
| ImGui submodule | `2b415e642b002f4312ac02f6bfa955960f8bd3b6` (unchanged in the tree; the fork's CMake applies `imgui-smash/patches/imgui/0001-paged-codepoint-index.patch`, `09e7b2fd…`, to a copy) |
| Historical patch | `patches/imgui-smash/renderer-bb47.patch` (`4e138e35…`), now fork commit `ae77450`; no longer applied by the tool |

Previous pins: 0.10.5–0.10.8 archive `c1e4471b354565ab97b2c8d5b5698a70f774a991c540fce7fc12511fb42c0d88`,
14,820,452 bytes (fork `main` `f9844e9`, also the standalone 1.1.0 archive);
0.10.4 archive `26ea2c3b8f401b710d0827efe10cb4059de091757b9254dd832b5e5e0a84d58d`,
14,788,410 bytes (fork `sparse-codepoint-index` `9405a49`); 0.10.3 archive `3141ede99c1c4edea759556f8cd706c3a8d77702820375d2dd9f5a97040eddf8`,
14,753,490 bytes (fork `unicode-shared-font` `bec80ec`); archive `666401152c6e624cebcd7896c5ef198f6c8b8f0daae21519585b48cd309a9dbc`,
14,545,660 bytes (fork `966835c`, the glyph budget; in a 0.10.3 build that was
never released); 0.3.9–0.10.2 archive `09b296a0f5c67641d229bb4a6d8b170f75281368da3957d666af424476bc2731`,
13,851,844 bytes (fork `deluxe` `c185303`); 0.3.8 archive `8a06be16dbfd50d10bac81ee5bdd2ffa9cd3472773151cc45f1c2101541f8f7c`,
13,851,556 bytes (fork `7f0e47c`); 0.3.0–0.3.7 archive
`6c9591cc9f140ca6ce2efee2cdcaa0d8278b43319ea497b3f2434ce19d09ccca`,
17,181,302 bytes, built from upstream `bb47b205` plus the local patch.

The renderer correction prevents overlapping ImGui frames and gives each
in-flight overlay submission its own command, control, geometry and uniform
storage. Eight slots are reused only after a nonblocking fence check reports
completion. If all slots are busy, that overlay draw is skipped. Exhausted
command memory uses a bounded reserve to finish and discard the unsubmitted
draw safely. Since 0.3.9 each slot's command pool is one 64 KiB memory-pool
page (32 KiB initial + 32 KiB reserve; was 256 KiB + 256 KiB) and its control
block is 16 KiB (8 KiB + 8 KiB; was 64 KiB + 64 KiB): the largest recording
seen across the Eden evidence with Deluxe and Elite open together is 1,256 B
of command memory and 120 B of control memory, so the initial budgets keep
more than 25x that before the reserve is touched. Over eight slots the pool
and heap cost falls from 5 MiB to 640 KiB; geometry buffers stay demand-grown
(64 KiB initial, 1 MiB cap) and the 4 KiB uniform buffer is unchanged.
`renderer-status.txt` (`imgui_draw_max_command`, `imgui_draw_max_control`,
`imgui_draw_overflow`) shows the live maxima on the embedded host.

### Fork branch `deluxe` (2026-10-14)

| Commit | Change |
|---|---|
| `ae77450` | Renderer correction (the former `renderer-bb47.patch`, applied verbatim) |
| `8ef779e` | Crate root replaced with the standalone companion crate (drops `imgui-api`, prefixes the bootstrap hook, links a pinned archive); reproduces archive `6c9591cc` and the installed standalone NRO `9a9e575c` byte for byte |
| `b923d90` | `IMGUI_DISABLE_DEMO_WINDOWS`; the ShowDemoWindow link removed; `imgui_show_demo_window_wrapper` stays exported as an empty function |
| `ef98524` | `IMGUI_DISABLE_DEBUG_TOOLS`; `igDebugLog`, `igDebugLogV`, `igShowFontSelector`, `igDebugTextEncoding`, `igDebugFlashStyleColor` kept as no-ops so the `ig*` set is unchanged |
| `5ec9928` | ProggyClean/ProggyForever default fonts dropped (the displayed font, JetBrains Mono NL 18 px, is unchanged) |
| `384b095`, `7f0e47c` | Companion crate pinned to archive `8a06be16`; archive linked `kind = "static"` with `ImGui::GetCurrentContext` so `cimgui.o` stays out of the standalone |
| `c185303` | Draw-slot budgets 32 KiB + 32 KiB command (one 64 KiB pool page) and 8 KiB + 8 KiB control per slot, defined in `command_memory_reserve.hpp` with a host test on the NX constants; CMake accepts `IMGUI_SMASH_RESERVE_{COMMAND,CONTROL}_BUDGET` overrides |
| `77cdab7` | Companion crate pinned to archive `09b296a0` |

### Fork branch `unicode-shared-font` (2026-11-10, 0.10.3)

Names with characters outside ASCII (`Æsir`, kana, kanji) drew `?` in the
overlay: the only font was JetBrains Mono's ASCII subset (95 glyphs, no U+FFFD),
and the backend uploaded the atlas once, so ImGui locked it and drew its
fallback glyph for anything else.

| Commit | Change |
|---|---|
| `966835c` | The NVN backend honours ImGui's texture requests (`ImGuiBackendFlags_RendererHasTextures`): one memory pool and descriptor (257..355) per texture, uploads of the changed rectangles, a texture and descriptor cache invalidation in the next recording, and destruction only after every earlier draw-slot submission has signalled. The system shared fonts (`nn::pl`) are merged after JetBrains Mono's ASCII subset, read in place from the system's read-only shared memory. Alpha8 atlas, 512x128 to start, at most 1024x1024; at most 512 shared-font glyphs, none once packing would pass half the largest atlas. `imgui_smash_font_stats` reports fonts, glyphs and atlas bytes. Host tests: `imgui-smash/host-tests/run.py`. |
| `bec80ec` | The glyph budget is replaced by two sets. The static set (ASCII, Latin-1 Supplement, Latin Extended-A) is rasterized once at start-up. The dynamic set holds only the other characters of the text on screen. Between frames (`procDraw`, before `ImGui::NewFrame`), the host reads the last frame's draw data; once a dynamic glyph that was on screen has gone 60 frames without a draw, it drops every dynamic glyph and repacks the atlas into a new texture through the texture requests, and what is still on screen loads again in the next frame. Measuring text loads advances only. The fill guard stays. Stats version 2 counts static and dynamic glyphs, rebuilds, texture and index bytes; `imgui_smash_font_dynamic_set` lists the dynamic set. |

ASCII keeps its glyphs and advances (host test against the legacy atlas). With
the static set and the opponent label, the atlas is 512x128 Alpha8: 64 KiB of
ImGui pixels plus a 64 KiB pool, against 256 KiB plus 256 KiB for the legacy
RGBA32 atlas. Characters outside the static set cost atlas space only while on
screen. ImGui's per-codepoint index (6 bytes per codepoint up to the highest
one loaded) follows the same rule: about 2 KiB with European names, about 75
KiB with a kana name, about 330 KiB with a Hangul name, released at the rebuild
after the name leaves. Both archives were built twice, byte for byte, with
rootless Podman running the same pinned devkitA64 image and
`prepare_imgui.py`'s own commands; the same route rebuilt the previous pin
`09b296a0` exactly. `renderer-status.txt` adds `imgui_font_*` lines and
`imgui_font_dynamic_set`. The external host (a standalone `libimgui_smash.nro`)
keeps its own backend and font. The fork's standalone has this work from
1.1.0 on (below); v1.0.1 and the 1.0.2 build predate it.

### Fork branch `sparse-codepoint-index` (2026-11-10, 0.10.4)

From `unicode-shared-font` `bec80ec`. Dear ImGui's per-codepoint index (two
arrays with an entry per codepoint up to the highest one loaded, 6 bytes each)
was the one font cost that grew with the language: in Eden (0.10.3's `dun-x2`
and `dun-x3`, [Validation](VALIDATION.md)) 16,560 bytes
with Latin text, 94,910 with the kana label, 336,134 with a Hangul and a kanji
name (each figure includes the glyph table).

| Commit | Change |
|---|---|
| `9405a49` | `patches/imgui/0001-paged-codepoint-index.patch` against the submodule, applied by CMake to a copy in the build tree (the submodule stays upstream). It adds `ImFontAtlasFlags_PagedCodepointIndex`: a bake created with it keeps the index in 256-codepoint pages, allocated where a codepoint is indexed (a 512-byte page map plus 1.5 KiB per page). `ImFontBaked::IndexPaged` is a spare bit beside `LoadNoRenderOnLayout`, so no struct changes size or offset. Every direct use of the index goes through `IndexGetAdvanceX`/`IndexGetLookup` or `ImFontAtlasBakedSetIndex`. `imgui_smash_font_use_paged_index(1)` before `imgui_smash_init` turns it on for the overlay's fonts; it is off by default. Font stats version 3 adds `indexPaged` and `indexPages`. |

Deluxe 0.10.4 calls `imgui_smash_font_use_paged_index(1)` on the embedded host
only. On the external host Deluxe draws in the standalone NRO's context, whose
bakes that NRO creates and other plugins read with an unpatched Dear ImGui;
that context stays dense, and Deluxe's patched code reads dense bakes as before.

The fork's host test `paged_index_test` builds the unpatched and the patched
Dear ImGui. It requires identical answers from the unpatched index, the patched
dense index and the patched paged index over a corpus (ASCII, Latin-1,
Latin Extended-A, kana, kanji, Hangul, Cyrillic, missing scripts, U+E000,
U+FFFF, astral codepoints) in 8,550 dumped lines: every codepoint's entry,
glyphs, advances, text sizes, word wraps, RenderText's vertices, the password
font and the struct layouts. `font_setup_test` runs every overlay test in both
modes. With the host fixture font, `stats().indexBytes` is:

| Text on screen | Dense | Paged |
|---|---|---|
| Latin only | 16,248 B | 16,916 B |
| The kana label | 88,266 B | 18,452 B |
| Hangul and kanji together | 324,738 B | 26,300 B |

`CalcTextSize` of one label costs 11–27% more with the paged index on the host
(x86-64, -O2; dense and paged alternating in one process, the median of five
runs): the kana label 81.7 → 93.3 ns per call, the Korean name 73.6 → 83.4 ns.
The archive was built twice, byte for byte. `renderer-status.txt` adds
`imgui_font_index=<dense|paged> pages=<n>`.

None of the disable macros changes a struct in `imgui.h` or `imgui_internal.h`
(nor does the paged-index patch: its bit and flag use spare space, checked by
`paged_index_test`), so contexts stay compatible across old and new builds and the external-host
checks below still hold (`1.92.7 WIP (19263)` tag, `imgui_setup_context_export`
and `imgui_smash_add_on_draw_frame_wrapper` in text at the same addresses,
`text_offset == 0`, identical export set). Standalone companion built from
`77cdab7` (0.3.9): `libimgui_smash.nro` 888,832 bytes, SHA-256
`946de84f98546cb791640e40fbf5848ea3965c511631ef18b32e5c805b67d50e`; the
0.3.8 companion from `7f0e47c` was the same size with SHA-256
`a3f794b2d2af15d5f2c2868f22e81c865702524160640864604731b7afe6775d` (before
the fork: 1,282,048 bytes). Remaining deferred trims with their measured
costs (`ClearTexData()` 256 KiB, R8 atlas 384 KiB, gc-sections for the
Skyline link, fewer slots) are listed in the tangent evidence
`imgui-fork-1014/REPORT.md`.

### Fork `release-1.3.0` `8afc0d1` (2026-11-24, 0.10.9 candidate)

Characters from the console's shared fonts (everything but ASCII, accented
Latin included) were drawn 1.32 times bigger than the ASCII beside them. ASCII
came from the embedded JetBrains Mono, whose line box is 1.32 em; the shared
fonts' is 1.00 em; Dear ImGui sizes each font so that its own line box is the
font size.

| Commit | Change |
|---|---|
| `6ae89ba` | The embedded font, its files and its licence text are removed. The first valid shared font is the 18 px base and the others merge into it at its em. Font size still means line height: the glyphs are scaled so capitals keep the share of the line they had (730/1320), from the font's own cap height and line box, and the font's line box is centred in the line. With no valid shared font the host adds no font and starts no frame |
| `f6fe1fa` | A dynamic glyph the fill guard refused is no longer left marked "not found" by a rebuild, so it draws at the next one. It showed only when the fallback glyph is U+FFFD, which the console's standard font does not have |
| `bbb01cb` | Drawing waits for a shared font that covers printable ASCII, so a symbol-only font that loads first no longer becomes the base. Fonts that load later join the live font between frames. Found in review |
| `b8e30b5` | The font's sources stay in query order: a font that loads after one that follows it builds the font again once, so the standard font is the base whenever it is loaded |
| `c6c7881` | Every `nn::pl` font call is an IPC to `pl:u`. One worker thread makes all of them (lowest priority, the system's default core, a 16 KiB stack from the host allocator) and publishes the loaded fonts through atomics; it ends when all six font types are loaded. The render path makes no such call. If the thread cannot be created the window stays off |

Text in the window is now proportional. At 18 px a capital is 9.87 px tall
(9.95 px before) and the digits share one advance. The 18 px bake, the static
and dynamic glyph sets and the atlas limits are unchanged. Two clean builds
with the pinned image produced the same archive. The fork's standalone 1.3.0 links this same archive.
The fork's host tests (`font_setup_test`, 9 suites of 9) cover it with an open
font reshaped to the console fonts' line box. An Eden run of the released Deluxe build
reported six shared fonts and zero rejected fonts. See the [release record](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/tag/v0.10.9).

### Fork `main` `f9844e9` (2026-11-13, 0.10.5)

The fork's `main` holds `9405a49`'s source plus two commits of the fork's
1.0.2 line (applying their diff to `9405a49` gives `main`'s `imgui-smash/`
tree, apart from the upstream README). The fork's standalone 1.1.0 links this
same archive. Two clean builds with the fork's `Build-Standalone.ps1 -Action
archive` and one with this repository's `prepare_imgui.py` commands (a clone
of the pinned commit; rootless Podman in place of Docker) gave the same bytes.

| Commit | Change | What it changes for Deluxe's embedded host |
|---|---|---|
| `97ca947` | Swapchain texture-table guard (`overlay_texture_policy.hpp`): `nvnWindowBuilderSetTextures` copies at most three texture pointers into the backend's table (the old `memcpy` copied any count into three entries) and still passes the native count and pointer on; every table replacement drops the current index; the acquire wrapper publishes an index only after a successful acquire whose index fits the table, and returns the native result (it returned nothing before); the overlay draws only with an accepted index. | With at most three textures and successful acquires, the overlay draws as before. Otherwise it skips the frame instead of reading or writing past the table. Deluxe's own `nvnWindowAcquireTexture` wrapper (`src/runtime/nvn.rs` `window_acquire`) sits above the backend's and returns nothing, as before, so the result the game sees is unchanged. |
| `c27ab7e` | L3 + R3 toggles ImGui gamepad navigation only after `imgui_smash_set_gamepad_nav_toggle(true)`. The flag starts false (`InputHelper.cpp`), `nav_toggle::next` keeps navigation off while it is false, and the backend passes the pad to ImGui (`updateGamepad`) only while navigation is on. | Deluxe doesn't call that function or read `imgui_smash/config.ini`, so L3 + R3 no longer turns ImGui gamepad navigation on (with `26ea2c3b` it did). Deluxe's windows are created with `NoNavInputs` and `NoNavFocus` (`src/runtime/imgui.rs` `WINDOW_FLAGS`) and Deluxe reads the pad itself through `nn::hid`, so no window of Deluxe's used ImGui navigation; ImGui just stops receiving pad input after the chord. |

In Eden (`ims-x1`, [Validation](VALIDATION.md)) both hosts drew the opponent
label `Æsir テスト` with each character's own glyph: 0.10.4 drawing in the
standalone 1.1.0, and this pin's built-in ImGui. After L3 + R3, neither called
`updateGamepad`.

## Preparing the archive

Docker and Git are required for a source build. The script uses the pinned
devkitA64 image recorded in `archive-pin.json`, the current user's uid/gid,
two CPUs and a 2 GiB container limit.

```text
/usr/bin/python3 tools/prepare_imgui.py
```

A local checkout of the pinned source and submodule avoids cloning:

```text
/usr/bin/python3 tools/prepare_imgui.py --upstream /path/to/imgui-smash
```

An already-built archive must match the same digest:

```text
/usr/bin/python3 tools/prepare_imgui.py --source /path/to/libimgui_smash.a
/usr/bin/python3 tools/test_prepare_imgui.py
```

The script clones the pinned commit of the pinned repository (applying a
patch only if the pin names one), builds from a clean source copy and
verifies the result before installing the archive, sidecar digest and
`provenance.json`. Deterministic `ar qcD` and `ranlib -D` rules produced
identical archives in two clean builds. An existing verified archive skips
the build. `build.rs` performs no downloads; host builds do not link the
archive. Use `--source` with the v1.3.0 release archive to install that exact pin.

## Renderer diagnostics

The existing five-second writer appends `imgui_frame_*` and `imgui_draw_*`
counters to `renderer-status.txt` when Deluxe owns the embedded backend.
It adds no background thread or per-frame file writes. `imgui_stats=not_embedded`
means those local counters do not describe the active host.

The former `PROBE_MENU_GPU_COMPLETION` probe and original-command-buffer
recording hooks have been removed. They were investigation tools and did not
describe the replacement's per-slot buffers. The analysis script still reads
their archived trace records; numeric event IDs have not been reassigned.

## What the archive provides and needs

Members: `cimgui`, `InputHelper`, `fsHelper`, `memoryHelper`,
`ImguiShaderCompiler`, `MemoryBuffer`, `MemoryPoolMaker`, `DrawSlots`,
`font_setup`, `frame_guard`, `imgui_impl_nvn`, `imgui_nvn`, `shared_fonts`,
`imgui_smash`, `Logger`, ImGui core, demo, draw, tables, widgets.
It defines the C API (`imgui_smash_init`, `imgui_smash_bootstrap_hook`,
`imgui_smash_add_on_draw_frame`, `imgui_smash_context_setup`,
`imgui_smash_set_logger`, …), the `ig*` cimgui functions, and its own allocator
(`Mem::*`), so it imports no `operator new`.

Symbols resolved at NRO load (game or nnSdk exports): `__cxa_guard_acquire/release`,
`nn::fs::{OpenFile, ReadFile, WriteFile, CreateFile, CreateDirectory,
OpenDirectory, CloseDirectory, GetEntryType, GetFileSize, SetFileSize,
CloseFile}`, `nn::os::{GetSystemTick, ConvertToTimeSpan}`,
`nn::ro::LookupSymbol`, `nn::gfx::detail::GlslcDll::{GetInstance, Finalize,
IsInitialized}`, `nn::hid::{GetNpadStyleSet, GetNpadState (FullKey, Handheld,
JoyDual), InitializeKeyboard, InitializeMouse, GetKeyboardState,
GetMouseState, GetTouchScreenState<1>}`, `nn::diag::detail::AbortImpl`,
`nn::util::VSNPrintf`, and C library functions (`malloc`, `free`, `mem*`,
`str*`, `*printf`). The font work (0.10.3) added the console's shared fonts,
`nn::pl::{RequestSharedFontLoad, GetSharedFontLoadState,
GetSharedFontAddress, GetSharedFontSize}`.
`__cxa_guard_*` resolve to the game's C++ runtime, not to Skyline's private
copy involved in the earlier `get_plugin_addresses` abort.

## Runtime behaviour of `src/runtime/overlay_host.rs`

Skyline's first `nn::fs::MountRom` waits until `LoadPluginsImpl` has
`LoadModule`'d every plugin and finished every plugin `main`
(`source/main.cpp` mount hook, `PluginManager.cpp` load loop then the main
loop). `imgui_smash_init` during that `main` only queues callbacks;
`InitImGui` creates the context later, once the NVN device, queue, and command
buffer exist (`imgui_nvn.cpp`). Detection is by export, not by file path.

`src/imgui_host.rs` chooses:

- **Embedded** when none of the standalone exports resolve. This NRO calls
  `imgui_smash_init`, installs its NVN renderer, and registers `draw` on its
  own cimgui. Unchanged from the previous host.
- **External** when `imgui_setup_context_export` and
  `imgui_smash_add_on_draw_frame_wrapper` both fall in one other NRO's text
  segment, and that header's ro segment contains `1.92.7 WIP (19263)`.
  The text mapping must start at the NRO header (`text_offset == 0`, which the
  original Elite Legal Stages file uses: text `0x0/0xe8000`, ro
  `0xe8000/0x42000`, tag at file `0xf6083`). `imgui_get_context_export` is
  optional and, if present, must be in that same text segment. That Elite NRO
  does not export it. This path does
  not call this NRO's `imgui_smash_init` or `imgui_smash_bootstrap_hook`. It
  registers the setup callback and a draw thunk with the standalone. The thunk
  calls this NRO's `igSetCurrentContext` with the borrowed pointer, checks
  `igGetCurrentContext` matches, then runs the existing UI. `ig*` are direct
  links into this NRO's compiled cimgui. A readelf of this NRO showed those
  symbols are not dynamic exports. The standalone module can export the same
  names from its own compiled copy. `LookupSymbol` is not used for `ig*`,
  because that lookup would follow the export, not this NRO's copy.
  Since 2026-11-13 (`6c05693`), when that same standalone also exports them
  (imgui-smash 1.2.0), the External path, before the setup export:
  - calls `imgui_smash_declare_paged_index_reader_v1` with the draw thunk: the
    pinned archive carries `0001-paged-codepoint-index.patch`, so this NRO's
    `ig*` read a paged index. The standalone pages its fonts' index only when
    every plugin that names one of its context exports declared this, which
    makes the overlay's index the embedded host's (`recorded`, `late` or
    `unbound` in `overlay_host_external_paged_reader`; events `Compatibility 6`
    with the result);
  - keeps the standalone's counter getters (`imgui_smash_font_stats_wrapper`,
    `_font_dynamic_set_wrapper`, `_draw_stats_wrapper`,
    `_frame_guard_stats_wrapper`, `imgui_smash_host_clients_v1`), and
    `renderer-status.txt` then has `imgui_stats=external` with the embedded
    host's frame, draw and font lines (one formatter for both) plus
    `imgui_host_clients=<n> declared=<n> declarations=<n> plugins=<n>
    index=paged|dense`. Without the getters it stays `imgui_stats=not_embedded`.
- **Refuse** when any standalone export is present but the pair or the version
  tag is not. No `imgui_smash_init`, no draw callback, no `ig*` call. The NVN
  observation hook still chains to `original!()` so window setup keeps running.

The bootstrap hook records the `nvnBootstrapLoader` entry word (`HookEntryWord`,
site `0x200`) and a pre-existing far hook or branch as `Compatibility 4`.
External acceptance records `Compatibility 5` with detail `19263`. An unknown
ABI records `HookRejected` detail `8`. A null or unaligned borrowed context is
detail `5`. A `igSetCurrentContext` that does not stick is detail `6`.

Startup checkpoints: `overlay_host_begin`, then either
`overlay_host_bootstrap_hooked` / `overlay_host_ready`,
`overlay_host_external_chain` / `overlay_host_external_ready`, or
`overlay_host_refused_unknown_abi` / `overlay_host_entry_unreadable`.
Nothing is written per frame.

The embedded logger is still the lossy forwarder (first eight messages, then
one in 256). It is not installed on the external path, because that would
configure this NRO's copy rather than the standalone.

`ready()` is the embedded post-init callback, or the first external draw after
the borrowed context is current. `display_size()` reads the main viewport only
then, so it sees the same context the draw calls use. Otherwise it returns
1280x720.

## Coexistence and limits

- Training Modpack (`Layout::Draw`, layout-arc, fighter symbols), the overlay
  plugin (ui2d panes, 0x374812c, 0x1b6cc08, 0x1345558, 0x1d68b94) and
  `libcss_preserve.nro` do not touch `nvnBootstrapLoader`
  or the NVN proc table. The ImGui backend does not wrap
  `nvnQueuePresentTexture`.
- The game text setter at `0x37a28a0` already has a Skyline hook in the tested
  combined installation. Its owner has not been identified; the earlier
  attribution to CSS Preserve was unverified. The native banner calls through
  this entry after checking its standard trampoline and untouched original
  instruction tail.
- The backend snapshots window textures in its `nvnWindowBuilderSetTextures`
  wrapper and wraps `nvnWindowAcquireTexture`; the in-tree engine chains acquisition and preserves that texture ownership.
  Live profile changes with the overlay enabled passed the recorded Eden tests.
- The backend's own `InputHelper` only reads FullKey, Handheld and JoyDual
  pads, so ImGui-internal input ignores GameCube controllers; the menu polls
  `nn::hid` itself.
- `IM_ASSERT` aborts the game: Begin/End and Push/Pop must balance in the draw
  callback, and `ig*` must not be called outside a frame.
- The original Elite Legal Stages drew its own ImGui menu, and it and Deluxe
  both consumed D-pad input while their menus were open: edit one menu at a
  time. Legal Stages + Loser Counterpick has no menu of its own; its settings
  are a page in Deluxe's window.
- On the October 9 Switch build, the operator reports that Deluxe Debug's
  `L+R+Up` capture shortcut also opens the original Elite's menu. Deluxe showed `Capturing (10 s)`
  (the capture has been 30 s since 0.3.1 and the label now reads `Capturing`),
  so both responded. The collected files show recording completed, with a complete
  callback CSV and truncated API CSV; the source audit identified per-fragment
  flush-requesting writes in export. Avoid repeated chord presses during collection.
  The shortcut overlap does not establish the export cause or explain the launch
  failures. Shortcut rebinding is separate from the buffered-export correction.

## Attribution and live evidence

The backend source carries the [GPL v2 license](licenses/imgui-smash-GPL-2.0.txt).
Host glue is adapted from Coolsonickirby/imgui-smash; table layout and navigation
follow the preserved MSFS-RyZe fork. The linked archive remains outside Git.

Historical candidate 2ca7c6991f9a7565 was 1,683,456 bytes. Its embedded backend initializes in
Eden with TM and SGPO installed. User confirmed the top-left window on main menu
and CSS, and FX changes persist across process restart. Other scene transitions
and console behavior remain separately tracked in VALIDATION.md.

## Export name collision (2026-10-06)

Initial runtime validation exposed a symbol collision. The normal-order
Eden run showed both menus but did not prove this NRO's NVN chain. Both plugins
installed the same `nvn_bootstrap_hook` replacement address; the ELF relocation
for that symbol was `GLOB_DAT`. Reversed order left both UIs absent while this
NRO's NVN observations ran. `-Bsymbolic-functions` on this link (ld.lld) binds
this NRO's own function references locally and does not stop a later plugin
from resolving an export that still uses the shared name. Every
`#[skyline::hook]` callback is therefore exported with a `deluxe_rewrite_`
prefix. Before `install_hook`, bootstrap installation logs the chain, this
NRO's module base, the replacement address, and that address's module base
(`loaded_nro`). A replacement that is not this NRO is `HookRejected` detail
`9` (`overlay_host_foreign_bootstrap`) and is not installed. Callback
registration stays the one embedded or external path above. There is no
`Layout::Draw` hook and no `0x374812c` patch.

Candidate `defda6fdf99e01e08906f4ae7e8f7df7cfab0d4fa1eb42b478e9ad6499146135`
then passed three isolated Eden runs: embedded, standalone before rewrite,
and standalone after rewrite. The external cases used distinct replacement
addresses in the two NROs, registered nonzero rewrite present observations,
and displayed both Deluxe and Elite Legal Stages menus. FX persistence was
also checked in the embedded and reversed-order runs. All three exited
normally and test profiles were restored. Raw evidence and run IDs are in
`VALIDATION.md`; actual Elite stage filtering and Switch coexistence remain
separate tests.

## Native display follow-up, 2026-10-07

Candidate `4a927dc20904722d` showed standalone Deluxe and Elite windows together
with native CSS text in solo Eden tests, both with and without G&W. One
concurrent two-instance run had invisible external windows despite valid
registrations and working input edits; its native text and the second peer's
embedded window remained visible. That run did not establish a G&W or native-pane cause. The follow-up below
addresses two defects in the backend; the intermittent symptom still needs
Switch confirmation. See [NATIVE_DISPLAY.md](NATIVE_DISPLAY.md).


## Renderer correction and cleanup, 2026-10-09

The original backend reproduced an ImGui assertion that a previous frame had
not ended. The replacement uses one nonblocking owner for the whole frame.
It also stops re-recording command, geometry and uniform memory that can still
belong to an outstanding GPU submission. The fence belongs to the submitting
queue, and polling it never waits for the GPU.

The guard-only experiment still lost a menu once, then passed a later repeat.
That limits causal claims: the source defects are established, but the
intermittent visibility symptom was not deterministic. The combined correction
has passed the recorded Eden transitions; Switch confirmation remains required.

The final rewrite is `7fdad40f10705afb`. The cleanup removes three superseded
probe modules, their original-command-buffer wrappers and one unused UI status
accessor. Shared memory-region/reserve and retirement helpers reduce duplicate
C++ logic. Compared with the pre-cleanup Rust snapshot and pinned upstream C++,
the renderer correction plus cleanup adds 40 net production source lines.
Tests and the source-build script are counted separately; temporary audit
harnesses stay outside the repository.

Required host and Skyline checks pass, including 247 Rust tests. Four focused
C++ helpers pass with warnings denied; the full upstream C++ build retains its
existing warnings. Two clean source builds produce the pinned archive byte for
byte. Raw run evidence and exact artifact hashes are recorded in
[VALIDATION.md](VALIDATION.md).

The external-host path uses the standalone NRO's backend. It cannot acquire
this embedded fix just by updating Deluxe. The patched standalone companion
uses the same archive and preserves Elite's exports. Diagnostic variants used
temporary counter threads; the release companion disables those features.

{% endraw %}
