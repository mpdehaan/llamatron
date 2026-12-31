# Modulators

A modulator keeps a sound moving by turning a setting by itself, continuously,
while the notes play. Moving the pitch a little, several times a second, is
vibrato. Moving the filter slowly up and down is a sweep, and moving it so
slowly and irregularly that no pattern can be heard is what makes a long pad
sound as if someone were playing it. An instrument has four modulators on its Modulators tile. A
modulator makes only the movement, and what it moves, and by how much, is
chosen in the [Mod Matrix](MOD_MATRIX.md).

![Mod 1 of an instrument](../screenshots/instrument_modulators.png)

There are two types, one for movement that repeats and one for movement that
never does:

| Type | What it is |
| --- | --- |
| [LFO](modulators/LFO.md) | Moves a setting up and down repeatedly |
| [Snail](modulators/SNAIL.md) | Moves a setting slowly and unpredictably, such as a pad's brightness opening and closing over half a minute. It never repeats. |
| (none) | A modulator that nothing uses |

A modulator that is (none) becomes an LFO as soon as a slot of the Mod Matrix
uses it, so the matrix can come first and the movement be set up afterward.
Each modulator has a switch On, which takes its movement away for a
moment to hear the sound without it.
