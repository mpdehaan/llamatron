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

Held to the standard of a widget library such as a desktop toolkit's, for the entire UI: every existing page, dialog,
widget and framework, not only new work. A page says what it shows and names only its exceptions; the library does
the rest. Every export, screen and key stays the same throughout.

- OTH-29.11 One page-facing design, made once: the field, the picker, the refusal and the keys. It is written first as
  the clip page and the Instrument page in the new design, shown to the user, and built only after the user's yes.
- OTH-29.12 A field is a setting of an owner (the set, a song, a scene, a track, a clip, an instrument, a generator).
  The schema gives the field its kind of control, its range, its choices and its default; the field works out what it
  shows, a value from above included, what every key does there, its legend, and how it is stored, by one function for
  the whole program. A page writes more only where a field does something other than store its setting, and then as a
  plain function that captures nothing.
- OTH-29.13 A field is named by its setting; no page numbers its fields.
- OTH-29.14 A key produces exactly one of a value, a question or a refusal. A picker is a question with known answers,
  each a value and its shown name; it answers with one of its values, never a position, and ENTER and `[` and `]` are
  two uses of the one picker. A prompt is answered by typing. A refusal says why nothing can be done, in a dialog or
  on the status line. A value changes type at most once between the key and the set.
- OTH-29.15 A closed set of values (a direction, a pattern order, a follow action) is an enum that knows its word in
  the file and its shown name; a setting is a typed key, not text.
- OTH-29.16 One key table: a key action is a binding, whether it is offered where the cursor is, and what it does; a
  page's key actions in legend order give both its legend and its actions, the settings and list frameworks' own keys
  among them.
- OTH-29.17 A key class is one ordered list that includes other classes, with a mark on an entry F1 lists and the
  legend does not; no class repeats the everywhere keys or lists its keys twice.
- OTH-29.18 Layers run one way: text, style and geometry; the widgets, the settings page's controls among them, under
  the one widget trait; the pickers; the app, the page stack and the dialog frame; the settings, list and one-row
  frameworks; the pages, none using a sibling page. One entry point gives a page the library's names. Only the moves
  that break a cycle come before the pilot; the rest follow the conversion.
- OTH-29.19 Each page is converted once, to its final text, after the pilot. The library's insides then change under
  the pages: the field becomes widgets, a widget owns its movement and drawing (the tab box answering its own arrows,
  PgUp and PgDn), the widget that draws the cursor marks its kind of place in the map, and drawing keeps nothing in a
  page that the layout step can keep.
- OTH-29.20 Rules of the set that a page holds move into the document: a repeat of one dropping the morph, the refusal
  of a grab into a circle, adding and removing a clip's pattern.
- OTH-29.21 Texts filled in more than one place get a typed helper beside their template.
- OTH-29.22 The big files split into a page's layout, its keys and its tests; the bespoke screens (Arrange's grid, the
  pattern editor's) come last, sharing one grid cursor, rule and scroll.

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
