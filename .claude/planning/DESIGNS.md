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
the rest. Every export, screen and key stays the same throughout. The foundation changes first, and each page is then
converted once.

- OTH-29.23 A control is an object that lives. A page's controls and containers are built when the page opens and
  kept, and built again only when what the page shows changes (an edit of the set, a section opened or closed, a tab
  or an engine chosen); nothing is rebuilt to answer a key or to draw. Each kind of control is a type of its own
  under the one trait, which draws its row, lists its keys and says what each makes of it. Still to bring to it: what
  the field record holds beside its control (its label and value, whether `[` and `]`, ENTER and Bksp do anything and
  what the legend calls them, its cells, a table row's remark, a number's prompt, whether Space types, the setting it
  writes, and its handlers) moves into the control, each control answering its own keys rather than handing an edit
  back to its page, until no record stands for every kind of row.
- OTH-29.24 A control bound to a setting holds its setting and its owner. It reads its value from the set when it
  draws, and stores a new one itself; the schema gives it its range, its choices and its default. A page writes more
  only where a control does something other than store its setting.
- OTH-29.25 An instrument and a generator each get an owner type of their own under the owner trait, as the set, a
  scale, the current song, a track, a scene and a clip have, so that a page holds the owner it shows and never tests
  which kind it was handed. A scene is known by what stays the same when scenes are moved.
- OTH-29.26 A container owns its cursor and its movement: a column its row, a tab box its tab and the place inside it,
  a row of buttons its button, a list its row and Move mode, which is written once. A page's focus is a named place,
  never a number.
- OTH-29.27 A value changes type at most once between the key and the set.
- OTH-29.28 ENTER and `[` and `]` are two uses of the one picker. Every dialog's parts and answers are named values
  (YES, NO; save, discard, cancel). "From above", "(none)" and the + row are named cases, never an empty or a shown
  text compared.
- OTH-29.29 A closed set of values (a direction, a pattern order, a follow action) is an enum that knows its word in
  the file and its shown name; a setting is a typed key, not text. A table's row is a struct with named members, never
  a tuple read by position: still tuples are a tone, a heard chord's candidate, a clip's key among the notes, a
  preview's one clip, a list page's row and a grid picker's page.
- OTH-29.30 One page trait: a settings page, a list page and a one-row editor are compositions of widgets; a page
  that needs tabs over a list composes them, and no framework keeps a hook for one page. What only an animated page
  does is a small trait of its own.
- OTH-29.31 One key offer type: a binding, whether it is offered where the cursor is, and what it does, its context
  carrying the row, step or control. A bespoke screen's keys stay a table of offers, which gives its legend. A key
  class is one ordered list that includes other classes, with a mark on an entry F1 lists and the legend does not; no
  class repeats the everywhere keys or lists its keys twice, and an everywhere key carries its own action.
- OTH-29.32 One dialog frame holds a dialog's title, buttons, box and what happens with its answer; a dialog gives its
  body, made of the same controls a page uses.
- OTH-29.33 Behavior that varies by kind is a trait with a type for each kind, each in its own file, where a table is
  read by several switches kept in step, as a generator's setting views are. Still to bring to it: a shape's fields
  and a length of time, which the generator's page still makes for every kind; and the cells of a generator's table
  on its own page, which the page edits by the spelling of their setting's name and each kind should edit itself. A
  table that only lists data stays a table.
- OTH-29.34 Layers run one way, each folder using only those before it: text and styles; keys; music; the document;
  playback; the widgets (the trait and geometry, controls, containers, grids, the header and legend); the settings
  controls and owners, in one folder; the dialogs; the reusable kinds of page; the pages, none using a sibling; the
  application shell; testing. What two pages share moves down to the layer it belongs to. No folder is named for
  nothing in particular. Still against it: the bar of tabs reads a tab box's tabs; how the set's settings are shown
  opens the Notes page; the settings' fields open dialogs; `ui/` holds both the text and keys every layer uses and
  the application shell, which uses the pages; and the loose files beside the folders (the preferences, the shown
  settings, a new track's instrument).
- OTH-29.35 A file holds one subject a person can keep in mind: the tests standing in a page's or a widget's own
  file move to a file beside it only where the file is large or the tests are long, and a large file splits by its
  subjects (a cursor, a view, its keys, its dialogs):
  still whole are the tab box's drawing, the settings page and the field record, and the Instrument page and its Mod
  Matrix.
  The bespoke screens (Arrange's grid, the pattern editor's) share one grid cursor, rule and scroll.
- OTH-29.36 Rules of the set that a page holds move into the document: a repeat of one dropping the morph, the refusal
  of a grab into a circle, adding and removing a clip's pattern.
- OTH-29.37 Texts filled in more than one place get a typed helper beside their template: still filled in three or
  four places each are a percentage, a number of hertz, a repeat's mark, a scene's name by its number, the pattern
  editor's scale heading and a chosen flyout row.
- OTH-29.38 The order: the page trait and the key offer made one; controls and containers as living widgets, the settings page holding them; each page converted once onto them, the records and
  closures they replace deleted with the last; the folders as their contents are reworked.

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
