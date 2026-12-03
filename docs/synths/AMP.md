# Amp

The amp controls how loud each note is. By default Env 1 opens and closes it.
Each type adds a different character to loud notes.

| Setting | What it does |
| --- | --- |
| Type | Clean, Transistor, OTA or the low-pass gate. Asheville uses Transistor by default, and the others use Clean. |
| Volume | How loud the whole instrument is, after its effects, from 0% to 150%. The default is 90%. |
| Response | How Env 1 opens the amp. At 0% loudness follows it directly. Toward 100%, notes open later and fall away faster. |

## Clean

Adds no color by default.

| Setting | Range | What it does |
| --- | --- | --- |
| Response | 0 to 100% | Described above |
| Character | 0 to 100% | Warms the loudest moments |

## Transistor

The amp of classic monosynths. Warms and squashes loud notes.

| Setting | Range | What it does |
| --- | --- | --- |
| Response | 0 to 100% | Described above |
| Drive | 0 to 100% | How hard loud notes are pushed |
| Bleed | 0 to 100% | How much sound leaks through when it is closed |

## OTA

The amp of polysynths and modular synths. Softer than Transistor.

| Setting | Range | What it does |
| --- | --- | --- |
| Response | 0 to 100% | Described above |
| Drive | 0 to 100% | How hard loud notes are pushed |

## Low-pass Gate

Closes and darkens the sound together, like something struck or plucked. It
turns off To Amp and To Filter on the [Envelopes](ENVELOPES.md) tab, because
it replaces both. Turn either on again to use Env 1 or Env 2 as well.

| Setting | Range | What it does |
| --- | --- | --- |
| Trigger | Trigger, Gate, Env 1 | What opens it. A short flash, the held note, or Env 1. |
| Trigger time | 0.5 to 50 ms | How long the flash is |
| Mode | VCA, Lowpass, Both | Loudness, tone, or both |
| Signal | Oscillator, Ping, Both | The sound coming in. Ping is a short pulse at each note. |
| Ping time | 0.5 to 20 ms | How long the ping is |
| Resonance | 0 to 100% | How much Lowpass rings |
| Open | 100 Hz to 16 kHz | The cutoff when fully open |
| Key track | 0 to 100% | How much the cutoff follows the note |
| Response | 0 to 100% | How fast it is, from fast to lazy |
| Memory | 0 to 100% | How much of one note carries into the next |
| Age | 0 to 100% | Makes it dimmer and slower |
| Stability | 0 to 100% | How similar each note is |
