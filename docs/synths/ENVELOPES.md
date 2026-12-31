# Envelopes

An envelope gives a note its shape in time. The same oscillators and filter
can be a short pluck, a pad that swells in slowly, or an organ tone that is
simply on and then off, and the difference lies almost entirely in how the
loudness and the brightness rise when the note starts and fall away when it
ends. That rise and fall is what an envelope draws. Each built-in instrument
has three of them, and each has work to do from the start:

![Env 1 of an instrument](../screenshots/instrument_envelopes.png)

| Envelope | What it controls by default |
| --- | --- |
| Env 1 | Loudness. Turn this off with To Amp, and each note then plays at full level for as long as its key is held. |
| Env 2 | The filter, by its Env amount. Turn this off with To Filter. |
| Env 3 | Nothing, until it is routed in the [Mod Matrix](MOD_MATRIX.md). Routed to pitch, it makes a falling tom or a laser. |

Any of the three can be given more to do in the Mod Matrix, so Env 2 can move
the filter and the pitch at once.

## Types

Envelopes come in several types, which differ in the shapes they can draw and
in how they respond to the way a note is played. The type is chosen on the
envelope's tile, and any synth can use any of them, so the snappy envelope of
an acid bass is available to a string sound too.

| Type | What it is |
| --- | --- |
| [Acid Gate](envelopes/ACID_GATE.md) | The envelope of an acid bass. It makes accented notes louder. |
| [AD](envelopes/AD.md) | Rises over Attack and falls over Decay, however long the note is held. For struck sounds. |
| [ADSR](envelopes/ADSR.md) | Attack, decay, sustain and release |
| [AR](envelopes/AR.md) | Rises over Attack, stays up while the note is held, and falls over Release. For organs. |
| [Chip Steps](envelopes/CHIP_STEPS.md) | The volume envelope of the old sound chips, which falls or rises in sixteen steps |
| [SID ADSR](envelopes/SID_ADSR.md) | The ADSR of an 8-bit sound chip, whose slow fades have a faint staircase |
| [Vactrol](envelopes/VACTROL.md) | The light and sensor of a modular synth's low-pass gate. Hard hits are quick and soft ones linger. |
| (none) | An envelope that nothing uses. It becomes an ADSR when something uses it. A drum's envelopes are (none), since a drum shapes each hit itself. |
