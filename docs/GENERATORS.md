# Generators

A generator changes how a clip's pattern plays. It can arpeggiate a chord,
move a figure through a progression, strum, swell or share notes between
tracks. The pattern itself does not change, and other clips that play it are
not affected.

## Using a Generator

There are two ways to use one:

| Where | When to use it |
| --- | --- |
| The Chords, Arp, Accompaniment, Musician, Timing and Phrasing tabs of a clip or a track | For one clip or one track |
| The Generators field of a clip, a scene or a track | To use the same generator in several places. Changing it changes all of them. |

A clip runs its own generators first, then its scene's, then its track's.

The first box of a generator's tab or page says what the generator does. Where
it has a Mode, the text is about the Mode chosen.

On a More Generators tab, `Ctrl+N`, or `ENTER` on `+ Add`, adds one of the
set's generators to the list, and `Bksp` takes one out. `+ Add` is gray while
the set has no generators to add: make one first, in the sidebar's Generators.

## Generator List

| Generator | What it does | Demo |
| --- | --- | --- |
| [Accompaniment](generators/ACCOMPANIMENT.md) | Turns chords into a guitarist's strums and picking, or a keyboard or band figure | `examples/learning/21_guitarify.yml` |
| [Arpeggiator](generators/ARPEGGIATOR.md) | Plays a chord one note at a time | `examples/learning/11_sailor_arpeggiator.yml` |
| [Chords](generators/CHORDS.md) | Moves a figure through a chord progression, follows another track's chords, and voices chords | `examples/learning/06_chord_progression_generator.yml`, `examples/learning/22_follow_chords.yml`, `examples/learning/05_voice_leading.yml` |
| [Hocket](generators/HOCKET.md) | Shares one track's notes among several tracks | `examples/learning/17_hocket_shanty.yml` |
| [Musician](generators/MUSICIAN.md) | Plays a part as a band member would | `examples/learning/24_musician.yml` |
| [Phrasing](generators/PHRASING.md) | Plays a tune in lines, with breaths | `examples/learning/23_phrasing.yml` |
| [Shapes](generators/SHAPES.md) | Changes how many notes play, how loud and how long | `examples/by_genre/electronic/edm_density.yml` |
| [Timing](generators/TIMING.md) | Plays chosen steps early, late, short or sliding | `examples/learning/12_acid_glide.yml` |

[About Demos](DEMOS.md) shows which features every demo uses.

## Generators Page

Click the fifth sidebar mode, or press `Ctrl+G`, to list the set's generators,
each with its kind. Typing in the search box above the list narrows it.

| Key | What it does |
| --- | --- |
| `ENTER` | Opens the generator's page, named in the path by its kind and its name. A click opens it also. |
| `Ctrl+N`, or the Add button under the list | Adds a generator. Choose its kind. |
| `N` | Renames it |
| `Ctrl+C` | Copies it |
| `Bksp` | Deletes it at once. For a generator in use, a dialog asks first and says how many scenes, tracks and clips use it, such as `Used in 2 tracks and 3 clips`. YES also takes the generator out of them. |

The Copy button under a generator's page, or `Ctrl+C` there, copies the
generator shown.

## Enabled

Every generator has an Enabled setting, which is on by default. Turn it off
with `Space` or `ENTER`, or a click, to hear the part without it.

## Time Settings

Settings that are times, such as an arpeggiator's Step, choose from 1/64 up to
16 bars, including triplet and dotted times. The first choice is the default,
such as `(from pattern)` or `(whole)`.

## Restart

Restart sets when a generator starts over. The open list says it beside each
choice.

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

Press `ENTER` on a row's field, or double click it, to edit the row on a page
of its own. The page says what a step that is on does, and shows the steps'
numbers over their switches. `ESC` goes back.

| Key | What it does |
| --- | --- |
| Left, Right, `Home`, `End` | Move along the steps |
| `Space` or `ENTER` | Turns the cursor's step on or off. A click on any step does the same and moves the cursor there. |
| `I` | Inserts a step, up to 16 |
| `D` | Removes a step, down to 1 |

Each edit is one undo step. When the steps do not fit, the page shows those
around the cursor and says which, such as `‹ steps 1-15 ›`.

## Shapes

Density, Swell and Articulate each change from one percentage to another over
time. Set Density and Articulate on a scene or a clip, or set all three with a
[Shapes](generators/SHAPES.md) generator. A generator's is used first, then
the clip's, then the scene's.

![The Shapes tab of a clip](screenshots/shapes.png)

| Setting | What it does |
| --- | --- |
| Start, End | The percentages at the start and at the end. `(none)` is 100%, which changes nothing. `Bksp` clears one. |
| Over | How long the change takes, from 1/64 to 64 bars, shown as a gauge whose bar grows with the length. `[` and `]` step to the next shorter or longer length, and another length can be typed as a number of bars, such as 3/8. By default it is "(whole)", which is the whole scene or clip. |
| Then | What happens after that. "hold" stays, "repeat" starts again and "bounce" goes back. |

## Chance

Random choices are made again each time the song plays or exports. During one
play they stay the same, so an edit changes only what was edited.
