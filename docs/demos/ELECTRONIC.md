# Electronic

Demo songs in the electronic style. [About Demos](../DEMOS.md) lists the other
demos.

- [IDM](#aaaargh): `aaaargh.yml`
- [Articulate](#acid_articulate): `13_acid_articulate.yml`
- [Glide and Shorten](#acid_glide): `12_acid_glide.yml`
- [Density](#edm_density): `edm_density.yml`
- [Synthesizer Hoedown](#mainstreet_hoedown): `mainstreet_hoedown.yml`
- [Synthesizer Novelty Tune](#microwave_snacks): `microwave_snacks.yml`
- [Minimal Techno](#minimal_techno): `minimal_techno.yml`
- [Directions](#mtn_king_direction): `10_mtn_king_direction.yml`
- [Eurodance](#nomore_nomore): `nomore_nomore.yml`
- [Drum and Bass](#percussion_fish): `percussion_fish.yml`
- [Dungeon Synth](#roll_d20): `roll_d20.yml`
- [Arpeggiator](#sailor_arpeggiator): `11_sailor_arpeggiator.yml`
- [Trance Builds by Density](#sandworm): `sandworm.yml`
- [Morphing](#techno_morph): `16_techno_morph.yml`
- [Big Beat](#the_mineral): `the_mineral.yml`
- [Ties](#tie): `08_tie.yml`

<a id="aaaargh"></a>
## IDM: `aaaargh.yml`

An IDM piece of blips, bloops and odd loops, every part on the built-in
synths. Loops of five, seven, nine, eleven and thirteen sixteenths turn
against a sixteen-step kick, so they slip a step against each other every bar
and no two bars match. A pad and a sine bass, moved through i, VI, III and VII
by the [Chords](../generators/CHORDS.md) generator, and a slow tune stay steady
over them. The tune plays on [SID](../synths/oscillators/SID.md) with the
[SID ADSR](../synths/envelopes/SID_ADSR.md), and SID also plays the blips. The
bloops and noise ticks play on [Pocket](../synths/oscillators/POCKET.md) with
[Chip Steps](../synths/envelopes/CHIP_STEPS.md), and the noise snaps on
[PowerCart](../synths/oscillators/POWERCART.md) with
[Chip Fall](../synths/envelopes/CHIP_FALL.md). The
[Glitch Computer](../synths/oscillators/GLITCH_COMPUTER.md) plays bit
patterns, [Glitch1](../synths/oscillators/GLITCH1.md) the kick, and a short
saw is struck through the [low-pass gate](../synths/filters/LOW_PASS_GATE.md)
by a [Vactrol](../synths/envelopes/VACTROL.md). The parts enter one at a time,
the tune comes in the middle, and the pad and tune play alone in the break.

[`examples/by_genre/electronic/aaaargh.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/electronic/aaaargh.yml)
· A minor · 132 BPM · 2:25 · 10 scenes · 10 tracks

| Synth | progressions |
| :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../generators/CHORDS.md) |

<a id="acid_articulate"></a>
## Articulate: `13_acid_articulate.yml`

Described in [Tutorial Demos](TUTORIAL.md#acid_articulate).

[`examples/learning/13_acid_articulate.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/13_acid_articulate.yml) · A minor · 120 BPM · 3:00 · 9 scenes · 6 tracks

| Synth | FluidSynth | chords | chains | ties | CCs | shapes |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../PATTERNS.md#ccs) | [✓](../SCENES.md#section-shapes) |

<a id="acid_glide"></a>
## Glide and Shorten: `12_acid_glide.yml`

Described in [Tutorial Demos](TUTORIAL.md#acid_glide).

[`examples/learning/12_acid_glide.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/12_acid_glide.yml) · A minor · 128 BPM · 3:00 · 8 scenes · 4 tracks

| Synth | FluidSynth | feel |
| :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../generators/TIMING.md) |

<a id="edm_density"></a>
## Density: `edm_density.yml`

A club track in F minor whose intro, builds, breakdown and drops all come from
Density, which thins a clip's notes. Seven busy patterns play in every scene,
and only the densities change. Scene ramps fill the intro and builds, and thin
the outro. Shapes generators thin the breakdown, make the drums half time, and
swap the arp and the lead in the second drop.

[`examples/by_genre/electronic/edm_density.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/electronic/edm_density.yml) · F minor · 128 BPM · 3:00 · 8 scenes · 7 tracks

| Synth | FluidSynth | chords | chains | ties | shapes |
| :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#section-shapes) |

[![The Density demo, edm_density.yml, on
YouTube](https://img.youtube.com/vi/68vSj5sSW3c/hqdefault.jpg)](https://www.youtube.com/watch?v=68vSj5sSW3c)

<a id="mainstreet_hoedown"></a>
## Synthesizer Hoedown: `mainstreet_hoedown.yml`

An original Baroque hoedown on old synthesizers. A square lead plays a fiddle
tune over a boom-chick bass and harpsichord. The chords go around the circle of
fifths, the middle is in the dominant key, and the last time is a step higher.

[`examples/by_genre/electronic/mainstreet_hoedown.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/electronic/mainstreet_hoedown.yml) · D major · 138 BPM · 3:01 · 12 scenes · 7 tracks

| Synth | FluidSynth | chords | ties | key changes | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#scene-settings) | [✓](../generators/CHORDS.md) |

<a id="microwave_snacks"></a>
## Synthesizer Novelty Tune: `microwave_snacks.yml`

A dry, early-seventies synthesizer novelty tune. A popping lead bounces through
each chord over a bass on the root and fifth. The second part is in the
relative major with strings, and the last time is a step higher.

[`examples/by_genre/electronic/microwave_snacks.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/electronic/microwave_snacks.yml) · A minor · 130 BPM · 2:54 · 10 scenes · 8 tracks

| FluidSynth | chords | ties | key changes | progressions |
| :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#scene-settings) | [✓](../generators/CHORDS.md) |

<a id="minimal_techno"></a>
## Minimal Techno: `minimal_techno.yml`

A minimal techno piece, about three minutes long.

[`examples/by_genre/electronic/minimal_techno.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/electronic/minimal_techno.yml) · F minor · 126 BPM · 3:00 · 8 scenes · 6 tracks

| FluidSynth | chords | ratchets | morphs | probability | key changes | tempo changes |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../PATTERNS.md#advanced) | [✓](../CLIPS.md#morphing) | [✓](../PATTERNS.md#glide-and-probability) | [✓](../SCENES.md#scene-settings) | [✓](../SCENES.md#scene-settings) |

<a id="mtn_king_direction"></a>
## Directions: `10_mtn_king_direction.yml`

Described in [Tutorial Demos](TUTORIAL.md#mtn_king_direction).

[`examples/learning/10_mtn_king_direction.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/10_mtn_king_direction.yml) · B minor · 138 BPM · 2:33 · 11 scenes · 2 tracks

| FluidSynth | directions |
| :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#play-directions) |

<a id="nomore_nomore"></a>
## Eurodance: `nomore_nomore.yml`

An early-nineties eurodance song on one loop, i III v VII. It has a stabbed
organ riff, an offbeat bass, a kick on every beat, house piano in the choruses
and a breakdown on the pad.

[`examples/by_genre/electronic/nomore_nomore.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/electronic/nomore_nomore.yml) · D minor · 124 BPM · 3:02 · 10 scenes · 10 tracks

| Synth | FluidSynth | chords | chains | ties | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/CHORDS.md) |

<a id="percussion_fish"></a>
## Drum and Bass: `percussion_fish.yml`

An original drum and bass track with a changing breakbeat, a reese bass, a
quick tune and layers of hand percussion. After a pad and piano intro, it has
two drops, a stretch of percussion and sub, a half-time section, and the first
drop again.

[`examples/by_genre/electronic/percussion_fish.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/electronic/percussion_fish.yml) · A minor · 174 BPM · 4:58 · 11 scenes · 18 tracks

| Synth | FluidSynth | chords | chains | ties | shapes | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/SHAPES.md) | [✓](../generators/CHORDS.md) |

<a id="roll_d20"></a>
## Dungeon Synth: `roll_d20.yml`

An original dungeon synth piece, with the sounds of an old keyboard. One theme
goes from a recorder and harp to a tavern dance, a march for horn, a crypt with
organ and choir, and a battle with a dragon. It then returns with every
instrument, and ends on a bell.

[`examples/by_genre/electronic/roll_d20.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/electronic/roll_d20.yml) · D minor · 72 BPM · 5:05 · 8 scenes · 13 tracks

| Synth | FluidSynth | chords | chains | ties | tempo changes | shapes | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#scene-settings) | [✓](../generators/SHAPES.md) | [✓](../generators/CHORDS.md) |

<a id="sailor_arpeggiator"></a>
## Arpeggiator: `11_sailor_arpeggiator.yml`

Described in [Tutorial Demos](TUTORIAL.md#sailor_arpeggiator).

[`examples/learning/11_sailor_arpeggiator.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/11_sailor_arpeggiator.yml) · D dorian · 112 BPM · 3:26 · 24 scenes · 2 tracks

| FluidSynth | chords | arps |
| :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) |

<a id="sandworm"></a>
## Trance Builds by Density: `sandworm.yml`

A late-nineties trance anthem with builds made by Density. A saw lead repeats
one note in sixteenths, moved through i, iv, III and VII by a progression. The
bass gallops between the kicks. Density thickens the riff before each drop, and
a long breakdown plays on the pad.

[`examples/by_genre/electronic/sandworm.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/electronic/sandworm.yml) · G minor · 136 BPM · 3:04 · 10 scenes · 10 tracks

| Synth | FluidSynth | chords | chains | ties | shapes | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/SHAPES.md) | [✓](../generators/CHORDS.md) |

<a id="techno_morph"></a>
## Morphing: `16_techno_morph.yml`

Described in [Tutorial Demos](TUTORIAL.md#techno_morph).

[`examples/learning/16_techno_morph.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/16_techno_morph.yml) · A minor · 126 BPM · 2:17 · 8 scenes · 4 tracks

| FluidSynth | morphs | CCs |
| :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../CLIPS.md#morphing) | [✓](../PATTERNS.md#ccs) |

<a id="the_mineral"></a>
## Big Beat: `the_mineral.yml`

A late-nineties big beat track.

[`examples/by_genre/electronic/the_mineral.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/by_genre/electronic/the_mineral.yml) · E minor · 126 BPM · 3:03 · 10 scenes · 14 tracks

| Synth | FluidSynth | chords | arps | chains | ties | shapes | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/SHAPES.md) | [✓](../generators/CHORDS.md) |

<a id="tie"></a>
## Ties: `08_tie.yml`

Described in [Tutorial Demos](TUTORIAL.md#tie).

[`examples/learning/08_tie.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/08_tie.yml) · D mixolydian · 84 BPM · 2:58 · 9 scenes · 8 tracks

| FluidSynth | chords | arps | ratchets | grabs | morphs | directions | ties | probability | key changes | tempo changes | CCs | draws |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../PATTERNS.md#advanced) | [✓](../CLIPS.md#grabbing-notes) | [✓](../CLIPS.md#morphing) | [✓](../PATTERNS.md#play-directions) | [✓](../PATTERNS.md#ties) | [✓](../PATTERNS.md#glide-and-probability) | [✓](../SCENES.md#scene-settings) | [✓](../SCENES.md#scene-settings) | [✓](../PATTERNS.md#ccs) | [✓](../DRAWS.md) |
