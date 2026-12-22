# Video Game

Demo songs in the video game style. [About Demos](../DEMOS.md) lists the other
demos.

- [8-Bit Game Theme](#duck_blur): `duck_blur.yml`
- [Adventure Game Themes](#dangerous_to_go_alone): `dangerous_to_go_alone.yml`
- [Gothic Stage Theme](#fang_removal): `fang_removal.yml`
- [Platform Game Themes](#in_another_castle): `in_another_castle.yml`
- [Ten Stages](#incoming_message): `incoming_message.yml`

<a id="duck_blur"></a>
## 8-Bit Game Theme: `duck_blur.yml`

A bright, fast 8-bit game theme with a square lead, chord stabs, a triangle
bass in octaves and MechaDrum, the drum machine, as a kit on one track. A busy
verse leads to a climbing pre-chorus with a snare roll. The chorus is over bVI,
bVII and I, and a stuttering bridge comes before the last two. The
[Chords](../generators/CHORDS.md) generator moves the chords and the bass. The
chord stabs rise and fall on an [AD](../synths/envelopes/AD.md) envelope,
through a light [Bitcrush](../synths/effects/BITCRUSH.md). The bass plays through the [Program EQ](../synths/effects/PROGRAM_EQ.md), its Low
Boost and Atten turned up together at 60 Hz for weight without mud. The synths
play into [mixer](../MIXERS.md) 1, whose
[Shelf EQ](../synths/effects/SHELF_EQ.md) lifts the treble 2 dB and lowers the
bass 1.5 dB, and a Program EQ's High Atten then takes about 2 dB off the upper
midrange and the treble. The drums play into mixer 2, whose
[Tilt EQ](../synths/effects/TILT_EQ.md) of -2 dB around 500 Hz gives them a
little more weight. The master's [Cut Filter](../synths/effects/CUT_FILTER.md)
takes away rumble under 20 Hz and what lies over 20 kHz.

[`examples/by_genre/video_game/duck_blur.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/video_game/duck_blur.yml)
· G major · 156 BPM · 1:57 · 11 scenes · 4 tracks

| Synth | chords | ties | progressions |
| :---: | :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../PATTERNS.md#chords) | [✓](../PATTERNS.md#ties) | [✓](../generators/CHORDS.md) |

<a id="dangerous_to_go_alone"></a>
## Adventure Game Themes: `dangerous_to_go_alone.yml`

An adventure game's two themes, a heroic march and an eerie dungeon. A fanfare
on I, VII, VI and V leads to the march. A fall down the stairs leads to the
dungeon, on i VII VI V with a slow tune. The march then returns with every
instrument.

[`examples/by_genre/video_game/dangerous_to_go_alone.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/video_game/dangerous_to_go_alone.yml) · D major · 140 BPM · 2:54 · 14 scenes · 10 tracks

| FluidSynth | chords | ties | key changes | tempo changes | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#scene-settings) | [✓](../SCENES.md#scene-settings) | [✓](../generators/CHORDS.md) |

<a id="fang_removal"></a>
## Gothic Stage Theme: `fang_removal.yml`

A gothic eight-bit stage theme for three voices and noise, as on an old console.
A square lead plays a syncopated tune over a bass in octaves, and a second
square plays fast arpeggios. The chords fall from i to VII, VI and a major V.

[`examples/by_genre/video_game/fang_removal.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/video_game/fang_removal.yml) · E minor · 150 BPM · 2:59 · 11 scenes · 6 tracks

| FluidSynth | chords | arps | ties | progressions |
| :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/CHORDS.md) |

<a id="in_another_castle"></a>
## Platform Game Themes: `in_another_castle.yml`

A platform game's four worlds and a victory, each with different sounds. World
one is a bouncing tune, world two an underground riff, world three a waltz, and
world four a castle. A trip down a pipe joins them, and a fanfare ends it.

[`examples/by_genre/video_game/in_another_castle.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/video_game/in_another_castle.yml) · G major · 100 BPM · 3:05 · 15 scenes · 21 tracks

| FluidSynth | chords | ties | key changes | tempo changes | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#scene-settings) | [✓](../SCENES.md#scene-settings) | [✓](../generators/CHORDS.md) |

<a id="incoming_message"></a>
## Ten Stages: `incoming_message.yml`

Nine minutes of an action game's intro and boss themes. Each of ten stages has
its own theme and key, and the last repeats the first with every instrument. A
one-bar fill and a rising arpeggio join them. A progression of sixteen chords
moves each stage's bass, arpeggio and guitar. Patterns are named after their
stage, from stage_0 to stage_9.

[`examples/by_genre/video_game/incoming_message.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/video_game/incoming_message.yml) · E minor · 150 BPM · 8:46 · 29 scenes · 10 tracks

| FluidSynth | chords | ties | key changes | progressions |
| :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#scene-settings) | [✓](../generators/CHORDS.md) |
