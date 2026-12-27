# Arpeggiator

An arpeggiator plays a chord one note at a time, for as long as the chord
lasts.

## Applying the Generator

Turn on the Arp tab of a clip or a track, or add an arpeggiator to its
Generators field.
See [Generators](../GENERATORS.md#using-a-generator). Drum kit tracks and
their clips have no Arp tab.

Open `examples/learning/11_sailor_arpeggiator.yml` to hear one chord in every
order and octave setting.

## Settings

![The Arp tab of a track](../screenshots/arp.png)

| Setting | What it does |
| --- | --- |
| Step | How long each note is. By default it is `(from pattern)`, the pattern's step size. |
| Order | `up`, `down`, `up_down`, `down_up` or `random` |
| Octave range | Repeats the chord over 1 to 4 octaves. The default is 1. |
| Octave jump | With `after chord`, C E G becomes C E G C E G. With `after each note`, it becomes C C E E G G. |
| Offsets | Moves notes along the scale in a rhythm of its own. See [Offsets](#offsets). `Bksp` removes them. |
| Restart | When it starts over. See [Restart](../GENERATORS.md#restart). |

Rests stay rests. A single note changes only if there are offsets or an octave
range above 1.

## Offsets

Offsets are 1 to 16 steps. Each one plays the next note of the chord, moved
along the scale by its number. A blank step is silent. Offsets start again
with each chord.

Offsets shows `set` where the arpeggiator has some, and `(none)` where it has
none. Press `ENTER` on Offsets, or double click it, to edit them on a page of
their own. Each step
has a gauge that rises or falls from its zero line, over the steps' numbers.
A number past the gauge's top or bottom is marked with an arrow. `ESC` goes
back.

| Key | What it does |
| --- | --- |
| Left, Right, `Home`, `End` | Move along the steps |
| `[`, `]` | Step the number down or up |
| Digits | Type the number |
| `-` | Makes the number negative, or positive again. Type it first for a new negative number. |
| `ENTER` | Asks for the number in a box |
| `Bksp` | Blanks the step, which is then silent |
| `I` | Inserts a step. With no offsets, it adds the first. |
| `D` | Removes a step. Removing the last step leaves no offsets. |

| Mouse | What it does |
| --- | --- |
| Click on a gauge | Sets the step to that height |
| Double click | Asks for the number in a box |
| Drag up or down | Sets the step to where the pointer is |
| Right click | Blanks the step |

Each edit is one undo step, and one `Ctrl+Z` takes back every step of `[` and
`]` you took on a step since the cursor came to it.

With no scale, offsets move by semitones.
