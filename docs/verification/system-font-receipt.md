{% raw %}
# Named tests recovered from the retained font setup suite

Repository: intpa/imgui-smash
Commit: c6c78812ee26636b7ac088f157311c02b4ef0699

This receipt records a later verification of the original host log. The pinned source calls each named test in both index modes, and each test emits the linked lines under both headings. The original harness reports PASS only after the native test process exits zero. See the retained excerpts below for the output from both index modes and the suite totals.

Original log SHA-256 `88bf1c8154a207213cd0d2651f22d55fac6fc595250c1d1732a53d376a0307e9`. Pinned Git path `imgui-smash/host-tests/font_setup_test.cpp`, blob `1eba35eb368478f771eeb5d35d74766460824749`.

| Test | Result | Original host log | Pinned source lines |
| --- | --- | --- | --- |
| `test_latin_and_accented_capitals_are_one_height` | PASS | dense L19, paged L89 | 698–710 |
| `test_every_source_gets_the_first_sources_em` | PASS | dense L70-L72, paged L140-L142 | 774–818 |
| `test_the_shared_fonts_are_the_only_sources` | PASS | dense L14, paged L84 | 328–343 |
| `test_no_valid_shared_font_adds_no_font` | PASS | dense L15-L16, paged L85-L86 | 345–355 |

The source is [pinned in the imgui-smash repository](https://git.syntaxbyexample.com/intpa/imgui-smash/src/commit/c6c78812ee26636b7ac088f157311c02b4ef0699/imgui-smash/host-tests/font_setup_test.cpp).

## Original log excerpts

The numbers at left are the original line numbers.

```text
 14  shared only: sources=1 shared=1 H-source=0 Æ-source=0
 15  no valid shared font: inputs=0 font=null atlas-fonts=0 shared=0
 16  no valid shared font: inputs=1 font=null atlas-fonts=0 shared=0
 19  capital rows H=4.00..14.00 Æ=4.00..14.00
 70  source em U+30C6 alone=12.00x12.00 adv=13.581 merged=12.00x12.00 adv=13.581 source=1
 71  source em U+65E5 alone=10.00x12.00 adv=13.581 merged=10.00x12.00 adv=13.581 source=1
 72  source em U+D55C alone=13.00x13.00 adv=12.494 merged=13.00x13.00 adv=12.494 source=1
 84  shared only: sources=1 shared=1 H-source=0 Æ-source=0
 85  no valid shared font: inputs=0 font=null atlas-fonts=0 shared=0
 86  no valid shared font: inputs=1 font=null atlas-fonts=0 shared=0
 89  capital rows H=4.00..14.00 Æ=4.00..14.00
140  source em U+30C6 alone=12.00x12.00 adv=13.581 merged=12.00x12.00 adv=13.581 source=1
141  source em U+65E5 alone=10.00x12.00 adv=13.581 merged=10.00x12.00 adv=13.581 source=1
142  source em U+D55C alone=13.00x13.00 adv=12.494 merged=13.00x13.00 adv=12.494 source=1
159  font_setup_test: PASS
184  host tests: 9 passed, 0 failed
```

{% endraw %}
