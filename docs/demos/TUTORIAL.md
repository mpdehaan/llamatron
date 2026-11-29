# Tutorial Demos

The demos in `examples/learning/`, in learning order, each teaching one
feature a scene at a time. Each also appears on its genre's page; [About
Demos](../DEMOS.md) lists every page of demos.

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
- [Chains](#complex_gifts_chain): `15_complex_gifts_chain.yml`
- [Morphing](#techno_morph): `16_techno_morph.yml`
- [Hocketing](#hocket_shanty): `17_hocket_shanty.yml`
- [Few Patterns](#arrangement_shanty): `18_arrangement_shanty.yml`
- [Grabbed Parts](#look_ma_no_notes): `19_look_ma_no_notes.yml`
- [Guitarify](#guitarify): `21_guitarify.yml`
- [Follow Chords](#follow_chords): `22_follow_chords.yml`
- [Phrasing](#phrasing): `23_phrasing.yml`
- [Musician](#musician): `24_musician.yml`
- [Accents](#accents): `26_accents.yml`
- [Pattern Lists](#pattern_lists): `27_pattern_lists.yml`
- [Draws](#draws): `28_draws.yml`

<a id="hello_world"></a>
## Hello World: `01_hello_world.yml`

The smallest set: a C major scale up in the first scene, down in the second,
and up again in the third while a second track holds a C chord for a quarter
note, every note a sixteenth. Three seconds long. It shows what a pattern, a
track and a scene are, and is the set to play first when setting up real-time
MIDI (`docs/MIDI_SETUP.md`) and to record first (`docs/RECORDING.md`).

[`examples/learning/01_hello_world.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/01_hello_world.yml)
· C major · 120 BPM · 0:03 · 3 scenes · 2 tracks

| chords |
| :---: |
| [✓](../PATTERNS.md#chords) |

**New Features Introduced**

| chords |
| :---: |
| [✓](../PATTERNS.md#chords) |

<a id="pachelbel"></a>
## Patterns Only: `02_pachelbel.yml`

The opening of Pachelbel's Canon in D for three violins and a cello, in
nothing but patterns and scenes, as a score is copied in. The violins share
the same patterns, each a scene behind the one before.

[`examples/learning/02_pachelbel.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/02_pachelbel.yml)
· D major · 44 BPM · 1:19 · 7 scenes · 4 tracks

| tempo changes |
| :---: |
| [✓](../SCENES.md#scene-settings) |

**New Features Introduced**

| tempo changes |
| :---: |
| [✓](../SCENES.md#scene-settings) |

<a id="mary_keychange"></a>
## Key Changes: `03_mary_keychange.yml`

Mary Had a Little Lamb in four keys, one a scene: C major, C minor, E major,
and whole tone on F#. The tune and its bass are one pattern each, in scale
degrees; only each scene's Scale changes, so a key change is one field on the
Scene page.

[`examples/learning/03_mary_keychange.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/03_mary_keychange.yml)
· C major · 112 BPM · 1:09 · 4 scenes · 2 tracks

| key changes |
| :---: |
| [✓](../SCENES.md#scene-settings) |

**New Features Introduced**

| key changes |
| :---: |
| [✓](../SCENES.md#scene-settings) |

<a id="scale"></a>
## Scales: `04_scale.yml`

Every scale llamatron knows, each run up an octave and back down from D, one
scene per scale, in the order of the scale picker, for previewing a scale. A
scene sets its own scale, and a degree past the top of a scale wraps up an
octave.

[`examples/learning/04_scale.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/04_scale.yml)
· D major · 120 BPM · 3:01 · 47 scenes · 1 tracks

| key changes |
| :---: |
| [✓](../SCENES.md#scene-settings) |

<a id="voice_leading"></a>
## Voice Leading: `05_voice_leading.yml`

Block chords on the piano over a bass in D major, three progressions each
played three ways: in root position; inverted by hand with the chord editor's
Inv. row; and through a Chords generator's Voice leading, which plays each
chord in the inversion and octave nearest the chord before. The last scene
keeps the root in the bass.

[`examples/learning/05_voice_leading.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/05_voice_leading.yml)
· D major · 96 BPM · 3:00 · 9 scenes · 2 tracks

| chords | chains | ties | progressions |
| :---: | :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/CHORDS.md) |

**New Features Introduced**

| chains | ties | progressions |
| :---: | :---: | :---: |
| [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/CHORDS.md) |

<a id="chord_progression_generator"></a>
## Progressions: `06_chord_progression_generator.yml`

A pop song in C major from three one-bar patterns, an arpeggio, a bass figure
and a chord pad, each written over chord I and played through a different
progression in every scene: Pop, Fifties, Andalusian in A minor, Pachelbel's
eight chords, Pop with the pad's chords inverted to move less, and Pop with
the pad through a Chords generator's Voice leading.

[`examples/learning/06_chord_progression_generator.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/06_chord_progression_generator.yml)
· C major · 96 BPM · 3:00 · 6 scenes · 6 tracks

| chords | chains | ties | key changes | progressions |
| :---: | :---: | :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#scene-settings) | [✓](../generators/CHORDS.md) |

<a id="blues_chords"></a>
## Twelve-Bar Blues: `07_blues_chords.yml`

A shuffle blues in G whose one-bar walking bass, comping chords and riff play
through the twelve-bar and quick-change blues. The comp's dominant seventh
stays one on every chord, and the riff's blue note moves with the chords.

[`examples/learning/07_blues_chords.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/07_blues_chords.yml)
· G major · 96 BPM · 3:00 · 6 scenes · 7 tracks

| chords | grooves | progressions |
| :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../GROOVES.md) | [✓](../generators/CHORDS.md) |

**New Features Introduced**

| grooves |
| :---: |
| [✓](../GROOVES.md) |

<a id="tie"></a>
## Ties: `08_tie.yml`

An original downtempo piece in D Mixolydian whose pad draws its chords with
the Tie row rather than gates, and whose ending holds a bass note with ties
alone, longer than any gate could. It also brings the tracks in one at a time,
morphs a tune into its answer, grabs an echo and slides a filter: the closest
demo here to a finished song.

[`examples/learning/08_tie.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/08_tie.yml)
· D mixolydian · 84 BPM · 2:58 · 9 scenes · 8 tracks

| chords | arps | ratchets | grabs | morphs | directions | ties | probability | key changes | tempo changes | CCs | draws |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../PATTERNS.md#advanced) | [✓](../CLIPS.md#grabbing-notes) | [✓](../CLIPS.md#morphing) | [✓](../PATTERNS.md#play-directions) | [✓](../PATTERNS.md#ties) | [✓](../PATTERNS.md#glide-and-probability) | [✓](../SCENES.md#scene-settings) | [✓](../SCENES.md#scene-settings) | [✓](../PATTERNS.md#ccs) | [✓](../DRAWS.md) |

**New Features Introduced**

| arps | ratchets | grabs | morphs | directions | probability | CCs | draws |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../generators/ARPEGGIATOR.md) | [✓](../PATTERNS.md#advanced) | [✓](../CLIPS.md#grabbing-notes) | [✓](../CLIPS.md#morphing) | [✓](../PATTERNS.md#play-directions) | [✓](../PATTERNS.md#glide-and-probability) | [✓](../PATTERNS.md#ccs) | [✓](../DRAWS.md) |

<a id="groove"></a>
## Grooves: `09_groove.yml`

A twelve-bar organ shuffle in G minor in the spirit of a sixties organ trio: a
tonewheel organ lick, walking pedals, seventh chords through an arpeggiator,
and drums. The song shuffles with the factory groove `8th swing 66`, the
pedals and pads keep grooves of their own, and the drums are `off` so the kick
and snare stay on the grid. The scenes play it straight, drag it behind the
beat with a groove of the set's own, and shuffle it harder, showing the
track's choice winning over the scene's, and the scene's over the song's.

[`examples/learning/09_groove.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/09_groove.yml)
· G minor · 130 BPM · 1:51 · 5 scenes · 5 tracks

| chords | arps | grooves |
| :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../GROOVES.md) |

<a id="mtn_king_direction"></a>
## Directions: `10_mtn_king_direction.yml`

The theme of In the Hall of the Mountain King in each step direction, from
forward and the two reverses to pendulum, random and brownian. A clip's
direction overrides its pattern's.

[`examples/learning/10_mtn_king_direction.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/10_mtn_king_direction.yml)
· B minor · 138 BPM · 2:33 · 11 scenes · 2 tracks

| directions |
| :---: |
| [✓](../PATTERNS.md#play-directions) |

<a id="sailor_arpeggiator"></a>
## Arpeggiator: `11_sailor_arpeggiator.yml`

The verse of What Shall We Do With the Drunken Sailor, its chords through a
different arpeggiator in every scene: step lengths, orders, octave ranges and
jumps, offsets, and combinations. The plain tune plays alongside and can be
muted to hear the arpeggio alone.

[`examples/learning/11_sailor_arpeggiator.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/11_sailor_arpeggiator.yml)
· D dorian · 112 BPM · 3:26 · 24 scenes · 2 tracks

| chords | arps |
| :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) |

<a id="acid_glide"></a>
## Glide and Shorten: `12_acid_glide.yml`

Acid techno for a synth with portamento: one sixteen-note line throughout,
with Glide and Shorten rows of 5, 7 and 3 steps putting its slides and short
notes somewhere new each bar while the line never changes.

[`examples/learning/12_acid_glide.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/12_acid_glide.yml)
· A minor · 128 BPM · 3:00 · 8 scenes · 4 tracks

| feel |
| :---: |
| [✓](../generators/TIMING.md) |

**New Features Introduced**

| feel |
| :---: |
| [✓](../generators/TIMING.md) |

<a id="acid_articulate"></a>
## Articulate: `13_acid_articulate.yml`

An acid house line whose notes lengthen from short blips into long, gliding,
joined notes over each scene while its filter opens, with no gate changed.
Articulate is set on the scenes, on the line itself and as a generator that
bounces between short and long every bar; a copy of the line with a CC 74 row
opens the filter in the build, the drop and the peak.

[`examples/learning/13_acid_articulate.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/13_acid_articulate.yml)
· A minor · 120 BPM · 3:00 · 9 scenes · 6 tracks

| chords | chains | ties | CCs | shapes |
| :---: | :---: | :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../PATTERNS.md#ccs) | [✓](../SCENES.md#section-shapes) |

**New Features Introduced**

| shapes |
| :---: |
| [✓](../SCENES.md#section-shapes) |

<a id="bolero_swell"></a>
## Swell: `14_bolero_swell.yml`

An original piece in three: one tune and one snare rhythm, nine scenes of one
even crescendo, without one velocity changed in a pattern. Each scene's
Velocity Ramp In starts where the scene before ended, the first three scenes
keep the same instruments, and in the last the timpani run through a Shapes
generator whose Swell accents every downbeat. It needs velocity-sensitive
instruments.

[`examples/learning/14_bolero_swell.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/14_bolero_swell.yml)
· C major · 72 BPM · 3:00 · 9 scenes · 7 tracks

| chords | chains | ties | velocity | shapes |
| :---: | :---: | :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../PATTERNS.md#ties) | [✓](../SCENES.md#scene-settings) | [✓](../generators/SHAPES.md) |

**New Features Introduced**

| velocity |
| :---: |
| [✓](../SCENES.md#scene-settings) |

<a id="complex_gifts_chain"></a>
## Chains: `15_complex_gifts_chain.yml`

Simple Gifts on one track, growing from the plain tune into triads, then
synthwave, then happy metal, from a few patterns and a chain for each scene. A
chain runs its steps in order, each working on what the one before made.

[`examples/learning/15_complex_gifts_chain.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/15_complex_gifts_chain.yml)
· A major · 120 BPM · 2:24 · 9 scenes · 1 tracks

| chords | arps | ratchets | chains |
| :---: | :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../PATTERNS.md#advanced) | [✓](../generators/CHAIN.md) |

<a id="techno_morph"></a>
## Morphing: `16_techno_morph.yml`

A 16-step minimal techno groove whose bass and lead turn into other patterns
over 8 or 16 bars, in each morph style. The lead turns into the opening of Für
Elise.

[`examples/learning/16_techno_morph.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/16_techno_morph.yml)
· A minor · 126 BPM · 2:17 · 8 scenes · 4 tracks

| morphs | CCs |
| :---: | :---: |
| [✓](../CLIPS.md#morphing) | [✓](../PATTERNS.md#ccs) |

<a id="hocket_shanty"></a>
## Hocketing: `17_hocket_shanty.yml`

The Wellerman, held by a muted track called SILENT melody, with up to four
voices taking turns at its notes, one note each, through a Hocket generator
that names the melody's track as its source. One voice plays every note, two
alternate, and four each play every fourth note, on flute, clarinet, oboe and
violin.

[`examples/learning/17_hocket_shanty.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/17_hocket_shanty.yml)
· A minor · 100 BPM · 2:14 · 7 scenes · 5 tracks

| chains | hocket |
| :---: | :---: |
| [✓](../generators/CHAIN.md) | [✓](../generators/HOCKET.md) |

**New Features Introduced**

| hocket |
| :---: |
| [✓](../generators/HOCKET.md) |

<a id="arrangement_shanty"></a>
## Few Patterns: `18_arrangement_shanty.yml`

The Wellerman again, eight parts from four note patterns. The harmony is the
melody patterns transposed on its track, the bass grabs the roots of the pad's
chords, and a counter-line grabs the melody in its own rhythm, so changing one
pattern changes every part that follows it.

[`examples/learning/18_arrangement_shanty.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/18_arrangement_shanty.yml)
· A minor · 100 BPM · 2:34 · 8 scenes · 8 tracks

| chords | arps | grabs |
| :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../CLIPS.md#grabbing-notes) |

<a id="look_ma_no_notes"></a>
## Grabbed Parts: `19_look_ma_no_notes.yml`

A gospel song in A flat whose bass, piano and lead hold no notes. The organ
holds one seventh chord a bar, moved through the changes by Chords generators,
and every other part is Grab steps on the root of the organ's chord: the bass
an octave down, the piano's chords from its Chord row, and the lead from a
draw's rows, an arpeggiator, and climbing and falling ratchets. The last
chorus goes up a half step, and every part follows.

[`examples/learning/19_look_ma_no_notes.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/19_look_ma_no_notes.yml)
· Ab major · 76 BPM · 2:57 · 6 scenes · 7 tracks

| chords | arps | ratchets | grabs | ties | grooves | key changes | draws | progressions |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/ARPEGGIATOR.md) | [✓](../PATTERNS.md#advanced) | [✓](../CLIPS.md#grabbing-notes) | [✓](../PATTERNS.md#ties) | [✓](../GROOVES.md) | [✓](../SCENES.md#scene-settings) | [✓](../DRAWS.md) | [✓](../generators/CHORDS.md) |

<a id="guitarify"></a>
## Guitarify: `21_guitarify.yml`

Twenty-one short scenes of guitar playing on seven General MIDI guitars:
chords strummed in Strum mode, a country bass note and strum, thumb and finger
picking, bluegrass crosspicking, jazz comping, a blues in open G, power
chords, a surf tremolo, the folk strum, funk scratching, a singer's rolled
chords, metal gallops and a twelve bar shuffle. Every pattern is only a row of
chords or low notes, and each scene's Guitarify generator does the playing,
showing what Strum mode and the Shape and Strokes halves do.

[`examples/learning/21_guitarify.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/21_guitarify.yml)
· G major · 104 BPM · 3:19 · 21 scenes · 7 tracks

| chords | guitarify | key changes | tempo changes | progressions | strum |
| :---: | :---: | :---: | :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/GUITARIFY.md) | [✓](../SCENES.md#scene-settings) | [✓](../SCENES.md#scene-settings) | [✓](../PATTERNS.md#chords) | [✓](../generators/GUITARIFY.md) |

**New Features Introduced**

| guitarify | strum |
| :---: | :---: |
| [✓](../generators/GUITARIFY.md) | [✓](../generators/GUITARIFY.md) |

<a id="follow_chords"></a>
## Follow Chords: `22_follow_chords.yml`

A song in A minor whose chords are written once, on a muted track called
SILENT Chords. The bass, the pad and the arpeggio each play one bar over chord
I through a Chords generator in Follow Progression mode, which moves their
notes to the chord that track plays. The chords are heard plainly first, then
the band without following, stuck on one chord, then the bass following alone,
then everyone. Later scenes add a tune, change the chords under the same
patterns, change chord twice a bar, and follow a progression made on that
track.

[`examples/learning/22_follow_chords.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/22_follow_chords.yml)
· A minor · 96 BPM · 2:40 · 8 scenes · 8 tracks

| chords | follow chords | ties | progressions |
| :---: | :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/CHORDS.md) | [✓](../PATTERNS.md#ties) | [✓](../generators/CHORDS.md) |

**New Features Introduced**

| follow chords |
| :---: |
| [✓](../generators/CHORDS.md) |

<a id="phrasing"></a>
## Phrasing: `23_phrasing.yml`

A slow ballad in A minor whose tune plays as written, then through a Phrasing
generator with one setting changed in each scene: a deep breath after each
line, a rise and fall of loudness, choppy notes, and flowing notes on a tune
written short. The last two scenes, a verse and a chorus, use the settings
together.

[`examples/learning/23_phrasing.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/23_phrasing.yml)
· A minor · 68 BPM · 3:46 · 8 scenes · 6 tracks

| chords | phrasing | ties |
| :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/PHRASING.md) | [✓](../PATTERNS.md#ties) |

**New Features Introduced**

| phrasing |
| :---: |
| [✓](../generators/PHRASING.md) |

<a id="musician"></a>
## Musician: `24_musician.yml`

A band in G major whose players each have one bar. The first scene plays every
pattern as written. The scenes after hand the same patterns to Musician
generators: in the verse the rhythm guitar plays softer, the hi-hat keeps to
the beats, the organ sits out and the lead guitar plays only where the tune
rests; in the chorus everyone plays and the organ holds each chord; in the
breakdown the bass plays one hit a bar and the rhythm guitar is muted.

[`examples/learning/24_musician.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/24_musician.yml)
· G major · 104 BPM · 2:09 · 7 scenes · 9 tracks

| chords | chains | follow chords | musician | ties |
| :---: | :---: | :---: | :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../generators/CHAIN.md) | [✓](../generators/CHORDS.md) | [✓](../generators/MUSICIAN.md) | [✓](../PATTERNS.md#ties) |

**New Features Introduced**

| musician |
| :---: |
| [✓](../generators/MUSICIAN.md) |

<a id="accents"></a>
## Accents: `26_accents.yml`

A funk groove in E minor with no velocity typed: each part plays at its
track's Default velocity, and a step whose Accent switch is on plays louder by
the track's Accent. The first scene has every switch off. The scenes after
switch accents on a part at a time: hats on the beat, then off it, a snare
with quiet ghost notes under an accented backbeat, the bass and the keys, then
hats accented in threes across the beat. The last scene repeats the first.

[`examples/learning/26_accents.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/26_accents.yml)
· E minor · 100 BPM · 2:19 · 7 scenes · 5 tracks

| chords | accents |
| :---: | :---: |
| [✓](../PATTERNS.md#chords) | [✓](../TRACKS.md) |

**New Features Introduced**

| accents |
| :---: |
| [✓](../TRACKS.md) |

<a id="pattern_lists"></a>
## Pattern Lists: `27_pattern_lists.yml`

A hard rock riff in E minor from four one-bar patterns: the main figure, an
answer, a run up and a stop. Every clip of the riff plays a list of them
([Pattern Lists](../CLIPS.md#pattern-lists)), and every section is the same
four bars in another order. The first scene plays them once; the verse and
chorus list them two ways, the bass listing bars of its own and the drums
playing three bars of beat and a fill. Later scenes show Pattern order:
alternate, pendulum, and first, then random. The seventh scene sets Step
direction, playing each pattern's steps backward while the patterns keep their
order.

[`examples/learning/27_pattern_lists.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/27_pattern_lists.yml)
· E minor · 120 BPM · 2:24 · 8 scenes · 5 tracks

| guitarify | directions |
| :---: | :---: |
| [✓](../generators/GUITARIFY.md) | [✓](../PATTERNS.md#play-directions) |

<a id="draws"></a>
## Draws: `28_draws.yml`

Draws in eleven scenes, every note written as the same C in a chromatic scale,
so that everything that moves is a draw. A count-in plays C, C#, D and D# from
a forward draw. Four scenes deal twelve-tone rows from a serial draw, which
plays every pitch once before any repeats: plainly, between two instruments,
with rests and leaps, and in pairs. Four scenes over a bass add two draws on
alternate steps, add them together, pull one against the other, and add all
three. The last two gate notes by draws: a melody that grows as a draw counts
the bars, and a bell whose rhythm comes from a draw its own condition redraws.

[`examples/learning/28_draws.yml`](https://github.com/mpdehaan/llamatron/blob/main/examples/learning/28_draws.yml)
· C chromatic · 108 BPM · 2:58 · 11 scenes · 6 tracks

| draws | conditional execution |
| :---: | :---: |
| [✓](../DRAWS.md) | [✓](../PATTERNS.md#stop-when-restart-when-and-mute-when) |

**New Features Introduced**

| conditional execution |
| :---: |
| [✓](../PATTERNS.md#stop-when-restart-when-and-mute-when) |
