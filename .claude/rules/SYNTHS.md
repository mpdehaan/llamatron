# How the built-in synths sound

The rules for the sound of every built-in engine, effect, filter and modulator (the user's). `.claude/rules/RUST.md`
holds how their code is written, and `.claude/notes/synthesis/` the research they draw on.

- Before an engine, effect, filter or modulator is built or changed, its chapter in `.claude/notes/synthesis/` is read,
  and what the work teaches is added to the chapter, written as a textbook.
- Nothing aliases by accident: every wave with a jump is band-limited, every bright corner is corrected, and every
  curve that shapes the sound is anti-aliased by antiderivatives, oversampling or both. Aliasing stays only where it
  is the instrument's own sound, such as Bitcrush's rate or a chip's converter, and the code says so.
- Analog character comes from modeling its causes: drift, free-running phase, saturation where the circuit
  saturates, and spread between parts. Every random source is seeded from the instrument and the note, so that every
  render is the same.
- Nothing clicks or zips: a setting that moves while a note sounds is smoothed, a delay's read head never jumps, and an
  envelope restarts from where it is.
- Every loop that saturates is guarded against blowing up and resets itself if it does; denormals are flushed; and
  coefficients are worked out at a control rate wherever every sample's is not needed.
- A change to how something sounds comes with a test that measures it, such as the stray tones in a high note's
  spectrum, beside the test that hears it through the tracker. Its cost per sample per voice is timed before and after,
  and given in the recap.
- Sound comes first in the synthesis: where a costlier algorithm sounds better, it is chosen over a cheap one, its cost
  per sample per voice measured and reported; no two engines, filters or effects of a kind may sound alike, held by a
  test that measures how far apart they are.
- The synthesis notes hold a chapter for each kind of device (each filter, each drum, each effect), with its full
  mathematics and coefficients.
- No filter self-oscillates or runs away into feedback, at any setting: full Resonance and full Drive give a peak that
  rings when the sound excites it and always dies away, never a tone of its own; a test holds every filter to it, its
  ringing from an impulse decaying within a set time and silence staying silent.
- A voice's oscillators run free, as analog oscillators do: each starts a note at a phase drawn on its own, seeded by
  the note, never all at one phase, since oscillators that start together lock, and two in tune add up to one fixed
  wave rather than mixing. A sub-oscillator is its oscillator divided down and stays locked to it, switching only where
  its oscillator's cycle begins. A test of every engine with several oscillators holds both, hearing two in tune mix.
- Nothing is connected that a person cannot see and undo (`.claude/rules/UX.md`, "Nothing hidden"): one part of a voice
  moves another only through a setting shown on its page or a Mod Matrix route. The fixed connections are Env 1 to the
  Amp and Env 2 to the cutoff through the filter's Env amount, each shown on screen with its way out (Disconnect
  filter); a new fixed connection needs the user's yes.
- Every oscillator has a Detune in cents and a Fine in tenths of a cent, each a destination of the Mod Matrix, so that
  any oscillator can beat slowly against another or be moved by a modulator, as the slow chaotic modulators make most
  of.
- Every modulator with a rate offers tempo sync: a Sync switch, off unless switched on, which when on sets its Rate
  as a length of the song's beat, its cycle following the tempo, from 1/64 of a note up to 16 bars. A modulator of
  fixed, wandering cycles, such as Snail, has none.
- The engine is held to behavior and to the hardware each part stands for, not to the retired program's samples (the
  user's direction).
- **Every engine and drum its own settings** (the user's rule): every built-in engine and drum has its own settings, those
  the players of the instruments it follows reach for, named mostly as they name them, learned as exactly as can be done
  legally from the real instruments and chips; no engine shares another's settings or hides a different sound behind
  generic knobs; a flavor that is a variant of another engine's sound is a preset of that engine. A chip engine offers only
  what its chip can do, where that makes sense. An engine's settings are discussed with the user before they are built,
  each with a mockup of its Synth tab.
- **Few controls a module** (the user's rule): limits are good; a module shows the few controls that make its sound, never
  forty sliders, so that a player finds what each can do. An "all sweet spot" instrument is welcome, and one piece of code MAY
  be offered as several oscillator types, each a different face of it with its own small set of controls.
- **Presets** (the user's rule): every block type, effect and engine has at most 8 factory presets, each different from the
  others and representative of the instrument, the most useful first, few exotic ones. An engine preset loads the topology
  alone, the type of each block, and each block then takes its type's first preset. Every list of presets is brought to the
  user for a discussion once every synth is built, where the user may rename or delete them; until then they are drafts.
- **Emulations keep their sound** (the user's rule): every emulated engine keeps its own sound in the modular voice; where a
  chip or a machine has an envelope or filter of its own, it is a type of its own (the SID chip's ADSR, the handheld chip's
  steps, the acid gate), never forced into a generic one.
- **Protections whatever the patch** (the user's rule): the built-in synths protect ears and speakers whatever a patch
  does, with no setting that turns the protections off: an instrument whose chunk holds a number that is not finite, or is far
  louder than any patch makes, is silenced and its filters start again from rest, so that nothing can hang screaming; the
  output takes out DC and subsonic movement and ultrasonic hash, and a limiter holds its peaks under a ceiling, the soft knee
  after it the last guard (`src/backend/src/engine/safety.rs`). Every oscillator, and every modulator running at audio
  rate, is held between about 8 Hz and 20 kHz (pitch 0 to 135) and under half the sample rate, whatever the pitch
  envelope, the Mod Matrix, an audio-rate LFO, a Key ratio or a glide asks (`frequency_of` in
  `src/backend/src/oscillators/mod.rs`), so that no modulation drives a sound to a subsonic thump or past hearing; the
  output's guards then apply to whatever any modulation makes. A new engine or modulator MUST keep both.
