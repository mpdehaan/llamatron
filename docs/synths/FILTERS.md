# Filters

A filter makes a sound darker or brighter by removing part of it. The Filter
tab has one filter, the low-pass gate, or none.

![The Filter tab](../screenshots/synth_filter.svg)

| Setting | What it does |
| --- | --- |
| Cutoff | Where the filter starts removing sound |
| Resonance | Emphasizes the sound at the cutoff |
| Env amount | How much Env 2 opens the filter. Below zero, Env 2 closes it. |
| Key track | How much the cutoff follows the note, so that high notes are as bright as low ones |
| Drive | Pushes the sound into the filter for grit |

Full Resonance rings strongly and dies away. Filters do not make a sound on
their own.

## Ladder

![The Ladder filter](../screenshots/filter_ladder.svg)

The warm filter of classic monosynths. Loud notes darken and thicken, and
Drive makes it growl. Each instrument's Ladder sounds slightly different, and
always the same from one play to the next.

| Setting | What it does |
| --- | --- |
| Bass comp | Returns the bass that resonance takes away. The default is 80%. At 0% the sound is thinner, as on the original circuit. |
| Slope | How steep the filter is. Lower slopes are gentler. |

## Multimode

![The Multimode filter](../screenshots/filter_multimode.svg)

Removes high sounds, low sounds, both, or a narrow band, chosen with Mode: a
low-pass, high-pass, band-pass or notch. Its resonance stays round and in
tune.

## Sallen-Key

![The Sallen-Key filter](../screenshots/filter_sallen_key.svg)

The aggressive filter of early semi-modular synths, as a low-pass or a
high-pass. Its resonance is hard and thin, and becomes a snarl near the top.

## Diode

![The Diode filter](../screenshots/filter_diode.svg)

The squelchy filter of acid bass lines. Raising the resonance thins the bass
and makes the peak sing. A higher Env amount sweeps further and starts lower.

| Setting | What it does |
| --- | --- |
| Circuit | "Stock" is the original. "Modded" adds Filter FM. |
| Filter FM | Moves the cutoff with the oscillator, for growl |

## OTA

![The OTA filter](../screenshots/filter_ota.svg)

A smooth, round filter. Loud, quick sounds are softened, and loud bass stays
clean. Drive adds grit. Each instrument's OTA sounds slightly different.

## Low-pass Gate

![The low-pass gate](../screenshots/filter_low_pass_gate.svg)

A filter and an amp in one, from modular synths. Notes get darker as they get
quieter, like a struck object. Use it here to shape tone while Env 1 shapes
loudness, or on the [Amp tab](AMP.md#low-pass-gate) to shape both.

| Setting | What it does |
| --- | --- |
| Trigger | What opens it. "Trigger" is a short flash, "Gate" is open while the note is held, and Env 1, Env 2 and Env 3 follow that envelope. |
| Trigger time | How long the flash is |
| Mode | "Lowpass" changes only the tone, and "Both" changes tone and loudness |
| Signal | "Oscillator", "Ping", a short pulse that makes bongos and log drums with resonance, or "Both" |
| Ping time | How long the ping is |
| Open | The cutoff when fully open |
| Key track | How much the cutoff follows the note |
| Response, Memory, Age, Stability | The same as for the [vactrol](ENVELOPES.md#vactrol) |

Choosing it turns off To Filter on the Envelopes tab, so Env 2 no longer moves
it.
