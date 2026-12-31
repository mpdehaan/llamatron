# Arpeggiator

An arpeggiator plays a chord one note at a time, for as long as the chord
lasts. It plays the chords that [Chords](CHORDS.md) and [Style](STYLE.md) make,
where they are on.

## Applying the Generator

Turn on Arp on a clip or a track.
See [Generators](../GENERATORS.md#using-a-generator). Drum kit tracks and
their clips have no Arp.

Open `examples/learning/11_sailor_arpeggiator.yml` to hear one chord in every
order and octave setting.

## Settings

![The window Arp of a track](../screenshots/arp.png)

| Setting | What it does |
| --- | --- |
| Step | How long each note is. By default it is `(from pattern)`, the pattern's step size. |
| Order | `up`, `down`, `up_down`, `down_up` or `random` |
| Octave range | Repeats the chord over 1 to 4 octaves. The default is 1. |
| Octave jump | With `after chord`, C E G becomes C E G C E G. With `after each note`, it becomes C C E E G G. |
| Offsets | Moves notes along the scale in a rhythm of its own. See [Offsets](#offsets). |

Rests stay rests. A single note changes only if Offsets is on or Octave range is
above 1.

## Offsets

Turn on Offsets to move the arpeggio's notes up or down the scale. Each step plays
the next note of the chord, moved along the scale by the step's number. A blank
step is silent. The steps start again with each chord.

Steps sets how many steps there are, from 1 to 16. You start with 8 steps at 0,
which change nothing. Drag a step's bar up or down to move its note. The number is
under the bar.

| Key | What it does |
| --- | --- |
| Left, Right, `Home`, `End` | Move along the steps |
| `[`, `]` | Step the number down or up |
| Digits | Type the number |
| `-` | Makes the number negative, or positive again. Type it first for a new negative number. |
| `ENTER` | Asks for the number in a box |
| `Bksp` | Blanks the step, which is then silent |
| `I` | Inserts a step, up to 16 |
| `D` | Removes a step, down to 1 |

| Mouse | What it does |
| --- | --- |
| Click on a gauge | Sets the step to that height |
| Double click | Asks for the number in a box |
| Drag up or down | Sets the step to where the pointer is |
| Right click | Blanks the step |

Each edit is one undo step, and one `Ctrl+Z` takes back every step of `[` and
`]` you took on a step since the cursor came to it.

With no scale, offsets move by semitones.
