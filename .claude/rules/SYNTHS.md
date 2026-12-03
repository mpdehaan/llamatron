---
paths:
  - "src/backend/**"
  - ".claude/notes/synthesis/**"
---

# How the Built-In Synths Sound

How the sound of every built-in engine, effect, filter and modulator is made. The rules for their code are in
`.claude/rules/RUST.md`.

| Id | Rule | |
| --- | --- | --- |
| SY1 | Notes first | Before building or changing an engine, effect, filter or modulator, Claude MUST read its chapter in `.claude/notes/synthesis/`. Claude MUST add what the work teaches to that chapter, written as a textbook. Each kind of device (each filter, each drum, each effect) MUST have a chapter with its full mathematics and coefficients. |
| SY2 | No accidental aliasing | Every wave with a jump MUST be band-limited, and every bright corner MUST be corrected. Every curve that shapes the sound MUST be anti-aliased by antiderivatives, oversampling or both. Aliasing MAY stay only where it is the instrument's own sound (a sample-rate reducer, a chip's converter), and the code MUST say so. |
| SY3 | Analog character | Analog character MUST come from modeling its causes: drift, free-running phase, saturation where the circuit saturates, spread between parts. Every random source MUST be seeded from the instrument and the note, so that every render is the same. |
| SY4 | No clicks or zips | A setting that moves while a note sounds MUST be smoothed. A delay's read head MUST NOT jump. An envelope MUST restart from where it is. |
| SY5 | Numerical hygiene | Every loop that saturates MUST be guarded against blowing up, and MUST reset itself if it does. Denormals MUST be flushed. Coefficients SHOULD be worked out at a control rate wherever every sample's is not needed. |
| SY6 | Measured | A change to how something sounds MUST come with a test that measures it (the stray tones in a high note's spectrum), beside the test that hears it through the tracker (`T14`). Claude MUST time its cost per sample per voice before and after, and MUST give the timings in the recap. |
| SY7 | Sound first | Where a costlier algorithm sounds better, Claude SHOULD choose it over a cheap one, and MUST measure and report its cost. No two engines, filters or effects of a kind MAY sound alike; a test that measures how far apart they are MUST hold this. Claude MAY build an improvement to how a built-in filter sounds without asking, and MUST report it in the recap with what changed and the timing before and after. |
| SY8 | Behavior, not samples | The engine MUST be held to behavior and to the hardware each part stands for, and MUST NOT be held to the retired program's samples. Better synthesis MAY be built wherever it suits the instrument, and MUST be chosen and tested on purpose. |
| SY9 | Filters never run away | A filter MUST NOT self-oscillate or run into feedback at any setting. Full Resonance and full Drive MUST give a peak that rings when excited and always dies away, and MUST NOT give a tone of its own. A test MUST hold every filter: its ringing from an impulse decays within a set time, and silence stays silent. |
| SY10 | Oscillators run free | Each oscillator MUST start a note at a phase drawn on its own, seeded by the note. Oscillators MUST NOT all start at one phase, because oscillators that start together lock. A sub-oscillator MUST be its oscillator divided down, locked to it, switching only where its oscillator's cycle begins. A test of every engine with several oscillators MUST hold both, hearing two in tune mix. An oscillator type is held to this rule unless the user explicitly exempts that type. |
| SY11 | Nothing hidden | One part of a voice MUST move another only through a setting shown on its page or a Mod Matrix route. Each fixed connection MUST be shown on screen with its way out. A new fixed connection MUST have the user's yes. |
| SY12 | Its own settings | Every engine and drum MUST have its own settings. An engine MUST NOT share another's settings, and MUST NOT hide a different sound behind generic knobs. A variant of another engine's sound MUST be a preset of that engine. Claude MUST discuss an engine's settings with the user before building them, each with a mockup of its Synth tab. |
| SY14 | Protections whatever the patch | No setting MAY turn the protections off. The engine MUST silence an instrument whose chunk holds a number that is not finite, or that is far louder than any patch makes, and MUST start its filters again from rest. The output MUST take out DC, subsonic movement and ultrasonic hash. A limiter MUST hold peaks under a ceiling, and the soft knee after it MUST be the last guard (`src/backend/src/engine/safety.rs`). Every oscillator, and every modulator at audio rate, MUST be held between about 8 Hz and 20 kHz (pitch 0 to 135) and under half the sample rate, whatever any modulation asks (`frequency_of` in `src/backend/src/parts/synth/oscillators/mod.rs`). A new engine or modulator MUST keep both. |
| SY15 | Sound, never the notes | An instrument MUST shape the sound of the notes it is sent, and MUST NOT change the notes. A modulator or a Mod Matrix route MUST NOT move a note, its octave, its velocity, its glide or a CC sent out. Patterns, generators and Draws decide what notes play, before the sound. |
