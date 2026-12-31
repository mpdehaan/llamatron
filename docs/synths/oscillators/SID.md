# SID

SID is one voice of an 8-bit sound chip, for fast arpeggiated chords, buzzy
leads and swept pulse basses.

SID's suggested range, the notes it is made for, is C-2 to C8. Notes outside
it also play.

![SID on the Oscillators tile, with its wave, Ring, Sync and Arpeggio](../../screenshots/osc_sid.png)

| Setting | What it does |
| --- | --- |
| Wave | Triangle, Saw, Pulse or Noise. Noise follows the note. |
| Pulse width | The Pulse's width. Move `Osc (All) / Pulse Width` in the [Mod Matrix](../MOD_MATRIX.md) to sweep it. |
| Ring | Adds a bell-like clang from a second oscillator. It is off by default. The chip rings the Triangle alone, and SID rings every wave. |
| Sync | Makes a tearing lead. The note keeps its pitch, and Interval moves the bright peak. It is off by default. |
| Interval | How far the second oscillator is from the note. Move `Osc / Interval` in the Mod Matrix to sweep it. |
| Arpeggio | Semitone offsets played very fast, for chords on one voice. See [Arpeggio](#arpeggio). |
| Speed | How many frames each step of the Arpeggio lasts, from 1 to 4. The default is 1. |
| Frame rate | How many frames there are in a second: 50, 60, 100 or 200 Hz. The default is 50 Hz. |
| Tune | Tunes it in cents, from -2400 to +2400 |
| Fine | Tunes it in tenths of a cent |

Ring and Sync can be used together.

SID is designed to use the envelope [SID ADSR](../envelopes/SID_ADSR.md).

## Arpeggio

The arpeggio is up to 8 steps, played one after another for as long as the
note sounds. Each step moves the note by its number of semitones, from -24 to
24. A blank step is silent for its turn.

Speed and Frame rate set how fast it goes. At the defaults it plays 50 steps a
second, fast enough to blur into a chord. At a Speed of 4 it plays 12 or 13
steps a second, slow enough to hear each note.

Arpeggio shows `set` where it has steps, and `(none)` where it has none.
Press `ENTER` on Arpeggio, or double click it, to edit it on a page of its
own, and `ESC` to go back. The keys and the mouse work as they do on the
arpeggiator's [Offsets](../../generators/ARPEGGIATOR.md#offsets). `I` adds the
first step, and `D` on the only step removes the arpeggio.

## Presets

[Preset](../../INSTRUMENTS.md#presets) offers Pulse, Saw, Triangle,
Noise and Pulse arpeggio.
