# Amp

The amp controls how loud each note is. By default Env 1 opens and closes it.
Each type adds a different character to loud notes.

![The Amp tab of an instrument](../screenshots/instrument_amp.png)

| Setting | What it does |
| --- | --- |
| Type | Clean, Transistor, OTA or the low-pass gate. Asheville uses Transistor by default, and the others use Clean. |
| Volume | How loud the whole instrument is, after its effects, from 0% to 150%. The default is 90%. |
| Response | How Env 1 opens the amp. At 0% loudness follows it directly. Toward 100%, notes open later and fall away faster. |

## Clean

Adds no color by default.

See [Clean](amp/CLEAN.md).

## Transistor

The amp of classic monosynths. Warms and squashes loud notes.

See [Transistor](amp/TRANSISTOR.md).

## OTA

The amp of polysynths and modular synths. Softer than Transistor.

See [OTA](amp/OTA.md).

## Low-pass Gate

Closes and darkens the sound together, like something struck or plucked. It
turns off To Amp and To Filter on the [Envelopes](ENVELOPES.md) tab, because
it replaces both. Turn either on again to use Env 1 or Env 2 as well.

See [Low-pass Gate](amp/LOW_PASS_GATE.md).
