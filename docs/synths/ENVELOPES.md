# Envelopes

An envelope shapes how a note rises and falls, such as a quick pluck or a slow
swell.

Each envelope has a tile of its own.

![Env 1 of an instrument](../screenshots/instrument_envelopes.png)

| Envelope | What it controls by default |
| --- | --- |
| Env 1 | Loudness |
| Env 2 | The filter, by its Env amount |
| Env 3 | Nothing. Route it in the [Mod Matrix](MOD_MATRIX.md). |

Any of them can also be routed in the Mod Matrix. Env 3 routed to pitch makes
a falling tom or a laser.

| Setting | What it does |
| --- | --- |
| To Amp, under Env 1 | Connects Env 1 to the amp. It is on by default, except on Organ, Stringy and Glitch1 (Voice). When To Amp is off, or Env 1 is (none), each note plays at full level while its key is held and stops when the key is released. A 3 ms fade at the start and the end of each note keeps it from clicking. |
| To Filter, under Env 2 | Connects Env 2 to the filter. It is on by default. |

Click the name at the right of an envelope's tile to choose its kind. Any synth
can use any of them.

## Acid Gate

The envelope of an acid bass. It makes accented notes louder.

See [Acid Gate](envelopes/ACID_GATE.md).

## AD

Rises over Attack and falls over Decay, however long the note is held. Use
it for struck sounds.

See [AD](envelopes/AD.md).

## ADSR

See [ADSR](envelopes/ADSR.md).

## AR

Rises over Attack, stays up while the note is held, and falls over Release. Use
it for organs.

See [AR](envelopes/AR.md).

## Chip Fall

The volume envelope of an early home console. The level falls in sixteen
steps.

See [Chip Fall](envelopes/CHIP_FALL.md).

## Chip Steps

The volume envelope of a 4-bit chip.

See [Chip Steps](envelopes/CHIP_STEPS.md).

## SID ADSR

The ADSR of an 8-bit sound chip. Its settings are the chip's own steps, shown
with their times. Slow fades have a faint staircase.

See [SID ADSR](envelopes/SID_ADSR.md).

## Vactrol

A vactrol is a light and a light sensor, used in the low-pass gates of modular
synths. Hard hits are quick and soft ones linger, so repeated notes sound
alive.

See [Vactrol](envelopes/VACTROL.md).

## (none)

An envelope that nothing uses is (none): Env 1 on a synth that starts with To
Amp off, Env 2 when there is no filter, and Env 3 until the Mod Matrix uses it.
It becomes an ADSR when something uses it. An envelope stays as it is when you
change its settings, or when you turn off To Amp or To Filter.

Any envelope can also be set to (none). A drum's envelopes are (none) by
default, since it shapes each hit itself.
