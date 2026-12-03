{% raw %}
# Dispatcher backoff

The game's task dispatcher polls three local and three shared job queues in a
loop while it waits for a dependency. When every queue is empty and the awaited
job is still running, it does not wait on its event; it rescans immediately.
On the character select the main thread spends about 5 ms of every frame in
that loop while one UI layout job runs on a worker, and under CPU pressure the
two-image LessLag ring cannot hide the resulting variance (Switch: 48–50 fps on
the CSS, 60 in matches, before 0.4.0's present-at-flush removed the stall; see
[Rendering profiles](RENDERING.md)).

This build adds one inline hook at the point where all six probes have failed.
Locks and checks stay as they are.
When the dispatcher is the main thread, every pending record is still blocked,
the queues are empty and no fiber is ready to resume, the thread sleeps briefly
before the game's own rescan. No job, counter, lock or ordering changes; the
hook only decides whether to wait before repeating. It is installed for every
rendering profile and scene because the waste is in game code and exists in
Vanilla too.

Eden A/B/A with a 175% CPU quota on the CSS, using the diagnostic probe of
2026-10-12: LessLag 52 → 59 fps and 18% less CPU per frame; Vanilla and
LLDoubles held about 60 with 12–17% less; a live match held 59–60 fps. The
shipped hook then measured 54–56 → 60 fps on the same CSS
([validation](VALIDATION.md#character-select-slowdown-call-level-attribution-and-dispatcher-backoff--2026-10-12)).
**On 2026-10-25 the operator reported that the Eden benefit carried over to
the Switch.** That report gave no numeric Switch A/B, so the figures above
remain Eden measurements
([validation](VALIDATION.md#operator-report--eden-and-erista-switch--2026-10-25)).
The Performance
view shows a **Backoff** row: sleeps per second and the last sleep length,
`Idle` when nothing is waiting, `External` when another plugin already owns
the hook site, `Unavailable` when the game image does not match 13.0.5, and
`Off` when disabled.

## Tuning

The sleep lengths are the shipped defaults: 16 idle passes spin, then 5 µs
doubling to 50 µs on every later idle pass, main thread only. The optional
`dispatcher_backoff.ini` override was removed on 2026-10-16 (`aba048c`; v0.5.1
was the last release that read it). A file by that name is ignored.

`dispatcher_backoff=false` in `config.ini` (0.5.3) keeps the hook installed
but never sleeps, so an A/B needs only an INI edit and a restart; the Backoff
row then reads `Off (ini)`. `DISABLE_BACKOFF` in the data directory skips the
install entirely. The same fix ships alone as the
[ssbu-dispatcher-backoff](https://git.syntaxbyexample.com/intpa/ssbu-dispatcher-backoff)
plugin. Both check the original instruction words first, so whichever loads
first installs the hook and the other skips: Deluxe's Backoff row then reads
`External`, and the standalone plugin logs
`skipped_site_owned_by_another_plugin` in its `install.log`.

## Eligibility gate

Since 0.3.1 the hook also has an eligibility gate: it never sleeps before one
of the scene hooks has fired (main menu, Quickplay, Arena, local wireless,
stage setup or the character select), and never while the tracked window has
not presented for 250 ms. Boot, the logo/movie/title sequence and a stalled
renderer therefore run the game's original loop. The Backoff row reads
`Armed` until the gate first passes; event log code 102 with `a=5` marks
that moment. If the scene hooks fail their own checks the gate stays closed.

{% endraw %}
