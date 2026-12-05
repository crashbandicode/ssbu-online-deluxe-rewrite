{% raw %}
# Online Deluxe 0.10.9

**Hardware tested:** the released v0.10.9 NRO ran on Nintendo Switch across four boots in 8.5 hours with no crash or hang. [Download v0.10.9](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/tag/v0.10.9).

The window draws all its text with the console's own shared fonts. The
embedded JetBrains Mono is gone.

- **Why.** Characters outside ASCII, accented Latin included, were drawn 1.32
  times bigger than the ASCII beside them. ASCII came from the embedded font
  and everything else from the console's fonts, and the two were sized by
  different line boxes. With one font family there is nothing to mismatch.
- **What changes on screen.**
  - Text is proportional, not monospace. The digits still share one width, so
    numbers in the tables line up.
  - Capitals are as tall as before (9.87 px against 9.95 px at 18 px) and
    rows are as high as before.
  - Japanese, Korean and Chinese sit at the height of the Latin text.
  - The strip's timing bar is drawn at one cell pitch, so its width no longer
    depends on how full it is.
- **If no shared font that can show text is loaded yet,** the window is not
  drawn until one is. Fonts that load later are added as they arrive.
- **The standard font is the base whenever it is loaded,** also when a
  regional font arrived first, so Latin text always comes from it.
- **The system's font calls left the render path.** Each one is a request to
  a system service. One low-priority worker thread now makes them, and ends
  when all six font types are loaded. 0.10.3 to 0.10.8 made them once in the
  game's submit hook.
- **A refused glyph draws after the next atlas rebuild.** It could stay a
  fallback glyph when the fallback is U+FFFD; the console's standard font has
  none, so this did not show there.
- An external standalone ImGui host draws with its own font. The fork's
  standalone 1.3.0 links the same archive as this build.

The embedded font was 13,694 bytes of read-only data and a 17,896-byte copy
on the heap. The archive is `5f895b8b…` (15,121,360 bytes), from imgui-smash
commit `8afc0d1`. [Published archive](https://git.syntaxbyexample.com/intpa/imgui-smash/releases/tag/v1.3.0).

Tests: `the_timing_bar_cells_sit_at_one_pitch` here; in the fork's host tests
`test_the_shared_fonts_are_the_only_sources`,
`test_no_valid_shared_font_adds_no_font`,
`test_latin_and_accented_capitals_are_one_height`,
`test_capitals_keep_their_share_of_the_line`,
`test_the_text_keeps_its_place_in_the_line`,
`test_every_source_gets_the_first_sources_em`,
`test_a_refused_glyph_draws_after_the_rebuild_with_either_fallback`,
`test_symbol_only_does_not_make_the_overlay_ready`,
`test_late_shared_face_joins_the_live_font_once`,
`test_the_base_is_chosen_by_font_order_not_arrival`,
`test_the_render_path_makes_no_platform_call`,
`test_fonts_arrive_through_the_mask`,
`test_the_worker_ends_when_all_six_are_loaded` and
`test_no_worker_means_no_overlay_and_no_fallback`.

See [ImGui dependencies](IMGUI_DEPENDENCY.md) and [Build](BUILD.md).

{% endraw %}
