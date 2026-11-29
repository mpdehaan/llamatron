# Amp

The Amp, or VCA, is the last part of every note before the instrument's
effects: it sets how loud the note sounds, opened by Env 1 as a key is played
and closed as Env 1 falls, or by the note's gate where To Amp is switched off
on the [Envelopes](ENVELOPES.md) tab. Every voice has its own, and it always
closes when its note ends, so no sound is left droning. It sits on the Amp tab, between
the Filter and FX tabs, in the order the sound flows: Oscillators, Filter,
Amp, FX.

## Volume

The Amp tab's Volume, under its Type, is the whole instrument's level, from 0%
to 150%, 90% unless set. It dims or lifts everything the instrument plays,
after its effects, without changing how hard its notes drive the Amp or the
effects.

## Swappable Amps

An amp is a circuit with a character of its own. The discrete transistor amps
of the classic monosynths round off loud notes and leak a little of the sound
when shut; the chip amps of later polysynths and modular synthesizers open
along a steeper curve and saturate more softly. The Amp's Type chooses the
circuit, so an engine's oscillator and filter can be heard through another
engine's amp.

Each type saturates the signal itself, so a loud note, a hot signal from the
filter and a high setting all push it alike. A quiet note passes through
almost untouched.

Every type has a Response, how Env 1 opens it. At 0% the loudness follows the
envelope straight. Toward 100% it follows an exponential curve, so a note
opens later and falls away faster.

Each engine's preset chooses its Amp: Asheville starts on Transistor, the
others on Clean.

## Clean

A perfect amp: at its defaults the note comes out exactly as Env 1 shapes it.
Character, turned up, rounds off and gently saturates the loudest moments,
leaving the quiet ones alone.

| Setting | Range | What it does |
| --- | --- | --- |
| Response | 0 to 100% | How Env 1 opens it, from linear to exponential. |
| Character | 0 to 100% | How warmly the loudest moments are rounded off; 0% is perfectly clean. |

## Transistor

The discrete amp of the classic monosynths. It warms and squashes the
loudest notes, its Drive pushing it harder, and its Bleed lets a little of the
sound through when it is shut.

| Setting | Range | What it does |
| --- | --- | --- |
| Response | 0 to 100% | How Env 1 opens it, from linear to exponential. |
| Drive | 0 to 100% | How hard the loudest notes are pushed into saturation. |
| Bleed | 0 to 100% | How much leaks through when it is shut, at most 40 dB down. |

## OTA

The chip amp of the polysynths and modular synthesizers. It opens along a
steeper curve by default and saturates rounder than the Transistor, its Drive
pushing it harder.

| Setting | Range | What it does |
| --- | --- | --- |
| Response | 0 to 100% | How Env 1 opens it, from linear to exponential. |
| Drive | 0 to 100% | How hard the loudest notes are pushed into saturation. |

## Low-pass Gate

A vactrol in the amp's place, the note's last stage: one light-sensitive cell
that closes the sound and darkens it at once, as a struck or plucked thing
fades. It is the same
low-pass gate as the Filter tab's ([Filters](FILTERS.md#low-pass-gate)), with
the same settings, but here it always closes when its note ends: its Trigger
is Trigger, a short flash at each note; Gate, lit while the note is held; or
Env 1, whose level it follows through its cell. Its Mode adds VCA, the
loudness alone.

Standing here, the low-pass gate is the note's envelope, so it switches To Amp
and To Filter off on the [Envelopes](ENVELOPES.md) tab: Env 1 opens no Amp
after it, and Env 2 sweeps no filter before it. Switched back on, To Amp lets
a shorter envelope ride the Amp after the low-pass gate, and To Filter lets
Env 2 sweep a filter on the Filter tab again.

| Setting | Range | What it does |
| --- | --- | --- |
| Trigger | Trigger, Gate, Env 1 | What lights the cell. |
| Trigger time | 0.5 to 50 ms | How long the flash lasts, with Trigger. |
| Mode | VCA, Lowpass, Both | Loudness alone, the cutoff alone, or both together. |
| Signal | Oscillator, Ping, Both | The sound coming in, a short pulse each note, or both. |
| Ping time | 0.5 to 20 ms | How long the ping lasts, with a Ping. |
| Resonance | 0 to 100% | How much the Lowpass mode rings. |
| Open | 100 Hz to 16 kHz | The cutoff fully lit. |
| Key track | 0 to 100% | How far the cutoff follows the note. |
| Response | 0 to 100% | How fast the cell is, from fast to lazy. |
| Memory | 0 to 100% | How much of the last glow carries into the next note. |
| Age | 0 to 100% | An old cell: dimmer and slower. |
| Stability | 0 to 100% | How alike each note is. |

[Synths](../SYNTHS.md) lists every part of the built-in instruments.
