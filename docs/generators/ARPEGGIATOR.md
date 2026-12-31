# Arpeggiator

The Arp, short for arpeggiator, takes a chord that is written as held notes
and plays its notes one after another, over and over, for as long as the
chord lasts. It is how a slow progression of four held chords becomes a
rippling sixteenth-note line, and because the notes come from the chords, the
line changes harmony exactly when the chords do.

![The window Arp of a track](../screenshots/arp.png)

## Using the Arp

Open Arp on a clip or on its track
([Generators](../GENERATORS.md#using-a-generator)) and turn it on. Drum kit
tracks and their clips have no Arp.

The settings choose how fast the notes go, in what order, and over how many
octaves. To hear what each one does to a single chord, open
`examples/learning/11_sailor_arpeggiator.yml`.

| Setting | What it does |
| --- | --- |
| Step | How long each note is. By default it is the pattern's step size. |
| Order | `up`, `down`, `up_down`, `down_up` or `random` |
| Octave range | Repeats the chord over 1 to 4 octaves |
| Octave jump | With `after chord`, C E G becomes C E G C E G. With `after each note`, it becomes C C E E G G. |
| Offsets | Moves notes along the scale in a rhythm of its own. See [Offsets](#offsets). |

The Arp only fills the time that a chord lasts, so rests stay rests. A single
note is left alone unless Offsets is on or Octave range is above 1.

## Offsets

A plain arpeggio only ever plays the notes of the chord. Offsets lets it play
a tune instead. It is a row of up to 16 steps, each with a number, and each
note of the arpeggio is moved up or down the scale by the number of its step.
With a row of 0, 0, 2, 0, 1, the third note of every five is played two notes
higher in the scale and the fifth one note higher, and the result is a small melody that stays in key
and repeats against the chords in a rhythm of its own.

A blank step is silent, so the row can also put rests into the arpeggio. The
row starts again with each chord. In a clip with no scale, the numbers count
semitones.

## With Other Generators

The Arp runs after [Chords](CHORDS.md) and [Style](STYLE.md), so it plays the
chords as they made them. An arpeggio over chords that Style has put in voice
leading, for example, glides from one chord to the next without a leap.
