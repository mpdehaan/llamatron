# Tutorial Demos

Each of these demos, in `examples/learning/`, teaches one feature, a scene at a
time. Learn them in order. [About Demos](../DEMOS.md) lists the other demos.

- [Hello World](#hello_world): `01_hello_world.yml`
- [Patterns Only](#pachelbel): `02_pachelbel.yml`
- [Key Changes](#mary_keychange): `03_mary_keychange.yml`
- [Scales](#scale): `04_scale.yml`
- [Voice Leading](#voice_leading): `05_voice_leading.yml`
- [Progressions](#chord_progression_generator): `06_chord_progression_generator.yml`
- [Twelve-Bar Blues](#blues_chords): `07_blues_chords.yml`
- [Ties](#tie): `08_tie.yml`
- [Grooves](#groove): `09_groove.yml`
- [Directions](#mtn_king_direction): `10_mtn_king_direction.yml`
- [Arpeggiator](#sailor_arpeggiator): `11_sailor_arpeggiator.yml`
- [Glide and Shorten](#acid_glide): `12_acid_glide.yml`
- [Articulate](#acid_articulate): `13_acid_articulate.yml`
- [Swell](#bolero_swell): `14_bolero_swell.yml`
- [More Generators](#complex_gifts): `15_complex_gifts.yml`
- [Morphing](#techno_morph): `16_techno_morph.yml`
- [Hocketing](#hocket_shanty): `17_hocket_shanty.yml`
- [Few Patterns](#arrangement_shanty): `18_arrangement_shanty.yml`
- [Grabbed Parts](#look_ma_no_notes): `19_look_ma_no_notes.yml`
- [Guitarify](#guitarify): `21_guitarify.yml`
- [Follow Chords](#follow_chords): `22_follow_chords.yml`
- [Phrasing](#phrasing): `23_phrasing.yml`
- [Musician](#musician): `24_musician.yml`
- [Guitarify Plugin](#guitarify_plugin): `25_guitarify_plugin.yml`
- [Accents](#accents): `26_accents.yml`
- [Pattern Lists](#pattern_lists): `27_pattern_lists.yml`
- [Draws](#draws): `28_draws.yml`

<a id="hello_world"></a>
## Hello World: `01_hello_world.yml`

The smallest set, three seconds long. A C major scale goes up, down, and up
again with a chord. It shows patterns, tracks and scenes. Use it to test [MIDI
Output](../MIDI_OUTPUT.md) and [Recording](../RECORDING.md).

[`examples/learning/01_hello_world.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/01_hello_world.yml)
· C major · 120 BPM · 0:03 · 3 scenes · 2 tracks

| FluidSynth | chords |
| :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) |

**New Features Introduced**

| chords |
| :---: |
| [✓](../PATTERNS.md#chords) |

<a id="pachelbel"></a>
## Patterns Only: `02_pachelbel.yml`

The opening of Pachelbel's Canon in D, for three violins and a cello, written
only with patterns and scenes. The violins play the same patterns, each one
scene later than the last.

[`examples/learning/02_pachelbel.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/02_pachelbel.yml)
· D major · 44 BPM · 1:19 · 7 scenes · 4 tracks

| FluidSynth | tempo changes |
| :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../SCENES.md#scene-settings) |

**New Features Introduced**

| tempo changes |
| :---: |
| [✓](../SCENES.md#scene-settings) |

<a id="mary_keychange"></a>
## Key Changes: `03_mary_keychange.yml`

Mary Had a Little Lamb in C major, C minor, E major and whole tone on F#. The
tune and the bass are one pattern each, written in scale degrees. Only Scale on
each Scene page changes.

[`examples/learning/03_mary_keychange.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/03_mary_keychange.yml)
· C major · 112 BPM · 1:09 · 4 scenes · 2 tracks

| FluidSynth | key changes |
| :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../SCENES.md#scene-settings) |

**New Features Introduced**

| key changes |
| :---: |
| [✓](../SCENES.md#scene-settings) |

<a id="scale"></a>
## Scales: `04_scale.yml`

Every scale in llamatron, up and down an octave from D, for hearing what each
sounds like. There is one scene for each, in the scale picker's order.

[`examples/learning/04_scale.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/04_scale.yml)
· D major · 120 BPM · 3:01 · 47 scenes · 1 tracks

| FluidSynth | key changes |
| :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../SCENES.md#scene-settings) |

<a id="voice_leading"></a>
## Voice Leading: `05_voice_leading.yml`

Piano chords over a bass in D major. Each of three progressions is played in
root position, then inverted by hand with the chord editor's Inv. row, then
with Voice leading on a Chords generator. Voice leading plays each chord as
close as possible to the last. The last scene leaves the root in the bass.

[`examples/learning/05_voice_leading.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/05_voice_leading.yml)
· D major · 96 BPM · 3:00 · 9 scenes · 2 tracks

| FluidSynth | chords | "More Generators" | ties | progressions |
| :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../GENERATORS.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/CHORDS.md) |

**New Features Introduced**

| "More Generators" | ties | progressions |
| :---: | :---: | :---: |
| [✓](../GENERATORS.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/CHORDS.md) |

<a id="chord_progression_generator"></a>
## Progressions: `06_chord_progression_generator.yml`

A pop song in C major made from three one-bar patterns: an arpeggio, a bass and
a pad, all written over chord I. Each scene plays them through another
progression. The progressions are Pop, Fifties, Andalusian in A minor and
Pachelbel's. The last two scenes play Pop with the pad inverted by hand, then
with Voice leading.

[`examples/learning/06_chord_progression_generator.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/06_chord_progression_generator.yml)
· C major · 96 BPM · 3:00 · 6 scenes · 6 tracks

| FluidSynth | chords | "More Generators" | ties | key changes | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../GENERATORS.md) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#scene-settings) | [✓](../generators/CHORDS.md) |

<a id="blues_chords"></a>
## Twelve-Bar Blues: `07_blues_chords.yml`

A shuffle blues in G. A one-bar walking bass, chords and riff play through the
twelve-bar and quick-change progressions. Every chord is a dominant seventh,
and the riff's blue note moves with the chords.

[`examples/learning/07_blues_chords.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/07_blues_chords.yml)
· G major · 96 BPM · 3:00 · 6 scenes · 7 tracks

| FluidSynth | chords | grooves | progressions |
| :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../GROOVES.md) | [✓](../generators/CHORDS.md) |

**New Features Introduced**

| grooves |
| :---: |
| [✓](../GROOVES.md) |

<a id="tie"></a>
## Ties: `08_tie.yml`

An original downtempo piece in D Mixolydian. The pad's long chords use the Tie
row, and so does the last bass note, which is longer than a gate allows. The
tracks enter one at a time, a tune morphs into its answer, an echo is grabbed
from another track, and a CC moves a filter.

[`examples/learning/08_tie.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/08_tie.yml)
· D mixolydian · 84 BPM · 2:58 · 9 scenes · 8 tracks

| FluidSynth | chords | arps | ratchets | grabs | morphs | directions | ties | probability | key changes | tempo changes | CCs | draws |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../PATTERNS.md#advanced) | [✓](../CLIPS.md#grabbing-notes) | [✓](../CLIPS.md#morphing) | [✓](../PATTERNS.md#play-directions) | [✓](../PATTERNS.md#ties) | [✓](../PATTERNS.md#glide-and-probability) | [✓](../SCENES.md#scene-settings) | [✓](../SCENES.md#scene-settings) | [✓](../PATTERNS.md#ccs) | [✓](../DRAWS.md) |

**New Features Introduced**

| arps | ratchets | grabs | morphs | directions | probability | CCs | draws |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../generators/ARPEGGIATOR.md) | [✓](../PATTERNS.md#advanced) | [✓](../CLIPS.md#grabbing-notes) | [✓](../CLIPS.md#morphing) | [✓](../PATTERNS.md#play-directions) | [✓](../PATTERNS.md#glide-and-probability) | [✓](../PATTERNS.md#ccs) | [✓](../DRAWS.md) |

<a id="groove"></a>
## Grooves: `09_groove.yml`

A twelve-bar organ shuffle in G minor, in the style of a sixties organ trio.
The song uses the groove `8th swing 66`. The pedals and pads have other
grooves, and the drums are `off`, so they play on the grid. Scenes play it
straight, behind the beat and with a harder shuffle. A track's groove overrides
the scene's, and a scene's overrides the song's.

[`examples/learning/09_groove.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/09_groove.yml)
· G minor · 130 BPM · 1:51 · 5 scenes · 5 tracks

| FluidSynth | chords | arps | grooves |
| :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../GROOVES.md) |

<a id="mtn_king_direction"></a>
## Directions: `10_mtn_king_direction.yml`

In the Hall of the Mountain King in each step direction, such as reverse,
pendulum, random and brownian. A clip's direction overrides its pattern's.

[`examples/learning/10_mtn_king_direction.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/10_mtn_king_direction.yml)
· B minor · 138 BPM · 2:33 · 11 scenes · 2 tracks

| FluidSynth | directions |
| :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#play-directions) |

<a id="sailor_arpeggiator"></a>
## Arpeggiator: `11_sailor_arpeggiator.yml`

The chords of What Shall We Do With the Drunken Sailor, through a different
arpeggiator in every scene. Scenes change the step length, order, octaves,
jumps and offsets. Mute the tune to hear the arpeggio alone.

[`examples/learning/11_sailor_arpeggiator.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/11_sailor_arpeggiator.yml)
· D dorian · 112 BPM · 3:26 · 24 scenes · 2 tracks

| FluidSynth | chords | arps |
| :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) |

<a id="acid_glide"></a>
## Glide and Shorten: `12_acid_glide.yml`

Acid techno from one sixteen-note line, played on
[Oh3](../synths/oscillators/OH3.md) with its Glide switch on. The line leaps
an octave on three of its notes, so its slides travel far. Glide and Shorten
rows of 5, 7 and 3 steps move the slides and short notes each bar.

[`examples/learning/12_acid_glide.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/12_acid_glide.yml)
· A minor · 128 BPM · 3:00 · 8 scenes · 4 tracks

| Synth | FluidSynth | feel |
| :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../generators/TIMING.md) |

**New Features Introduced**

| feel |
| :---: |
| [✓](../generators/TIMING.md) |

<a id="acid_articulate"></a>
## Articulate: `13_acid_articulate.yml`

An acid house line that goes from short blips to long, gliding notes in each
scene. Articulate does this on the scenes, on the clips, and in a generator
that goes back and forth every bar. In the build, the drop and the peak, a CC
74 row opens the filter.

[`examples/learning/13_acid_articulate.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/13_acid_articulate.yml)
· A minor · 120 BPM · 3:00 · 9 scenes · 6 tracks

| Synth | FluidSynth | chords | "More Generators" | ties | CCs | shapes |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../SYNTHS.md) | [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../GENERATORS.md) | [✓](../PATTERNS.md#ties) | [✓](../PATTERNS.md#ccs) | [✓](../SCENES.md#section-shapes) |

**New Features Introduced**

| shapes |
| :---: |
| [✓](../SCENES.md#section-shapes) |

<a id="bolero_swell"></a>
## Swell: `14_bolero_swell.yml`

An original piece in three, with one tune, one snare rhythm and a crescendo
over nine scenes. Each scene's Velocity Ramp In starts where the last one
ended, so no pattern's velocity changes. In the last scene, Swell in a Shapes
generator accents every downbeat of the timpani. It needs velocity-sensitive
instruments.

[`examples/learning/14_bolero_swell.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/14_bolero_swell.yml)
· C major · 72 BPM · 3:00 · 9 scenes · 7 tracks

| FluidSynth | chords | "More Generators" | ties | velocity | shapes |
| :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../GENERATORS.md) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#scene-settings) | [✓](../generators/SHAPES.md) |

**New Features Introduced**

| velocity |
| :---: |
| [✓](../SCENES.md#scene-settings) |

<a id="complex_gifts"></a>
## More Generators: `15_complex_gifts.yml`

Simple Gifts on one track, going from the plain tune through fast arpeggios to
triads, and back to the tune. Each scene lists the generators it runs, in order, in a clip's "More Generators" section.

[`examples/learning/15_complex_gifts.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/15_complex_gifts.yml)
· A major · 120 BPM · 2:24 · 9 scenes · 1 tracks

| FluidSynth | chords | arps | ratchets | "More Generators" |
| :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../PATTERNS.md#advanced) | [✓](../GENERATORS.md) |

<a id="techno_morph"></a>
## Morphing: `16_techno_morph.yml`

A minimal techno groove. The bass and lead turn into other patterns over 8 or
16 bars, in each morph style. The lead becomes the opening of Für Elise.

[`examples/learning/16_techno_morph.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/16_techno_morph.yml)
· A minor · 126 BPM · 2:17 · 8 scenes · 4 tracks

| FluidSynth | morphs | CCs |
| :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../CLIPS.md#morphing) | [✓](../PATTERNS.md#ccs) |

<a id="hocket_shanty"></a>
## Hocketing: `17_hocket_shanty.yml`

The Wellerman, shared by up to four instruments. The melody is on a muted track
called SILENT melody. The Hocket generator deals its notes to one voice, then
two, then a flute, clarinet, oboe and violin.

[`examples/learning/17_hocket_shanty.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/17_hocket_shanty.yml)
· A minor · 100 BPM · 2:14 · 7 scenes · 5 tracks

| FluidSynth | "More Generators" | hocket |
| :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../GENERATORS.md) | [✓](../generators/HOCKET.md) |

**New Features Introduced**

| hocket |
| :---: |
| [✓](../generators/HOCKET.md) |

<a id="arrangement_shanty"></a>
## Few Patterns: `18_arrangement_shanty.yml`

The Wellerman, with eight parts from four patterns of notes. The harmony
transposes the melody. The bass grabs the roots of the pad's chords, and a
counter-line grabs the melody in another rhythm. Changing one pattern changes
every part that follows it.

[`examples/learning/18_arrangement_shanty.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/18_arrangement_shanty.yml)
· A minor · 100 BPM · 2:34 · 8 scenes · 8 tracks

| FluidSynth | chords | arps | grabs |
| :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../CLIPS.md#grabbing-notes) |

<a id="look_ma_no_notes"></a>
## Grabbed Parts: `19_look_ma_no_notes.yml`

A gospel song in A flat whose bass, piano and lead have no notes written. The
organ plays one chord a bar, moved by Chords generators. The other parts grab
its root. The bass plays it an octave down, the piano builds chords with its
Chord row, and the lead uses a draw, an arpeggiator and ratchets. The last
chorus goes up a half step, and every part follows.

[`examples/learning/19_look_ma_no_notes.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/19_look_ma_no_notes.yml)
· Ab major · 76 BPM · 2:57 · 6 scenes · 7 tracks

| FluidSynth | chords | arps | ratchets | grabs | ties | grooves | key changes | draws | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../PATTERNS.md#advanced) | [✓](../CLIPS.md#grabbing-notes) | [✓](../PATTERNS.md#ties) | [✓](../GROOVES.md) | [✓](../SCENES.md#scene-settings) | [✓](../DRAWS.md) | [✓](../generators/CHORDS.md) |

<a id="guitarify"></a>
## Guitarify: `21_guitarify.yml`

Twenty-one short scenes of guitar styles on seven guitars, such as strumming,
country picking, crosspicking, jazz comping, power chords, surf tremolo, funk
scratching and metal gallops. Each pattern is only a row of chords or low
notes. The Accompaniment generator plays them as a guitarist would, in strum
mode and in guitar mode with the settings of Style: Chords and Style: Strokes.

[`examples/learning/21_guitarify.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/21_guitarify.yml)
· G major · 104 BPM · 3:19 · 21 scenes · 7 tracks

| FluidSynth | chords | accompaniment | key changes | tempo changes | progressions | strum |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ACCOMPANIMENT.md) | [✓](../SCENES.md#scene-settings) | [✓](../SCENES.md#scene-settings) | [✓](../PATTERNS.md#chords) | [✓](../generators/ACCOMPANIMENT.md) |

**New Features Introduced**

| accompaniment | strum |
| :---: | :---: |
| [✓](../generators/ACCOMPANIMENT.md) | [✓](../generators/ACCOMPANIMENT.md) |

<a id="follow_chords"></a>
## Follow Chords: `22_follow_chords.yml`

A song in A minor whose chords are written once, on a muted track called SILENT
Chords. The bass, pad and arpeggio are one bar each. A Chords generator in
Follow Progression mode moves them to that track's chords. The scenes play the
chords alone, the band on one chord, the bass following, then everyone. Later
scenes add a tune, change the chords, change them twice a bar, and follow a
progression made by a generator.

[`examples/learning/22_follow_chords.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/22_follow_chords.yml)
· A minor · 96 BPM · 2:40 · 8 scenes · 8 tracks

| FluidSynth | chords | follow chords | ties | progressions |
| :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/CHORDS.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/CHORDS.md) |

**New Features Introduced**

| follow chords |
| :---: |
| [✓](../generators/CHORDS.md) |

<a id="phrasing"></a>
## Phrasing: `23_phrasing.yml`

A slow ballad in A minor. The tune plays as written, then through a Phrasing
generator. Each scene shows one setting: a breath after each line, a rise and
fall of loudness, choppy notes, and flowing notes. The last two scenes use them
together.

[`examples/learning/23_phrasing.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/23_phrasing.yml)
· A minor · 68 BPM · 3:46 · 8 scenes · 6 tracks

| FluidSynth | chords | phrasing | ties |
| :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/PHRASING.md) | [✓](../PATTERNS.md#ties) |

**New Features Introduced**

| phrasing |
| :---: |
| [✓](../generators/PHRASING.md) |

<a id="musician"></a>
## Musician: `24_musician.yml`

A band in G major with one bar for each player. The first scene plays the
patterns as written, and the rest use Musician generators. In the verse, the
rhythm guitar is softer, the organ rests and the lead guitar fills the tune's
gaps. In the chorus, everyone plays. In the breakdown, the bass plays one note
a bar and the rhythm guitar is muted.

[`examples/learning/24_musician.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/24_musician.yml)
· G major · 104 BPM · 2:09 · 7 scenes · 9 tracks

| FluidSynth | chords | "More Generators" | follow chords | musician | ties |
| :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../GENERATORS.md) | [✓](../generators/CHORDS.md) | [✓](../generators/MUSICIAN.md) | [✓](../PATTERNS.md#ties) |

**New Features Introduced**

| musician |
| :---: |
| [✓](../generators/MUSICIAN.md) |

<a id="guitarify_plugin"></a>
## Guitarify Plugin: `25_guitarify_plugin.yml`

Guitarify's twenty-one guitar styles played on the built-in Guitar synth, one
track for each of its thirteen presets: a strum on the neck single coil,
country on the middle and bridge coils, jazz on a hollow body with flat-wound
strings, funk deeply muted at the bridge, metal on heavy strings in drop D, and
an alternative song tapped. The Accompaniment generator plays the chords as a
guitarist would, and the Guitar plays each note on a string and a fret. For two
clips the player changes guitars: open g is played on strings tuned to open G,
and low and slow on strings in drop D, which those clips' own Tuning asks for.
A mild reverb is on every track and a warm drive on the loud ones.

[`examples/learning/25_guitarify_plugin.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/25_guitarify_plugin.yml)
· G major · 104 BPM · 3:21 · 21 scenes · 13 tracks

| built-in synth | Guitar | chords | accompaniment | key changes | tempo changes | effects |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../INSTRUMENTS.md) | [✓](../synths/oscillators/GUITAR.md) | [✓](../PATTERNS.md#chords) | [✓](../generators/ACCOMPANIMENT.md) | [✓](../SCENES.md#scene-settings) | [✓](../SCENES.md#scene-settings) | [✓](../synths/EFFECTS.md) |

**New Features Introduced**

| Guitar |
| :---: |
| [✓](../synths/oscillators/GUITAR.md) |

<a id="accents"></a>
## Accents: `26_accents.yml`

A funk groove in E minor that uses accents in place of velocities. Notes play
at the track's Default velocity, and accented notes are louder by the track's
Accent. The first scene has no accents. Later scenes accent the hats, the
snare's backbeat, the bass and the keys, then the hats in threes. The last
scene repeats the first.

[`examples/learning/26_accents.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/26_accents.yml)
· E minor · 100 BPM · 2:19 · 7 scenes · 5 tracks

| FluidSynth | chords | accents |
| :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../PATTERNS.md#chords) | [✓](../TRACKS.md) |

**New Features Introduced**

| accents |
| :---: |
| [✓](../TRACKS.md) |

<a id="pattern_lists"></a>
## Pattern Lists: `27_pattern_lists.yml`

A hard rock riff in E minor from four one-bar patterns: a figure, an answer, a
run and a stop. Each section's clips play them in another order ([Pattern
Lists](../CLIPS.md#pattern-lists)). Later scenes show the Pattern orders
alternate, pendulum, and first, then random. The seventh scene uses Step
direction to play each pattern backward.

[`examples/learning/27_pattern_lists.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/27_pattern_lists.yml)
· E minor · 120 BPM · 2:24 · 8 scenes · 5 tracks

| FluidSynth | accompaniment | directions |
| :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../generators/ACCOMPANIMENT.md) | [✓](../PATTERNS.md#play-directions) |

<a id="draws"></a>
## Draws: `28_draws.yml`

Eleven scenes of draws. Every note is written as C in a chromatic scale, so the
draws make all of the movement. A forward draw plays C, C#, D and D#. Four
scenes use a serial draw, which plays every pitch before repeating one. Four
scenes combine draws on alternate steps, added and subtracted. The last two use
draws to decide which notes play.

[`examples/learning/28_draws.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/28_draws.yml)
· C chromatic · 108 BPM · 2:58 · 11 scenes · 6 tracks

| FluidSynth | draws | conditional execution |
| :---: | :---: | :---: |
| [✓](../FLUIDSYNTH.md) | [✓](../DRAWS.md) | [✓](../PATTERNS.md#stop-when-restart-when-and-mute-when) |

**New Features Introduced**

| conditional execution |
| :---: |
| [✓](../PATTERNS.md#stop-when-restart-when-and-mute-when) |
