# Synth

These songs play entirely on the built-in synths. [About Demos](../DEMOS.md)
lists the other demos.

- [8-Bit Game Theme](#duck_blur): `duck_blur.yml`

<a id="duck_blur"></a>
## 8-Bit Game Theme: `duck_blur.yml`

A bright, fast 8-bit game theme with a square lead, chord stabs, a triangle
bass in octaves and MechaDrum, the drum machine, as a kit on one track. A busy
verse leads to a climbing pre-chorus with a snare roll. The chorus is over bVI,
bVII and I, and a stuttering bridge comes before the last two. The
[Chords](../generators/CHORDS.md) generator moves the chords and the bass. The
bass plays through the [Program EQ](../synths/EFFECTS.md#program-eq), its Low
Boost and Atten turned up together at 60 Hz for weight without mud. The synths
play into [mixer](../MIXERS.md) 1, whose
[Shelf EQ](../synths/EFFECTS.md#shelf-eq) lifts the treble 2 dB and lowers the
bass 1.5 dB, and a Program EQ's High Atten then takes about 2 dB off the upper
midrange and the treble. The drums play into mixer 2, whose
[Tilt EQ](../synths/EFFECTS.md#tilt-eq) of -2 dB around 500 Hz gives them a
little more weight. The master's [Cut Filter](../synths/EFFECTS.md#cut-filter)
takes away rumble under 20 Hz and what lies over 20 kHz.

[`examples/synth/duck_blur.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/synth/duck_blur.yml)
· G major · 156 BPM · 1:57 · 11 scenes · 4 tracks

| progressions | built-in synths |
| :---: | :---: |
| [✓](../generators/CHORDS.md) | [✓](../INSTRUMENTS.md) |
