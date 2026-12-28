---
paths:
  - "src/backend/**"
  - "src/synthesis/**"
---

# How the built-in synths sound

For every built-in engine, effect, filter and modulator, here called a device. Tests in `src/tests/synths/` and beside the devices measure the level, the difference between devices, the oscillators' phases and the filters' ringing.

## The work

**MUST**
- Claude MUST read a device's chapter in `../llamatron_designs/notes/synthesis/` before building or changing it, and add what the work teaches: what the device does, its equations and coefficients, and where each came from.
- Claude MUST discuss an engine's settings with the user, with a drawing of its Synth tab, before building them.
- A change to how something sounds MUST come with a test that measures it, beside the test that plays it as a person does.
- Claude MUST time a changed device's cost before and after (`llamatron-helper show-headroom`), and report both timings.
- Claude SHOULD choose a costlier algorithm that measures better (less aliasing, closer to the modeled circuit, or a difference the user hears and approves), and report both measurements.

**MUST NOT**
- An engine MUST NOT be judged against the retired program's samples: it answers to behavior and to the hardware each part stands for.

## What a person hears and sees

**MUST**
- Every engine and drum MUST have its own settings; a variant of another engine's sound MUST be a preset of that engine.
- A built-in synth MUST have its presets in one YAML file in its own folder, `presets.yml`, built into the program and written as a set file writes a sound, the first its plain sound, at most eight unless the user sets that aside.
- A preset MUST name every component it uses, and MUST list every setting of each of those components, including a setting at its starting value.
- A preset's name MUST be in that file, in place of a named constant.
- A preset MUST have a plain name that says what it sounds like or is for.
- A design for a new type of oscillators MUST include its presets: Claude MUST show the user their list with a sound file, have the user's yes to each name, and land the presets in the same change as the oscillators, so that a person finds the new sound in the Preset list over the tiles.
- One part of a voice MUST move another only through a setting shown on its page or a Mod Matrix route; a fixed connection MUST have the user's yes and be shown on screen, with its way out.

**MUST NOT**
- A preset MUST NOT have the same Source and Destination in two Mod Matrix routes.
- A preset, a shipped set or the program itself MUST NOT set an instrument's Volume over 100. A sound that needs more is too quiet inside, and its level there MUST be raised instead. Volume over 100 is reserved for a person.

## Clean sound

**MUST**
- Every wave with a jump MUST be band-limited, every bright corner corrected, and every curve that shapes the sound anti-aliased, by antiderivatives, oversampling or both, except where aliasing is the instrument's own sound and the code says so.
- Analog character MUST come from modeling its causes: drift, free-running phase, saturation where the circuit saturates, spread between parts.
- Every random source MUST be seeded from the play's seed, the instrument and the note; each play and export draws a fresh play seed, and tests and export comparisons give a fixed one.
- A sub-oscillator MUST be its oscillator divided down, locked to it, switching only where its oscillator's cycle begins.
- Every loop that saturates MUST be guarded against blowing up, and reset itself if it does.
- Denormals MUST be flushed.

**MUST NOT**
- A delay's read head MUST NOT jump.

## Protections

**MUST**
- A new engine or modulator MUST pass through every protection of `src/backend/src/engine/safety.rs`.
- Every oscillator, and every modulator at audio rate, MUST take its frequency through `frequency_of` (`src/synthesis/src/synth/oscillators/mod.rs`), which limits it to between about 8 Hz and 20 kHz and to under half the sample rate.
