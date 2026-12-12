# Envelopes

An envelope shapes how a note rises and falls, such as a quick pluck or a slow
swell.

![The Envelopes tab](../screenshots/synth_envelopes.svg)

| Envelope | What it controls by default |
| --- | --- |
| Env 1 | Loudness |
| Env 2 | The filter, by its Env amount |
| Env 3 | Nothing. Route it in the [Mod Matrix](MOD_MATRIX.md). |

Any of them can also be routed in the Mod Matrix. Env 3 routed to pitch makes
a falling tom or a laser.

| Setting | What it does |
| --- | --- |
| To Amp, under Env 1 | Connects Env 1 to the amp. It is on by default. When it is off, notes are fully loud while they are held. |
| To Filter, under Env 2 | Connects Env 2 to the filter. It is on by default. |

Choosing the [low-pass gate](filters/LOW_PASS_GATE.md) turns some of these
off. They can be turned on again.

Choose a kind of envelope with Type. Any synth can use any of them.

## ADSR

![ADSR](../screenshots/envelope_adsr.svg)

See [ADSR](envelopes/ADSR.md).

## AR

![AR](../screenshots/envelope_ar.svg)

Rises over Attack and falls over Release, however long the note is held. Use
it for struck sounds.

See [AR](envelopes/AR.md).

## ASR

![ASR](../screenshots/envelope_asr.svg)

Rises over Attack, stays up while the note is held, and falls over Release. Use
it for organs.

See [ASR](envelopes/ASR.md).

## SID ADSR

![SID ADSR](../screenshots/envelope_sid_adsr.svg)

The ADSR of an 8-bit sound chip. Its settings are the chip's own steps, shown
with their times. Slow fades have a faint staircase.

See [SID ADSR](envelopes/SID_ADSR.md).

## Vactrol

![Vactrol](../screenshots/envelope_vactrol.svg)

A vactrol is a light and a light sensor, used in low-pass gates. Hard hits are
quick and soft ones linger, so repeated notes sound alive.

See [Vactrol](envelopes/VACTROL.md).

## Acid Gate

![Acid Gate](../screenshots/envelope_acid_gate.svg)

The envelope of an acid bass. Notes with velocity at or above Accent at are
accented. An accent is louder and opens the filter further, and several in a
row open it more each time.

See [Acid Gate](envelopes/ACID_GATE.md).

## Chip Steps

![Chip Steps](../screenshots/envelope_chip_steps.svg)

The volume envelope of a 4-bit chip.

See [Chip Steps](envelopes/CHIP_STEPS.md).

## Chip Fall

![Chip Fall](../screenshots/envelope_chip_fall.svg)

The volume envelope of an early home console. The level falls in sixteen
steps.

See [Chip Fall](envelopes/CHIP_FALL.md).

## Off

Env 2 and Env 3 can be Off. With Env 2 off and the filter set to (none), the
oscillator is heard as it is.

Env 1 can be Off only on a drum, which shapes each hit with its own envelope.
A drum's Env 1 is Off by default. On any other synth Env 1 ends each note, so
it always has a type.
