# The Constants Defined More Than Once

A review of every constant in the program, for those defined more than once with one meaning, read in the code (the
list of fixes for OTH-4).

## Summary

Main findings, from 9,390 constants scanned:

- **The octave's half steps**: 17 definitions under 7 names. One file (`tracker/src/screens/keyswitch_map_dialog.rs`) holds it under two names at once.
- **The highest MIDI value (127)**: 20 definitions under 14 names, over four real meanings (note, velocity, CC number, CC value). The "five names" are `MAX_MIDI_NUMBER`, `HIGHEST_NOTE`, `HIGHEST_PITCH` twice and `MIDI_TOP`.
- **Tracker and daemon contract**: 21 numbers are typed separately on each side (event kinds, controllers 102 to 106, tempo parts, records version). These are the riskiest duplicates.
- **Wrong-meaning aliases**: the tracker's port kinds are spelled from set-file constants while the daemon reads `wire::`; `DEFAULT_GROOVE` borrows a Mod Matrix source's "none".
- **Renaming constants**: 166 found; 92 go, 60 stay as real second meanings, 8 borrow the wrong meaning.
- **Unused model table constants**: about 120 (53 of 115 limits, 42 of 76 defaults), mostly stale synth copies.

Three decisions are needed first:

1. Where backend-shared numbers live; the backend cannot see the model or math crates. I recommend the names crate.
2. How one number serves several number types.
3. Whether `HALVES`, `PAIR` and `TWICE` count as one meaning each.

The model crate was being edited by other work during the review, so line numbers in `model/src/objects/` and `model/src/file/data.rs` have moved.

---

# OTH-4: constants of one meaning defined once

A review of every `const` and `static` in `src/` (all eleven crates, their tests, `src/development/checks` and `src/development/compare`).

All paths are under `/Users/michaeldehaan/Devel/llamatron/src/`; `tracker/src/page.rs:34` means `/Users/michaeldehaan/Devel/llamatron/src/tracker/src/page.rs`, line 34.

## How it was done, and its limits

- A scan found 9,390 constants: names 2,349, strings 2,535, tracker 1,800, backend 1,624, model 462, engine 192, checks 141, compare 112, importers 67, math 60, exporters 49.
- Three passes over that list:
  - (a) constants whose whole value is another constant's path (the renames);
  - (b) constants sharing a name and a value across files (560 groups);
  - (c) constants sharing a value under different names, numbers and texts both, matched against the central tables (`names/src/midi.rs`, `model/src/schema/tables/`, `model/src/fundamentals/tables/`, `engine/src/units.rs`).
- Each group proposed for joining had its uses read. Use lists come from a whole-word search of each file, so a use in a doc comment may be counted, and uses reached through `super::` from a sibling file may be missed.
- The model crate was being edited by other work while this was read: `model/src/objects/reading.rs` deleted; `setlist.rs`, `pattern.rs`, `named.rs`, `song.rs`, `mod.rs` and `model/src/file/data.rs` modified, uncommitted. Line numbers in those files moved between my own reads.
- The texts (2,535 in the strings crate, about 400 in the parts' `texts.rs`) were grouped by value and judged group by group, not pair by pair.
- The inner constants of `tracker/src/tables/keybindings.rs` (`EVERYWHERE`, `IN_HELP`, `IN_LEGEND`, repeated per class) are a table's rows by design (`S19`), not findings.

## Decisions needed before any step

-----------------------------------------------------
1. [Need To Choose An Option] Where a number shared by the backend and the other crates is defined. The backend's manifest names only the names and strings crates, so it cannot read the model's tables, the engine's units or the math crate. The octave, the highest MIDI numbers, middle C, a hundred percent, a minute's seconds and the tracker-to-daemon numbers are needed on both sides.
   - A. The names crate holds them: `names/src/midi.rs` for MIDI's numbers, `names/src/wire.rs` for the numbers the tracker and the daemon exchange, and a new module `names/src/units.rs` for the octave, percent and time units. The model's `schema/tables/midi.rs` and `fundamentals/tables/intervals.rs` then re-export or go.
   - B. The model's tables stay the home and the backend keeps one copy of each in `backend/src/dsp/mod.rs`. Two definitions of each remain.
   - C. The backend's manifest gains the math crate, and the units live there. This changes the layering (`RU9`).

   I recommend A: the names crate's own header says it exists so that every crate, the backend included, reads its names in one place, and `S14` already names it as the home.

-----------------------------------------------------
2. [Need To Choose An Option] How one number serves several number types. The octave is `i64` in the model, `usize` as an array length, `i128` in a pattern's data and `f64` in the synthesis.
   - A. One definition as an integer in the names crate; each crate that reckons in another type keeps exactly one derived constant of the same name in its own units file (`engine/src/units.rs`, `backend/src/dsp/mod.rs`), such as `pub const HALF_STEPS_PER_OCTAVE: f64 = units::HALF_STEPS_PER_OCTAVE as f64;`. `engine/src/units.rs:20` already does this for `DEFAULT_TEMPO`.
   - B. One definition and an `as` cast at every use.

   I recommend A: the value is typed once, the timing paths keep plain lines, and a cast of a constant costs nothing either way. Under A the derived constant is a conversion, not a rename, and keeps the one name.

-----------------------------------------------------
3. [Confirm?] The plain arithmetic names (`HALVES`, `PAIR`, `HALF`, `TWICE`, `TWO`, `SQUARED`; findings 4, 6, 8, 9 and 15) exist because `S13` asks a name of every 2. I read each as one meaning and propose one definition per crate family: the math crate's `number.rs` for model, engine, importers, exporters, tracker, compare and strings; `backend/src/dsp/mod.rs` for the backend. If the user sees `HALVES` in a page's layout and `HALVES` in a generator as different meanings, those five findings are dropped and the rest stands. I recommend joining.

## Part A: numbers defined more than once with one meaning

Ordered by how many definitions each joins. "Safe" means a pure rename: the same value reaches the same arithmetic, so every export is byte for byte the same.

-----------------------------------------------------
4. `HALVES` = 2, the two halves a thing is cut into: 22 definitions, one name.

   | Definition | Type |
   | --- | --- |
   | `strings/src/fill.rs:45`, `tracker/src/page.rs:34`, `tracker/src/text.rs:13` (pub), `tracker/src/screens/dialogs/mod.rs:48`, `tracker/src/screens/arrange/scene_view.rs:63`, `tracker/src/screens/arrange/arrange_page/mod.rs:84`, `tracker/src/screens/pattern/pattern_editor.rs:71`, `backend/src/dsp/spectrum.rs:14`, `backend/src/parts/synth/oscillators/tables.rs:24`, `backend/src/parts/synth/oscillators/acid/sound.rs:16`, `compare/src/main.rs:93` | `usize` |
   | `tracker/src/components/keyboard.rs:27`, `backend/src/daemon/mod.rs:50` | `i64` |
   | `engine/src/morph.rs:24`, `engine/src/shapes.rs:33`, `engine/src/generators/phrasing.rs:32`, `engine/src/generators/guitarify.rs:64`, `engine/src/generators/musician.rs:99` | `i128` |
   | `tracker/src/themes.rs:35`, `tracker/src/visualizers/piano_roll.rs:36`, `tracker/src/visualizers/mod.rs:35` (pub), `backend/src/parts/effects/bax/sound.rs:19` | `f64` |

   - One meaning: each divides by two to take a half or a middle. The tracker already shares two of them (`text::HALVES`, `visualizers::HALVES`) and still redefines them in seven files.
   - Define once: `math/src/number.rs` (`HALVES`, an integer, the engine's `i128` and the float derived per decision 2); the backend's four in `backend/src/dsp/mod.rs`.
   - Uses: every `HALVES` in the 22 files, by import.
   - Safe: pure rename. Three engine files are on the render's path; value and type at each use stay the same.

-----------------------------------------------------
5. The half steps of an octave = 12: 17 definitions, 7 names.

   | Definition | Name | Type | Uses |
   | --- | --- | --- | --- |
   | `model/src/fundamentals/tables/intervals.rs:7` | `HALF_STEPS_PER_OCTAVE` (pub) | `i64` | the one the model and engine import; re-exported at `engine/src/units.rs:7`, which eight tracker files import |
   | `model/src/fundamentals/tables/chord_shapes.rs:11` | `HALF_STEPS_PER_OCTAVE` (pub) | `i64` | none found |
   | `tracker/src/chord_text.rs:22` | `HALF_STEPS_PER_OCTAVE` | `i64` | 7 in the file |
   | `tracker/src/visualizers/color.rs:34` | `HALF_STEPS_PER_OCTAVE` | `i64` | 1 |
   | `tracker/src/visualizers/piano_roll.rs:34` | `HALF_STEPS_PER_OCTAVE` | `i64` | 2 (line 254 among them) |
   | `tracker/src/screens/dialogs/sound.rs:32` | `HALF_STEPS_PER_OCTAVE` | `i64` | 2 |
   | `tracker/src/screens/pattern/pattern_editor.rs:83` | `HALF_STEPS_PER_OCTAVE` | `i64` | 3 |
   | `tracker/src/realtime/preview.rs:46` | `HALF_STEPS_PER_OCTAVE` | `i64` | 2 |
   | `tracker/src/screens/keyswitch_map_dialog.rs:36` | `SEMITONES_AN_OCTAVE` | `i64` | lines 65, 73, 74; the same file imports `HALF_STEPS_PER_OCTAVE` at line 14 and uses it at 64, 291, 295 |
   | `importers/src/keys.rs:23` | `NOTES_AN_OCTAVE` | `usize` | lines 27, 30, 128, 129, 130, 149, 155, 156, 157 |
   | `importers/src/keys.rs:24` | `PITCH_CLASSES` | `i64` | lines 55, 77, 94, 151, 189, 190, 204, 220, 225 |
   | `importers/src/chord_naming.rs:18` | `OCTAVE` | `i64` | lines 85, 112, 187, 323, 360, 419, 422, 427 |
   | `compare/src/main.rs:90` | `PITCH_CLASSES` | `i64` | `compare/src/edits.rs:525`, `527` |
   | `model/src/objects/instrument_previews.rs:32` | `STEPS_IN_AN_OCTAVE` | `i128` | lines 92, 96, 100 |
   | `backend/src/dsp/mod.rs:22` | `SEMITONES_AN_OCTAVE` (pub) | `f64` | `instrument/patch.rs:1019`, `drums/mod.rs:161`, `parts/synth/oscillators/mod.rs:64`, `416`, `oscillators/pocket/sound.rs:116`, `oscillators/basic/sound.rs:56`, `low_pass_gate/sound.rs:236` |
   | `backend/src/engine/tests.rs:553` | `OCTAVE_UP` | `f64` | lines 571, 575, 607, 613 |
   | `tracker/tests/synth_controls.rs:294` | `OCTAVE_UP` | `i128` | line 286 |

   - One meaning: all are the count of half steps (or pitch classes, the same twelve) in an octave, used to take a pitch's octave or its place within one.
   - Stay apart, agreeing by chance: `backend/src/parts/synth/oscillators/tables.rs:60` `OCTAVE_BANDS` (how many band-limited tables), `tables.rs:217` `SID_DAC_BITS`, `model/src/schema/tables/limits.rs:63` `MAX_SCALE_LENGTH` and `:105` `MAX_TUNING` (limits), `model/src/fundamentals/tables/chord_shapes.rs:13` `OCTAVE` (a chord shape, a list), `backend/src/dsp/mod.rs:21` `OCTAVE` = 2.0 (a frequency ratio).
   - Define once: per decision 1, `names/src/units.rs` as `HALF_STEPS_PER_OCTAVE: i64`; the model's `intervals.rs` re-exports it or goes; the backend's `dsp/mod.rs` holds the one `f64` derived from it under the same name.
   - Safe: pure rename. The backend's uses are on the synthesis path; `12.0` stays `12.0`.

-----------------------------------------------------
6. `PAIR` = 2, the two items of a pair: 13 definitions, one name, all `usize`.
   - Definitions: `importers/src/cutting.rs:29`, `checks/src/import_groups.rs:37`, `tracker/src/text.rs:15`, `tracker/src/visualizers/spectrum.rs:26`, `tracker/src/screens/arrange/scene_view.rs:64`, `tracker/src/screens/pattern/pattern_editor.rs:72`, `backend/src/parts/synth/modulators/mod.rs:570`, `backend/src/parts/synth/envelopes/sid_adsr/sound.rs:15`, `backend/src/parts/effects/mod.rs:249`, `backend/src/dsp/mod.rs:192`, `model/src/objects/pattern.rs:48`, `engine/src/generators/phrasing.rs:33`, `engine/src/generators/musician.rs:100`.
   - One meaning: a window or chunk of two neighbors.
   - Define once: `math/src/number.rs`; the backend's four in `backend/src/dsp/mod.rs` (which already holds one); the checks crate, which depends only on names, keeps its own.
   - Safe: pure rename.

-----------------------------------------------------
7. A hundred percent = 100, by which a percentage becomes a share: 12 definitions, 2 names. And the percent that leaves a value unchanged: 5 definitions, 2 names.

   | Definition | Name | Type |
   | --- | --- | --- |
   | `engine/src/units.rs:10` | `PERCENT` (pub, documented as the one) | `i128` |
   | `engine/src/groove.rs:21` | `PERCENT` | `i128` |
   | `importers/src/cutting.rs:28`, `importers/src/writing.rs:56` | `PERCENT` | `i128` |
   | `tracker/src/sound_spec.rs:18`, `tracker/src/realtime/transport.rs:51` | `PERCENT` | `f64` |
   | `backend/src/parts/mod.rs:204`, `backend/src/parts/synth/oscillators/basic/sound.rs:19`, `backend/src/parts/synth/envelopes/adsr/sound.rs:15` | `PERCENT` | `f64` |
   | `backend/src/audio/player.rs:34` | `PERCENT` | `u64` |
   | `compare/src/headroom.rs:46` | `PERCENT` | `f64` |
   | `compare/src/headroom.rs:53` | `FULL_PERCENT` | `i128` |
   | `engine/src/shapes.rs:22`, `tracker/src/screens/arrange/details.rs:40`, `tracker/src/screens/set/instrument/mod.rs:77` | `UNCHANGED` | `i128`, `i64`, `i64` |
   | `tracker/src/screens/arrange/track_editor.rs:39`, `tracker/src/screens/generators/plugin_editor.rs:37` | `UNCHANGED_PERCENT` | `i64` |

   - One meaning for the first twelve: the divisor of a percentage. `engine/src/groove.rs` redefines the constant its own crate's `units.rs` documents as "named once".
   - One meaning for the last five: the percentage at which a velocity, a shape or a tempo is left as it is. The two meanings are tied, so `UNCHANGED_PERCENT` may be defined as `PERCENT`, but they keep two names.
   - Stay apart: `model/src/schema/tables/limits.rs:80` `MAX_PERCENT`, `:47` `MAX_DENSITY`, `:117` `MAX_LFO_DEPTH`, `:120` `MAX_ENVELOPE_AMOUNT`, `plugin_editor.rs:42` `MOST_DENSITY_PERCENT`, `backend/src/parts/synth/speeds.rs:23` `MOST_PERCENT`, `backend/src/parts/synth/matrix/slot.rs:14` `MOST_AMOUNT`, `engine/src/drift.rs:31` `CHANCE_PERCENT` (limits of settings, each its own); `model/.../defaults.rs:18` `KEYSWITCH_VELOCITY` and `tracker/src/realtime/preview.rs:45` `TRIAL_VELOCITY` (velocities); `tracker/src/history.rs:15` `HISTORY_DEPTH`; `backend/src/instrument/patch.rs:883` `CENTS_A_SEMITONE`.
   - `tracker/src/screens/set/instrument/mod.rs:74` `MAX_PERCENT` repeats the model's and shows no use in its own file; it goes, or its sibling files import the model's.
   - Define once: `PERCENT` in `names/src/units.rs` (decision 1), derived in `engine/src/units.rs` and `backend/src/dsp/mod.rs`; `UNCHANGED_PERCENT` in `engine/src/units.rs`, where the tracker's pages can read it.
   - Safe: pure rename.

-----------------------------------------------------
8. Twice = 2.0: 11 definitions, 2 names.
   - `TWICE`: `backend/src/drums/mod.rs:296`, `backend/src/dsp/mod.rs:43`, `backend/src/dsp/saturation.rs:19`, `backend/src/parts/synth/filters/ladder/sound.rs:41`, `filters/diode/sound.rs:31`, `oscillators/tables.rs:40`, `oscillators/asheville/sound.rs:39`, `math/src/mersenne_twister.rs:46`.
   - `TWO`: `math/src/number.rs:24` (`f64`), `math/src/rational.rs:26` (`i128`), `tracker/src/screens/title_card.rs:26` (`f64`).
   - Define once: the backend's seven as `dsp::TWICE` (line 43 already exists; make it the one); the math crate's as `number::TWO`, which `mersenne_twister.rs` and `title_card.rs` import.
   - Stay apart: `backend/src/dsp/mod.rs:21` `OCTAVE` = 2.0 (the frequency ratio of an octave); `JUMP` = 2.0 (see 24).
   - Safe: pure rename, on the synthesis path with the value unchanged.

-----------------------------------------------------
9. `HALF` = 0.5: 10 definitions.
   - Definitions: `backend/src/drums/mod.rs:57`, `backend/src/dsp/one_pole.rs:12`, `backend/src/dsp/oversample.rs:28`, `backend/src/parts/synth/envelopes/mod.rs:414`, `filters/diode/sound.rs:32`, `oscillators/asheville/sound.rs:37`, `oscillators/tables.rs:22`, `math/src/number.rs:23`, `tracker/src/visualizers/lava_lamp.rs:99`, `tracker/src/visualizers/plasma.rs:74`.
   - Define once: `backend/src/dsp/mod.rs` for the backend's seven; `number::HALF` (made public) for the tracker's two.
   - Stay apart: `HALF_CYCLE` (see 24); `importers/src/keys.rs:25` `SQUARE_ROOT` (a power); `TONE_LEVEL` (a test's level).
   - `ROUNDING` = 0.5 (`importers/src/steps.rs:18`, `model/src/objects/pattern.rs:49`) is one meaning between those two, the half added before truncating, and may join in the math crate under its own name.
   - Safe: pure rename.

-----------------------------------------------------
10. The highest MIDI data value = 127, in its four uses: 20 definitions, 14 names.

    `names/src/midi.rs:20` `DATA_TOP: u8 = 0x7F` is the byte. `model/src/schema/tables/midi.rs` names its four uses (`MAX_MIDI_NUMBER:8`, `MAX_VELOCITY:10`, `MAX_CC_NUMBER:12`, `MAX_CC_VALUE:14`). Those four are different meanings that MIDI ties to one byte, and they keep four names. Each is then defined again:

    | Meaning | Central | Defined again | Uses |
    | --- | --- | --- | --- |
    | highest note number | `MAX_MIDI_NUMBER` | `backend/src/sender/engine.rs:28` `HIGHEST_NOTE: u8` | line 279 |
    | | | `tracker/src/screens/arrange/scene_view.rs:57` `HIGHEST_PITCH: i64` | lines 387, 391 |
    | | | `tracker/src/visualizers/piano_roll.rs:33` `HIGHEST_PITCH: i64` | line 387 |
    | | | `tracker/src/screens/pattern/rows_view.rs:80` `MIDI_TOP: i64` | line 1630, a fallback for a row's highest value |
    | highest velocity | `MAX_VELOCITY` | `backend/src/engine/mod.rs:34` `VELOCITY_TOP: f64` | `engine/voices.rs:141`, `engine/tests.rs:649` |
    | | | `backend/src/drums/mod.rs:47` `VELOCITY_TOP: f64` | line 162 |
    | | | `backend/src/parts/synth/envelopes/mod.rs:36` `VELOCITY_TOP: f64` | lines 314, 733 |
    | | | `tracker/src/visualizers/mod.rs:42` `FULL_VELOCITY: f64` (pub) | `plasma.rs:182`, `lava_lamp.rs:174`, `spectrum.rs:115` |
    | | | `engine/src/generators/guitarify.rs:44` `FULL_VELOCITY: i64` | line 706, where `engine/src/timing.rs:200` and `:215` use `MAX_VELOCITY` for the same fallback |
    | | | `tracker/tests/synth_controls.rs:40` `MIDI_TOP: f64` | lines 199, 873 |
    | highest CC number | `MAX_CC_NUMBER` | `tracker/src/screens/set/instrument/mod.rs:95` `HIGHEST_CC: i64` | lines 103, 888 |
    | | | `backend/src/parts/synth/matrix/mod.rs:257` `HIGHEST_CONTROL: u8` | line 266 |
    | highest CC value | `MAX_CC_VALUE` (no use found) | `model/src/objects/setlist.rs` `HIGHEST_CONTROL_VALUE: i64` (line 721 at last read) | the pan's CC value a few lines above it |
    | | | `backend/src/instrument/patch.rs:268` `CONTROL_TOP: f64` | line 339 |
    | | | `backend/src/drums/mod.rs:69` `KNOB_TOP: f64` | lines 154, 340 |
    | | | `backend/src/parts/synth/oscillators/drum/mod.rs:55` `MOST_KNOB: i64` | line 63 |

    - The user's count of five names for the highest MIDI number matches the first block: `MAX_MIDI_NUMBER`, `HIGHEST_NOTE`, `HIGHEST_PITCH` (twice), `MIDI_TOP`.
    - Stay apart:
      - `DEFAULT_VELOCITY` = 127 (a default, finding 22).
      - `model/.../limits.rs:19` `MAX_DRIFT_VELOCITY`, `:43` `MAX_STEP_ACCENT`, `:116` `MAX_VELOCITY_THRESHOLD` (limits of settings; none has a use, finding 43).
      - `tracker/.../instrument/mod.rs:113` `MOST_INSTRUMENT_ACCENT` and `tracker/.../track_editor.rs:40` `MOST_TRACK_ACCENT` (limits of two settings; if the schema's descriptions hold them, the pages read them there).
      - `math/src/rational.rs:25` `LARGEST_SHIFT` (bits of an `i128`).
      - `backend/src/parts/synth/oscillators/mod.rs:71` `HIGHEST_PITCH` = 135.0 (the oscillators' safety limit).
    - Define once: per decision 1, the ten constants of `model/src/schema/tables/midi.rs` move to `names/src/midi.rs` under their present names, beside `DATA_TOP`; the model's file re-exports them or goes. The backend derives its `f64`s once in `dsp/mod.rs` (decision 2).
    - Imports that change if the model's file goes: `model/src/values/note.rs:16`, `model/src/objects/pattern_munges.rs:19`, `model/src/schema/checking.rs:18`, `model/tests/file_refusals.rs`; `engine/src/shapes.rs:15`, `sound.rs:11`, `pattern_player.rs:26`, `timing.rs:10`, `generators/guitarify.rs:20`, `chords.rs:22`, `parts.rs:9`; the tracker's `keyswitch_map_dialog.rs:16`, `track_editor.rs:18`, `instrument/mod.rs:38`, `whole_pattern.rs:19`.
    - Safe: pure rename. `envelopes/mod.rs:314` and `voices.rs:141` are on the synthesis path; the value is unchanged.

-----------------------------------------------------
11. The checks crate's shared words: 9 constants, 45 definitions.
    - `REPORTED` = 1: `checks/tests/lint_limits.rs:16`, `checks/src/lint_limits.rs:33`, `import_groups.rs:35`, `page_drawing.rs:61`, `retired_names.rs:44`, `touched_functions.rs:45`, `main.rs:75`.
    - `FAILED` = 2: `lint_limits.rs:34`, `import_groups.rs:38`, `page_drawing.rs:62`, `retired_names.rs:45`, `touched_functions.rs:46`, `main.rs:76`.
    - `RUST_SUFFIX` = ".rs": `import_groups.rs:24`, `page_drawing.rs:29`, `retired_names.rs:23`, `touched_functions.rs:30`, `main.rs:81`, and `backend/tests/no_part_names_another.rs:33`.
    - `SAMPLES` = "src/development/checks/tests/data/": `import_groups.rs:23`, `page_drawing.rs:28`, `retired_names.rs:22`, `touched_functions.rs:32`.
    - `UNREADABLE`: `import_groups.rs:33`, `page_drawing.rs:59`, `retired_names.rs:42`, `main.rs:69`.
    - `UNPARSED`: `import_groups.rs:34`, `page_drawing.rs:60`, `retired_names.rs:43`, `main.rs:70`.
    - `BUILT` = "/target/": `touched_functions.rs:31`, `main.rs:82`.
    - In its tests, `FLAGGED_MARK` = "// flagged" and `PLACE_SEPARATOR` = ':' (each in `checks/tests/named_values.rs`, `import_groups.rs`, `page_drawing.rs`, `retired_names.rs`, `touched_functions.rs`); `WIDGETS_FLAG` (`checks/tests/page_drawing.rs:17`, `checks/src/page_drawing.rs:27`).
    - Also `checks/src/main.rs:38` `WORD_JOINER` and `checks/src/lint_limits.rs:28` `PATH_SEPARATOR` repeat `names/src/characters.rs:17` and `:43`.
    - Define once: `checks/src/lib.rs` (it already holds `RUST_FOLDER`); the tests' two in one shared test-support module; the two characters from the names crate.
    - Safe: tools only. The exit codes are what `check_before_commit.sh` reads, so their values must not change.

-----------------------------------------------------
12. Middle C = MIDI note 60: 8 definitions, 2 names.
    - `f64`: `backend/src/instrument/patch.rs:44` (uses 302, 1019), `backend/src/drums/mod.rs:39` (161, 310), `backend/src/parts/synth/low_pass_gate/sound.rs:48` (236), `backend/src/engine/tests.rs:18` (6 uses), `backend/src/parts/synth/oscillators/asheville/sound.rs:512` (a test module's, 3 uses).
    - `i64`: `importers/src/voices.rs:23` (287, 293), `tracker/src/screens/arrange/scene_view.rs:58` (387, 389).
    - `backend/src/sender/mod.rs:166` `PITCH: u8` is a test's note and may stay a test's own.
    - Stay apart: `backend/src/instrument/patch.rs:57` `RECIPES_TUNED_AT`, `tracker/src/visualizers/piano_roll.rs:31` `START_CENTER`, the defaults and limits valued 60 in the model's tables, `SECONDS_A_MINUTE`.
    - Define once: `names/src/midi.rs` `MIDDLE_C: i64`, the backend's `f64` derived once in `dsp/mod.rs`.
    - Safe: pure rename; `patch.rs:1019` and `low_pass_gate/sound.rs:236` are on the synthesis path, value unchanged.

-----------------------------------------------------
13. A thousand milliseconds a second: 7 definitions, 2 names.
    - `MILLISECONDS`: `tracker/src/sound_spec.rs:17`, `tracker/src/realtime/transport.rs:37`, `backend/src/parts/mod.rs:205`, `backend/src/parts/effects/multitap/sound.rs:140`, `compare/src/headroom.rs:48`.
    - `MILLISECONDS_A_SECOND`: `backend/src/dsp/mod.rs:30` (pub), `backend/src/parts/synth/envelopes/mod.rs:413`.
    - Define once: `names/src/units.rs` `MILLISECONDS_A_SECOND`, beside `names/src/midi.rs:58` `MICROSECONDS_A_SECOND`, which moves with it; the backend uses its existing `dsp::MILLISECONDS_A_SECOND`.
    - Stay apart: `engine/src/units.rs` `TEMPO_DENOMINATOR` = 1000 (a rounding grain).
    - Safe: pure rename.

-----------------------------------------------------
14. The major scale's half steps `[0, 2, 4, 5, 7, 9, 11]`: 7 definitions, 4 names.
    - Definitions: `model/src/fundamentals/tables/scale_shapes.rs:7` `MAJOR` (the table); `importers/src/keys.rs:40` `MAJOR_STEPS`; `tracker/src/chord_text.rs:27` `SHAPE_WITHOUT_A_SCALE`; `tracker/src/screens/dialogs/sound.rs:30` `MAJOR_STEPS`; `tracker/src/screens/generators/plugin_editor.rs:1137` `MAJOR_SHAPE`; `tracker/src/screens/generators/chords_editor.rs:825` `MAJOR_SHAPE`; `engine/src/generators/chords.rs:49` `MAJOR_SHAPE`.
    - One meaning: the major scale, which each file falls back to or counts numerals along.
    - Three of them also carry a second meaning worth one shared name, "the scale a song without a scale is placed by" (`chord_text.rs:27`, `plugin_editor.rs:1137`, `engine/.../chords.rs:49`), with its companions `ROOT_WITHOUT_A_SCALE` = "C" (`chord_text.rs:26`) and `PLACED_SCALE_SIZE` = 7 (`chord_text.rs:28`, `engine/src/generators/chords.rs:48`).
    - Stay apart: `tracker/src/components/keyboard.rs:15` `WHITE_KEYS` (which keys are drawn white), `scale_shapes.rs:8` `IONIAN` (the table's own second row), `importers/src/keys.rs:41` `MINOR_STEPS`.
    - Define once: the model's `scale_shapes::MAJOR`, imported; the fallback scale as one public constant of the engine (`engine/src/generators/chords.rs`), which the tracker reads.
    - Safe for five. `engine/src/generators/chords.rs` is on the render's path; a slice replaces a slice of the same numbers, to be proved by the comparison.

-----------------------------------------------------
15. Squared = 2 as a power: 5 definitions, 2 names, all `i32`.
    - `SQUARED`: `backend/src/drums/mod.rs:290`, `backend/src/dsp/oversample.rs:32`, `backend/src/parts/effects/drive/sound.rs:33`.
    - `SQUARE`: `backend/src/dsp/blep.rs:46`, `tracker/src/screens/title_card.rs:27`.
    - Define once: `backend/src/dsp/mod.rs` `SQUARED`; the tracker's from the math crate.
    - Safe: pure rename.

-----------------------------------------------------
16. A minute's seconds = 60: 5 definitions, 2 names.
    - `SECONDS_A_MINUTE`: `backend/src/engine/mod.rs:41` (pub, `f64`), `engine/src/timing.rs:26` (`f64`), `tracker/src/realtime/transport.rs:54` (`f64`), `tracker/src/page.rs:25` (`i64`; lines 186, 187, 203).
    - `SECONDS_PER_MINUTE`: `tracker/src/realtime/row_clock.rs:12`.
    - With it, a whole note's quarter notes = 4 (6 definitions, 4 names): `tracker/src/realtime/transport.rs:53` `QUARTERS_A_WHOLE_NOTE`; `tracker/src/realtime/row_clock.rs:11` and `backend/src/parts/synth/speeds.rs:39` `QUARTERS_PER_WHOLE`; `tracker/tests/keyswitches.rs:51` `QUARTERS_A_WHOLE`; `exporters/src/live.rs:34` and `importers/src/reading.rs:17` `BEATS_A_WHOLE_NOTE`.
    - `engine/src/units.rs:22` `WHOLE_NOTE_SECONDS_AT_ONE` = 240 is their product and may be written as it.
    - Stay apart: `model/src/file/data.rs:44` `SIXTY` (the base of a sexagesimal number in a set file).
    - Define once: `names/src/units.rs` `SECONDS_A_MINUTE` and `QUARTERS_A_WHOLE_NOTE`, derived per decision 2.
    - Safe: pure rename; `engine/src/timing.rs` is on the render's path, value unchanged.

-----------------------------------------------------
17. The sample rate the tests play at = 48000: 6 definitions.
    - Shared one: `backend/src/dsp/testing.rs:11` `RATE: f64` (pub), with `:12` `SECOND: usize` and `:16` `TENTH_SECOND`.
    - Redefined at `backend/src/dsp/blep.rs:190` (`usize`), `backend/src/parts/effects/drive/sound.rs:262` (`usize`), `backend/src/parts/effects/multitap/sound.rs:467` (`f64`), `backend/src/parts/synth/filters/mod.rs:604` `WHOLE_RATE`, `tracker/tests/synth_controls.rs:28`.
    - `TENTH_SECOND` again at `backend/src/parts/synth/oscillators/mod.rs:461` and `oscillators/asheville/sound.rs:514`.
    - Define once: `backend/src/dsp/testing.rs`, which the backend's test modules import. The tracker's test cannot see a `cfg(test)` module of the backend and keeps its own.
    - Stay apart: `model/.../limits.rs:121` `MAX_HOLD_RATE`.
    - Safe: tests only.

-----------------------------------------------------
18. Hexadecimal and decimal bases: 7 definitions, 3 names.
    - `HEX_RADIX` = 16: `exporters/src/xml.rs:34`, `tracker/src/terminal.rs:34`, `tracker/src/svg.rs:34`; `model/src/file/data.rs:43` `HEXADECIMAL`.
    - `DECIMAL` = 10: `math/src/rational.rs:27` (`i128`), `model/src/file/data.rs:42`, `tracker/src/screens/arrange/scene_view.rs:65`.
    - A color's hex digits, one meaning in two files: `HEX_DIGITS` = 2 and `HEX_PLACES` = [0, 2, 4] at `tracker/src/terminal.rs:33`, `:35` and `tracker/src/svg.rs:33`, `:35`.
    - `FIRST_PRINTABLE` = 0x20 at `strings/src/fill.rs:40`, `model/src/file/data.rs:49`, `compare/src/main.rs:82`; `QUOTES` = 2 at `strings/src/fill.rs:39`, `model/src/file/data.rs:48`.
    - Define once: the two bases and `FIRST_PRINTABLE` in `names/src/characters.rs`; the color's hex digits in one of `terminal.rs` or `svg.rs`, or a small color module both use.
    - Safe: pure rename; `exporters/src/xml.rs` writes an export, value unchanged.

-----------------------------------------------------
19. The interval names in half steps: 14 definitions over 6 intervals. The engine's `units.rs:47` to `:56` is the one table.
    - `MINOR_THIRD` = 3: `tracker/src/screens/generators/plugin_editor.rs:46`, `chords_editor.rs:44`.
    - `MAJOR_THIRD` = 4: `plugin_editor.rs:47`, `compare/src/main.rs:91`, `engine/src/generators/auto_chord.rs:123` (a test module's).
    - `PERFECT_FIFTH` = 7: `plugin_editor.rs:49`; `auto_chord.rs:124` `FIFTH`; `tracker/tests/synth_controls.rs:42` `FIFTH` and `:295` `FIFTH_UP`.
    - `DIMINISHED_FIFTH` = 6: `plugin_editor.rs:48`, `chords_editor.rs:45`, and `tracker/src/heard_chords.rs:33` as `= TRITONE`.
    - `AUGMENTED_FIFTH` = 8: `plugin_editor.rs:50`, `chords_editor.rs:46`, `heard_chords.rs:34` as `= MINOR_SIXTH`.
    - `heard_chords.rs` shows the right shape: a diminished fifth is the tritone's interval under the name a chord's quality needs, a second meaning on one number.
    - Define once: `engine/src/units.rs` gains `DIMINISHED_FIFTH` and `AUGMENTED_FIFTH` beside `TRITONE` and `MINOR_SIXTH`; the three tracker files and compare import all five.
    - With them, a scale's third and fifth in scale steps: `THIRD_STEPS` = 2 and `FIFTH_STEPS` = 4 at `tracker/src/heard_chords.rs:38`, `:39` (`usize`) and `plugin_editor.rs:38`, `:39` (`i64`); and `ROMAN_NUMERALS` at `heard_chords.rs:31` and `plugin_editor.rs:1138` (pub). One definition each, in `heard_chords.rs` or the engine.
    - Stay apart: `checks/src/main.rs:67` `THIRD_PLACE` (an argument's place); the backend's `SECOND_HARMONIC`, `THIRD_HARMONIC`, `KICK_THIRD_DIVISOR`. `engine/src/generators/chords.rs:43` `THIRD_PLACE` = 2 and `:45` `FIFTH_PLACE` = 4 are the same idea as `THIRD_STEPS` and may join it.
    - Safe: pure rename; pages and tests only.

-----------------------------------------------------
20. The numbers the tracker and the daemon must agree on: 21 constants, 2 definitions each. These are the most important joins in this report: each pair is a contract typed on both sides, and a change to one side alone breaks playback without failing to build.

    | Meaning | Daemon | Tracker |
    | --- | --- | --- |
    | an event's kind for the built-in engine: `NOTE_ON` 0, `NOTE_OFF` 1, `ALL_OFF` 2, `SCENE_STARTED` 4, `CONTROL` 5, `TEMPO_COARSE` 6, `TEMPO_FINE` 7, `PLAY_STARTED` 8 | `backend/src/engine/mod.rs:43`, `:44`, `:47`, `:49`, `:51`, `:55`, `:56`, `:59` (pub) | `tracker/src/wav.rs:39`, `:40`, `:41`, `:42`, `:43`, `:46`, `:47`, `:49` |
    | the controllers no device is sent: `SCENE_STARTED` 102, `TEMPO_COARSE` 103, `TEMPO_FINE` 104, `PLAY_STARTED` 105, `PLAY_STOPPED` 106 | `backend/src/sender/outputs.rs:33`, `:35`, `:36`, `:38`, `:39` (`u8`) | `tracker/src/realtime/timeline.rs:25`, `:28`, `:33`, `:31`, `:32` (`i64`, pub) |
    | a tempo's two parts: `TEMPO_PART` 128, `TEMPO_TENTHS` 10 | `backend/src/engine/mod.rs:62`, `:63` (`f64`) | `tracker/src/realtime/timeline.rs:35`, `:34` (`i64`, `f64`) |
    | the records' version, 1 | `backend/src/sender/mod.rs:27` | `tracker/src/realtime/backend.rs:29` |
    | the built-in instruments of a port, 16 | `backend/src/sender/outputs.rs:40` (pub) | `tracker/src/realtime/transport.rs:32` |
    | a note off's velocity, 0 | `backend/src/sender/engine.rs:27` `NO_VELOCITY` | `tracker/src/realtime/timeline.rs:43` `NO_VELOCITY` |
    | decibels as an amplitude: `DECIBEL_BASE` 10, `DECIBELS_A_DECADE` 20 | `backend/src/dsp/mod.rs:25`, `:26` (pub) | `tracker/src/wav.rs:61`, `:62` |
    | stereo, 2 channels | `backend/src/audio/wav.rs:15` `CHANNELS`, `backend/src/engine/mod.rs:33` and `backend/src/fluid/mod.rs:28` `STEREO` | `tracker/src/wav.rs:55` `CHANNELS` |

    - The tracker's comments already point at the other side ("the backend's engine/mod.rs", "the backend's PLAY_STARTED"), which is the sign of a copy.
    - Define once: `names/src/wire.rs`, which already holds the texts of the same contract (`START`, `ADD`, `MIDI`), gains the numbers; both sides import, each casting to its own type once.
    - The tracker depends on the backend, so importing `llamatron_backend::engine::NOTE_ON` would also work, but `S14` and the existing `wire` module point to the names crate.
    - Safe: pure rename with casts; the WAV export in `tracker/src/wav.rs` sends the same numbers.

-----------------------------------------------------
21. MIDI's own bytes, defined in `names/src/midi.rs` and again elsewhere: 6 constants, 9 extra definitions.
    - `tracker/src/realtime/timeline.rs:19` to `:23` `NOTE_ON`, `NOTE_OFF`, `CONTROL_CHANGE`, `PROGRAM_CHANGE` (`i64`, pub) repeat `names/src/midi.rs:8` to `:11` (`u8`).
    - `backend/src/sender/outputs.rs:30`, `:31` and `backend/src/fluid/mod.rs:37`, `:38` `KIND_MASK`, `CHANNEL_MASK` repeat `names/src/midi.rs:18`, `:19` exactly. `fluid/mod.rs` imports six other names from `names::midi` three lines above its two copies.
    - `backend/src/fluid/mod.rs:27` `SEVEN_BITS` = 7 looks like `names/src/midi.rs:43` `DATA_BITS`; its use was not read.
    - Define once: `names/src/midi.rs`; the tracker's timeline keeps one cast or changes its event kind's type.
    - Safe: pure rename.

-----------------------------------------------------
22. General MIDI's channels: 12 definitions over 6 constants.
    - The drums' channel, 9 from 0: `exporters/src/midi.rs:38` (`u8`; line 552), `importers/src/reading.rs:14` (line 52), `tracker/src/realtime/transport.rs:38` (line 817), `tracker/src/realtime/preview.rs:33` (3 uses).
    - The melodic channels in turn: `exporters/src/midi.rs:40` (`u8`; 554), `tracker/src/realtime/transport.rs:39` (`i64`; 820).
    - A channel counted from 1: `CHANNEL_OFFSET` at `transport.rs:36` and `preview.rs:38`, the same number as `model/.../midi.rs:15` `MIN_CHANNEL`.
    - The first General MIDI sound: `MIN_GM_SOUND` at `transport.rs:40` (880) and `preview.rs:35` (679, 712, 792) repeat `model/src/schema/tables/limits.rs:39`.
    - The pan controller, 10: `exporters/src/midi.rs:242` and `tracker/src/realtime/timeline.rs:45`, with the same comment word for word.
    - The default velocity, 127: `model/src/schema/tables/defaults.rs:21` (pub), `importers/src/writing.rs:51` (124), `tracker/src/screens/set/instrument/mod.rs:75` (582, 592, 595).
    - One meaning each: `transport.rs:779` says a FluidSynth track "takes the channel the General MIDI export gives it", so the exporter's table and the player's must be one.
    - Define once: `DRUM_CHANNEL`, `MELODIC_CHANNELS` and `PAN_CONTROL` in `names/src/midi.rs`; `MIN_GM_SOUND` and `DEFAULT_VELOCITY` from the model's tables, imported.
    - Safe: pure rename; `exporters/src/midi.rs` writes an export with the same numbers.

-----------------------------------------------------
23. The model's limits and defaults, copied into pages and importers: 19 definitions over 12 constants.

    | The model's | Copied at |
    | --- | --- |
    | `limits.rs:66` `MAX_GATE` = 4 | `importers/src/steps.rs:20` (108), `importers/src/voices.rs:29` (526) as `MAX_GATE: i128`; `tracker/src/screens/pattern/rows_view.rs:78` (1289), `pattern_editor.rs:70` (788, 1040) as `MOST_GATE` |
    | `limits.rs:60`, `:61` `MIN_TEMPO_PERCENT`, `MAX_TEMPO_PERCENT` | `importers/src/writing.rs:52`, `:53` (224, 225, 525) |
    | `limits.rs:16` `MIN_RAMP_BARS` = 1 | `tracker/src/screens/arrange/scene_page.rs:49` (386, 388), `arrange_tabs.rs:31` (47, 186, 188) |
    | `defaults.rs:26` `DEFAULT_REPEAT` = 1 | `tracker/src/screens/arrange/details.rs:41` (419), `arrange_page/mod.rs:87` (183, 859) |
    | `limits.rs:57` and `values/tables/note.rs:40` `MAX_OCTAVE` = 10 (two in the model itself, with `MIN_OCTAVE` at `limits.rs:56` and `note.rs:39`) | `tracker/src/screens/pattern/rows_view.rs:77` `HIGHEST_OCTAVE` (830, 1216, 1365) |
    | `defaults.rs:11` `DEFAULT_OCTAVE` = 5 | `tracker/src/new_set.rs:19` (108), although line 20 derives `DEFAULT_DRUM_OCTAVE` from the model |
    | `defaults.rs:7` `DEFAULT_TEMPO` = 120 | `tracker/src/new_set.rs:25` `TEMPO`; `backend/src/engine/mod.rs:40` `FIRST_TEMPO` |
    | `defaults.rs:9` `DEFAULT_STEP_SIZE` = "1/16" | `tracker/src/new_set.rs:18` `STEP_SIZE` |
    | `defaults.rs:31` `DEFAULT_GROOVE_CELL_LENGTH` = "1/16" | `engine/src/groove.rs:22` `DEFAULT_CELL_LENGTH` |
    | `defaults.rs:28` `DEFAULT_DRAW_SLOT_COUNT` = 8 (no use found) | `tracker/src/screens/set/draws_page.rs:23` `DEFAULT_SLOT_COUNT` |
    | `names/src/file_format.rs:1120` `LIVE_OCTAVE_OFFSET` = 2 | `tracker/src/screens/pattern/pattern_editor.rs:75` (1089); `piano_roll.rs:13` imports the real one |
    | `names/src/file_format.rs:1063` `FLUIDSYNTH_DEVICE` | `importers/src/writing.rs:57` (384) |

    Also inside the tracker:
    - A new pattern's steps: `NEW_PATTERN_STEPS` = 16 at `tracker/src/screens/arrange/arrange_page/edits.rs:27` and `tracker/src/screens/pattern/patterns_edits.rs:32` (one meaning; `tracker/src/new_set.rs:26` `STEPS` is likely the same).
    - A new groove's cells: `NEW_GROOVE_CELLS` at `tracker/src/named_edits.rs:22` and `GROOVE_CELLS` at `tracker/src/screens/set/grooves_page.rs:25` (not confirmed as one).
    - The CC lanes of a track: `CC_LANES` = 4 at `engine/src/pattern_player.rs:248`, `importers/src/voices.rs:33`, `tracker/src/screens/arrange/track_editor.rs:68` (one meaning; the engine's goes public or moves to the model's limits).
    - A set file's suffixes: `SET_SUFFIXES` at `tracker/src/everywhere.rs:23` and `tracker/src/screens/set/open_page.rs:33`.
    - The smallest screen: `SMALL_WIDTH` and `SMALL_HEIGHT` at `tracker/src/app.rs:29`, `:30` (pub) and `compare/src/main.rs:79`, `:80`.
    - The uses a refusal lists: `MOST_USES_SHOWN` = 5 at `tracker/src/screens/list_page.rs:143` and `generators_page.rs:443`.

    - Stay apart: `model/.../defaults.rs:8` `FIRST_NUMBER` and `tracker/src/named_edits.rs:34` `FIRST_NUMBER` (to be read before joining), `PREVIEW_STEP_SIZE`, `PREVIEW_OCTAVE`, `REFERENCE_OCTAVE`, the test files' octaves.
    - Define once: the model's table, imported; the model's two `MAX_OCTAVE` become one.
    - Mostly safe. One is not a pure rename: the backend's `FIRST_TEMPO` = 120.0 is "the tempo a song is taken to play at until it says" inside the daemon, and the model's `DEFAULT_TEMPO` is the set's default. Joining them means a change to the set's default would change the daemon's starting tempo. I recommend leaving `FIRST_TEMPO` apart and saying so in its comment.

-----------------------------------------------------
24. Repeats inside the backend's parts and DSP: 13 constants, 31 definitions.
    - `TENTHS_A_CENT` = 10.0: `instrument/patch.rs:884`, `oscillators/asheville/sound.rs:251`, `oscillators/basic/sound.rs:18`.
    - `LOWEST_CUTOFF` = 20.0: `filters/mod.rs:47`, `filters/ladder/sound.rs:81`, `low_pass_gate/sound.rs:49`.
    - `HIGHEST_SHARE` = 0.45: `dsp/mod.rs:64` (pub), `drums/mod.rs:59`.
    - `MOST_STEP` = 0.45: `oscillators/mod.rs:47`, `oscillators/asheville/sound.rs:99`.
    - `COEFFICIENT_STEP` = 4: `filters/mod.rs:54`, `low_pass_gate/sound.rs:53`.
    - `STAGES` = 4: `filters/ladder/sound.rs:32` (pub), `diode/sound.rs:26`, `ota/sound.rs:11`.
    - `HALF_CYCLE` = 0.5 and `JUMP` = 2.0: `dsp/blep.rs:23`, `:24`, `parts/synth/modulators/mod.rs:35`, `:36`; `HALF_CYCLE` also `oscillators/sid/sound.rs:16`.
    - `TRIANGLE_SLOPE` = 4.0: `dsp/blep.rs:148`, `oscillators/tables.rs:35`.
    - `UNIFORM_VARIANCE_DIVISOR` = 3.0: `filters/ladder/sound.rs:43`, `oscillators/asheville/sound.rs:49`.
    - `DEFAULT_MEMORY` = 0.3: `low_pass_gate/sound.rs:35`, `envelopes/vactrol/sound.rs:16`.
    - `BITS_A_BYTE` = 8: `dsp/mod.rs:58`, and `names/src/wav.rs:27`, `math/src/sha512.rs:112`.
    - Test tolerances: `EXACT` = 1e-6 (`parts/synth/modulators/mod.rs:572`, `parts/effects/mod.rs:247`) and `CHUNK` = 128 (`engine/safety.rs:274`, `engine/tests.rs:20`).

    These need a reading by someone weighing `S21` and `S22`, because two parts sharing a number is sometimes the point and sometimes a chance:
    - One meaning, join in `backend/src/dsp/mod.rs`: `TENTHS_A_CENT`, `HIGHEST_SHARE` (already there), `HALF_CYCLE`, `JUMP`, `TRIANGLE_SLOPE` (the shape of a waveform, which `dsp/blep.rs` owns), `UNIFORM_VARIANCE_DIVISOR` (a statistical fact), `BITS_A_BYTE` (from `names/src/wav.rs`).
    - One meaning, join in the kind's own `mod.rs`: `LOWEST_CUTOFF` and `COEFFICIENT_STEP` (`filters/mod.rs`, if `S21` allows the gate to use the filters' file, else `dsp/`).
    - Agree in value, stay apart: `STAGES` (each filter's own circuit has four stages, `S22`); `DEFAULT_MEMORY` (two parts' own defaults); `MOST_STEP` and `HIGHEST_SHARE` across oscillators and drums unless their comments say one protection.
    - Safe where joined: pure rename on the synthesis path, values unchanged. The headroom tool should be run before and after, since `S3` asks a measurement of anything touching these functions.

-----------------------------------------------------
25. The sharp note names, a note's letters, and the root "C".
    - `tracker/src/realtime/preview.rs:47` `SHARP_NAMES: [&str; 12]` repeats `model/src/values/tables/note.rs:36` `SHARP_NAMES`, which `tracker/src/heard_chords.rs:17` and `tracker/src/chord_text.rs:13` already import.
    - A note's letters: `tracker/src/heard_chords.rs:30` `LETTERS` (chars) and `tracker/src/chord_text.rs:24` `LETTERS` = "CDEFGAB". One meaning in two types; `S18` favors the array.
    - The root "C": `tracker/src/chord_text.rs:26` `ROOT_WITHOUT_A_SCALE`, `tracker/src/named_edits.rs:33` `NEW_SCALE_ROOT`, `tracker/src/new_set.rs:23` `ROOT`, `model/src/objects/instrument_previews.rs:34` `PREVIEW_ROOT`, against `model/src/values/tables/note.rs:11` `C` (no use found). These are four meanings (a fallback, a new scale's, a new set's, a preview's) and stay apart, each written as `note::C`.
    - Safe: pure rename.

-----------------------------------------------------
26. Characters defined in `names/src/characters.rs` and again locally.
    - `SPACE` = ' ' (`characters.rs:9`) at `tracker/src/visualizers/piano_roll.rs:56`, `tracker/src/screens/title_card.rs:73`, `tracker/src/screens/arrange/scene_view.rs:74`.
    - `ELLIPSIS` (`characters.rs:61`) at `tracker/src/drawing.rs:15`.
    - `OPENING_BRACE` (`characters.rs:53`) as `FIELD_OPENING` at `tracker/tests/command_line.rs:13` and `strings/src/fill.rs:15`.
    - `FULL_BLOCK` = '█' at `tracker/src/forms/pattern_grid.rs:15` and `tracker/src/screens/arrange/grid.rs:234`.
    - `LINE_CHARACTER` = '─' at `piano_roll.rs:55` and `scene_view.rs:71`.
    - `SPACE` = " " as text at `tracker/src/drawing.rs:16`, `visualizers/picture.rs:20`, `visualizers/spectrum.rs:51`.
    - Stay apart: `INDENT` = "  " at `tracker/src/drawing.rs:17` and `model/src/file/writing.rs:18` (a page's indent and YAML's). `strings/src/fill.rs`'s template marks (`FIELD_OPENING`, `SIGN_ALWAYS`, ...) are the template language's own meanings.
    - Define once: the names crate's `characters`; the two drawing characters in `tracker/src/drawing.rs`, which already holds `RULE` and `BAR`.
    - Safe: pure rename.

-----------------------------------------------------
27. Pairs inside the tracker's pages, one meaning each, 2 to 5 definitions.
    - `LABEL_GAP` = 2 (5): `screens/import_dialog.rs:50`, `field_page.rs:32`, `arrange/scene_view.rs:143`, `pattern/rows_view.rs:74`, `pattern/pattern_editor.rs:69`.
    - `SIDES` = 2: `svg.rs:26`, `forms/drawing.rs:24`, `scene_view.rs:66`.
    - `CELL_WIDTH` = 5: `forms/pattern_grid.rs:20`, `screens/generators/step_row_editor.rs:19`, `screens/set/groove_editor.rs:28`.
    - `HEADING_LINES` = 2: `screens/list_page.rs:33`, `generators/generators_page.rs:39`, `pattern/patterns_page.rs:40`.
    - `TAB_ROW_LINES` = 3: `forms/drawing.rs:26`, `pattern/patterns_page.rs:72`.
    - `DIATONIC_NOTES` = 7: `chord_tones.rs:29`, `pattern/pattern_editor.rs:68`.
    - `SPELLING_OCTAVE` = 4: `set/scale_page.rs:33`, `pattern_editor.rs:85`.
    - The two piano rolls: `OTHER_LANE` = 5, `LOWEST_PITCH` = 0, `HIGHEST_PITCH` = 127 at `visualizers/piano_roll.rs:64`, `:32`, `:33` and `arrange/scene_view.rs:136`, `:56`, `:57`.
    - The plasma's and lava lamp's `SUPERSAMPLE`, `COLOR_STEP_SHIFT`, `MEAN_FALL_PER_SECOND`: `visualizers/plasma.rs:33`, `:34`, `:72`; `lava_lamp.rs:35`, `:36`, `:97`.
    - `COLUMNS`: `screens/generators/chain_editor.rs:26`, `generator_list_page.rs:27`.

    These are layout numbers:
    - `LABEL_GAP`, `HEADING_LINES`, `TAB_ROW_LINES` and `SIDES` are one convention of every page (`U2`) and join in `tracker/src/forms/drawing.rs`.
    - `CELL_WIDTH`, the two piano rolls' and the two visualizers' numbers join only if the user wants those things to stay alike when one changes; otherwise each is its component's own (`S22`).
    - Field ids such as `NAME` = 0 (seven pages), `SCALE` = 4, `GROOVE` = 5, `OK` = 0 are each page's own places and stay apart.
    - Safe: pure rename. Joining a layout number is a statement that two pages change together, which is the only behavior at stake.

## Part B: texts

"The texts above all": the strings crate was grouped by value. The rule applied: two texts are one meaning when they label the same thing in the same role; two labels that read alike on different things stay apart, since the user edits wording per place (`F6`).

-----------------------------------------------------
28. The same page names twice.
    - `strings/src/texts/legends.rs:169` to `:178` (`ARRANGE`, `DRAWS`, `GENERATORS`, `GROOVES`, `INSTRUMENTS`, `PATTERNS`, `SCALES`, `SONGS`, `WIZARD`) and `strings/src/texts/labels.rs:75` to `:83` hold the nine page names with the same names and values.
    - `EXPORT` at `legends.rs:163` and `labels.rs:117`.
    - One meaning: a page's name, in a legend and in a heading. Define once, in `labels.rs`, the legends' struct reading it.
    - Safe: pure rename; the screens' tests read the drawn text.

-----------------------------------------------------
29. A number shown plainly or signed, repeated per part.
    - `"{number}"` in 11 constants: `strings/src/texts/synths.rs:88` `MSG_NUMBER_SHOWN` and ten `..._UNIT` in `backend/src/parts/synth/oscillators/texts.rs:44`, `:70`, `:93`, `:98` and following.
    - `"{number:+}%"`: `strings/src/texts/synths.rs:79`, `backend/src/parts/synth/filters/texts.rs:18`, `modulators/texts.rs:72`.
    - `"{number:+d}"`: `strings/src/texts/marks.rs:111` `MSG_SIGNED_NUMBER`, `marks.rs:234` `MSG_SIGNED_NUMBER_SHOWN`, `envelopes/texts.rs:7`.
    - `"{number:+d} st"`: `marks.rs:233`, `oscillators/texts.rs:114`, `:135`.
    - `"every {number}"`: `marks.rs:238`, `oscillators/texts.rs:126`, `envelopes/texts.rs:40`.
    - `"{number}/15"`: `marks.rs:239`, `envelopes/texts.rs:17`, `:38`.
    - One meaning each: how a kind of value is shown. `S15` lets a part provide its own texts, but a unit's format is not a part's own wording.
    - Define once: the strings crate (`texts/marks.rs`), which the backend can read; each part's setting names the shared format. `marks.rs:111` and `:234` are two constants in one file for one format and join whatever else is decided.
    - Safe: pure rename.

-----------------------------------------------------
30. Texts repeated between the backend's parts.
    - The low pass gate's and the vactrol envelope's: `MSG_TRIGGER`, `MSG_TRIGGER_TIME`, `MSG_RESPONSE`, `MSG_MEMORY`, `MSG_AGE`, `MSG_STABILITY` at `backend/src/parts/synth/low_pass_gate/texts.rs:7`, `:8`, `:15`, `:16`, `:17`, `:18` and `backend/src/parts/synth/envelopes/texts.rs:19`, `:21`, `:22`, `:23`, `:24`, `:25`.
    - The filters' labels again in the gate: `MSG_RESONANCE`, `MSG_KEY_TRACK`, `MSG_MODE` at `filters/texts.rs:8`, `:10`, `:14` and `low_pass_gate/texts.rs:12`, `:14`, `:9`.
    - `MSG_DRIVE`, `MSG_OTA_NAME` at `filters/texts.rs:11`, `:28` and `amp/texts.rs:7`, `:12`.
    - `MSG_SHORT_ON`, `MSG_SHORT_SHAPE`, `MSG_SHORT_SPEED`, `MSG_SHORT_RATE` at `modulators/texts.rs:8`, `:12`, `:25`, `:31` and `oscillators/texts.rs:50`, `:37`, `:20`, `:22`.
    - One meaning for the first six: both parts model the same component and show its controls. The rest are the labels of the same control on different parts.
    - `S22` says only what several components truly share lives outside them, so this is the user's call per group. I recommend joining the six vactrol texts (and the five `Setting` tables of finding 46) in a place both parts use, and leaving the one-word labels (`Mode`, `Drive`, `Rate`) with each part.
    - Safe: pure rename.

-----------------------------------------------------
31. Separators and joins in the strings crate, the largest value groups.
    - `" "` in 20 constants, `", "` in 13, `"  "` in 9 (`texts/marks.rs`, `printing.rs`, `importing.rs`, `messages.rs`, `song_wizard.rs`, `reprs.rs`).
    - `"(none)"` in 6: `texts/marks.rs:8` `MSG_NONE_SHOWN`, `plugin_texts/guitarify.rs:26`, `texts/synths.rs:62`, `:97`, `texts/song_wizard.rs:143`, `backend/src/parts/synth/filters/texts.rs:30`.
    - `"off"` shown in 5: `texts/synths.rs:84`, `:96`, `texts/marks.rs:169`, `:208`, `backend/.../modulators/texts.rs:64`.
    - `"1 bar"` and `"{bars} bars"` in 4 and 3: `texts/printing.rs:15`, `:16`, `song_wizard.rs:135`, `:224`, `:223`, `marks.rs:76`, `:75`.
    - The gauge blocks `"█"` and `"░"`: `texts/synths.rs:69`, `:72`, `song_wizard.rs:193`, `:194`, `marks.rs:150`, `:155`, `:258`.

    Judged:
    - `W4` fixes "(none)" as what every empty field shows, so the six are one meaning and join as `MSG_NONE_SHOWN`.
    - "1 bar" and "{bars} bars" are one meaning (a count of bars shown) and join as `MSG_ONE_BAR` and `MSG_BARS`.
    - The full and empty gauge cells of the sound page and the wizard are one meaning (`G5`).
    - The list join `", "` is one meaning in at least `MSG_LIST_JOIN`, `MSG_NAMES_JOIN`, `MSG_PATHS_JOIN`, `MSG_NUMERALS_JOIN` (`W2`).
    - The single spaces and the "off" labels are separate places' wording and stay apart unless the user wants one.
    - Safe: pure rename. A later wording change to one place then changes all, which is the point and the risk.

-----------------------------------------------------
32. Error templates with one wording.
    - `"{name} must be an integer from {lowest} to {highest}, got {value!r}"` in 7: `strings/src/texts/errors.rs:24`, `:82`, `:115`, `:118`, `:133`, `:160`, `:236`.
    - `"{name} must be one of: {choices}, got {value!r}"` in 4: `errors.rs:81`, `:88`, `:117`, `:519`.
    - `"an octave must be an integer from {lowest} to {highest}, got ..."` in 2: `errors.rs:80`, `:259`.
    - One meaning each: `W2` gives the shape once, and every one takes `{name}`.
    - Define once: `ERR_BAD_VALUE` (`errors.rs:160`) and `ERR_NOT_A_CHOICE` (`errors.rs:81`); the others go and their raisers pass the name.
    - Not a pure rename for the tests: a test that names `ERR_BAD_SHAPE_PERCENT` changes its constant, though the raised text is the same. No export changes.

-----------------------------------------------------
33. Texts that repeat a names-crate word and stay apart.
    - `strings/src/texts/legends.rs` holds key labels and legend words (`A` to `G`, `PERIOD`, `SLASH`, `MOVE`, `COPY`, `DELETE`, `RENAME`, `SORT`, `OPEN`, `CLOSE`, `START`, `MUTE`, `SOLO`) with the same values as `names/src/keys.rs`, `words.rs`, `wire.rs` and `file_format.rs`. A legend's word "open", the wire's message "open" and the file's value "open" are three meanings and stay apart.
    - The same holds inside the names crate, where one spelling stands in up to six modules (`ACCENT`, `DRUM`, `NAME`, `OFF`, `VELOCITY`, `DOWN` six times each across `spec.rs`, `fill.rs`, `file_format.rs`, `words.rs`, `keys.rs`, `wire.rs`): a set file's key, a sound spec's key, a template's field and a wire message differ by their module.
    - Not read here: `names/src/words.rs` repeats words that `spec.rs` or `file_format.rs` already hold, perhaps in the same sense (`NONE`, `MIDI`, `AMP`, `HIGH`, `LOW`, `ON`, `SHORT`, `STRIKE`, `HELD`). Each needs its uses read before it is called a duplicate.

## Part C: local constants that only give another constant a shorter name

166 constants have another constant's path as their whole value. Each was sorted into one of three kinds; the three lists below name about 160 of them, and the rest were not sorted.

-----------------------------------------------------
34. Go: the constant adds no meaning, only a shorter or local name. 92 constants. The use changes to the full name, imported once. "Uses" are lines in the same file unless a file is named.

    | File | Constants (line: name = target; uses) |
    | --- | --- |
    | `backend/src/protocol/mod.rs` | 28 to 41: `READY`, `FAILED`, `LOAD`, `STATISTICS`, `RENDERED`, `INSTRUMENT`, `NOTES`, `SILENCE`, `CLOSE`, `RENDER`, `SOUNDFONT`, `SOUNDFONT_READY`, `MIDI`, `FORGET_MIDI`, each `= wire::` the same name (pub). Uses: `backend/src/daemon/mod.rs:186`, `216`, `232`, `283`, `284`, `295`, `314`, `318`, `324`, `336`, `372`, `378`; `backend/src/daemon/sending.rs:230`, `243`, `270`; `backend/src/protocol/mod.rs:118`; `tracker/src/realtime/backend.rs:140`, `197`, `279`, `291`, `414`. `STATISTICS` and `FORGET_MIDI` show no use. |
    | `backend/src/daemon/sending.rs` | 39 to 51: `OPEN`, `START`, `ADD`, `FORGET`, `STOP_TAG`, `STOP_ALL`, `SILENCE`, `SOUNDS`, `CLOSED` (pub) and `MIDI`, `BUILT_IN`, `FLUIDSYNTH`, `IMMEDIATE`, each `= wire::` the same name. Uses: lines 70, 97, 101, 116, 135, 139, 208, 217, 306, 307, 313, 317, 318, 319, 320, 345, 373, 423; `tracker/src/realtime/backend.rs:188`, `227`, `262`, `279`, `369`, `377`, `385`, `389`. `SILENCE` is aliased in both backend files. |
    | `tracker/src/realtime/backend.rs` | 25 `MIDI = file_format::InstrumentKind::MIDI`, 26 `BUILT_IN = file_format::TrackSetting::BUILT_IN`, 27 `FLUIDSYNTH = words::FLUIDSYNTH` (pub). Uses: line 313; `tracker/src/realtime/transport.rs:23`, `692`, `699`, `705`. See finding 37: these name the wrong meaning. |
    | `tracker/src/realtime/transport.rs` | 35 `BUILT_IN_KIND = TrackSetting::BUILT_IN` (751) |
    | `tracker/src/realtime/preview.rs` | 40 `CLIP_RESTART = file_format::LiveResponsiveness::CLIP_RESTART` (603); 50 `MIDI_KIND = file_format::InstrumentKind::MIDI` (206, 207) |
    | `tracker/src/wav.rs` | 50 `BUILT_IN = TrackSetting::BUILT_IN` (119, 212) |
    | `tracker/src/screens/set/instrument/mod.rs` | 73 `UNIPOLAR = spec::UNIPOLAR`; 79 `MIDI` (85, 312, 430, 718, 757); 80 `BUILT_IN` (425, 741, 755); 82 `OFF = spec::OFF` (85, 424, 754); 83 `FLUIDSYNTH` (85, 429, 756); 84 `LLAMASYNTH` (85, 425, 627, 755); 87 `NORMAL = file_format::InstrumentRole::NORMAL` (460, 738, 744); 88 `PERCUSSION = spec::PERCUSSION` (460, 697, 738, 742); 89 `ARPEGGIO = spec::ARPEGGIO` (373, 414, 883); 246 `DISCONNECT_AMP`, 247 `DISCONNECT_FILTER` (`= spec::` the same name). Those with no use in `mod.rs` are read by the folder's other files through `super::`, which also change. |
    | `tracker/src/named_edits.rs` | 24 `TRACKS` (pub; 40, 471, 491, 520, 614, 704, 707, 725, 736), 25 `SONGS` (480, 524, 528, 534, 636, 705, 731), 26 `GROOVES` (54, 493, 508, 674), 27 `INSTRUMENTS` (165, 169, 190, 194, 597, 629, 632), 28 `CHAINS` (72, 86, 680), 29 `PATTERNS` (232, 238, 254, 278, 319, 357, 407, 441, 744, 767), each `= Section::` the same name |
    | `tracker/src/screens/pattern/rows_view.rs` | 41 `BASICS`, 43 `TIMING`, 45 `ADVANCED`, 47 `DRAW_APPLY`, 48 `STOP_WHEN`, 49 `RESTART_WHEN`, 50 `MUTE_WHEN` (`= words::` the same name), 46 `CC = TrackSetting::CC` (all pub). Uses: lines 52 to 63, 165, 176, 178, 184, 189, 190, 191, 220, 415. |
    | `tracker/src/screens/pattern/whole_pattern.rs` | 35 `TOP = words::TOP` (pub; 434, 563; `pattern_editor.rs:1480`) |
    | `tracker/src/screens/field_page.rs` | 140 `SPACE = words::SPACE` (969), 141 `ENTER = words::ENTER` (850, 967, 969, 972) |
    | `tracker/src/screens/generators/guitar_bar_editor.rs` | 31 `NOTHING = file_format::Stroke::NOTHING` (273) |
    | `tracker/src/tables/choices.rs` | 663 `PLAYS_PITCHES = words::PLAYS_PITCHES` (pub; `tracker/src/tables/generator_views.rs:648`, `740`; `plugin_editor.rs:448`) |
    | `tracker/src/visualizers/plasma.rs`, `lava_lamp.rs` | 204 and 270: the inner `const OPTION: &'static str = OPTION;` repeats the file's own `OPTION` as a trait's constant. It goes if the trait's constant is set to the `words::` name directly. |
    | `model/src/objects/pattern.rs` | 357 `TIE = Row::TIE` (198, 244, 422, 425), 358 `VELOCITY = Row::VELOCITY` (662) (line numbers moving) |
    | `model/src/file/migrations.rs` | 11 `VERSION = SetlistSetting::VERSION` (42) |
    | `engine/src/shapes.rs` | 36 `DENSITY`, 37 `SWELL`, 38 `ARTICULATE` (`= file_format::Shape::` the same name, pub). Uses: 40, 41; `engine/src/clip_player.rs:36`, `37`, `401`, `440`, `441`, `442`; `tracker/src/screens/generators/plugin_editor.rs:645`, `646`. |
    | `engine/src/morph.rs` | 19 `LEFT = words::LEFT` (40; `tracker/src/screens/arrange/clip_page.rs:1025`), 20 `RIGHT = words::RIGHT` (41) (pub) |
    | `engine/src/generators/chords.rs` | 38 `MODE = file_format::PartSetting::MODE` (pub; 83, 242; `tracker/src/tables/generator_views.rs:283`, `590`; `engine/src/clip_player.rs:269`; `engine/src/generators/guitarify.rs:900`), 39 `CHORDS_FROM = words::CHORDS_FROM` (pub; 95; `generator_views.rs:211`, `645`; `clip_player.rs:326`) |
    | `engine/src/generators/auto_chord.rs` | 22 `FROM_SCALE = words::FROM_SCALE` (pub; 156; `engine/src/generators/chords.rs:30`, `222`) |
    | `backend/tests/no_part_names_another.rs` | 40 `WORD_JOINER = characters::WORD_JOINER` (142) |
    | `backend/src/parts/effects/mod.rs` | 261 the inner `RATE = testing::RATE` (258, 286, 289, 360) |
    | `compare/src/edits.rs` | 288 `ADDED = words::ADDED` (154, 155, 160, 161, 268, 280) |

    Safe: every one is a pure rename. `engine/src/shapes.rs`, `chords.rs` and `auto_chord.rs` are on the render's path; the text compared is the same text.

-----------------------------------------------------
35. Stay: the constant gives a second meaning to a value on purpose, which `S14` asks for. 60 constants.
    - A default named for what it defaults: `model/src/schema/tables/defaults.rs:13` `DEFAULT_OCTAVE_LABELS`, `:14` `DEFAULT_FOLLOW_ACTION`, `:33` `DEFAULT_LIVE_RESPONSIVENESS`; `backend/src/parts/synth/speeds.rs:19` `DEFAULT_SPEED`, `:22` `AUDIO_SPEED`.
    - A role in a table or a design:
      - `tracker/src/drawing.rs:33` to `:57`. `CHORD_NOTE`, `READ_HEAD`, `DETAILS_DIVIDER`, `GRID_FRAME`, `PLAYING_SCENE`, `DETAILS_LOCKED`, `DETAILS_STOCK` name what a color is for and stay; `BOLD`, `DIM`, `REVERSE` are plain renames inside a style struct and could go.
      - `tracker/src/forms/drawing.rs:21` `TABLE_CELL_GAP`, `:22` `COLUMN_GAP`, `:25` `INSET`.
      - `tracker/src/heard_chords.rs:33` `DIMINISHED_FIFTH`, `:34` `AUGMENTED_FIFTH` (finding 19).
      - `tracker/src/screens/keyswitch_map_dialog.rs:40` `BUTTONS_PLACE`; `tracker/src/realtime/player.rs:32` `WINDOW_SECONDS`; `backend/src/sender/mod.rs:32` `TAG_AT`; `engine/src/shapes.rs:29` `ACCENTED`; `engine/src/realizer.rs:1697` `STOP_REGISTER_ROW`, `:1698` `RESTART_REGISTER_ROW`.
      - `backend/src/parts/synth/oscillators/mod.rs:319` `PHASE_MIX` and `backend/src/parts/effects/bitcrush/sound.rs:20` `DITHER_SEED` (two uses of one mixing constant).
      - `backend/src/parts/synth/oscillators/mod.rs:351` `OWN_OSCILLATORS` and `:353` `MOST_OSCILLATORS` (two meanings on one count, though naming `asheville` outside its folder is `S21`'s business).
      - `model/src/file/layout.rs:17` to `:19` `OBJECT_CHAINS`, `OBJECT_SCENE_TRACKS`, `OBJECT_CHAIN_STEPS`.
    - Each plugin's or visualizer's own entry under one shared name, which a table walks:
      - `strings/src/plugin_texts/*.rs` `MSG_KIND_WORD`, `MSG_CAPTION_WORD`, `MSG_CHANGED_WORD` (20 constants in `drift.rs`, `phrasing.rs`, `hocket.rs`, `shapes.rs`, `guitarify.rs`, `chords.rs`, `arp.rs`, `musician.rs`, `timing.rs`, lines 10 to 12), read by `tracker/src/screens/generators/plugin_editor.rs:69` to `:76` and `tracker/src/history.rs:132` to `:139`.
      - `tracker/src/visualizers/*.rs` `OPTION`: `plasma.rs:31`, `piano_roll.rs:22`, `cycle.rs:18`, `lava_lamp.rs:32`, `spectrum.rs:19`.
    - A test's or a tool's scenario value: `compare/src/shots.rs:523` `TEXT_ELEMENT`, `:524` `LINE_PLACE`; `compare/src/players.rs:260` `LIVE_EDIT_SCENE`; `compare/src/explore.rs:106` `ANY_PLACE`; `compare/src/edits.rs:292` `EDITED_DIRECTION`, `:293` `EDITED_GROUP`; `checks/src/lib.rs:15` `RUST_FOLDER`; `checks/src/main.rs:112` `FORMAT_SHOWN`.
    - A part's own word for "none": `backend/src/parts/synth/filters/mod.rs:60` `NO_FILTER`, `backend/src/parts/synth/envelopes/mod.rs:167` `OFF`, `backend/src/parts/effects/mod.rs:60` `EMPTY` (all `= spec::NONE`).
    - The instrument page's and the guitar bar editor's roles: `tracker/src/screens/set/instrument/mod.rs:249` `NO_ENVELOPE`, `:244` `AMP_ENVELOPE`, `:245` `FILTER_ENVELOPE`, `:166` `FILTER_PART`, `:92` `CONTROL_PREFIX`, `:93` `MIDI_CC_CHOICE`; `tracker/src/screens/generators/guitar_bar_editor.rs:25` `KIND`, `:26` `SECTION`.
    - `model/src/file/layout.rs:528` `CHAIN_LISTS` shows no use and goes as unused.

-----------------------------------------------------
36. Wrong: the alias borrows a constant of another meaning because its value agreed. 8 constants. These are the opposite of a duplicate, a missing definition, and each should get its own.
    - `model/src/schema/tables/defaults.rs:32` `DEFAULT_GROOVE = file_format::MatrixSource::NONE`: a set's default groove takes its text from a Mod Matrix source. Used at `tracker/src/uses.rs:79`, `tracker/src/scene_notes.rs:293`, `tracker/src/screens/set/song_page.rs:114`, `353`, `433`, `engine/src/realizer.rs:453`. It should name the groove's own "none".
    - `strings/src/plugin_texts/guitarify.rs:19`, `:20` `MSG_DOWN`, `MSG_UP = file_format::ChipDirection::DOWN`, `UP`: a strum's shown direction takes its text from a chip envelope's direction. Also `:25` `MSG_OPEN_POSITION = file_format::PartSetting::OPEN` and `:29` `MSG_EVERY_STRING = words::ALL`. Shown texts are template constants of their own (`S15`), which the user edits; an edit to the borrowed name would change a file's key.
    - `compare/src/edits.rs:786` `SHOT_TITLE = file_format::OctaveLabels::LLAMATRON`: a screenshot's title takes the program's name from an octave-label choice.
    - `tracker/src/realtime/backend.rs:25` to `:27`: finding 37.
    - Safe: each keeps its value; no export changes. These are fixes of meaning, not renames, listed apart so that nobody "joins" them the wrong way.

-----------------------------------------------------
37. The tracker's port kinds name the wrong constants.
    - `tracker/src/realtime/backend.rs:25` to `:27` define the kinds of port the sender opens as `file_format::InstrumentKind::MIDI`, `file_format::TrackSetting::BUILT_IN` and `words::FLUIDSYNTH`.
    - The daemon reads the same three from `names/src/wire.rs:32`, `:9`, `:22` (`wire::MIDI`, `wire::BUILT_IN`, `wire::FLUIDSYNTH`, through its own aliases at `backend/src/daemon/sending.rs:48` to `:50`).
    - The values agree today ("midi", "built_in", "fluidsynth"), so it works. But the two sides of one message are spelled from different constants, and a rename of the set file's instrument kind would silently break the wire.
    - Fix: the tracker's uses (`tracker/src/realtime/backend.rs:313`, `tracker/src/realtime/transport.rs:692`, `699`, `705`) name `wire::` directly.
    - Safe: same values.

## Part D: constants whose values agree by chance, which stay apart

Named here so that a later pass does not join them.

-----------------------------------------------------
38. Valued 12 without being an octave: `tracker/src/forms/gauges.rs:13` `GAUGE_CELLS`, `tracker/src/keyswitches.rs:19` `KEYSWITCH_NOTE_WIDTH`, `names/src/wav.rs:21` `RATE_AT`, `backend/src/dsp/oversample.rs:97` `SIDE_TAPS`, `backend/src/engine/safety.rs:34` `MOST_TURNED_DOWN_DB`, `engine/src/generators/musician.rs:91`, `:94`.
    The four dialogs' `SHOWN_CHOICES`, `SHOWN_PICKS`, `SHOWN_ROWS`, `SHOWN_SOUNDS` (`tracker/src/screens/dialogs/mod.rs:52`, `pick_many.rs:22`, `grouped_choice_dialog.rs:22`, `dialogs/sound.rs:23`) may be one meaning, how many rows a picker shows, and are worth asking the user about.

-----------------------------------------------------
39. Valued 16.
    - The step denominators are close to one meaning (a sixteenth note as the default step) and should be read against `defaults.rs:9` `DEFAULT_STEP_SIZE` = "1/16" before deciding: `tracker/src/screens/pattern/rows_view.rs:79` `DEFAULT_STEP_DIVISOR`, `model/src/objects/setlist.rs` `FALLBACK_STEP_DENOMINATOR`, `compare/src/main.rs:87` `SIXTEENTH`, `compare/src/tour.rs:141` `DIVIDED_STEP_PARTS`.
    - Their own: `model/.../midi.rs:16` `MAX_CHANNEL`, `limits.rs:34`, `:69`, `:84`, `names/src/wav.rs:28` `PCM_BITS`, `math/src/sha512.rs:108`, `compare/src/main.rs:60` `CHANNELS`.
    - The bit depths in `backend/src/parts/effects/bitcrush/` (`mod.rs:17` `MAX_BITS`, `sound.rs:14` `MOST_CRUSHED_BITS`, `sound.rs:17` `DEFAULT_BITS`) are three constants of one part that may be two meanings, most and default.

-----------------------------------------------------
40. Valued 128.
    - `backend/src/instrument/patch.rs:267` `CONTROL_COUNT` (how many CC numbers there are; it is `MAX_CC_NUMBER + 1` and may be written so).
    - `model/.../limits.rs:40` `MAX_GM_SOUND`; `math/src/sha512.rs:107`.
    - The audio chunk sizes: `backend/src/daemon/mod.rs:33` `OFFLINE_CHUNK`, `compare/src/headroom.rs:30` `BLOCK_FRAMES`, `backend/src/daemon/sending.rs:52` `DEFAULT_BLOCK`.
    - `engine/src/timing.rs:29` `GLIDE_OVERLAP_PARTS` and `engine/src/generators/timing.rs:22` `DEFAULT_GLIDE_DIVISOR` look like one meaning in the engine and should be read together.

-----------------------------------------------------
41. Valued 64.
    - The middle of a CC's range in three roles: `model/.../defaults.rs:44` `DEFAULT_KNOB` (no use found), `backend/src/drums/mod.rs:41` `MIDDLE_KNOB`, `tracker/src/realtime/preview.rs:37` `MIDDLE_PAN`. One could be derived from `MAX_CC_VALUE`; none is a duplicate of another.
    - `exporters/src/midi.rs:37` `NOTE_OFF_VELOCITY`, `importers/src/cutting.rs:25` `FINEST_DENOMINATOR`.
    - The slide steps `(1, 64)` at `importers/src/steps.rs:418` and `exporters/src/midi.rs:45` `SLIDE_STEP`: same name and value, an importer and an exporter of the same thing. Likely one meaning; neither was read.

-----------------------------------------------------
42. The backend's defaults against the model's unused ones.
    - `backend/src/parts/synth/filters/mod.rs:44` `DEFAULT_CUTOFF_HERTZ` and `model/.../defaults.rs:53` `DEFAULT_CUTOFF`.
    - `envelopes/acid_gate/sound.rs:16` and `defaults.rs:67` `DEFAULT_ACCENT_THRESHOLD`.
    - `oscillators/sid/sound.rs:21` and `defaults.rs:47` `DEFAULT_INTERVAL`.
    - `oscillators/pocket/sound.rs:17` and `defaults.rs:49` `DEFAULT_SWEEP_STEP`.
    - `envelopes/chip_steps/sound.rs:14` and `defaults.rs:48` `DEFAULT_START_LEVEL`.
    - `parts/synth/modulators/mod.rs:38` and `limits.rs:104` `LFO_COUNT`.

    These are one meaning each, but the part's folder is the home `S14` names. Five of the six model copies have no use (finding 43), so for them the fix is removal, not a join. `limits.rs:104` `LFO_COUNT` is not among the unused ones, so its uses need reading first.

## Part E: found on the way

-----------------------------------------------------
43. Unused constants in the model's hand-kept tables (`S14`: unused constants are removed). A whole-word search of all of `src/` finds no use outside a definition for:
    - 53 of the 115 constants of `model/src/schema/tables/limits.rs`;
    - 42 of the 76 of `defaults.rs`;
    - 2 of `midi.rs` (`MIN_CC_VALUE`, `MAX_CC_VALUE`);
    - 23 of the 32 of `model/src/values/tables/note.rs` (the note names `C_FLAT` to `B_SHARP`, `KNOWN_NOTE_NAMES`, `NO_LENGTH`);
    - `model/src/fundamentals/tables/chord_shapes.rs:11` `HALF_STEPS_PER_OCTAVE` and `model/src/file/layout.rs:528` `CHAIN_LISTS`.

    Most of the unused limits and defaults are the built-in synths' (`MAX_CUTOFF`, `DEFAULT_RESONANCE`, `DEFAULT_SID_ATTACK`, ...), whose homes are now the parts' folders. A search by word cannot see a use built by a macro; none was seen in these files. Removing them removes about 120 second definitions at once and should come first, since several findings above shrink with it. Safe: a constant with a use will fail to build.

-----------------------------------------------------
44. `tracker/src/screens/set/instrument/mod.rs:74` to `:77` (`MAX_PERCENT`, `DEFAULT_VELOCITY`, `DEFAULT_ACCENT`, `UNCHANGED`) restate the model's tables for the folder's files; `:76` `DEFAULT_ACCENT` = 0 against `defaults.rs:23` `DEFAULT_INSTRUMENT_ACCENT`. The page should read the model's.

-----------------------------------------------------
45. `engine/src/units.rs:7` re-exports the model's `HALF_STEPS_PER_OCTAVE`, so the same constant is imported by two paths: `llamatron_engine::units::` in eight tracker files and several engine files, the model's own path in `engine/src/sound.rs:10` and the model. One definition, two doors; pick one path when the constant moves.

-----------------------------------------------------
46. `Setting` descriptions repeated between parts.
    - `TRIGGER_TIME`, `RESPONSE`, `MEMORY`, `AGE`, `STABILITY` at `backend/src/parts/synth/low_pass_gate/mod.rs:37`, `:120`, `:132`, `:144`, `:156` and `backend/src/parts/synth/envelopes/vactrol/mod.rs:28`, `:40`, `:52`, `:64`, `:76` (same name, same first line).
    - `ATTACK` and `RELEASE` at `envelopes/adsr/mod.rs:15`, `:75`, `asr/mod.rs:12`, `:24`, `ar/mod.rs:12`, `:24`.

    Whether these are one meaning is `S21` and `S22`'s question and belongs with OTH-1, not here; they are named so that the two pieces of work agree.

## Plan

Each step is one commit, after `make check` exits 0, and leaves every export byte for byte the same; each ends with `make compare` over the render and the exports as `T7` asks. Decisions 1 to 3 come first. Steps touching the model's `objects/` files wait until the work now changing them has landed.

| Step | Commit | Findings | Risk |
| --- | --- | --- | --- |
| 1 | Remove the unused constants of the model's tables, `chord_shapes::HALF_STEPS_PER_OCTAVE` and `CHAIN_LISTS`. | 43, 42 | none: a missed use fails to build |
| 2 | `names/src/midi.rs` takes the model's ten MIDI limits, middle C, the drums' and melodic channels and the pan controller; the model's `midi.rs` re-exports; every second definition of a highest note, velocity, CC number or CC value goes. | 10, 12, 21, 22 | rename; synthesis path, measure headroom before and after |
| 3 | `names/src/units.rs` is made with the half steps of an octave, a hundred percent, a minute's seconds, a whole note's quarters and a second's milliseconds; `engine/src/units.rs` and `backend/src/dsp/mod.rs` derive their types once; the seventeen octave definitions and the percent, minute and millisecond copies go. | 5, 7, 13, 16, 45 | rename; render and synthesis paths, measure |
| 4 | `names/src/wire.rs` takes the numbers the tracker and the daemon exchange; `tracker/src/wav.rs`, `tracker/src/realtime/timeline.rs`, `backend.rs` and `transport.rs` import them; the tracker's port kinds name `wire::`. | 20, 37 | rename; play a set and export a WAV once by hand, since no comparison holds the live wire |
| 5 | The protocol's and the sender's `wire::` aliases go (`backend/src/protocol/mod.rs`, `backend/src/daemon/sending.rs`), their uses naming `wire::` directly. | 34 (first two rows) | rename |
| 6 | The tracker's renaming constants go: the instrument page's folder, `named_edits.rs`, `rows_view.rs`, `whole_pattern.rs`, `field_page.rs`, `guitar_bar_editor.rs`, `choices.rs`, `preview.rs`, `transport.rs`, `wav.rs`. `S2` applies: each function touched meets every rule, so the six files OTH-4 names are brought up first in commits of their own. | 34, 44 | rename; large diff, split by file |
| 7 | The engine's and the model's renaming constants go (`shapes.rs`, `morph.rs`, `generators/chords.rs`, `auto_chord.rs`, `pattern.rs`, `migrations.rs`). | 34 | rename; render path |
| 8 | The wrong-meaning aliases get definitions of their own: the default groove, Guitarify's four shown texts, the screenshot's title. | 36 | same values; shown texts unchanged |
| 9 | The model's limits and defaults replace their copies in the pages, the importers and the engine; the model's two `MAX_OCTAVE` become one; `CC_LANES`, `NEW_PATTERN_STEPS`, `SET_SUFFIXES`, `SMALL_WIDTH` and `SMALL_HEIGHT` are each defined once. `FIRST_TEMPO` is left apart. | 23 | rename, except where noted |
| 10 | The major scale, the fallback scale, the interval names, the sharp names and the Roman numerals are each defined once. | 14, 19, 25 | rename; `engine/src/generators/chords.rs` is on the render path |
| 11 | The plain arithmetic names are defined once per crate family (math's `number.rs`, the backend's `dsp/mod.rs`); bases, `FIRST_PRINTABLE` and the repeated characters come from the names crate. | 4, 6, 8, 9, 15, 18, 26 | rename; widest diff, least value: last of the numbers, and only if decision 3 is yes |
| 12 | The backend's repeats inside parts and DSP, as far as `S21` and `S22` allow, and the tests' sample rate. | 17, 24 | rename; synthesis path, measure; coordinate with OTH-1 |
| 13 | The checks crate's shared words move to its `lib.rs` and one test-support module. | 11 | tools only; exit codes unchanged |
| 14 | The texts: the page names, "(none)", the bar counts, the gauge cells, the list join, the value formats and the two error templates are each defined once. | 28, 29, 31, 32 | same shown text; the user may want some kept apart, so each group is confirmed first |
| 15 | The tracker's layout pairs, each confirmed with the user as "these change together" or left. | 27 | rename |
| 16 | `STYLE.md`, "Where names live", gains OTH-4's two sentences; `check-named-values` gains a check for a constant whose whole value is another constant's path outside the allowed kinds of finding 35, so that the renames do not come back. | | rules and a tool |

Open after this review, each needing its uses read before it is called one meaning:
- the `words.rs` overlaps inside the names crate (finding 33);
- the sixteenth-note denominators (39);
- the two glide divisors (40);
- `SLIDE_STEP` (41);
- the four pickers' row counts (38);
- the two accent limits against the schema (10);
- `SEVEN_BITS` against `DATA_BITS` (21);
- the two new-groove cell counts (23).