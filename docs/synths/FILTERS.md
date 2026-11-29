# Filters

A filter takes away part of the sound, making a synth darker or brighter. The
Filter tab holds one filter, or the low-pass gate, or none.

![The Filter tab](../screenshots/synth_filter.svg)

Cutoff is where the filter starts cutting, in hertz. Env 2 opens it on each
note by its Env amount, a share of several octaves; below zero, Env 2 closes
it instead. Key track moves the cutoff with the note, so a high note is as
bright as a low one. Drive pushes the sound into the filter for grit; any
driven filter runs its Drive at twice the sample rate or more, smoothed so a
high note driven hard stays clean. The cutoff is moved in octaves, by all of
these and the [Mod Matrix](MOD_MATRIX.md) together, sample by sample.

## How the Filters Are Built

Every filter is a zero-delay-feedback model, made with the
topology-preserving transform. An analog filter's output feeds back to its
input with no delay; a simple digital filter waits one sample to feed back,
which detunes it and lets it blow up when its cutoff moves fast. Here the loop
is solved exactly each sample, so the filter behaves as its circuit does at
every cutoff, and the cutoff can sweep as fast as an envelope moves it with no
stepping and no blow-up. The coefficients are worked out again every few
samples, too often to hear as steps. Each filter's state is flushed to zero
once its tail falls below hearing, so a long fade never slows into the tiny
numbers a processor is slow with.

## Ladder

![The Ladder filter](../screenshots/filter_ladder.svg)

The warm four-pole filter of the traditional monosynths, modeled on its
circuit: four stages, each a pair of transistors charging a capacitor, the
last stage's voltage fed back to the pair at the input. Each pair bends its
curve as it is pushed, so a loud note darkens and thickens, and a driven
Ladder growls. At full Resonance the loop's gain stops just short of ringing
on its own, so the peak rings strongly when the sound excites it and always
dies away; no filter here holds a tone of its own.

Each instrument's Ladder is a unit of its own: its capacitors are a little off
their values and its transistor pairs a little off balance, which adds the
soft even harmonics a perfectly matched filter lacks. The same instrument
always sounds like the same unit, and two instruments sound like two. The
circuit's warmth also wanders very slowly, as with temperature, so a held note
breathes.

The Ladder runs at four times the sample rate, and at eight once Drive is
turned up, so the harmonics its curves make above hearing are filtered away
rather than folding back down as out-of-tune whistles. As the resonance rises
the bass thins, as the circuit's does; Bass comp, at 80% unless set, gives
most of the bass back, and at 0% leaves the circuit's own thinner sound. Slope
taps an earlier stage for a gentler filter of one, two or three poles, the
feedback still taken from the last.

## Multimode

![The Multimode filter](../screenshots/filter_multimode.svg)

A state-variable filter: two integrators in a loop, which give a low-pass, a
band-pass and a high-pass at once, and a notch from their sum. Mode picks
which is heard, and the resonance sets its Q, how sharply it peaks at the
cutoff. Its band integrator saturates softly, so a loud, resonant peak is held
round rather than ringing out of bounds, while quiet sounds pass as before.

On every filter, a cutoff the Mod Matrix moves at audio rate, by an
oscillator or an LFO at Very High speed, is worked out afresh every sample, so
filter FM is smooth rather than stepped.

## Sallen-Key

![The Sallen-Key filter](../screenshots/filter_sallen_key.svg)

The aggressive two-pole filter of early semi-modular monosynths, low-pass or
high-pass, modeled on its circuit. Two one-pole sections pass the sound, and
a third, a high-pass, sits in the feedback loop, so the resonance peaks hard
and thin. Drive pushes the saturation inside the loop, so a driven, resonant
Sallen-Key growls and screams rather than only getting louder. As the
resonance nears the top the loop saturates harder, turning the peak from a
whistle into a snarl; full resonance rings long after each note but stops
just short of self-oscillating.

## Diode

![The Diode filter](../screenshots/filter_diode.svg)

The squelchy filter of acid bass lines, after Open303's model of the original
circuit: four stages in a ladder with a high-pass inside its feedback loop, so
as the resonance rises the bass thins and the peak sings rather than booms,
stopping short of ringing on its own. It runs at four times the sample rate,
and after it an all-pass, a high-pass and a notch shape the low end as the
circuit's coupling does. Its Env amount follows the circuit's measured
mapping: the higher the amount, the further the envelope sweeps, and the lower
the sweep starts.

Its Circuit is Stock or Modded. Modded shows Filter FM, the oscillator itself
moving the cutoff, which adds growl.

## OTA

![The OTA filter](../screenshots/filter_ota.svg)

A creamier four-pole ladder, with a softer drive before it, as filters built
on transconductance amplifiers sound. Driven, or set past half its Resonance,
it runs at twice the sample rate, so its saturation's harmonics are filtered
away rather than folding back down.

## Low-pass Gate

![The low-pass gate](../screenshots/filter_low_pass_gate.svg)

The filter and the amp of modular synthesizers in one: a single
light-sensitive cell, a vactrol, sets both how loud the note is and how
bright, so the sound darkens as it fades, like a struck object. On the Filter
tab it is each note's own, and it switches To Filter off on the
[Envelopes](ENVELOPES.md) tab, so Env 2 sweeps it no more. The [Amp](AMP.md)
still follows it, opened by Env 1, so the low-pass gate can shape the tone
while Env 1 shapes the loudness, and the note ends once either has closed.
The same low-pass gate can stand in the Amp's place instead
([Amp](AMP.md#low-pass-gate)).

Trigger chooses what lights the cell: Trigger, a short flash at each note
lasting its Trigger time; Gate, lit for as long as the note is held; or the
level of Env 1, Env 2 or Env 3, smoothed by the cell as it follows. Mode is
Lowpass, the cutoff alone, through a resonant two-pole filter, so a falling
cutoff rings a pitch that drops as the gate closes; or Both, loudness and a
one-pole filter's cutoff together. Signal feeds the gate the Oscillator, a
Ping, or both: a ping is a short pulse at each note, lasting its Ping time,
which with some resonance makes a pitched bongo or log drum with no oscillator
at all. Open is the cutoff fully lit, and Key track moves it with the note, so
a pinged gate plays in tune. Response, Memory, Age and Stability are the
cell's own, as in the [vactrol envelope](ENVELOPES.md#vactrol).

## Planned

The agreed filter types, each its own circuit with its original's controls:
Ladder, Diode, OTA, State Variable (its Mode sweeping from low-pass through
notch to high-pass), Scream, Comb, Formant, Resonator and SID. The low-pass
gate becomes an envelope type, so the Filter slot stays free before it.
