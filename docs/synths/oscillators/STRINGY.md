# Stringy

Stringy is the divide-down string ensemble of the 1970s, for warm string pads,
sweeping chords and soft brass. Every key plays from one shared set of tones,
so octaves never beat against each other and a chord sounds as one wide,
even wash.

Stringy's suggested range, the notes it is made for, is C-2 to G7. Notes
outside it also play.

![Stringy on the Oscillators tile, with the levels of its sections and its tone](../../screenshots/osc_stringy.png)

| Setting | What it does |
| --- | --- |
| Violin | How loud the violins are, bright at 8' and 4' |
| Viola | How loud the violas are, at 8' with a little 16' |
| Cello | How loud the cellos are, at 16' over 8' |
| Bass | How loud the basses are, dark at 16' |
| Horn | How loud the horns are, hollow at 8' and 4' |
| Trumpet | How loud the trumpets are, bright and brassy at 8' and 4' |
| Crescendo | How long each key takes to swell in |
| Sustain | How long each key takes to fade after it is let go |
| Brightness | How open the strings' and the brass's tone is |
| Tune | How far apart Stringy's two sets of tones are tuned, in cents, from -2400 to +2400. A few more cents swell faster, and every octave up swells twice as fast. |
| Fine | The same in tenths of a cent, from -10.0 to +10.0 |
| Age | How worn the instrument is. Higher drifts slowly in pitch, wavers a little and clicks softly as a key opens. |

Each section is in percent, by default Violin 80%, Viola 60%, Cello 40% and
the rest 0%. The sections share one level, so raising one makes the others a
little quieter.

Each key swells and fades by its own Crescendo and Sustain, in place of the
Amp's envelope, by default. To Amp under Env 1 switches it back on. A new Stringy instrument starts with no filter and the
[Chorus](../effects/CHORUS.md) in Ensemble on its first effect, which
is the string machine's own sound. Turning the Chorus off leaves the plain,
organ-like tone.

Stringy sounds every key held, however many, so it has no Voices setting. A
pitch route in the [Mod Matrix](../MOD_MATRIX.md) bends every key together,
as the instrument's tones all bend at once. The newest key's routes set the
bend.

## Presets

[Preset](../../INSTRUMENTS.md#presets) offers Strings, High strings,
Low strings, Brass, Strings and brass, and Slow strings.
