# Generators

A generator changes how a clip's pattern plays. It can arpeggiate a chord,
move a figure to another track's chords or strum. The pattern itself does not
change, and other clips that play it are not affected.

## Using a Generator

On a track's page or a clip's, click the button Chords, Arp, Style, Timing or
Phrasing at the top right, and turn the generator on in the window that opens.
The button is lit while the generator is on. Timing contains four, Rush, Drag,
Shorten and Glide. One on a track plays on every clip of the track, and one on
a clip replaces the track's of the same kind.

Generators run in this order: Chords, Arp, Style, Timing, Phrasing.

## Generator List

| Generator | What it does | Demo |
| --- | --- | --- |
| [Arpeggiator](generators/ARPEGGIATOR.md) | Plays a chord one note at a time | `examples/learning/11_sailor_arpeggiator.yml` |
| [Chords](generators/CHORDS.md) | Moves a figure to another track's chords, builds chords from single notes, and voices chords | `examples/learning/22_follow_chords.yml`, `examples/learning/05_voice_leading.yml` |
| [Phrasing](generators/PHRASING.md) | Plays a tune in lines, with breaths | `examples/learning/23_phrasing.yml` |
| [Style](generators/STYLE.md) | Turns chords into a guitarist's strums and picking, or a keyboard or band figure | `examples/learning/21_guitarify.yml` |
| [Timing](generators/TIMING.md) | Plays chosen steps early, late, short or sliding | `examples/learning/12_acid_glide.yml` |

[About Demos](DEMOS.md) shows which features every demo uses.

## Turning a Generator On

Every generator is off by default. Its switch is Enabled at the top of its
window, or, in the windows Style and Timing, the switch in the heading of each
box. Turn it on or off with `Space` or `ENTER`, or a click.

The settings of a generator that is off are gray. They show their values, and
cannot be changed until it is on.

## Time Settings

Settings that are times, such as an arpeggiator's Step, choose from 1/64 up to
16 bars, including triplet and dotted times. The first choice is the default,
such as `(from pattern)`.

## Rows of Steps

[Timing](generators/TIMING.md) uses rows of 1 to 16 steps, and changes notes
that start on a step that is on. A row repeats from the start of the clip. A row
of 5 or 7 steps falls in a new place each time.

The row is at the bottom of its box. A step that is on is dark. Steps, above the
row, sets how many steps there are. A longer row has new steps at its end, which
are off.

| Key | What it does |
| --- | --- |
| Left, Right | Move along the steps, and past the first or last step to the box beside it |
| `Home`, `End` | Go to the first or last step |
| `Space` or `ENTER` | Turns the step on or off. A click on a step does the same. |
| `I` | Inserts a step, up to 16 |
| `D` | Removes a step, down to 1 |

Each edit is one undo step. The [Arpeggiator](generators/ARPEGGIATOR.md#offsets)'s
Offsets are a row too, with a number on each step.

## Chance

Random choices are made again each time the song plays or exports. During one
play they stay the same, so an edit changes only what was edited.
