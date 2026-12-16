# Program EQ

A passive program equalizer, for broad and musical tone shaping of a bass,
a drum mixer or a whole mix. Its knobs run from 0% to 100%. By default
every Boost and Atten is 0, so the sound does not change. A make-up stage
after the equalizer adds a gentle color. Boosting makes the sound louder, and
cutting makes it quieter.

![Program EQ in FX 1 on the FX tab](../../screenshots/effect_program_eq.png)

The LOW column shapes the bass:

| Setting | What it does |
| --- | --- |
| Freq | 20, 30, 45, 60, 80, 100 or 150 Hz. It is 60 Hz by default. |
| Boost | Lifts the bass under Freq, by up to about 16 dB |
| Atten | Cuts the bass under Freq, by up to about 20 dB |

Boost and Atten work at once. Turned up together, they lift the deep bass and
dip the sound just above it, a classic way to add weight without mud.

The HIGH column shapes the treble:

| Setting | What it does |
| --- | --- |
| Freq | From 2 kHz to 20 kHz, where Boost peaks. It is 8 kHz by default. |
| Boost | Lifts a band around Freq, by up to about 13 dB |
| Bandwidth | How wide the boost is, from sharp at 0% to broad at 100%. It is 50% by default. |
| Atten | Cuts the treble over Shelf |
| Shelf | 5, 7.5, 10, 15 or 20 kHz, where Atten starts. It is 20 kHz by default. |

Boosting at one frequency and cutting from a higher Shelf adds air without
harshness. A [Mod Matrix](../MOD_MATRIX.md) route can move every knob and
frequency smoothly. A moved frequency sweeps between its steps.
