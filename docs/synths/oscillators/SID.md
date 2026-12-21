# SID

SID is one voice of an 8-bit sound chip, for fast arpeggiated chords, buzzy
leads and swept pulse basses.

SID's suggested range, the notes it is made for, is C-1 to C9. Notes outside
it also play.

![SID on the Oscillators tab, with its wave, Ring, Sync and Arpeggio](../../screenshots/osc_sid.png)

| Setting | What it does |
| --- | --- |
| Wave | Triangle, Saw, Pulse or Noise. Noise follows the note. |
| Pulse width | The Pulse's width. Move `Osc / Pulse Width` in the [Mod Matrix](../MOD_MATRIX.md) to sweep it. |
| Ring | Adds a bell-like clang from a second oscillator. It is off by default. |
| Sync | Makes a tearing lead. The note keeps its pitch, and Interval moves the bright peak. It is off by default. |
| Interval | How far the second oscillator is from the note. Move `Osc / Interval` in the Mod Matrix to sweep it. |
| Arpeggio | Semitone offsets played very fast, for chords on one voice. See [Arpeggio](#arpeggio). |
| Detune | Tunes it in cents |
| Fine | Tunes it in tenths of a cent |

Ring and Sync can be used together.

SID is designed to use the envelope [SID ADSR](../envelopes/SID_ADSR.md).

## Arpeggio

The arpeggio is up to 8 steps, played one after another 50 times a second
for as long as the note sounds. Each step moves the note by its number of
semitones, from -24 to 24. A blank step is silent for its turn.

Arpeggio shows `(none)` until it has steps. Press `ENTER` on Arpeggio, or
double click it, to edit it on a page of its own. The page works as the
arpeggiator's [Offsets](../../generators/ARPEGGIATOR.md#offsets) page does.
