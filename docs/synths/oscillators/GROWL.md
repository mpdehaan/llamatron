# Growl

Growl is two analog oscillators after a duophonic synthesizer's, for raw
basses and leads that bite. Two saws beat slowly against each other by
default, and turning the levels up drives the filter harder. The oscillators
are never quite clean. The bottom of the range plays sharp, the top plays
flat, and each oscillator wanders a little on its own. Growl plays one note
at a time, or two with Duo. It is designed to use the filter
[Growl](../filters/GROWL.md).

Growl's suggested range, the notes it is made for, is C-1 to B8. Notes
outside it also play.

![Growl on the Oscillators tab](../../screenshots/osc_growl.png)

## Oscillators

| Setting | Choices | What it does |
| --- | --- | --- |
| Wave 1, Wave 2 | Triangle, Saw, Square, Pulse, Narrow | Each oscillator's wave. Saw is the default for both. Square is 42.5% to 49.5% wide, so it is not a true square. Pulse is 19% to 21% wide and Narrow 8% to 9%. Each oscillator has its own width within these, which no setting changes. |
| Octave 1, Octave 2 | 32', 16', 8', 4', 2' | Each oscillator's octave. 8' plays the note as written and is the default. |
| Detune | −4.00 to +4.00 st | Tunes Osc 2 against Osc 1, which stays on the note. The default of +0.10 st beats slowly. |
| FM | 0% to 100% | Osc 2 bends the pitch of Osc 1, for clangorous tones like a ring modulator's. At 100% it bends Osc 1 about 0.8 octave either way. It works whatever Level 2 is. Turning it up also raises the pitch heard, about 2.4 semitones at 100% with Osc 2 a Square. |
| Duo | on or off | Off by default, one note sounds at a time. On, with two keys held, Osc 1 plays the higher and Osc 2 the lower. With one key held both play it. Letting either of two keys go moves both to the key still held. The note goes on until the last key is let go. |

## Mixer

| Setting | Choices | What it does |
| --- | --- | --- |
| Level 1, Level 2 | 0% to 100% | Each oscillator's level, 70% by default. Turning both up drives the filter harder. Near full, the mixer itself starts to distort, more on one side than the other, which adds grit before the filter. |
| Noise | 0% to 100% | Adds white noise. It is 0% by default. |

## Character

| Setting | Choices | What it does |
| --- | --- | --- |
| Uneven | 0% to 100% | How uneven the triangle is, 30% by default. Uneven acts on the triangle alone and changes nothing on the Saw, Square, Pulse or Narrow. At 0% the triangle is nearly clean. Turning Uneven up flattens and rounds its lower corner, moves that corner off the middle and makes its two halves unequal. |
| Drift | 0% to 100% | How far each oscillator wanders from its tuning, each on its own. At 15%, the default, each wanders about a cent, like a warmed-up, freshly tuned unit. At 100% each wanders 10 to 15 cents, like an old unit out of tune. Drift also makes each cycle's pitch differ a little from the last and adds a faint 100 Hz hum to the pitch. At 0% the pitches hold still. |

The waves change only as fast as the original's slow parts allow. High saws
lose some of their top and lean. The triangle buzzes on low notes and gains a
bright edge on high ones. The pulses have soft edges and widen on high notes.
Above about 1 kHz the Narrow pulse no longer reaches full height and grows
quieter and duller, and the Pulse does the same above about 2.5 kHz. A narrow
pulse into a driven filter clips on one side first. Each note starts cleanly,
with no thump and no dip in pitch. The two oscillators differ a little, as two
circuits do, in their pulses' widths, their triangles and how sharp their
lowest notes play. Each instrument's Growl differs again, and each play draws
its parts afresh. None of these has a setting.

Glide acts on Osc 1 alone. Osc 2 moves to each new note at once. Glide is
described in [Voice Settings](../OSCILLATORS.md#voice-settings).

The [Mod Matrix](../MOD_MATRIX.md) can move the pitch and tuning of both
oscillators together or of either alone, `Osc 1 / Level`, `Osc 2 / Level`,
`Osc / FM`, `Osc / Noise`, `Osc / Uneven` and `Osc / Drift`. `Osc 2 / Detune`
moves the Detune setting.

## Presets

The [Presets tab](../../INSTRUMENTS.md#presets) offers Growl bass, Growl lead,
Band growl and FM growl.
