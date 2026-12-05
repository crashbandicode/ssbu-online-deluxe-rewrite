{% raw %}
# System-font requirement trace

The v0.10.9 font change uses the console’s shared fonts as the overlay’s input. This verification record preserves the November 24, 2026 design trace. The pinned host tests ran against both the dense and paged indexes.

## Requirement trace

| Operator clause | Design | Test | Repository | Commit | Receipt |
| --- | --- | --- | --- | --- | --- |
| "when there are foreign characters they render bigger than the typical characters which looks off" | one font family for every character; further sources get the first source's em | `test_latin_and_accented_capitals_are_one_height`, `test_every_source_gets_the_first_sources_em` | `intpa/imgui-smash` | `c6c78812ee26636b7ac088f157311c02b4ef0699` | [Named host-suite results](system-font-receipt.md) |
| "can we ditch the font altogether and just used what's built in?" | no embedded font; the shared fonts are the only sources | `test_the_shared_fonts_are_the_only_sources`, `test_no_valid_shared_font_adds_no_font` | `intpa/imgui-smash` | `c6c78812ee26636b7ac088f157311c02b4ef0699` | [Named host-suite results](system-font-receipt.md) |
| "seems unnecessary to bundle the font when the system provides it" | the embedded data and its files leave the archive and the NRO | `test_the_shared_fonts_are_the_only_sources` | `intpa/imgui-smash` | `c6c78812ee26636b7ac088f157311c02b4ef0699` | [Named host-suite results](system-font-receipt.md) |

## Reproduce the compliance check

Use the reviewed playbook checkout and this committed plugin checkout. Download
the published v0.10.9 NRO and verify the pin before running the checker:

    curl --fail --location --output libssbu_online_deluxe_rewrite.nro \
      https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases/download/v0.10.9/libssbu_online_deluxe_rewrite.nro
    printf '%s  %s\n' 39dc8b8c6934231b06a1e05716584571e74a5a332b3c289afb7028ec3bd3b1f5 libssbu_online_deluxe_rewrite.nro | sha256sum -c -

Run from the plugin checkout, substituting the reviewed playbook checkout path:

    python3 -I /path/to/reviewed-playbook/tools/check/compliance.py . \
      --base 3467eb04868d2d2a549189adecdb12471b422392 \
      --nro libssbu_online_deluxe_rewrite.nro \
      --trace docs/verification/system-font-trace.md

The NRO is the published v0.10.9 file. This verifies the source rows and
the pinned release binary rows. The committed receipt records the external
host tests and does not require an imgui-smash checkout or a new run.

{% endraw %}
