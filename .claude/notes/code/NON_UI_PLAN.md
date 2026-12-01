# Steps for the Code Outside the Tracker

The agreed steps of OTH-105, which mend what `NON_UI_REVIEW.md`, beside this file, found. Each is one to three
commits and says what changes, where, whether an export or a sound could change and how it is shown unchanged, what
it does to speed and how that is measured, its risk and its size. A step leaves this file in the change that
builds it, so that the file holds only what is still to build.

## The order

- Clearer, nothing moves: OTH-105.3, .1, .2, .4, .15, .18, .19, .16, .24, .31, .33, .34, .26, .27, .22, .32, .37.
- Faster, the same output: OTH-105.5 to .10, .13, .20, .25, .36.
- Closed sets as types: OTH-105.11, .12, .14, .21, .23, .17.
- The synth's hot path, last of the code: OTH-105.29, .28, .30, a commit a circuit, each measured; a circuit that
  measures slower or changes one byte of a WAV is taken back and reported.
- The one change of an export: OTH-105.35.
- Last, since each ends in a report to the user: OTH-105.38, .39.

A step whose export or WAV differs, or that measures slower, is set aside and named, never forced through.

## What every step is held to

- Every export stays byte for byte the same, the version line aside (`T7`): `make compare` for each step of the
  comparison, and every example exported before and after and compared.
- A step that touches the backend also exports a WAV of every example that uses a built-in synth before and
  after, compared byte for byte.
- Nothing is slower (`B10`, `PR8`). The export's speed counts although nobody waits on an export: it runs the
  code the real-time paths share, so its time stands for theirs. A step that claims to be faster gives the export time of the largest example
  sets before and after; a backend step gives the headroom tool's numbers (`src/compare/src/headroom.rs`) before
  and after.
- The audio callback, the sender and the player's tick go on allocating nothing and waiting on no lock (`RU16`).
- Every check of `src/backend/src/engine/safety.rs` stays as it is.
- A touched function meets every rule (`S2`); where that would make a step large, the function is brought up in a
  commit of its own first.

## Engine

- OTH-105.1 **A helper for refusals.** One function taking a template and its fields replaces the 35 sites that build a
  refused render by hand. Files: `src/engine/src/error.rs` and the eleven files that raise. Output: cannot change;
  the texts are the same constants. Speed: neutral; the helper keeps the cold path out of line as now. Risk: low.
  Size: about 200 lines removed.

- OTH-105.2 **Typed texts for the raw errors.** The eight error texts typed in place move to
  `src/strings/src/texts/errors.rs`. Files: `src/engine/src/clip_player.rs`, `src/engine/src/clip.rs`,
  `src/exporters/src/xml.rs`, `src/importers/src/reading.rs`. Output: none of these texts is in an export. Speed:
  neutral. Risk: low. Size: small.

- OTH-105.3 **Comments back on their items.** The stacked and stranded documentation comments go to the functions they
  describe, and comments naming files that are gone are corrected. Files: `src/engine/src/realizer.rs`,
  `src/model/src/objects/pattern.rs`, `src/model/src/schema/tables/settings.rs`,
  `src/model/src/schema/tables/plugins.rs`, `src/backend/src/parts/synth/filters/mod.rs`. Output and speed:
  comments only. Risk: none. Size: small.

- OTH-105.4 **One body for each doubled loop.** `one_pass_length` and `played_once`; the passes' adding up in `play_passes`
  and `play_patterns`; the search for a circle in `grab_source` and `followed_clip`; the scene's tempo through
  `tempo_in`; a track's place through one function; one "cannot be played" refusal. Files: `realizer.rs`,
  `clip_player.rs`. Output: the same arithmetic in the same order, shown by the comparisons. Speed: neutral.
  Risk: low. Size: about 100 lines removed.

- OTH-105.5 **The step values of a pattern, worked out once a render.** `every_step_values` is kept for each pattern in
  the render's memory and shared, in place of being rebuilt for every pass. Files: `src/engine/src/memory.rs`,
  `src/engine/src/pattern_player.rs`. Output: cannot change; the values are the same and no random draw is
  involved. A test holds both paths, first use and reuse (`T12`). Speed: faster, most where patterns repeat;
  measured by export time. The cache lasts one render like its neighbors, so it cannot go stale (`P3`). Risk: low.
  Size: small.

- OTH-105.6 **A clip's chain, worked out once a render.** `chains_of` is kept for each scene and track. Files: `memory.rs`,
  `realizer.rs`, `clip_player.rs`. Output: cannot change provided the kept chain is in the order built now, which
  the comparisons show. Speed: faster. Risk: low. Size: small.

- OTH-105.7 **Remembered clips shared, not copied.** The memory hands back a shared clip, and is keyed by the scene and the
  track's place in place of a new text. `total_length` adds lengths up without copying the sounds. Files:
  `memory.rs`, `src/engine/src/clip.rs`, `realizer.rs`. Output: cannot change. Speed: faster, in the engine and in
  both exporters. Risk: low to medium, since a caller that changed its copy must now copy on purpose; the compiler
  finds each. Size: medium.

- OTH-105.8 **Scene starts as running totals.** `scene_start` and `run_offset` read totals kept once. Files: `realizer.rs`.
  Output: exact fractions added in the same order give the same sums. Speed: faster for long songs. Risk: low.
  Size: small.

- OTH-105.9 **Per-pass work only when needed.** The text saying where an error would be is made when an error is raised;
  whether a pattern uses Draws comes with OTH-105.5's kept values. Files: `pattern_player.rs`. Output: cannot change.
  Speed: faster. Risk: low. Size: small.

- OTH-105.10 **The step's effects as a value handed on.** `effects: RefCell<StepEffects>` becomes a field of what the
  step's functions are handed. Files: `pattern_player.rs`. Output: cannot change. Speed: neutral or faster.
  Risk: low. Size: small.

- OTH-105.11 **Generator kinds and Restart as enums.** A `GeneratorKind` knows its word in the file; a chain's step holds
  it; the state's key is a small struct. The arm that builds an Arp for an unknown kind goes. Files:
  `realizer.rs`, `clip_player.rs`, `src/engine/src/generators/mod.rs`, `src/names/src/file_format.rs`. Output:
  unchanged for every set the schema accepts; a scratch test shows no shipped or test set holds an unknown kind.
  Speed: neutral or faster. Risk: medium. Size: medium.

- OTH-105.12 **A step's closed choices as enums.** Dot, accidental, omitted notes, doubling, bass note and chord scale are
  resolved where OTH-105.5 builds the kept values, and the statement rows' kinds become an enum. Files:
  `pattern_player.rs`, `src/engine/src/tables.rs`. Output: unchanged; the same tables are read, earlier. An
  unknown word must raise the error it raises now, at the step it raises it now. Speed: faster. Risk: medium.
  Size: medium.

- OTH-105.13 **The scale type resolved once.** A clip's scale type is found when the clip starts playing, not at each step
  or slice. Files: `pattern_player.rs`, `src/model/src/values/scale.rs`. Output: unchanged. Speed: faster.
  Risk: low. Size: small.

- OTH-105.14 **Drift compiled once.** Each drifting value becomes a struct with typed fields built when the play begins.
  Files: `src/engine/src/drift.rs`. Output: could change only if the random draws came in another order; the
  order is kept draw for draw, and the comparisons of every set that drifts show it. Speed: faster. Risk: medium.
  Size: medium.

- OTH-105.15 **Named results.** The five strum values, the three doubled-note values and a placed shape become structs; the
  tuple parameters of `morphed` become named ones, and its `#[expect]` goes. Files: `realizer.rs`,
  `clip_player.rs`, `src/engine/src/generators/guitarify.rs`, `src/engine/src/shapes.rs`, `tables.rs`. Output:
  cannot change. Speed: neutral. Risk: low. Size: small.

- OTH-105.16 **The Realizer as a folder.** Its six subjects become files, as the review lays out; then the pattern player's
  four. Moves only. Output and speed: neutral. Risk: low. Size: large as a diff, nothing changed.

- OTH-105.17 **A finished clip apart from a working one.** Two types where `Clip` is now both. Files: `clip.rs`,
  `realizer.rs`, `clip_player.rs`, both exporters. Output: cannot change. Speed: neutral. Risk: medium, since it
  touches the exporters. Size: medium to large.

## Model

- OTH-105.18 **Setting readers with defaults.** `Holder` gains readers for a whole number, a yes or no and a text with a
  default, and the twenty or so sites use them. Files: `src/model/src/objects/holder.rs`,
  `src/model/src/objects/song.rs`, `src/model/src/objects/setlist.rs`. Output: cannot change. Speed: neutral.
  Risk: low. Size: about 50 lines removed.

- OTH-105.19 **One truth test.** The two local `truthy` functions give way to methods of `Data`, each rule under its own
  name where the rules differ. Files: `src/engine/src/pattern_player.rs`, `src/model/src/objects/pattern.rs`,
  `src/model/src/file/data.rs`. Output: unchanged provided each site keeps its own rule; a scratch test compares
  old and new over every kind of value. Speed: neutral. Risk: low. Size: small.

- OTH-105.20 **Getters that lend.** The song's and the set's getters hand back borrowed values where they now copy, and
  parsed values (step size, time signature) are parsed once where the engine reads them per pass. Files:
  `song.rs`, `setlist.rs`. Output: cannot change. Speed: faster. Risk: low. Size: medium, many call sites.

- OTH-105.21 **One row description.** The two tables keyed by a row's name become one, which also says whether the row
  sounds, rests or restarts; the hand-kept lists in `pattern.rs`, `pattern_player.rs` and
  `src/names/src/file_format.rs` are asked of it. Files: `src/model/src/schema/tables/rows.rs` and those three.
  Output: unchanged provided each list comes out in the order it has now, which a scratch test compares name for
  name before the old lists go. Speed: neutral or faster. Risk: medium. Size: medium.

- OTH-105.22 **The schema tables in the project's own layout.** Formatted at 100 columns, their error texts in the strings
  crate, their limits named, the `Check` variants named for what they check, each name from the group that means
  it. Files: `src/model/src/schema/tables/settings.rs`, `rows.rs`, `plugins.rs`,
  `src/model/src/fundamentals/tables/enums.rs`. Output: cannot change; error texts are compared before and
  after by the tests of refusals. Speed: neutral. Risk: low, large as a diff. Size: large; a commit a table.

- OTH-105.23 **Scale and chord shapes once.** `SCALE_TYPES` reads the shapes of
  `src/model/src/fundamentals/tables/scale_shapes.rs`; `FIXED_CHORDS` reads `CHORD_TYPES`. Output: unchanged
  provided the numbers agree today, which a scratch test shows first; a disagreement found is a defect to bring
  to the owner, not to settle in passing. Speed: neutral. Risk: low. Size: small.

- OTH-105.24 **Files by subject.** The instrument's readers out of `setlist.rs`; `data.rs` into the value, its writing and
  its loading. Moves only. Risk: low.

## Backend

- OTH-105.25 **Three bytes without the heap.** `Sent::data` answers a small array and a length. Files:
  `src/backend/src/sender/engine.rs`. Output: the same bytes. Speed: faster on the sender's thread, an
  allocation fewer an event. Risk: low. Size: small.

- OTH-105.26 **One registry type.** Filters, oscillators, envelopes, amps and effects use the entry and the look-up of
  `src/backend/src/registry.rs`, and its test for an unregistered folder walks every kind. Output: unchanged
  provided each kind's list keeps its order, which the pages show. Speed: neutral. Risk: low. Size: about 120
  lines removed.

- OTH-105.27 **Constructors for settings.** A part's setting is written through a small constructor named for its kind.
  Files: every `mod.rs` under `src/backend/src/parts/`. Output: unchanged; a scratch test compares every
  setting's description field for field before and after. Speed: neutral, the statics are still built at compile
  time. Risk: low. Size: 1,000 lines or more removed; a commit a kind of part.

- OTH-105.28 **The filter as an enum of circuits.** Each circuit's settings and memory move into its folder; `FilterPart`
  and `FilterState` become enums. The arithmetic moves word for word. Output: could change only if an operation
  were reordered; shown by the backend's tests and the WAV exports byte for byte. Speed: neutral or faster, a
  smaller voice; measured by the headroom tool. `SY9`'s test of every filter and the safety checks are
  untouched. Risk: medium to high; it is the hot path. Size: large; a commit a circuit.

- OTH-105.29 **Parts seed themselves.** The patch asks the filter and the oscillator to seed their own parts. Files:
  `src/backend/src/instrument/patch.rs` and the two kinds' `mod.rs`. Output: unchanged provided the seeds are
  drawn in the same order. Speed: neutral. Risk: low. Size: small.

- OTH-105.30 **The oscillators' memory by type.** As OTH-105.28, for `OscillatorState`. Same proof, same measure. Risk: medium.

- OTH-105.31 **The patch file by subject, and tests beside their code.** `patch.rs` into the voice, the modular parts, the
  drum, the patch and the compile step; the tests of the matrix, the modulators and the envelopes into files of
  their own. Moves only. Risk: low.

## Exporters

- OTH-105.32 **The grid answers its own layout.** A row's longest clip and a track's clip in a row are methods of the
  grid's row, used by both exporters. Files: `realizer.rs` (the grid's types), `src/exporters/src/live.rs`,
  `src/exporters/src/midi.rs`. The two exporters' different length for an empty scene is kept exactly. Output:
  cannot change. Speed: neutral. Risk: low. Size: about 40 lines removed.

## Names, checks

- OTH-105.33 **The file format's names, a file an object.** `file_format.rs` split in the file's own order. Moves only.
  Risk: low. Size: large as a diff.

- OTH-105.34 **The named-values check in a file of its own.** As every other check. Moves only.

## Decided with the user

- OTH-105.35 **An empty scene takes a bar in the MIDI file.** The MIDI export gives a scene with no clips one bar,
  as the Live set does, so that what follows it starts where it does there. Files: `src/exporters/src/midi.rs`.
  Output: the MIDI export of a song with an empty scene changes, recorded with
  `--record-approved-export-change` in its commit; every other export stays byte for byte the same. Speed: neutral.
  Risk: low. Size: small.

- OTH-105.36 **The timing allowances measured.** `play_pass` and `sound_voice` are written the plain way in a
  scratch copy and measured; each keeps its allowance with what the plain way costs in its comment (`S3`), or
  becomes the plain way where that costs nothing. Output: cannot change. Risk: low. Size: small.

- OTH-105.37 **The words of no group.** `src/names/src/words.rs` is emptied into the groups its words belong to, in
  one pass. Output: cannot change; each constant keeps its value. Speed: neutral. Risk: low, large as a diff.

- OTH-105.38 **The Chord Scale row's choices checked.** Whether the doubled and tripled names in the row's list of
  choices leave a scale out or only repeat a text: read and run, nothing changed, and what is found brought to
  the user.

- OTH-105.39 **Setting reads measured.** After the steps that make the export faster, the time the export still
  spends reading settings by name is measured and brought to the user, each setting read most named, before
  anything is drawn up for settings read by place or for the set's sections as typed lists.

## Elsewhere

- A part's own unusual control, in place of `Control`'s variants that serve one part, comes with the tracker's
  controls (OTH-29.23).
- Several values named on one line, and what the named-values check reads, are settled in `S13`.
