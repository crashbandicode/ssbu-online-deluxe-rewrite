# Online Deluxe 0.10.8

Online Deluxe 0.10.8 (2026-11-18) for Smash players using Skyline on Switch or Eden.

## What you need

| Thing | Upstream | Our fork | What the fork changes |
| --- | --- | --- | --- |
| Switch firmware | [23.5.0](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22525) | — | — |
| Atmosphère | [1.12.2](https://github.com/Atmosphere-NX/Atmosphere/releases/latest) | [RO cleanup](https://git.syntaxbyexample.com/intpa/atmosphere-ro-cleanup-p1) (optional) | Cleans up after a module fails to load. |
| Super Smash Bros. Ultimate | 13.0.5 | — | — |
| Skyline | [beta](https://github.com/skyline-dev/skyline/releases/latest) | [Skyline fork](https://git.syntaxbyexample.com/intpa/skyline) (optional) | Protects the logging queue when multiple threads write messages. |

## Install

1. Close Smash. In the Skyline plugins folder, remove the original Online Deluxe, `libssbusync.nro` and `libssbu_pia_manager.nro`. Keep shared plugins used by other mods.
2. Download [`libssbu_online_deluxe_rewrite.nro`](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/download/v0.10.8/libssbu_online_deluxe_rewrite.nro) and copy it to `sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_online_deluxe_rewrite.nro`.
3. Keep `manifest.json` and `SHA256SUMS.txt` on your computer for download verification.

**Update.** Replace the rewrite NRO at the same path. Keep `sd:/ultimate/ssbu_online_deluxe_rewrite/` for your settings.

**Uninstall.** Close Smash and remove `libssbu_online_deluxe_rewrite.nro` from the Skyline plugins folder.

## What changed

| Feature | Change | Guide |
| --- | --- | --- |
| Game speed beside ping and buffer | Network battles show how quickly match time advances, including Sudden Death. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/src/tag/v0.10.8/docs/GAME_SPEED.md) |
| Slowdown hints | “Delay too low” marks sustained slowdown. “Lag spikes” marks a pause. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/src/tag/v0.10.8/docs/GAME_SPEED.md) |
| Online play with Deluxe installed | The operator played online on Switch without crashes or desync. | [Details](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/src/tag/v0.10.8/docs/GAME_SPEED.md) |

## Tested on

| Feature | Hardware | Eden |
| --- | --- | --- |
| Game speed beside ping and buffer | no | yes |
| Slowdown hints | no | yes |
| Online play with Deluxe installed | yes | yes |

“No” means the release records no test of that feature on that platform.

<video width="640" src="https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/media/blob/165ffff3866d3792b5613a22f06c80cdeab74e49" aria-label="Game speed before, during and after a peer throttle" autoplay muted loop playsinline controls></video> [Open the clip](media/game-speed-0108-observer.mp4)

*Game speed falls and recovers in Eden Quickplay.*

## Known limits

- Slowdown can come from either system. Arena, Elite Smash, local wireless and explicit rematches remain unverified. [Guide](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/src/tag/v0.10.8/docs/GAME_SPEED.md).

[Earlier releases](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases)
