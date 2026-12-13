# Generators

A generator changes how a clip's pattern plays. It can arpeggiate a chord,
move a figure through a progression, strum, swell or share notes between
tracks. The pattern itself does not change, and other clips that play it are
not affected.

## Using a Generator

There are three ways to use one:

| Where | When to use it |
| --- | --- |
| The Chords, Arp, Accompaniment, Musician, Timing and Phrasing tabs of a clip or a track | For one clip or one track |
| The Generators field of a clip, a scene or a track | To use the same generator in several places. Changing it changes all of them. |
| A [Chain](generators/CHAIN.md) | To use several generators together in several places |

A clip runs its own generators first, then its scene's, then its track's.

## Generator List

| Generator | What it does | Demo |
| --- | --- | --- |
| [Accompaniment](generators/ACCOMPANIMENT.md) | Turns chords into a guitarist's strums and picking, or a keyboard or band figure | `examples/learning/21_guitarify.yml` |
| [Arpeggiator](generators/ARPEGGIATOR.md) | Plays a chord one note at a time | `examples/learning/11_sailor_arpeggiator.yml` |
| [Chain](generators/CHAIN.md) | Runs several generators in order | `examples/learning/15_complex_gifts_chain.yml` |
| [Chords](generators/CHORDS.md) | Moves a figure through a chord progression, follows another track's chords, and voices chords | `examples/learning/06_chord_progression_generator.yml`, `examples/learning/22_follow_chords.yml`, `examples/learning/05_voice_leading.yml` |
| [Drift](generators/DRIFT.md) | Changes a part slowly over the whole song | `examples/by_genre/electronic/mainstreet_hoedown.yml` |
| [Hocket](generators/HOCKET.md) | Shares one track's notes among several tracks | `examples/learning/17_hocket_shanty.yml` |
| [Musician](generators/MUSICIAN.md) | Plays a part as a band member would | `examples/learning/24_musician.yml` |
| [Phrasing](generators/PHRASING.md) | Plays a tune in lines, with breaths | `examples/learning/23_phrasing.yml` |
| [Shapes](generators/SHAPES.md) | Changes how many notes play, how loud and how long | `examples/by_genre/electronic/edm_density.yml` |
| [Timing](generators/TIMING.md) | Plays chosen steps early, late, short or sliding | `examples/learning/12_acid_glide.yml` |

[About Demos](DEMOS.md) shows which features every demo uses.

## Generators Page

Press `G` on the main screen. The list shows each generator's kind and how
many places use it, in the set's order.

![The Generators page](screenshots/generators.svg)

| Key | What it does |
| --- | --- |
| `A` | Adds a generator. Choose its kind. |
| `ENTER` | Opens it |
| `N` | Renames it |
| `C` | Copies it |
| `/` | Searches |
| `Bksp` | Deletes it, after asking, and removes it everywhere it is used |
| `M` | Moves it. `↑↓` carry it and `ENTER` drops it. |
| `S` | Sorts the generators by name |

## Enabled

Every generator has an Enabled setting, which is on by default. Turn it off
with `Space` or `ENTER` to hear the part without it.

## Time Settings

Settings that are times, such as an arpeggiator's Step, choose from 1/64 up to
16 bars, including triplet and dotted times. The first choice is the default,
such as `(from pattern)` or `(whole)`.

## Restart

Restart sets when a generator starts over.

| Choice | When it starts over |
| --- | --- |
| "every clip" | With every clip. This is the default. |
| "on new scene" | When a scene first plays, and not on its repeats |
| "whole song" | Never. It continues from the top of the song. |

With "whole song", a progression continues across scenes and a ramp can last
the whole song. Each track has its own copy of the generator's progress.

## Rows of Steps

[Timing](generators/TIMING.md) uses rows of 1 to 16 steps, and changes notes
that start on a step that is on (`▣`). A row repeats from the start of the
clip. A row of 5 or 7 steps falls in a new place each time.

Press `ENTER` on Steps to open a row.

| Key | What it does |
| --- | --- |
| Left, Right | Move along the row |
| `Space` or `ENTER` | Turns the step on or off |
| `I`, `D` | Inserts or removes a step |

## Shapes

Density, Swell and Articulate each change from one percentage to another over
time. Set Density and Articulate on a scene or a clip, or set all three with a
[Shapes](generators/SHAPES.md) generator. A generator's is used first, then
the clip's, then the scene's.

| Setting | What it does |
| --- | --- |
| Start, End | The percentages at the start and at the end. Blank is 100%, which changes nothing. `Bksp` clears one. |
| Over | How long the change takes. By default it is "(whole)", which is the whole scene or clip. |
| Then | What happens after that. "hold" stays, "repeat" starts again and "bounce" goes back. |

## Chance

Random choices are made again each time the song plays or exports. During one
play they stay the same, so an edit changes only what was edited.
