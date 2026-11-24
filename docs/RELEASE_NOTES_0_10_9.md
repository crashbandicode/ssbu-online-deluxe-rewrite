# Online Deluxe 0.10.9

**Not released; not yet checked in a game.**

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
- **A refused glyph draws after the next atlas rebuild.** It could stay a
  fallback glyph when the fallback is U+FFFD; the console's standard font has
  none, so this did not show there.
- An external standalone ImGui host draws with its own font. The fork's
  standalone 1.3.0 links the same archive as this build.

The embedded font was 13,694 bytes of read-only data and a 17,896-byte copy
on the heap. The archive is `fb5efaea…` (14,864,796 bytes), from the local
imgui-smash commit `bbb01cb`, not yet on Forgejo.

Tests: `the_timing_bar_cells_sit_at_one_pitch` here; in the fork's host tests
`test_the_shared_fonts_are_the_only_sources`,
`test_no_valid_shared_font_adds_no_font`,
`test_latin_and_accented_capitals_are_one_height`,
`test_capitals_keep_their_share_of_the_line`,
`test_the_text_keeps_its_place_in_the_line`,
`test_every_source_gets_the_first_sources_em`,
`test_a_refused_glyph_draws_after_the_rebuild_with_either_fallback`,
`test_symbol_only_does_not_make_the_overlay_ready` and
`test_late_shared_face_joins_the_live_font_once`.

See [ImGui dependencies](IMGUI_DEPENDENCY.md) and [Build](BUILD.md).
