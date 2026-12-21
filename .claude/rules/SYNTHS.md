---
paths:
  - "src/backend/**"
  - "src/synthesis/**"
---

# How the Built-In Synths Sound

How the sound of every built-in engine, effect, filter and modulator is made. The rules for their code are in `CLAUDE.md`.

## Notes first

Before building or changing an engine, effect, filter or modulator, read its chapter in `../llamatron_designs/notes/synthesis/` (outside git, 3743 A), and add what the work teaches to that chapter, written as a chapter that teaches it: what the device does, its equations and coefficients, and where each came from. Each kind of device (each filter, each drum, each effect) has a chapter with its full mathematics and coefficients.

## Sound before cost

Where a costlier algorithm measures better (less aliasing, closer to the modeled circuit's response, or a difference the user hears and approves), Claude *should* choose it, and report both measurements. No two engines, filters or effects of a kind sound alike, and a test measuring how far apart they are holds this. The engine is held to behavior and to the hardware each part stands for, never to the retired program's samples; better synthesis *may* be built wherever it suits the instrument, chosen and tested on purpose. Claude *may* improve how a built-in filter sounds without asking, and reports what changed.

## Measured

A change to how something sounds comes with a test that measures it, beside the test that hears it through the tracker (the testing guide). Time its cost per sample per voice before and after, and give both timings in the report.

Every engine at its defaults plays as loud as the General MIDI piano, within about 1 dB by a loudness measure weighted as the ear hears, and every effect at its defaults keeps the level of what comes in, likewise (1495 B); a new or changed engine or effect is matched before it lands, and one test walks every engine and effect over the registry to hold it.

## Clean sound

Every wave with a jump is band-limited and every bright corner corrected; every curve that shapes the sound is anti-aliased by antiderivatives, oversampling or both. Aliasing *may* stay only where it is the instrument's own sound, and the code says so. Analog character comes from modeling its causes: drift, free-running phase, saturation where the circuit saturates, spread between parts. Every random source is seeded from the play's seed, the instrument and the note: each play and each export draws a fresh play seed, so that no two plays sound exactly alike, and the tests and export comparisons give a fixed one, so that they compare byte for byte (3630 A). A setting that moves while a note sounds is smoothed; a delay's read head never jumps; an envelope restarts from where it is. Every loop that saturates is guarded against blowing up and resets itself if it does; denormals are flushed; coefficients *should* be worked out at a control rate wherever every sample's is not needed.

## Oscillators and filters

Each oscillator starts a note at a phase drawn on its own, seeded by the note, never all at one phase, because oscillators that start together lock. A sub-oscillator is its oscillator divided down, locked to it, switching only where its oscillator's cycle begins. A test of every engine with several oscillators holds both, hearing two in tune mix; only the user exempts an oscillator type. Exempt: Stringy and Organ, whose every key sounds from one shared, phase-locked tone source, as their hardware's did (1473 A). A filter never self-oscillates or runs into feedback at any setting: full Resonance and full Drive give a peak that rings when excited and always dies away, never a tone of its own. A test holds every filter: its ringing from an impulse decays within a set time, and silence stays silent.

## Settings a person sees

One part of a voice moves another only through a setting shown on its page or a Mod Matrix route; each fixed connection is shown on screen with its way out, and a new one needs the user's yes. Every engine and drum has its own settings: none shares another's or hides a different sound behind generic knobs, and a variant of another engine's sound is a preset of that engine. Discuss an engine's settings with the user before building them, with a drawing of its Synth tab.

## Protections

No setting turns a protection off, and a new engine or modulator keeps them all. The engine silences an instrument whose chunk holds a number that is not finite or is far louder than any patch makes, and starts its filters again from rest. The output takes out DC, subsonic movement and ultrasonic hash; a limiter holds peaks under a ceiling, and the soft knee after it is the last guard (`src/backend/src/engine/safety.rs`). Every oscillator, and every modulator at audio rate, is held between about 8 Hz and 20 kHz (pitch 0 to 135) and under half the sample rate, whatever any modulation asks (`frequency_of` in `src/synthesis/src/synth/oscillators/mod.rs`).
