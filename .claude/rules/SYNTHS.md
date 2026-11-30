---
paths:
  - "src/backend/**"
  - ".claude/notes/synthesis/**"
---

# How the Built-In Synths Sound

How the sound of every built-in engine, effect, filter and modulator is made. Their code: `.claude/rules/RUST.md`.

| Id | Rule | |
| --- | --- | --- |
| SY1 | Notes first | Before an engine, effect, filter or modulator is built or changed, its chapter in `.claude/notes/synthesis/` is read, and what the work teaches is added to it, written as a textbook. Each kind of device (each filter, each drum, each effect) has a chapter with its full mathematics and coefficients. |
| SY2 | No accidental aliasing | Every wave with a jump is band-limited, every bright corner corrected, and every curve that shapes the sound anti-aliased by antiderivatives, oversampling or both. Aliasing stays only where it is the instrument's own sound (a sample-rate reducer, a chip's converter), and the code says so. |
| SY3 | Analog character | Comes from modeling its causes: drift, free-running phase, saturation where the circuit saturates, spread between parts. Every random source is seeded from the instrument and the note, so that every render is the same. |
| SY4 | No clicks or zips | A setting that moves while a note sounds is smoothed, a delay's read head never jumps, and an envelope restarts from where it is. |
| SY5 | Numerical hygiene | Every loop that saturates is guarded against blowing up and resets itself if it does; denormals are flushed; coefficients are worked out at a control rate wherever every sample's is not needed. |
| SY6 | Measured | A change to how something sounds comes with a test that measures it (the stray tones in a high note's spectrum), beside the test that hears it through the tracker (`T14`). Its cost per sample per voice is timed before and after and given in the recap. |
| SY7 | Sound first | Where a costlier algorithm sounds better, it is chosen over a cheap one, its cost measured and reported. No two engines, filters or effects of a kind may sound alike, held by a test that measures how far apart they are. An improvement to how a built-in filter sounds MAY be built without asking, reported in the recap with what changed and the timing before and after. |
| SY8 | Behavior, not samples | The engine is held to behavior and to the hardware each part stands for, never to the retired program's samples; better synthesis is welcome wherever it suits the instrument, chosen and tested on purpose. |
| SY9 | Filters never run away | No filter self-oscillates or runs into feedback at any setting: full Resonance and full Drive give a peak that rings when excited and always dies away, never a tone of its own. A test holds every filter: its ringing from an impulse decays within a set time, and silence stays silent. |
| SY10 | Oscillators run free | Each starts a note at a phase drawn on its own, seeded by the note, never all at one phase, since oscillators that start together lock. A sub-oscillator is its oscillator divided down, locked to it, switching only where its oscillator's cycle begins. A test of every engine with several oscillators holds both, hearing two in tune mix. |
| SY11 | Nothing hidden | (`U1`) One part of a voice moves another only through a setting shown on its page or a Mod Matrix route; each fixed connection is shown on screen with its way out, and a new one needs the user's yes. |
| SY12 | Its own settings | Every engine and drum has its own settings: none shares another's or hides a different sound behind generic knobs; a variant of another engine's sound is a preset of that engine. An engine's settings are discussed with the user before they are built, each with a mockup of its Synth tab. |
| SY13 | Few controls | A module shows the few controls that make its sound, never forty sliders, so that a player finds what each can do. An "all sweet spot" instrument is welcome; one piece of code MAY be offered as several oscillator types, each with its own small set of controls. |
| SY14 | Protections whatever the patch | No setting turns them off. An instrument whose chunk holds a number that is not finite, or is far louder than any patch makes, is silenced and its filters start again from rest. The output takes out DC, subsonic movement and ultrasonic hash; a limiter holds peaks under a ceiling, the soft knee after it the last guard (`src/backend/src/engine/safety.rs`). Every oscillator, and every modulator at audio rate, is held between about 8 Hz and 20 kHz (pitch 0 to 135) and under half the sample rate, whatever any modulation asks (`frequency_of` in `src/backend/src/parts/synth/oscillators/mod.rs`). A new engine or modulator MUST keep both. |
| SY15 | Sound, never the notes | An instrument shapes the sound of the notes it is sent and never changes the notes: no modulator or Mod Matrix route moves a note, its octave, its velocity, its glide or a CC sent out. What notes play is decided before the sound, by patterns, generators and Draws. |
| SY16 | Presets | Every block type, effect and engine has at most 8 factory presets, each different and representative, the most useful first, few exotic. An engine preset loads the topology alone (the type of each block), each block then taking its type's first preset. Every list of presets is a draft until the user has discussed it, and the user may rename or delete them. |
| SY17 | Random only by a modulator | Nothing in a built-in sound is random unless a modulator is attached: a drum hit sounds the same each time it is played, and a shape that moves within a hit offers set motions, never random steps. |
