# Designs Agreed and Not Yet Built

What the user agreed and is not built yet, so that a design survives a conversation being summarized. Each section's
heading starts with its idea's ID in `.claude/features/`, and each item is a bullet with an ID of its own, the idea's
ID and a number (`OTH-9.3`), never reused. A section leaves once built, once its idea is dropped or once replaced, and
a built item is taken out as it lands (`.claude/rules/COMMUNICATION.md`, `I6`). The song wizard's designs are in
`.claude/planning/WIZARD_DESIGNS.md`; the order of work is `.claude/planning/QUEUE.md`.

## OTH-9 Transposition on an instrument, a track and a scene

- OTH-9.1 Three settings, each on an instrument, a track and a scene, each 0 unless set, built in this order: an octave
  transposition, every note moved by whole octaves, -4 to 4; a diatonic transposition, the same in steps of the scale;
  a chromatic transposition, the same in half steps.
- OTH-9.2 The three places add together: a note played by an instrument transposed up 1, on a track transposed up 1,
  in a scene transposed down 1, moves up 1. None of them touches a drum track.
- OTH-9.3 A track already has Transpose, in half steps: when the chromatic transposition is reached, the user is asked
  whether the track's chromatic transposition is that setting or replaces it. The ranges of the diatonic and chromatic
  transpositions are asked.

## OTH-29 The Rust testing strategy

Built: llamatron's own screen baseline, the key tour from its own bindings, and the crash sweep.

- OTH-29.1 A small Rust driver: open a set, press keys by binding, check named things (the set's data, the status line,
  a field's shown value); a test per feature and per bug fixed.
- OTH-29.2 Sound and timing checked through an audio loopback where one is installed, skipped where not: the built-in
  synths' and FluidSynth's sound, envelope shapes, a launch landing on time; every example's WAV export held by its
  loudness and length to llamatron's own last; run before a push.

## OTH-29 The declarative widget set

Held to the standard of a widget library such as a desktop toolkit's: a page is a tree of widgets, each control
declared once with what happens on each of its events. Built in this order.

- OTH-29.3 The tracker's folders: `ui/` (the tracker, the page stack, keys, drawing, the theme), `widgets/controls/`
  (one thing a person acts on: a button, a toggle, a number, a choice, a text, a gauge, a list row), `widgets/panels/`
  (what holds and arranges other widgets: the tab box, a list, a table, a button row, a section, a frame, the legend,
  the status line), `widgets/grids/` (the step, roll, row, key and scene grids and Arrange's grid), `dialogs/`,
  `pages/` by area, `music/`, `playback/` and `testing/` (the screen reader, the key walk, the layout checks); the key
  table split into a file per area of pages.
- OTH-29.4 A widget owns its model, its movement and its drawing together, the tab box first: it answers its own
  arrows, PgUp and PgDn; one table column type, one spot type.
- OTH-29.5 The list page holds an optional row of tabs, and the Patterns and Generators pages are rebuilt on it; the
  settings and list frameworks share one set of identity methods.
- OTH-29.6 Dialogs are a type of their own, apart from pages, in a stack of layers; the tour's hooks leave the page
  type; a page has one drawing call, returning its lines with the map of what was drawn where.
- OTH-29.7 Every key a page offers is paired with its action where it is offered, as the main screen's table does;
  Arrange first, then the pattern editor.
- OTH-29.8 A page's modes are layers, each with its own keys and drawing: the Scene View and the visualizer pushed over
  Arrange; the piano roll and the rows view two views behind one interface.
- OTH-29.9 Scroll and cursor are worked out in a layout step before drawing and before each key; drawing changes
  nothing.
- OTH-29.10 Every control carries a handler for each of its events, declared where it is built: `on_press` (ENTER or
  Space on a button or toggle), `on_change` (a value stepped, typed or chosen), `on_clear` (Bksp), `on_open` (ENTER
  opening a page or an editor); a dialog's answer comes back through them. The control decides how ENTER becomes a
  prompt or a picker, how `[` and `]` step and stop at the range, and what its legend says for each event; a page holds
  no function deciding what a key does to a field. One page at a time.

## SYN-3 Presets on the Instrument page

- SYN-3.1 An "Engine presets" button under the Synth field, shown only for LlamaSynth, opens a picker of the synth's
  engine presets (SELECT PRESET). Choosing loads the topology, every block's type, each block then taking its type's
  first preset, as one undo step with no dialog, the status line saying `loaded preset (NAME)`, each block's Preset then
  naming the preset it took.
- SYN-3.2 A Preset field at the top of each block's tab, beside its Type where it has one, applies to the whole tab (all
  four LFOs, every matrix slot); its picker lists (none), then the type's presets.
- SYN-3.3 Once a setting changes, the Preset shows `NAME (changed)` until another preset loads.
- SYN-3.4 Changing a block's Type sets Preset to (none), carrying over the settings that mean the same thing.
- SYN-3.5 A Glide switch on the MIDI engine, on unless set off: on, a glided step's note overlaps the next as today; off,
  each note is struck afresh; it sends no CC.

## SYN-36 The Choir engine

- SYN-36.1 Band-limited saws, a few detuned voices a note, through a five-formant cascade, breath through the same
  formants, and an ensemble chorus.
- SYN-36.2 Settings: Voice (Auto by register, Bass, Tenor, Alto, Soprano), Vowel (oo, oh, ah, eh, ee), Morph along the
  vowels, Formant shift, Source (Saw, Pulse), Breath, Voices and Spread, Vibrato with its rate and delay, Ensemble, the
  envelope.
- SYN-36.3 Its Synth Control rows: Pitch, Attack, Release, Morph, Formant, Breath, Pan and one blank.
- SYN-36.4 It sings and does not speak: no consonants.
- SYN-36.5 A Hum toggle, off by default, opens each note on a soft hummed "m" that morphs into the vowel.

## SYN-41 The agreed engines

- SYN-41.1 ComplexOsc, one engine for the classic West Coast and the modern complex oscillator, the separate West
  Coast engine gone: a Gate setting, Envelope or Low-pass gate (Strike, Decay, Memory), for pongs and plucks.
- SYN-41.2 ComplexOsc's master oscillator: Shape blending sine to square to saw to folded sine, with Fold and Symmetry.
- SYN-41.3 ComplexOsc's modulator: a triangle, square or saw from band-limited tables, a Ratio to the note or Fixed in
  hertz down to LFO rates, a linear FM Index with a Through-zero toggle off by default, AM depth and Sync.
- SYN-41.4 ComplexOsc's audio-rate FM: a cumulative-sum phase, about 10 µs a voice, aliasing held by band-limited
  modulator tables, a sine carrier until shaped, the index capped by the sidebands' spread at high notes, and the fold
  anti-aliased.
- SYN-41.5 Hurt, after the harmonic oscillator: one core; eight harmonic sliders with Center, Width and Tilt over them;
  the core's saw, square and triangle levels; a gentle linear FM from a sine at a Ratio; Envelope or Low-pass gate; the
  spectral comb part of it.
- SYN-41.6 Hurt's Synth Control rows: Pitch, Decay, Center, Width, Tilt, FM index, Pan and one blank, Tilt, Center,
  Width and Pan certainly moved by modulation; eight sine reads a voice a chunk, about 16 µs.
- SYN-41.7 From the modular study (the user's names): the pulse-burst oscillator as Formant Blip's Mask row, its drum
  Tick; Bytecrunch, the bit-formula oscillator; Flock, the slope-generator cluster; Settle, the scanned wavetable;
  PhoneHome, the talking-toy voice; Dialup, the data chirp, oscillator and drum; Undertones, a subharmonic mode of Basic,
  SID and Pocket; Halo, the sine ensemble tuned to the scale.
- SYN-41.8 Effects from the modular study: Shifty, the frequency shifter; SpringReverb; Skipper, the buffer corruptor;
  BitMangler, the logic cross-modulator; Bloom, the diffused, pitched echo; the rotating filter bank as the resonator
  bank's Rotate; pitch per tap as part of Taps.
- SYN-41.9 One Filter effect whose Type is Ladder, Multimode, Sallen-Key, Diode or OTA, so that any filter can follow any
  engine, in any number; an engine whose sound is its filter keeps that filter inside it, as Asheville its ladder, with
  a switch to turn it off and use a Filter effect instead.
- SYN-41.10 An engine's own filter has a contour envelope on each note (Attack, Decay, Sustain, amount, key tracking); a
  Filter effect a simpler one (Env amount, Attack, Decay) fired by each note of the instrument, unless that proves
  expensive.
- SYN-41.11 Cutoff moves per step through the Synth Control rows: an engine with its own filter has Cutoff among its six;
  for the others the blank eighth row moves the first Filter effect's cutoff.

## SYN-80 The modulator modules

Built: LFO, LFO+ and Snail as types of a Modulators slot.

- SYN-80.1 Chaos: System (Lorenz, Rössler, Chua, Thomas, Pendulum, Predator & prey), Chaos amount, Speed, and X, Y and Z
  outputs. The measured ranges are in `.claude/notes/synthesis/MODULATORS_RESEARCH.md`, 2.1: an amount means something
  different in each system, so its range and its outputs' scaling are each system's own.
- SYN-80.2 Tide, Turing, Bounce and Swarm, each a type of a slot, built one at a time after Chaos.
- SYN-80.3 Each module's own settings show only while it is chosen; a module of several outputs adds them to the Mod
  Matrix's sources, such as "LFO 1 · Snail A X", only while the slot holds it.

## UX-67 A disabled generator's tab

- UX-67.1 A tab whose generator is disabled (Enabled off) draws its heading dim, as the song wizard's tree draws a
  locked part, so that what is off shows from the tab bar.

## DEM-19 The homages' misses

- DEM-19.1 The tunes that sit too high are lowered (`aunt_clara`, `come_on_down`, `sax_reindeer`, `annandale`,
  `spot_over_there`, `know_your_slang`, `green_men`, `tropical_51`, `peanut_buttercup`, `microwave_snacks`,
  `phoenix_foundation`), a sung tune staying under about A5 and an instrument inside its real range; `intersection_pact`
  opens with a short guitar introduction, not a whole chorus.
- DEM-19.2 Every TV theme is cut to about a minute with its hook first, as `meeting_the_eye` is.
- DEM-19.3 `bad_pelican` gets a hook that returns and a plainer kick, `loud_complaint` its kick, and `three_hour_tour`
  less of one tune. Each lands as its own commit.
