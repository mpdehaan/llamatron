# Other Ideas

Wanted work that is not the synths, the generators, the song wizard, a demo or the UX.
The rules every ideas file follows are in `.claude/rules/COMMUNICATION.md`, "The ideas files and the queue".

## The Rules

- OTH-1 **Each oscillator its own implementation**: every oscillator type implements one trait, chosen through the registry,
  in place of one enum matched on its kind, and likewise for effects and filters, timed against the headroom tool and
  kept as the enum where dispatch costs time; discussed before it is designed.
- OTH-2 **The settings pages' shared trait narrowed**: the optional hooks of the settings pages' shared trait, which grow with
  each page's quirk, gathered into a few named capabilities or carried by the fields themselves; discussed, with a list
  of the hooks and their users, before it is designed.
- OTH-3 **The readers on their objects, and the Realizer by subject**: the functions of `model/src/objects/reading.rs` move
  onto the objects they read, and the Realizer is split into its tempo ramps, strums, chains and timelines, every export
  byte for byte the same and its timing measured; discussed before it is designed.
- OTH-4 **Constants of one meaning defined once**: after the expert reviews are discussed, an agent reads every constant in
  the program for those defined twice with one meaning, and plans how to define each once without breaking anything,
  never joining constants whose values only happen to agree: the texts above all, the numbers too. The 313 local
  constants that only rename a names-crate constant (`const MIDI: &str = file_format::InstrumentKind::MIDI;`) go, the
  owner's module imported and its constant used by its own name; one meaning keeps one name, such as the half steps of
  an octave (six names today) and the highest MIDI number (five). STYLE.md, "Where names live", gains: a local constant
  that only gives another a shorter name is not written, and a second constant for one meaning is a duplicate even
  under another name.

- OTH-5 **Documentation comments on every item**: every crate's root holds the `missing_docs` lint, as RUST.md's
  documentation rule asks, each crate's public items documented first, those of fewest gaps first. The strings and
  names crates' text and name constants, whose names say everything, are a question for the user: the lint asks a
  comment of each, which the rule does not.
- OTH-6 **The documents' third concise pass**: the documentation expert finishes the demo pages the earlier passes left,
  links each learning demo's description on a genre page to Tutorial Demos, and keeps each reference table in one
  place, linked from every page that repeats it, aiming at a document about 40% shorter than before the passes.

## The Model

- OTH-8 **A clip's list of patterns** (DESIGNS.md); a Repeat Behavior idea may change what Repeat counts; a clip's other pattern by a
  table, thought over on top of it.
- OTH-9 **Shifts** on an instrument, a track and a scene: octave, then scale step, then semitone; then **velocity adjust**
  (DESIGNS.md).
- OTH-10 **Enabled** on a generator and a chain, and on a track and an instrument; **Skip over** on a scene; the song wizard's button
  on the main screen: each a discussion.
- OTH-11 **Drum-kit sequencing**, each its own discussion: a kit-wide accent lane, hit-restarted modulation across tracks, a
  kit grid, rolls with rate and swell, a control track, clip start and length, layering and choke on any instrument.

## Export, Import and Playback

- OTH-13 **An offline video export** through the visualizer, extra-tight timing without the recorder, a visualizer chosen, an accurate
  progress bar.
- OTH-14 **The corpus browser** (a tree by source, genre, composer and work, importing a piece into a song) and a Download / Reinstall
  of the collection, as a later source for the Import Wizard.
- OTH-15 **The remaining visualizer modes**: Llamas, Hypercube, Pipes, Maze, Mystify, Laser Llama, Mandelbrot and Digital
  rain, each from the retired program's intent; Mystify is renamed Polygons, the set file's word `polygons`.
- OTH-16 **CoreMIDI's -304** (MIDIClientCreate refused): watch whether it returns.
- OTH-17 **The Hue Bridge Pro lighting**: A subject to discuss.

## The Code

- OTH-18 **The song wizard's screens comparison in Rust**, inside llamatron-compare, timed before and after, holding the wizard's
  screens to the Python's frozen ones until its port is done, the one whole-screen comparison left.
- OTH-19 **The Rust's shape**, discussions: ratatui for the UI (a crate needs the user's yes); directory depth and smaller files, the
  UI's implementation split from its presentation; testing (cargo-nextest, snapshots, properties, fakes behind traits, no
  allocation on the audio thread, benchmarks, cargo-deny); style (newtypes for units, enums over strings, invalid states
  unrepresentable, checked conversions, the API naming guidelines, workspace lints); UI organization (one-way data flow,
  domain, UI and derived state apart, overlays on a stack); a thin main.rs; duplication (lookups by name, change_set closures,
  per-plugin matches, near-identical field lists); whether the frontend's design is ideal; too many primitive types or not;
  the Python's outputs kept as plain text and the comparison moved into cargo test, or not stored at all; the functional
  tests ported; the rules for the Rust and the Python split cleanly; more named `let`s in place of deep nesting.
- OTH-20 **The Rust made more Rust-like** once the Python is gone: no code that only mimics Python (its number mixing, str.format
  templates, PyYAML rules), the generated/ folders made ordinary source, tests that only held the port pruned.
- OTH-21 **Code a person can work on without Claude**: every test and tool brought over to the program's constants.
- OTH-22 **Steps that must go together** made one function: rename and follow, copy and show it, delete and keep the cursor in range,
  add and go to it, swept across the pages.
- OTH-23 **Hand-written caches** audited against the memoization rule.
- OTH-24 **The import order rule** applied to every module with a rule test (asked first); the rule tests' wording in TESTING.md, a new
  rule getting a test only when a break would be silent and harmful.
- OTH-25 **The suite back toward 30 seconds**, the slowest parts split, timings before and after.
- OTH-26 **A row of ifs against constants**: Whether a lookup table would avoid the repeated checks; measured first.
- OTH-27 **FluidSynth vendored** and statically linked by cargo: a discussion.
- OTH-28 **The style plans**: The checkable "reads like a book" rules as tests, the longest function body down to 25 lines.

## The Documents and the Tools

- OTH-29 **Page tests that read the page**, built on shared widgets and a layout map, in this order (the research for its
  widgets, their kinds, the one layout pass, the junction function, the viewport and a migration, is in
  `.claude/notes/ui/WIDGET_MODEL.md`, with its open questions, discussed before this is designed):
  1. The widgets consolidated, needing no design decision: one cell-width measure, with `fit`, padding, slicing and the
     canvas in cells and one way of centring; one search (typed text, matches, settle, complete, its keys and status) for the list pages, the
     pickers, the sound dialog and the Patterns and Generators pages; one viewport with a centered and a least-scroll
     policy for every scrolled list; a boxes module whose junction function works each box character out from the arms
     that meet, and one frame for every rectangle; every box fitted to the space it is given by the same means rather
     than each its own way: a box taller than its space keeps its edges drawn and scrolls inside through that one
     viewport, as the settings pages' tab box does, with a layout check failing any box drawn without its closing edge; one step grid for the pattern grid, the one-row editors, the Draws
     strip and the statement table; a button that changes its name (Listen and Stop listening) sized to its widest
     state and acted on by id; table widths worked out by the drawing from each column's widest possible value, with no
     padding in a field's value; a value from above (`(from scene)`) as one field kind giving its shown value, its
     `Bksp` wording and its picker's first entry from one source, and one builder of the ramp fields; two-column choices
     in the picker; one dialog of fields drawn as a settings page draws them, for New pattern, Import and the keyswitch
     dialogs; and the Patterns and Generators pages as list pages, with tabs or groups.
  2. After a design with drawings is agreed, which also settles which box edges are dim: styles as named roles mapped in
     one theme table; and one layout pass returning the lines with a map of every label, value, button and cursor and
     where each is drawn, which the keys read too, so that no page keeps what it drew, and the pattern editor lays out
     in the area it is given.
  3. One screen reader in a shared test-support module, which draws the tracker's screen
  at 80x24 and answers as a person reading it (the cursor's line, where a label is drawn, the value beside it, the legend,
  the status line, a dialog's title and choices, the tabs, Arrange's headings and boxed cell), with verbs that act as a
  person does (go to a label by the arrows, open a tab, choose a listed choice, press a key through the tracker); every
  page test converted onto it, none calling a page's `press` or setting its fields; the screen tour's whole-screen
  comparison and its baselines removed, its crash sweep and the key map's walk kept.
  The screen reader reads the layout map and checks that each thing is drawn where the map says. Layout checks run at
  every place the key tour reaches, at 80x24 and 160x50, with no baselines: no line overflows (none cut silently), every
  box joint meets its neighbors' arms, one cursor in a focused layer, a column's values start in line, a table's widths
  hold as its values step, and the legend and F1 fit 80x24; each low-level widget has unit tests of its widths, joints,
  scrolling and search. Every test's set is a data file read by a shared scenario helper. Among the first page tests,
  the main screen's contents in full, read as a person does: every cell drawn once with its key and its page's name,
  each where the geometry puts it, the counts beside them, and the file bar's actions.
  The scene page's remarks, its length and Problem lines, fit 80x24, as the layout checks will hold.
  4. Action tables for Arrange, the pattern editor and the main screen, so that the keys a page shows and the keys it
     answers come from one list.
  With it, the tests the review found thin: the engine's, the exporters' and the importers' behavior tested at their own
  layer, the command line's tests through constants and a working folder of their own, and `synth_controls` made faster.
- OTH-30 **The coverage report**: a tool in `internal_tools/`, run by the commit check as a warning, listing every setting of
  every object and generator and every pattern row that no example uses, built from the file format's tables; then a
  discussion of how each uncovered feature is best shown: in new learning examples that sound good and keep the
  examples progressive, in a demo it serves, or, for what is too unusual for a person working through the examples, in
  test data (`.claude/rules/TESTING.md`).
- OTH-31 **The development tools in a crate of their own**: `src/compare/` becomes `src/internal_tools/`, the one crate of
  every tool not for users, building its own program, never the shipped `llamatron`: the comparisons, the screenshots,
  the key map's walk, with the screen tour (`tour.rs`) and the screenshots' drawing (`svg.rs`) moved out of the tracker
  into it as its modules. The scripts in `internal_tools/` build and run it under its new name. With it, the port's
  leftovers go from the shipped program: no page shows a
  Python class's name. The Python tools that carry logic are rewritten in it: `compare_llamatron.py` with the
  `python/` package it uses, `bump_version.py`, `make_diagrams.py` and `stage_docs_site.py`; `serve_docs.py` gives way
  to the website builder's own preview server, and `check_named_values.py` and its test go once no Python tool is left.
  The shell scripts stay as thin starters.
- OTH-32 **The tracker's tables named for what they are**: the key bindings of `src/tracker/src/tables/keybindings.rs` are
  split by page group, each key a `Key::` constant
  and each shown text a strings-crate constant, with a test that no class binds a key twice or shadows an everywhere key.
- OTH-33 **No YAML in strings**: every set a test starts from held as a string becomes a data file in its crate's
  `tests/data/`, named for what it holds; the synth control trials become data structures; the new-set template is
  built in code from the model's types, the tools sharing the one function (`.claude/rules/STYLE.md`).

- OTH-34 **The documents divided by feature** rather than by screen; a documentation expert perhaps.
- OTH-35 **An overhaul of all the documentation** to match the new architecture.
- OTH-36 **At the video tutorial**: Changes to the documents for people proposed first as an exact before and after, and
  DOCS.md's "Who edits them" updated.
- OTH-37 **Skills**: Whether the reply format or the macros should become skills or slash commands.

- OTH-38 **One source for each rule of the code**: whether a track is heard worked out once,
  `Song::is_heard`, real-time playback minding solo as the render does; the lists of sections and settings built from
  the schema rather than kept by hand.
- OTH-39 **Undo recorded only when the set changed**: a cursor move copies nothing, a failed undo says so, timed before and
  after.
- OTH-40 **Checked writes and a lock-free sender**: `set_written` checks a value against its object's settings, at least in
  the tests; a misnamed `{placeholder}` fails a test; the sender thread takes no lock the daemon holds while drum hits
  render.
- OTH-41 **Dead code and comments**: unused text and schema constants removed, the wizard's kept until its port; every
  function given its comment, crate by crate with
  the lints turned on as each is clean (`.claude/rules/RUST.md`).
- OTH-42 **Settings pages by field**: each settings page's fields an enumeration rather than numbered ids, and the instrument
  editor split into a module a tab; functions over a hundred lines divided where a reader would name the parts.

## More Ideas

- OTH-46 **Music videos from a Live set's audio, a helper script apart from the tracker**: A spin-off
  mode of the project, a helper script that works differently from the tracker and turns a finished song into a music video
  for YouTube, a `.mov` of a visualizer playing to the song's own audio. It takes two things: the audio that Ableton Live
  renders from the song's Live set, probably AIFF, where the set may have been given any synths and effects in Live, and the
  song's MIDI files, which the script reads so that the visualizer follows the real notes and everything lines up with the
  audio. The Live set has to keep the song's playing time, so that the audio and the MIDI last the same. - **What the video
  shows.** The visualizer alone, full screen, with no scene bar, no clips and no tracker around it. It doesn't open with the
  splash's sine-wave letters; instead something like a "produced by llamatron" that flies in from the left and then fades
  away, its look to be designed. - **Where it lives.** Not in the GUI: a script run from the command line, given the audio
  file and the MIDI files. - **What it would mean for the code.** The visualizer modes (`src/tracker/src/visualizers/`) already
  draw from what they hear (`src/tracker/src/visualizers/mod.rs`), which the script would feed from the MIDI files by time
  rather than from real-time playback; each frame drawn at a fixed rate, rendered to images rather than to a terminal, and
  joined with the audio into a `.mov` (`ffmpeg`, if installed, or AVFoundation on a Mac). How the visualizer's characters
  and big pixels become video frames, at what resolution, is the main thing to design. - **Undecided.** The audio formats
  taken; how the MIDI files are given (the MIDI (Stems) export, the single file, or the set itself); which visualizer mode,
  or Cycle; the intro's look and length; the video's size and frame rate; and what is done when the audio and the MIDI
  disagree in length.
- OTH-48 **More ways to munge a pattern**: The user has tried the pattern editor's munge dialog (`M`: reverse after the cursor,
  reverse before it, reverse all, pivot around it, randomize) by hand, so the next step is to think about which other munges
  earn a place in it. Each is a `Pattern` method that rearranges or rewrites the steps in place, like the five there now,
  and the cursor stays on its step. Candidates to weigh, not decisions: rotate the steps left or right by one (the step
  sequencers' and grooveboxes' nudge), invert the degrees around the step under the cursor or around the scale's root,
  transpose every degree by a number of scale steps, double the pattern by repeating it at twice the steps or halve it, thin
  it by dropping every other note or by a probability, swap two halves, and copy one row's values from another pattern.
  Which of them belong in the munge dialog, which are really pattern generators (see "Pattern generators on the Patterns
  page", which already has notes for pattern builders, and "Transforms that enrich a melody") and which want a key of their
  own is the thing to decide.
- OTH-50 **The JazzStandards collection in the corpus and the Public Domain Library**: The fetch script for the library gains
  https://github.com/mikeoliphant/JazzStandards, and the Import Wizard's library browser can import from it. Undecided: the
  collection's license and what it holds (chord charts of standards, many of them copyrighted songs, so that the chords may
  be measured and imported while no melody is), checked before it is fetched; how its charts become a song, chords alone or
  with a bass and drums the import writes; and how the browser files it, by composer or by title.
- OTH-51 **A visualizer called Chords**: A visualizer mode named Chords, placed right after Piano Roll and before Spectrum in the
  order the modes step through. Each chord heard while the song plays gets a block with its chord's name written on it, the
  blocks gathering in the order first played from the upper right. When a chord sounds, its block lights up around its edge
  and the light fades out. When the screen is full, the block played longest ago gives its place to the new chord. It helps
  people hear chords while playing tunes. Until the first chord is played it shows "(no chords yet)", centered, so that a
  song without chords never leaves a blank screen. Silent tracks count too; where several instruments play different chords
  at once, each chord shows, lit together. Undecided: whether the blocks name the chord (Am7) or its type (minor seventh),
  whether the numeral shows, and where the chords come from: the heard chords Scene View and the PDF export use, read from
  the clips playing.
- OTH-52 **Live export with audio tracks, and the WAV export's kinds**: The Ableton Live export asks, for each track whose
  instrument plays through FluidSynth or a built-in synth, whether that track goes into the Live set as MIDI or as WAV
  audio, to discuss when it comes up. The WAV export offers what the MIDI export does: a single WAV of the song, stems, a
  WAV for each track, and the clip tree, a WAV for each clip.
- OTH-53 **Pitch bend, and CC smoothing between a pattern's steps**: The user asks for an investigation: whether FluidSynth plays
  pitch bend (it does take MIDI pitch bend, two semitones either way by default, to be confirmed for the sounds llamatron
  uses), what CC smoothing llamatron has, and whether a CC could glide between a pattern's steps, set per instrument
  perhaps, with pitch bend done the same way and switched on or off per instrument. Today llamatron sends no pitch bend at
  all, and the only CC smoothing is Munge's Smooth CCs (`Pattern.smooth_ccs`), which fills a row's blank steps from a
  straight line between two values: a value a step, never between steps. A glide between steps would add events between a
  step's moment and the next, at a rate to be chosen, in the render or in the real-time timeline and every export; questions
  are where the setting lives (the instrument, the track, the row), the curve, how dense the events are, what a DAW does
  with them, and what it costs the render, measured. Pitch bend itself is a MIDI message of its own, with values from -8192 to 8191, which llamatron has no way to send
  today, in a pattern, an export or real time, so the import leaves it out and counts it: a fifth kind of lane that a
  track's CC setting names, `PB` say, whose 0 to 127 are sent as pitch bend with 64 as no bend, about 3 cents a level
  over a bend of two semitones; the Live set already has a pitch bend target on every MIDI track
  (`src/exporters/src/live.rs`). A good public-domain MIDI song that uses pitch bend goes in `examples/midi/`, to prove
  it by the import's round trip. Once built, the electronic genres use it as a riser and a bass slide.
- OTH-54 **A fill pattern for a clip, played over the scene's last bar**: A clip names a second pattern as its fill, and the fill
  plays in place of the clip's pattern at the end of the scene: a fill as long as a bar plays over the last bar, a shorter
  one over the last steps, so a drum fill is written once as its own pattern rather than worked out with draws and
  registers, which stay for anyone who wants them. To decide: whether the fill replaces the pattern's notes where the two
  overlap or plays over them; whether it plays on every pass, on the last pass of the scene only, or on a chance; whether a
  scene can name a fill for every clip; how real-time playback knows the scene is about to end when a scene loops until a
  person moves on; and how Arrange shows that a clip has a fill.
- OTH-56 **A track's phrase pattern: each note plays a short pattern from that note**: A track names a pattern as its Phrase
  pattern (a setting of the track, not of the instrument), and every note the track's clips play starts
  that pattern in the note's place, the phrase's degree 1 landing on the note played: a pattern of 1 3 5 3 played from a
  written D in C major sounds D F A F. One note becomes a figure, so a line of long notes turns into an arpeggiated or
  riffing part, and the figure is written once. To decide: how long the phrase plays (the note's length, cutting the phrase
  short or looping it; or the phrase's own length, running past the note); what a chord does (the phrase from each of its
  notes, from its root, or the phrase's own chord moved); whether a rest in the phrase leaves a gap; how velocity combines
  (the phrase's own velocities scaled by the note's); whether a drum track may have one; how it sits among the track's
  generators (before the chain, as a pattern is played, or as a step of it); and how the pattern editor and the piano roll
  show a clip whose track has a phrase pattern. The Arpeggiator does a part of this with offsets on a grid; a phrase pattern
  is a whole pattern, with its rows, rhythm and gates.
- OTH-57 **MIDI clock sent to a track's device**: The real-time sender sends MIDI clock, 24 pulses to the quarter note, with Start
  and Stop, so that a hardware sequencer or synth can follow llamatron's tempo. Off by default and switched on for each
  track, a setting of the track, since clock confuses some synths. It needs the
  sender to schedule notes with CoreMIDI timestamps, the real-time redesign's stage 3, so that the pulses are steady; the
  clock follows tempo changes and ramps, starts on a launch from silence and stops with Ctrl+T and the corner's stop.
- OTH-58 **Pitch rows and rhythm rows of different lengths**: A pattern's pitch rows (Degree, Octave, Chord and the like) and its
  rhythm rows (the steps that play, Velocity, Gate, Tie) each loop at a length of their own, so that a figure of five
  pitches over a rhythm of eight steps comes round in a new order every pass, as the hardware sequencers' separate track
  lengths do. Each group of rows shows a loop mark where its loop starts again, and the piano roll draws the notes as heard,
  the pitches laid over the rhythm, rather than as written. To decide: which rows go in which group, how a length is set (a
  field on the pattern, or a mark placed on a row), what a clip's repeat and the pattern's length mean when the two loops
  differ, and how Munge and Reconfigure treat the groups.
- OTH-59 **Step input from a MIDI keyboard**: Playing notes on a MIDI keyboard into the pattern editor, one step at a time: each
  key pressed writes its note into the step under the cursor, as a degree of the pattern's scale where it fits, and the
  cursor may move on to the next step by itself, so a line is typed by playing it. A chord held writes a chord. To decide:
  how a note outside the scale is written, whether the step moves on by itself (a setting, the user's thought), which key or
  pedal writes a rest or a tie, and how the keyboard is chosen. It needs MIDI input, which llamatron does not have today: a
  port opened for listening, as the real-time playback opens one for sending, and the CC knob idea would share it.
- OTH-60 **Chords**: ### Grabbing whole chords Today a grab step takes a single note, the chord's root, even when the track it
  grabs from plays a chord. A chord grab feature could let a step take the whole chord. If it comes, it should probably be a
  choice rather than a change, because single-note grabs are what basslines and hocketing need. ### Custom scale
  types Let a set define its own scale types (custom chord types are the idea "Chord types of your own"), a new kind of
  named object usable anywhere the built-in ones are. A custom scale
  type would be one octave of half steps, as `ScaleType` values are, and a named scale could then use it as its type. The
  user noted that a user's scale type is independent of any root, so it's entered as half steps from the root
  rather than as note names, for instance by toggling keys on the Scale page's keyboard drawn from C
  (`src/tracker/src/keys.rs`). Things to settle: the scale picker would need a page for the set's own, and
  renaming or deleting one has to update or refuse its uses, as with everything else. ###
  African scales Consider adding scale types from African traditions to the built-in list.
  Many of them don't sit on twelve equal half steps: the equiheptatonic scales of the Chopi timbila and of Ugandan and
  Mozambican xylophone music divide the octave into seven roughly equal steps, and the equipentatonic scales of the Gogo and
  much of East Africa into five, so a `ScaleType` built from half steps can only approximate them, and the approximation may
  not sound right without microtuning, which llamatron doesn't do and MIDI only manages with pitch bend or a tuning table in
  the synth. Worth including anyway where a twelve-note approximation is in use already, such as the anhemitonic pentatonic
  shapes common across West Africa and the Ethiopian kiñit (tezeta, bati, ambassel and anchihoye), which are pentatonic
  modes that fit twelve notes. Each would be one octave of half steps, like every `ScaleType`, so adding them is a list
  change plus a page in the scale picker, and the picker's names would need to fit. A microtuning note in the guide would
  say what's approximate.
- OTH-61 **Looping a whole scene, to tweak patterns live**: A way to loop one whole scene in real-time playback, for changing
  patterns by ear as they play. While the loop is set, no clip's follow action runs, so the scene plays round until the loop
  is taken off. A scene set to loop blocks export, which needs a song that ends, and never blocks real-time playback. To
  work out: whether the loop is a setting kept in the set's file or a state of the tracker only; what sets it and takes it
  off, and how Arrange shows it; and how export says which scene blocks it. Asked before,, as a scene that
  loops until another is launched, where a scene's Repeat is a fixed count. To decide with it: whether an export ignores the
  loop and plays the scene's Repeat as it does now, or warns in the export dialog and on the command line, where this idea
  says the loop blocks export. For the code it would be read only by real-time playback and never by `SongRealizer` or the
  exporters. How it sits with a looping clip needs settling first, since a scene whose every clip loops already plays until
  the human starts something else, which stops an export today.
- OTH-62 **Recording in Rust**: the recording tools ported to Rust from `user_scripts/record.sh` and `python/record.py`, with
  the recorder's announcing of each song, its batch of takes and its scrolling title, the batch videos of every demo, and
  the visualizer's preview.
- OTH-63 **Porting the helper scripts to Rust**: Porting the other helper scripts in user_scripts/ and internal_tools/ to Rust,
  which needs a discussion with the user first about which and why.
- OTH-64 **A Delay row: a step's note played early or late**: A row in the pattern editor's Timing section that moves one step's
  note off the grid, earlier or later, by a share of the step, so a single snare can lag behind the beat or a single note
  can push ahead. It differs from Rush and Drag, which are on or off, and from a groove, which moves every step in a place
  of the bar alike. To decide: the unit (a share of the step, ticks, or milliseconds), the range, whether a note moved later
  than the next step is allowed, how the piano roll draws a moved note, and whether the humanize idea shares the render
  work. Every exporter and real-time playback read the moved times; the render already places notes by exact lengths, so a
  step's offset would be one more term there.
- OTH-65 **The program built by GitHub Actions**: llamatron built for each supported platform on each release
  and attached to it; setup.sh downloads the right ones and checks their checksums, so that no one needs Rust installed.
- OTH-72 **Time signatures, what's left**: - **Scenes.** A meter change mid-song would be an optional `time_signature` on a scene, meaning the song's when
  left out, written as a second meta event where the scene starts and into Live's scene settings. It's rare in this music,
  and it needs no migration, so it waits for a song that needs it. - **Bar lines and bar counts, low priority.** Beats have
  bold numbers and a bold double line down their left edge. The first step of each bar could get one more
  mark, a heavier line or a bar count in the header, which would help most in long patterns, where a block of steps may
  start in the middle of a bar. - **Patterns that don't fill a bar.** A pattern shorter or longer than a bar, or one with a
  pickup, starts its count somewhere, which links to the pickups idea.
- OTH-73 **Morphing**: ### More morph types Morphing today only moves notes from one pattern to the other, sweeping in from the
  left, the right or the middle. Other kinds of morph worth exploring would slowly move between the two patterns' other
  settings too, such as averaging velocities, probabilities or CC values across the repeats, rather than only swapping
  notes. ### Morphers as objects Morph strategies could become their own object type, MORPHERS, defined by name with their
  settings as generators are, and then picked on a clip in place of today's `morph_style`. The details haven't
  been discussed yet.
- OTH-74 **Songs with very many patterns**: `examples/by_genre/ragtime/entertainer.yml` is a whole piece written eight bars at a
  time, and it has 81 patterns on six tracks over 20 scenes, and had 107 over 38 when its phrases were four bars. That's a
  realistic size for a full composition, and it shows where a plain list of patterns starts to strain: - **Going straight
  from a clip to its morph target or its chain.** `J` (jump to pattern) opens a clip's pattern from Arrange and the clip page; the
  same could work for its `morph_to` pattern and for its chain. - **Making many patterns at once.** Typing in a long piece
  means making one pattern per phrase per track. Copying a scene's patterns to new names in one step, or naming new patterns
  from their scene and track, would cut that down. - **Size on disk.** The file is about 50 KB and still reads well in a
  diff, so the file format isn't the limit yet. ### The notes a pattern plays, under every step The pattern editor's
  description line says what the step under the cursor plays, which the user likes, and would really like to see for every
  step at once: a blank line under the step grid, then a row in a lighter color with the actual note each step plays, like
  `C3 E3 G3 -- C4`, lined up under the steps so the eye can read the melody without moving the cursor. The description line
  of the step under the cursor could then go, with that space used for the default a blank cell would get when the cursor is
  on one, such as `Default gate: 1/16`, where a row has a default to show; a blank Note cell has nothing to show, so the
  space stays empty there. What it touches: `PatternDrawing` already works out what one step plays for `describe()`, through
  the current song's scale and the editor's `cell_text`, so the row is that per step, fitted to the same cell width as the
  grid, and scrolling sideways with it, with the lighter color being `Style.DIM` because the tracker draws with the
  terminal's own colors only. The 80 by 24 budget is the constraint: the grid grows by two lines (the blank one and the
  notes); a drum pattern's row would show the drum note letters and a chord step the chord's name or its lowest note. The
  defaults shown for a blank cell come from `src/model/src/schema/tables/defaults.rs` and the set's step size, which the Gate row's default
  is. ### A way home, now that pages can jump `P` (Pattern) was the first jump, and it settled what going back means: ESC
  goes back to the page the jump came from, the crumbs show the path taken (`ARRANGE › clip: (scene 1, lead) › pattern:
  tune`), and a page that comes back redraws from the current set and follows renames. What's left to think about: getting
  to the main screen could take many presses of ESC once more jumps exist, so a key that goes straight there may be needed;
  and if a pattern could jump to the clips that use it, the stack could grow without end, so a jump to a page already on the
  stack might go back to it instead of opening it again.
- OTH-75 **Ideas from other trackers**: Look through other trackers for features worth borrowing, the way the step sequencer and
  the mono groovebox have already given llamatron note grab, registers, step directions, CC slides and its arpeggiator. Ones
  worth a look include the leading trackers on the computer, chip trackers, the tracker on the handheld console, and the
  hardware trackers. Things to look for: how they handle long songs and many patterns (see above), effect columns and
  per-step commands, groove and swing, pattern chaining and song order, and how they keep everything reachable from the
  keyboard.
- OTH-77 **Live launching scenes in line with llamatron's**: In llamatron a scene finishes before the next
  starts, and the exported Arrangement View lays the scenes end to end at exactly those lengths. Session View is different:
  launching a scene fires its clips together at the next launch quantization boundary (a bar by default, counted by the time
  signature), each clip then loops on its own, and nothing waits for a scene to finish. So a scene whose length isn't a
  whole number of bars (it lasts as long as its longest non-looping clip) drifts from where the Arrangement put it when
  launched by hand. Two things could help: the Arrange page showing a scene's length in bars and marking one that doesn't
  divide evenly; and writing Live's scene follow actions, which can advance to the next scene after a set time, so that
  Session View plays the set the way llamatron does. The second needs checking against the template and proving in Live, and
  it's the same auto-advance idea as the real-time playback design below, on Live's side.
- OTH-79 **Real-time MIDI, what's left**: - **More follow actions, like
  Live's.** with the Advance field's "With Scene", "Next" and "Off": Live's "Previous", "First"
  and "Last" could follow, each a value of `FollowAction` that `Player._send_starts` turns into a scene other than the one
  below, with the same Launch together rule when the start arrives. "Any" and "Other", Live's random ones, would take the
  song's seed. Nothing in the format changes but the list of choices. - **Testing over the wire with a receiver**, from the
  user: a small program the tests spin up, which makes itself visible as a MIDI device (a virtual port through
  CoreMIDI's virtual sources on a Mac, or the IAC driver) and records every event with its time, so that
  what the tracker sends over a real port is compared with the MIDI export, every example and demo through it, the timing
  errors reported to the user with Claude's opinion of whether they would sound tight.
- OTH-80 **Exporting to other DAWs**: Today llamatron exports an Ableton Live set, one MIDI file of the whole song, MIDI stems or a
  folder of MIDI clips. Which other DAWs get a project format of their own is to be decided: for now the stems
  and the single MIDI file are the way into any other DAW, and real-time MIDI will be the other. When one is chosen, a new
  kind is one subclass of `Exporter` (`src/exporters/src/`) listed in `src/exporters/src/`,
  sharing the note timing in `src/engine/src/timing.rs`, so it mainly needs to write the format.
- OTH-81 **Tidying away unused patterns**: With the MIDI import, since a bad import is undone by
  deleting its song. Deleting a song offers to delete the patterns that song used and no other song uses, in a question that
  lists them. The Patterns page gets a key that deletes every pattern no song uses, after a confirmation that says how many.
  What it would mean for the code: `uses_of` and the Patterns page's USED count already know which patterns are unused, so
  it's a question after the Songs page's delete and a key on the Patterns page, each one undo step. Undecided: the key's
  letter, and whether the question lists the patterns or only counts them.
- OTH-83 **Rendering a Live set, measured**: each track is a copy of the template's track and every shared id is renumbered by
  walking the whole tree; fine for a few tracks, but worth measuring for songs with many tracks and scenes, since the Live
  set is the slowest part of rendering a big song. A faster version goes in only where it is measurably needed, as clear as
  what it replaces.
- OTH-84 **Chords From a Named Scale, and Typed Chords**: Of the chords that leave the scale, now that a step and a progression's
  chord have a Scale, a Quality and Tensions and one Chord dialog: borrowing from a named scale with a root of
  its own (only a scale type on the clip's root is borrowed); typing a chord as a numeral or a name in the Chord dialog;
  shortcuts for the dominant of the next chord and the tritone substitute; the piano roll's thin lines for a chord's
  tensions.
- OTH-85 **TiMidity as a Second Synthesizer**: The user's idea, to consider. TiMidity supported beside FluidSynth as what makes
  sound with no DAW. When both are installed the tracker asks which to use as it starts; an environment variable sets the
  default and skips the question; when only one is installed there is no question. It means: TiMidity loaded and played as FluidSynth
  is; an instrument's device able to name either; the question at startup and the variable that
  answers it; the WAV export and the scripts that make and record the demos choosing the same way; an install script that
  offers it; and the pages on FluidSynth saying so.

- OTH-86 **The website, what's left**: The site builds from `docs/GUIDE.md` and `docs/` with VitePress and is built into
  `output/web_docs/`, which git ignores, and published by `internal_tools/publish_docs.sh`, as the `gh-pages` branch: - A landing page with a hero section and feature cards, in place of the guide's opening as the front page, which
  would need new text the user writes or confirms. - "Edit this page on GitHub" links, VitePress's `editLink`, pointing at
  each Markdown source. - A logo and a favicon. - Nicer addresses: the pages are named by their files, like
  `/llamatron/PATTERNS`; lower case would need the staging to rename the pages and rewrite the links. - Links from the
  documents to files in the repository, like `examples/by_genre/electronic/edm_density.yml`, are dead on the site and
  ignored (`ignoreDeadLinks`); the staging could point them at the files on GitHub. - The screenshots are light SVGs, which
  look harsh in the site's dark mode. - Mermaid makes VitePress warn of a large bundle; loading it only on the pages with
  diagrams would help. - A look through the site in a browser for anything that renders oddly.
- OTH-87 **Guides on subjects that cross chapters**: Chapters on chaos (registers, binding, conditions, probability, generators,
  Drift, saying chaos suits tame songs too), on harmony (the Harmonizer, the Hocket, Grab, chords, progressions, voice
  leading) and on density (Density, Swell and Articulate), each in `docs/` and in `docs/GUIDE.md`'s table of guides, linking
  the page chapters rather than repeating them, since each thing is described in one chapter only; and a chapter on the
  render pipeline, linked from `developer_docs/ARCHITECTURE.md`, with every stage and its order of precedence.
  `docs/CONCEPTS.md` already covers part of the first three as recipes.
- OTH-88 **Two tutorials from screenshots, for people starting from scratch**: A very easy walk-through for someone who has never
  opened llamatron, built around screenshots of the real tracker: starting a set, writing a simple song of a couple of
  patterns, arranging them in a scene or two, saving, and exporting it as a Live set and as MIDI stems. Then a second, the
  advanced steps on the same song: grooves, chains and generators, registers, grabs, morphs and the rest, one at a time.
  Both are chapters in `docs/` linked from `docs/GUIDE.md`, the user will edit them, and Claude takes the first shot.
  `docs/CONCEPTS.md` is the order to use the pages in, without screenshots, and the tutorials would link to it rather than
  repeat it. How they're written: by what's selected and what's seen, never by counted presses. "Select Patterns from the
  main menu and press ENTER", "on the Song page, select Tempo and type 124", not "go down three steps", because counts break
  the moment a row is added. Keystrokes are named where they help, in the words the legend uses, and every one of them has
  to be kept true as keys change: a check like `python/tests/test_doc_paths.py`'s, reading the key names the tutorials quote
  against the pages' `keys()`, would keep them honest, and `make shots` already regenerates the
  screenshots from the real tracker, so the tutorials' shots join its list and are retaken the same way. The song the
  tutorials build should be a set in `examples/`, so that each step's screenshot comes from a real file and the finished
  song can be loaded to compare.
- OTH-89 **A tips and tricks document, and a FAQ**: A tips and tricks document for ways of working that need no new feature, and a
  FAQ beside it. The first tip to include is pattern categories by naming: a set shares its patterns between every song, so
  the list grows, and naming patterns with a prefix like `leads foo` and `bass foo` groups them, since the Patterns page
  sorts by name with `S` (Sort). The earlier idea of a `category` field with a completing picker is folded into this; a
  filter on the Patterns page can come later if naming isn't enough.
- OTH-90 **Sheet music for the examples, to be discussed**: The user wants to talk about open-source tools that could make sheet
  music of the examples for the documentation website, and wants it only if the result won't look terrible, since many
  examples have a lot of tracks. Nothing is to be built before that talk. Points to bring to it: - Candidate tools: LilyPond
  (engraving from its own text format, the best-looking output, and `examples/midi/` already keeps the Entertainer's
  LilyPond source), MuseScore's command line (MusicXML or MIDI in, PDF or SVG out), and Verovio (MusicXML or MEI in, SVG
  out, small enough to run in the build), with music21 or the MIDI export as the way in. - Ways to keep a score readable:
  one or two chosen tracks only, such as the lead and the bass, named by each set; a lead sheet (the melody with chord
  symbols from the Progression chains) instead of every part; the first scene alone; drums left out or on one line. - What
  the export gives: llamatron already writes MIDI per track (stems) and General MIDI, but notation needs more than MIDI
  holds, such as the key, beams and ties at bar lines, so a tool that quantizes and spells notes well matters. - Where it
  would go: an image under each demo's summary on its genre page, made by the docs build, never by hand.
- OTH-91 **Keyswitches: what the first build left out**: An instrument's Keyswitch Map, a pattern's Keyswitch row and their playing
  are built. Wanted, none of it designed: a slot that switches by a
  controller's value, a program change or a MIDI channel rather than a note, to be read from a plugin's own documentation
  and not from memory; a generator naming a slot, as the guitar generators' muted strokes would; whether a ready-made map
  ships for any plugin, which depends on what may be said about a product's layout; and a demo, which waits for the user's
  word.
- OTH-92 **One song per movement, when the Import Wizard brings in a suite or a multi-movement work**: The professor's advice for
  the Import Wizard: a suite or a multi-movement work comes in as one song per movement or dance in one set, since each
  movement has its own tempo, key and form. Waits for a way for a song to go on to the next song of the set when it ends (a
  song advance), which llamatron doesn't have and which would be tiresome to set up by hand; until then the import makes one
  song.

## The Rust Expert's Review

Each agreed with the user; each proved with every export byte for byte the same where it touches the program.

- OTH-93 **No bare yes or no, and no tuple parameters**: the ~240 bare `true`/`false` calls and the 16 tuple parameters
  (such as `start_play(.., false, false, false)` on the player) become two-value enums or named fields, as STYLE.md's
  "A call names its values" asks, as each function is touched.
- OTH-94 **Settings pages say what each field writes**: the clip, track and scene pages' hand-numbered field ids and id
  ranges give way to the instrument page's way, each field carrying what it writes, `write_edit` matching on that with
  the plain cases in one shared arm; designed with the user first, page by page.
- OTH-95 **Key handling as a list of keys**: each key of a `press` function one line calling a method named for what it
  does, in the list page's `press_named`, the Generators page's, the keyswitch map's, the grouped choice dialog's and
  the piano roll's `press_roll`.
- OTH-96 **Each filter's own rules in its own folder**: the 26 branches on a filter's type in `FilterPart::compiled` move into
  each filter's folder, behind a function or description the shared file asks, at patch-building time only, the
  per-sample code untouched; the synth-control tests and the headroom tool showing no change. RUST.md gains: a kind's
  shared file holds only what every type of the kind shares and the registry, and a branch there on one type's name
  moves to that type.
- OTH-97 **A file per drum machine**: each of the ten machines in `src/backend/src/drums/mod.rs` a file of its own with its
  constants; and a machine no registry holds plays nothing, as the registry rule says, rather than the kick.
- OTH-98 **The realizer made plain**: `decide`'s closure called where it is written becomes a named function called before
  the guess is removed; whether a row takes draws is asked of the row's description, not read from its name's ending;
  then, designed first, the five caches always used together become one type with methods.
- OTH-99 **A note's onset worked out once**: the start moved by groove and nudge, written twice in `timed_events`, becomes
  `clip.onset_at(start)`, and the function is split into its three passes.
- OTH-100 **Typed-number prompts sharing their parsing**: `PromptDialog::for_number(title, shown, range, then)` and a length
  version own the parse and the refusals for the 20 prompts that write their own; `use` lines in place of the 144
  in-line `crate::screens::` paths.
- OTH-101 **The Live exporter's texts named, and the named-values check widened**: its 14 raised sentences into `errors.rs`
  and its ~51 element paths into a names-crate module; the check reports any text with a space or a capital passed to
  a call outside the places that define names.
- OTH-102 **The shared screen reader**: `Screen::of(tracker)` in the test support, with `row_with(label)`,
  `value_beside(label)`, `move_cursor_to(label)`, `legend()`, `status()` and `dialog_title()`, replacing the tests'
  own press loops and screen reads. TESTING.md gains: a test that would draw the screen, look for a line or press a key
  in a loop of its own first gives the shared reader the missing question.
- OTH-103 **Test scenarios from named parts**: the sounds and sets tests build as nested data, such as in `tried_in` and
  `set_with`, made from short named parts (`one_saw_oscillator()`, `a_held_envelope()`), using the stored value's new
  builders.
- OTH-104 **Named structs for three returned values**: the 26 functions returning three or more unnamed values return a named
  struct as each is touched, `box_lines` and the import's `lines_of`, eight deep, first.
- OTH-105 **The tools' longest functions broken up**: the screenshot tool's `shots` as a table of shots walked by one loop,
  and the comparer's `edits_of_pattern` likewise.
- OTH-106 **The entire function brought up to standard**: a check, run by the commit check, reads the entire function around
  every changed line and holds it to the numbers of STYLE.md's "The entire function touched is brought up to
  standard": four arguments or one named struct, no bare yes or no, three blocks deep at most.

