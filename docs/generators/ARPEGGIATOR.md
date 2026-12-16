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

![An arpeggiator's settings](../screenshots/arp_editor.svg)

| Setting | What it does |
| --- | --- |
| Name | Renames the arpeggiator, with `ENTER` |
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

Press `ENTER` on Offsets to edit them. They start as 8 steps of 0.

![The offsets editor](../screenshots/offsets_editor.svg)

| Key | What it does |
| --- | --- |
| Left, Right | Move along the steps |
| Digits | Type an offset |
| `[`, `]` or Up, Down | Lower or raise the offset |
| `Space` | Makes the step silent, or plays it again |
| `I`, `D` | Inserts or removes a step |

With no scale, offsets move by half steps. A bar too tall for the screen is
marked `▲` or `▼`.
