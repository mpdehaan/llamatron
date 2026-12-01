# A Design Review of the Code Outside the Tracker

A read-only review of every crate but the tracker: names, math, strings, model, engine, exporters, importers,
backend, and the two tool crates, checks and compare, with a short look at `internal_tools/` and `python/`. It
looks for the same kinds of trouble the review of the tracker found: tables read by far-away switches, one record
standing for several things, things known by the spelling of a name, values passed through side channels, the same
work done again and again, and files holding several subjects. The steps that would mend each are in
`NON_UI_PLAN.md`, beside this file. Duplicated constants are not counted again here: `CONSTANTS_REVIEW.md`, beside
this file, holds them.

Nothing was built or run for this review. Every statement about what the code does was read in the code, not
measured; every statement about speed is a count of the work the code does, not a timing. A line number is where
the thing stood when it was read.

Three limits hold for every proposal: every export and every sound stays byte for byte the same; nothing gets
slower, and the real-time threads keep allocating nothing and waiting on no lock; every check of
`src/backend/src/engine/safety.rs` stays.

## How far the reading went

About 66,000 lines of Rust stand outside the tracker.

| Crate | Files | Read |
| --- | --- | --- |
| engine | 33 | In full: `realizer.rs`, `memory.rs`, `clip_player.rs`, `drift.rs`, most of `pattern_player.rs`, `clip.rs`, `generators/mod.rs`, `tables.rs`, `units.rs`. Outline only: `generators/guitarify.rs`, `generators/chords.rs`, `generators/arp.rs`, `generators/musician.rs`, `generators/timing.rs`, `timing.rs`, `registers.rs`, `shapes.rs`, `sound.rs`. |
| model | 45 | In full: `objects/holder.rs`. Most of: `objects/setlist.rs`, `objects/song.rs`, `objects/pattern.rs`, the first half of `file/data.rs`, the schema tables. Outline only: `schema/checking.rs`, `objects/edits.rs`, `objects/step_checks.rs`, `file/layout.rs`, `file/writing.rs`, `file/corrections.rs`. |
| backend | 126 | In full: `parts/mod.rs`, `registry.rs`. Most of: `instrument/patch.rs`, `parts/synth/filters/mod.rs`, `parts/synth/oscillators/mod.rs`, the Mod Matrix's per-sample part, the sender's engine. Searched for allocation and locks: `engine/`, `audio/player.rs`, `sender/`. Outline only: every part's `sound.rs`, `drums/`, `dsp/`, `daemon/`, `fluid/`, the effects. |
| exporters | 4 | Outline, and the layout helpers of `live.rs` and `midi.rs`. |
| names | 18 | Outline of `file_format.rs` and `words.rs`. |
| importers, strings, math, checks, compare | 79 | Outline only: sizes, top-level items, and searches for the patterns below. |
| `internal_tools/`, `python/` | | A listing only. |

A finding marked "outline only" was inferred from signatures and searches and should be confirmed before work
starts on it.

## What each crate is, as it stands

| Crate | What it holds | Its shape |
| --- | --- | --- |
| names | Every name used as a value. | `file_format.rs` (1,809 lines) holds 88 empty structs, each a group of text constants, and about 80 hand-kept lists of the same texts. `words.rs` holds 568 words of no group, from music words to the names of Rust's own test macros. |
| math | Exact fractions, the random generator and the hash the frozen answers need. | Small and clean. |
| strings | Every shown text and the function that fills a template by name. | Clean; `texts/errors.rs` is long (569 lines) because it is a list. |
| model | The set file as objects, its schema and its checks. | Every object is a `Holder`: a list of written values beside a static table of settings, each read by a search for the setting's name as text. A value is a `Data`, which can be any kind a file can hold. The set keeps its patterns, scales, generators and songs in one list of sections of one enum, `Item`. |
| engine | Playing a song into clips. | `SongRealizer`, then `ClipSlotPlayer`, then `PatternPlayer`, each remembering work in `ClipMemory`. Generators are a closed enum, built by matching a kind's text. |
| exporters | The MIDI files and the Live set. | Two writers that each lay the Arrange grid out for themselves. |
| importers | MIDI files into sets. | Five files of 500 to 700 lines, a stage each. Outline only. |
| backend | The built-in synths, the audio callback, the MIDI sender, the daemon. | Parts described as data (`Part`, `Setting`, `Control`), a registry a kind, a voice loop that is careful about time. The filter is one record for five circuits. |
| checks, compare | The commit check's own lints; the comparisons with the frozen answers, the screenshots and the headroom tool. | A file a check, except the named-values check, which is all of `src/checks/src/main.rs`. |

## Kludges, ranked by the damage they do

### 1. Things are known by the spelling of a name, at every layer

The file's words are text, and the text is carried all the way to the innermost loop instead of being turned into
a typed value once, where the file is read.

- A setting is read by searching its object's table for the setting's name: `Holder::get` in
  `src/model/src/objects/holder.rs`. Every getter of a song, a scene, a track or a pattern goes through it, and the
  engine calls those getters for every pass of every clip.
- A set finds a pattern by two searches by text, the section and then the name, and each of fourteen getters in
  `src/model/src/objects/setlist.rs:359` to 446 and 566 to 600 then matches the one `Item` it wants and throws the
  rest away.
- A pattern's row is found by searching the list of row names (`src/model/src/objects/pattern.rs:259`), and the kind
  of a row and its blank value by two more searches of two tables keyed by the same names (lines 37 and 91).
- A generator's kind is text. `src/engine/src/realizer.rs` asks `step.kind == ...` at lines 471, 502, 601 and 675;
  `src/engine/src/clip_player.rs` matches the same text twice (lines 205 to 236 and 240 to 320). A generator's
  remembered state is keyed by a tuple of two texts and a number (`realizer.rs:276`), and a generator's Restart
  setting is compared as text (`realizer.rs:1365` to 1378).
- A step's closed choices (its dot, accidental, omitted notes, doubling, bass note, chord scale) are kept as text in
  `StepValues` (`src/engine/src/pattern_player.rs:222`) and looked up in a table at every step (lines 1033, 1339,
  1358).
- A scale type is found by putting its name in capitals and searching 49 entries
  (`src/model/src/values/scale.rs:26`), after `scale_at` has already put the same name in capitals
  (`pattern_player.rs:952` and 975), for every slice of a ratchet (`pattern_player.rs:1075`).
- Drift keeps a trigger's numbers in a map keyed by names borrowed from other groups, and builds its settings'
  names with `format!` (`src/engine/src/drift.rs:109`, 190 and 238).
- The kinds of statement row are places in an array (`pattern_player.rs:116` to 141: `STOP = 0`, `RESTART = 1`,
  `MUTE = 2`).

The ordinary shape: each closed set is an enum that knows its word in the file (as `S13` already says), made once
where the file is read or the player is built, and a setting is read by its place in its table, which a constant
holds. Twenty-six enums exist in the engine and the model today against 88 groups of text constants in the names
crate.

What it costs: speed (see the next section), and clarity, since a wrong name is a silent miss at run time where
a wrong enum variant would not build.

### 2. An unknown generator kind builds an arpeggiator

In `src/engine/src/clip_player.rs:240` to 320, `generator_of` matches the kind's text and its last arm, `_ =>`,
builds an Arp for anything it does not know. `S20` says a name no registry holds builds nothing and never falls
through to another. The schema's check likely keeps an unknown kind from reaching this arm today, so no export
depends on it, but nothing in the engine says so. A `GeneratorKind` enum removes the arm.

### 3. The filter is one record for five circuits

`src/backend/src/parts/synth/filters/mod.rs` holds `FilterPart`, with a `kind` and the settings of every circuit
(`ladder`, `poles`, `fm`, `push`, `oversampled` and more), and `FilterState`, with every circuit's memory (`stages`,
`acid`, `sallen_key`, `halfband`, `ladder`, `outputs`). `process` (lines 422 to 466) is a chain of
`if self.kind ==` for every sample; `prepare` (lines 551 to 572) answers 0.0 for the three circuits that have no use
for it; a table of rules holds a function pointer and a yes or no, read through `is_ladder()`. Every voice carries
all five circuits' memory, and a voice struck again copies all of it.

The oscillators and the envelopes of the same crate already have the ordinary shape, an enum whose variants each
hold one type's settings (`OscillatorPart`, `EnvelopePart`). The filter wants the same: one enum of circuits and one
of their memories, each circuit's code in its own folder, where most of it already is.

The oscillators' memory has the same fault in smaller form: `OscillatorState` in
`src/backend/src/parts/synth/oscillators/mod.rs` is one flat record holding each oscillator type's own fields, and
`begin`, `retune`, `free_run` and `choose_band` each ask for particular types by name inside the shared file.

`src/backend/src/instrument/patch.rs:273` to 284 reaches into the filter's `ladder.unit` and names one oscillator
type to seed them, where `S21` asks that a part be asked to seed itself.

### 4. A clip is two things

`Clip` in `src/engine/src/clip.rs` is a working run of sounds while a pattern plays, and it is also the finished
clip an exporter reads, whose `groove`, `nudge`, `strum`, `handed`, `keyswitches` and `keyswitch_lead` the Realizer
fills in afterwards (`realizer.rs:698` to 713). Nothing tells a reader which fields are set at which stage. Its
thirteen fields are written out in full in three places (`clip.rs:82` to 99, the `section` method, and
`clip_player.rs:143` to 158). Two types, the played sounds and the finished clip that holds them, would say it.

### 5. A side channel in the pattern player

`PatternPlayer` holds `effects: RefCell<StepEffects>` (`pattern_player.rs:446`), written inside the step loop at
line 706 and read at lines 780, 819 and 939 by functions that are not handed it. It is a parameter passed by leaving
it where the next function will look. It belongs in the value the step's functions are already handed.

### 6. Row lists kept by hand in five places

Which rows make a rest, which hold notes, which restart, which are played, which carry velocity: `pattern.rs:281` to
355 keeps `REST_ROWS` (44 names), `NOTE_ROWS` (18) and `RESTART_ROWS` (5); `pattern_player.rs` keeps `PLAYED_ROWS`,
its own `NOTE_ROWS`, `VELOCITY_ROWS`, `RESET_ROWS` and `STATEMENT_ROWS`; `file_format.rs` keeps `CHORD_ROWS`,
`PITCH_ROWS`, `PATTERN_ROWS` and four more. The schema has a table of rows with each row's kind
(`src/model/src/schema/tables/rows.rs`) and a second table, keyed by the same names, with each row's description.
`S14` says no list is kept by hand where the schema holds it. One row description with what the row is (its kind,
whether it sounds, whether it restarts) would let each list be asked of the table.

### 7. The schema tables still carry the shape of the tool that first wrote them

`src/model/src/schema/tables/settings.rs`, `rows.rs`, `plugins.rs` and
`src/model/src/fundamentals/tables/enums.rs` are headed as kept by hand in the layout a generator first wrote them
in, are exempt from the formatter, and have lines hundreds of columns wide. They hold error texts typed in place
(`error: "loop must be true or false, got {value!r}"`, against `S15`), bare limits (`Some(9999)`, against `S13`),
and a `Check` enum whose variants are named for the classes and methods of the retired program (against `RU13`).
Names from the wrong group are used where the texts happen to agree: a track's Velocity setting as a row's name, a
scene's Repeat as a clip's, an instrument's kind "off" as a follow action (against `S14`: different meanings are
different constants).

One thing to check before anything else in these tables: the Chord Scale row's choices in `rows.rs` name the
"major" quality twice and a progression's "minor" three times where the names crate has the scale kinds' own
constants (`file_format.rs:1754` onward). If the texts differ from the scale kinds' texts, a choice is missing or
doubled, which would be a defect and not a matter of style. Outline only.

### 8. Scale and chord shapes are typed more than once

A scale's intervals stand in `src/model/src/fundamentals/tables/scale_shapes.rs` (49 statics, of which only the
major scale is used outside the file), again as numbers in `SCALE_TYPES` in `enums.rs`, and again under each alias.
Chord shapes stand in `CHORD_TYPES` in `enums.rs` and again in `FIXED_CHORDS` in `src/engine/src/tables.rs`. A
number corrected in one stays wrong in the others.

### 9. Five registries beside the shared one

`src/backend/src/registry.rs` has a general `Entry` and `find`, used only by the drums. Filters, oscillators,
envelopes, amps and effects each define their own `Entry`, their own `offered()` and their own look-up by name
(`filters/mod.rs:138`, `oscillators/mod.rs:241`, `envelopes/mod.rs:198`, `amp/mod.rs:92`, `effects/mod.rs:64`).
The test that fails for a folder no registry names is written once for drums and again for effects, and not at
all, as far as the outline shows, for the other kinds (`T22`).

### 10. Two exporters lay out the grid twice

`src/exporters/src/live.rs:190` to 213 and `src/exporters/src/midi.rs:408` to 421 both work out each scene's
length as its longest clip and each scene's start, and they differ: the Live set gives an empty scene a bar, the
MIDI file gives it nothing. Both find a track's clip in a scene by searching for the track's name
(`live.rs:562`, `midi.rs:400`), and both build a scene's list of tempos (`live.rs:224`, `midi.rs:394`). The
difference for an empty scene is behavior nobody may have chosen (`D3`) and is named here for the owner, not
proposed for change. The shared part, the longest clip and the clip look-up, belongs on the grid's row.

### 11. Smaller ones

- `Control` in `src/backend/src/parts/mod.rs` has 19 variants, several of which serve one part alone and are read
  by switches in the tracker.
- `morphed` in `clip_player.rs:670` takes a tuple standing for two parameters and carries an `#[expect]` whose
  reason promises later work (`RU4`).
- `filter_stage` in `patch.rs:1006` takes two tuples standing for four parameters (`S5`, `S8`).
- `guitarify::strum_values` returns five values as a tuple (`realizer.rs:610`); `doubled_notes` in
  `src/engine/src/tables.rs` returns three (`S8`).
- A grid row's clips are pairs of a track's name and a clip; a scene's tempos are pairs of a time and a number.
- `ported_step` (`realizer.rs:1788`) is named for the port (`RU13`).
- The seed for a pattern's random order is a template filled with `.replace("{seed}", ..)` from constants local to
  `clip_player.rs:43` to 46, where the names crate has a module of name templates.

## Work done more often than needed

Each is a count of work read in the code. None was timed; the plan says how each would be measured.

| # | Where | What is repeated | How often |
| --- | --- | --- | --- |
| E1 | `pattern_player.rs:335` to 428, called at 585 | `every_step_values` copies every row of the pattern and turns each cell into a `StepValues`, making new texts for each step. | Every pass of every pattern, each repeat, each clip, each scene, and again in each round of deciding the Draws. The pattern does not change during a render. |
| E2 | `realizer.rs:1214` to 1309 | `chains_of` filters and sorts the generator table, copies each generator's settings, and builds new texts. | Six or more times for each clip of each scene: from `hearing`, `handed_notes`, `pool` (inside two loops), `strum_plan`, `nudge_plan`, and twice from the clip player. |
| E3 | `memory.rs`, `realizer.rs:715` to 729 | A remembered clip is handed back as a copy of all its sounds; each look-up also makes a new text for the track's name as its key. | Every read of a remembered clip: following, grabbing, continuing, finishing. |
| E4 | `clip.rs:167` to 177 | `total_length` copies every sound of the clip to add up their lengths. | Each call, and it is called several times for a clip (`clip_player.rs:135`, 207, 396, 817) and again by both exporters for every clip of every scene. |
| E5 | `realizer.rs:490` and 1381 | A scene's start is found by adding up every earlier scene's length. | Each call; a running total kept once would answer it. |
| E6 | `pattern_player.rs:581` to 598 | The text saying where an error would be, the seed's name, the direction's text and whether the pattern uses Draws are all made before the pass starts. | Every pass, whether or not anything goes wrong. |
| E7 | `pattern_player.rs:933` to 985 and 1075 | The scale type is looked up by name, with new texts in capitals. | Every step, and every slice of a ratchet. |
| E8 | `drift.rs:83` to 128 | A trigger and its map are copied, a key text is made, and a written length is parsed again. | Every step of a drifting clip. |
| E9 | `setlist.rs:602`, `song.rs:837` to 915 | Getters copy a `Data` and parse it (step size, time signature, tempo), or build a new list of names to hand one back. | Every call; the engine calls them per pass. |
| E10 | `pattern_player.rs:1253` and 1277 | A tied step copies every sounding note, and then each again. | Every tied step. |
| E11 | `src/backend/src/sender/engine.rs:50` to 55 | `Sent::data` makes a new list of two or three bytes on the heap for every event sent (called at lines 325, 330 and 384). | Every MIDI event, on the sender's thread. An array of three bytes and a length needs no heap. |
| E12 | `src/backend/src/parts/synth/filters/mod.rs:422` | The filter asks its kind up to five times in a chain for every sample, and every voice carries and copies all five circuits' memory. | Every sample of every voice. Small; the processor predicts it well. Named for the size of the voice, not the branch. |

The caches the engine has are sound: `memory.rs` says each lasts one render, and nothing changes the set during one,
so none can go stale (`P3`). E1 and E2 are the same kind of cache and would live in the same place.

The real-time paths were searched for allocation and locks and are careful. The audio callback's buffers are made
when the stream opens (`src/backend/src/audio/player.rs:247`); the helper threads take a lock a place of the board
(`src/backend/src/engine/workers.rs:47`), which only the thread that claimed the place holds; the Mod Matrix's
`moved` (`src/backend/src/parts/synth/matrix/mod.rs:753`) is a plain loop over copied routes. The one lock the
sender takes on the way to the callback, `commands.lock()` at `audio/player.rs:88`, is documented as held by the
sender's thread alone. `stop_tag` and `stop_all` in the sender's engine collect keys into a new list, which happens
when playing stops, not while it plays.

## Boilerplate

| What | Where | Sites | Lines saved, about |
| --- | --- | --- | --- |
| Raising a refusal: `out_of_line(|| RenderError::Refused(named(ERR_X, &[(fill::K, v.into())])))` | engine, and once in `src/model/src/file/data.rs` | 35 | 150 to 200, with a `refused(template, fields)` helper |
| A setting read with a default: `get_written(X).and_then(Data::as_i64).unwrap_or(defaults::Y)` | `song.rs`, `setlist.rs` | about 20 | 40 to 60, with `Holder::whole_or` and its like |
| A getter for each kind of item, matching `Item` | `setlist.rs:359` to 446, 566 to 600 | 14 | 80 to 100, with typed sections |
| A part's setting written as a twelve-line static | `src/backend/src/parts/` | about 190 statics, 38 in one oscillator's file and 28 in one effect's | 1,000 to 1,500, with small constructors named for the kind of setting (a percent, a time, a choice) |
| A registry's `Entry`, `offered` and look-up | the five part kinds | 5 | 100 to 150 |
| A clip written out field by field | `clip.rs`, `clip_player.rs` | 3 | 30 |
| The same loop twice | `one_pass_length` and `played_once` (`realizer.rs:1069` to 1105); the passes' adding up in `play_passes` and `play_patterns` (`clip_player.rs:640` and 778); the search for a circle in `grab_source` and `followed_clip` (`realizer.rs:1118` and 1158) | 3 pairs | 60 |
| The scene's tempo, falling back to the song's | `realizer.rs:613`, 664; `clip_player.rs:522`, though `tempo_in` exists at `realizer.rs:123` | 3 | 15 |
| A track's place found by searching the names | `realizer.rs:642`, 732, 1404 | 3 | 15 |
| "This scene cannot be played" | `realizer.rs:824`, 878, 1645 | 3 | 15 |
| The grid's layout | `live.rs`, `midi.rs` | 2 | 40 |

## Organization

### Every file over 500 lines

| Crate | Files |
| --- | --- |
| engine | `realizer.rs` 1,870; `pattern_player.rs` 1,419; `generators/guitarify.rs` 920; `clip_player.rs` 883; `generators/chords.rs` 764 |
| names | `file_format.rs` 1,809; `words.rs` 583 |
| backend | `instrument/patch.rs` 1,087; `parts/synth/filters/mod.rs` 997; `parts/synth/matrix/mod.rs` 813; `parts/synth/modulators/mod.rs` 781; `parts/synth/envelopes/mod.rs` 777; `parts/effects/multitap/bucket_brigade.rs` 704; `engine/tests.rs` 670; `parts/synth/oscillators/mod.rs` 665; `parts/synth/oscillators/asheville/sound.rs` 658; `parts/effects/multitap/sound.rs` 653; `parts/synth/oscillators/asheville/mod.rs` 619; `parts/synth/modulators/snail/sound.rs` 587; `parts/effects/multitap/mod.rs` 535; `audio/player.rs` 528 |
| model | `objects/song.rs` 1,037; `schema/checking.rs` 953; `objects/pattern.rs` 868; `objects/setlist.rs` 754; `objects/edits.rs` 728; `file/data.rs` 640; `file/layout.rs` 528 |
| exporters | `live.rs` 780; `midi.rs` 732 |
| importers | `writing.rs` 675; `steps.rs` 645; `cutting.rs` 624; `voices.rs` 565; `reading.rs` 510 |
| strings | `texts/errors.rs` 569 |
| compare | `edits.rs` 817; `shots.rs` 672 |
| checks | `main.rs` 554 |

### How the largest would be split

- `src/engine/src/realizer.rs` holds six subjects. As a folder named for the Realizer: the Realizer itself and
  `realize`; the tempo ramps (lines 100 to 219); the grid's types (221 to 247); the chains and the generators'
  state (1212 to 1440); the deciding of Draws (789 to 1065); the runs and their offsets; and the estimates (1470 to
  1583 and 1801 to 1829).
- `src/engine/src/pattern_player.rs`: the step's values and how a pattern's rows become them (to line 430); the
  pass loop; chords and scales at a step (933 to 1084 and 1330 on); ties and sequences.
- `src/names/src/file_format.rs`: a file an object of the set file (the set, the song, the scene, the track, the
  pattern and its rows, the instrument and its sound, the generators), which is the order the file already has.
  `src/names/src/words.rs` should shrink as each word moves to the group it means; the Rust macro names the checks
  use belong to the checks.
- `src/backend/src/instrument/patch.rs`: the voice; the modular voice's parts; the drum; the patch and its voice
  loop; and the step that compiles a patch from a sound.
- `src/backend/src/parts/synth/filters/mod.rs`: what remains after each circuit takes its own settings and memory
  into its folder is the enum, the registry and the shared tests.
- The `mod.rs` of the matrix, the modulators and the envelopes are each half tests (the envelopes' tests start at
  line 370 of 777). The project's newest change puts a page's tests in a file beside it; the same would halve these.
- `src/model/src/objects/setlist.rs` holds the instrument's readers (lines 636 to 712), which want a file of
  their own; `src/model/src/file/data.rs` holds the `Data` type, the writing of a value the way the frozen answers
  write it, and the loading of YAML.
- `src/checks/src/main.rs` is the named-values check; every other check has its own file under `src/checks/src/`.

### Layering

The crates use only what their manifests name, and nothing read showed a lower crate reaching up. Two soft spots:
the engine's `tables.rs` holds chord shapes that are the model's business, and the names crate's `words.rs` is
where a constant goes when nobody has said what it means.

## Where the code goes against the project's own rules

| Rule | What | Where |
| --- | --- | --- |
| `S15` | Error texts typed in place. | `clip_player.rs:538`, 567, 710; `clip.rs:153`; `src/exporters/src/xml.rs:308`; `src/importers/src/reading.rs:111`, 121, 171; the `error:` fields of the schema tables; eleven `#[error("...")]` attributes in `src/backend/src/audio/player.rs`, `src/backend/src/fluid/mod.rs` and `src/backend/src/sender/coremidi.rs` |
| `S20` | An unknown generator kind falls through to the Arp. | `clip_player.rs:240` to 320 |
| `S13` | Closed sets kept as text or as places in an array; bare limits in the schema tables. | Kludge 1 and kludge 7 |
| `S13` | Numbers named several at once by a tuple (`let (bass, passed, treble, cut) = (100.0, 0.9, 8000.0, 0.01);`), which names them but reads as a way round the rule. | About 110 lines, most in the backend's tests (18 in `envelopes/mod.rs`, 14 in `filters/mod.rs`, 12 in `modulators/snail/sound.rs`, 10 in `oscillators/mod.rs`) |
| `S14` | A constant of one meaning used for another; lists retyped where the schema holds them. | Kludges 6 and 7 |
| `S16` | A template filled by replacing text in a local constant. | `clip_player.rs:43` to 46, 578 to 586 |
| `S5`, `S8` | Tuples standing for parameters; three or more values returned as a tuple. | Kludge 11 |
| `S28` | Three functions called `truthy` with two sets of rules, beside `Data::is_truthy`. | `pattern_player.rs:284`; `pattern.rs:51`; `src/model/src/file/data.rs:128` |
| `S3` | A timing allowance whose comment gives no measurement. | `play_pass` (`pattern_player.rs:558`); `sound_voice` (`patch.rs:534`) |
| `S21` | The patch names a filter's inner part and an oscillator type to seed them. | `patch.rs:273` to 284 |
| `RU4` | An `#[expect]` whose reason promises later work; files exempt from the formatter. | `clip_player.rs:670`; the schema tables |
| `RU12` | Paths written in full where a `use` belongs; a `use` inside a function; a `use` after an item. | `src/engine/src/units.rs`; `generators/mod.rs:26`; the schema tables |
| `RU13` | Names from the retired program. | The `Check` enum's variants in `settings.rs`; `ported_step` |
| `RU17` | Two comments stacked on one item, the first belonging to a function that moved away. | `realizer.rs:121`, 332, 651, 695, 1067, 1470; `pattern.rs:224`; `settings.rs:86`; `plugins.rs:7` |
| `RU17` | Comments naming files that no longer exist. | `filters/mod.rs` |
| `T22` | The test for an unregistered folder covers drums and effects only. | `registry.rs`; `effects/mod.rs:420` |
| `STYLE.md`, its opening | The named-values check passes over every test and the whole compare crate, though the rule says tests and tools are held alike. | `UNSEEN_PLACES` at `src/checks/src/main.rs:109` |

The last row may be an exemption the owner agreed; it is listed because the rule's text and the check disagree.

## What is fine

- Time is exact fractions from the file to the exporters, and the one place that rounds as the frozen answers do
  (`rounded`, `realizer.rs:130`) says why.
- `RenderError` and `Rendered` are small and used the same way everywhere.
- `Generator` is a closed enum whose two matches are in one file. Only how one is chosen is by text.
- The engine's caches last one render and say so.
- The voice loop in `patch.rs` allocates nothing, lifts what it can out of the loop, and reads an envelope only
  where something listens.
- The Mod Matrix is compiled once into plain routes with enums for its sources and destinations: the shape the
  engine's generators and Drift should have.
- The audio callback, the helper threads and the sender take no lock that another thread holds for long, and the
  callback's queues are lock-free.
- The parts are described as data, each in its folder with its names and texts, and the oscillators and envelopes
  are enums of their types.
- The exporters go through a small XML type and a MIDI track type; no format is typed as text.
- The math crate, the strings crate's `named` filling, and the layout of the checks, a file a check, need nothing.
- The safety checks were not touched by any proposal here.
