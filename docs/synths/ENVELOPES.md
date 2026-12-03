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

Choosing the [low-pass gate](FILTERS.md#low-pass-gate) turns some of these
off. They can be turned on again.

Choose a kind of envelope with Type. Any synth can use any of them.

## ADSR

![An ADSR on Env 1](../screenshots/envelope_adsr.svg)

| Setting | What it does |
| --- | --- |
| Attack | How long it takes to rise |
| Hold | How long it stays at the top |
| Decay | How long it takes to fall to the sustain |
| Sustain | The level while the note is held |
| Release | How long it takes to fall after the note ends |
| Curve | The shape of the attack. Above 0 is quick then slow, 0 is straight, and below 0 is slow then quick. |
| Snap | Adds a click to the start of the decay |

## AR

![An AR on Env 1](../screenshots/envelope_ar.svg)

Rises over Attack and falls over Release, however long the note is held. Use
it for struck sounds.

## ASR

![An ASR on Env 1](../screenshots/envelope_asr.svg)

Rises over Attack, stays up while the note is held, and falls over Release. Use
it for organs.

## SID ADSR

![A SID ADSR on Env 1](../screenshots/envelope_sid_adsr.svg)

The ADSR of an 8-bit sound chip. Its settings are the chip's own steps, shown
with their times. Slow fades have a faint staircase.

## Vactrol

![A vactrol on Env 1](../screenshots/envelope_vactrol.svg)

A vactrol is a light and a light sensor, used in low-pass gates. Hard hits are
quick and soft ones linger, so repeated notes sound alive.

| Setting | What it does |
| --- | --- |
| Response | How fast it is, from fast at 0% to lazy at 100% |
| Trigger | "Trigger" is a short flash at each note. "Gate" is lit while the note is held. |
| Trigger time | How long the flash is |
| Memory | How much of one hit carries into the next |
| Age | Makes it dimmer and slower |
| Stability | How similar each hit is |

It also gets slower as it is played hard, and recovers after a rest.

## Acid Gate

![An acid gate on Env 1](../screenshots/envelope_acid_gate.svg)

The envelope of an acid bass. Notes with velocity at or above Accent at are
accented. An accent is louder and opens the filter further, and several in a
row open it more each time.

| Setting | What it does |
| --- | --- |
| Circuit | "Stock" uses the original's times. "Modded" shows more settings. |
| Accent at | The velocity that makes an accent |
| Accent level | How much louder an accent is |
| Accent decay, Accent sweep | How an accent moves the filter, with Modded |
| Amp decay, Soft attack | How a note falls and starts, with Modded |

## Chip Steps

![Chip steps on Env 1](../screenshots/envelope_chip_steps.svg)

The volume envelope of a 4-bit chip.

| Setting | What it does |
| --- | --- |
| Start level | The level a note starts at, one of sixteen |
| Level pace | How often the level steps. It can also be held. |
| Level goes | Up or down |

## Chip Fall

The volume envelope of an early home console. The level falls in sixteen
steps.

| Setting | What it does |
| --- | --- |
| Pace | How fast it falls, from quick at 0 to over a second at 15 |
| Loop | Starts again when it reaches nothing |

## Off

Env 2 and Env 3 can be Off. With Env 2 off and the filter set to (none), the
oscillator is heard as it is.
