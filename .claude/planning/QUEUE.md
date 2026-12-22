# Work Queue

The order of work, and nothing else: not a master file, since the ideas files decide what is wanted. Each line names an
idea by its ID and bold name; the ID's prefix names its ideas file in `../llamatron_designs/` (SYN for SYNTH_IDEAS, GEN for
GENERATOR_IDEAS, WIZ for WIZARD_IDEAS, DEM for DEMO_IDEAS, UX for UX_IDEAS, OTH for OTHER_IDEAS), where what it is lives.
Before starting a line, check its idea is still in its file; if it is gone, it was likely done on another computer: check
`git log` and drop the line.

## The order of work (the user, 2026-12-19, 2026-12-20)

Back in the queue for after the update (3982 A): lane3's cursor item (UX-90), and lane4's two pattern-page speed-ups
(3945 A, 3946 A; see each lane's left file for anything begun).
Before the lanes start again after the update: the five quotations of the user in code and test comments
(src/tests/playing/fades.rs, two; src/ux/tauri/web/src/end_to_end/layout_rules.ts; src/ux/src/window/tests/listening.rs;
src/ux/src/window/legend.rs) reworded in plain words, through the check (3981 A). Past commit messages stay.

First of all (the user, 2026-12-21):
the Drift generator removed, with everything only it uses (src/model/src/objects/generators/drift.rs, its kind,
DriftedValue, its file words, pages, texts and tests), test sets moved off it. The one example that uses it is
volcano (examples/by_genre/rock/volcano.yml: the generator "climb", used in one clip, and named in its
description); its climbing runs are written as notes into the pattern itself, so the clip sounds as it did as far
as notes can say (3979 B), composed as .claude/format/EXAMPLES.md says, its description reworded to match, and
its export's change named in the commit. No migration of older sets is added without the user's yes.

The order, first to last (the user, 2026-12-21, 3879 and 3880 A), each described further below: our own checks, in
the order agreed (3872 A); the rule files moved into .claude/rules/; levels that follow how loud they sound (SYN-186);
the chip oscillators (SYN-26, SYN-27, SYN-28, SYN-90, SYN-100); Drone's redesign (SYN-31.23 to 31.26); the code width
at 120 columns (3747 A); the first refactorings (the shared holder type, folding, SettingChoices, settings through
their declarations, pattern rows, the two value types); the idioms refactorings (chain names, long chains, bool
enums, curves on settings, one declaration file a part); then everything else in the order below. Running now and
finished first: Fracture and the two click bugs (lane3), the every-note test (lane), one Description (OTH-119) and
the Growl test fix (lane2). The "Used in" line is dropped (UX-83.0).

First for the next lane free (the user): a Roll on a drum voice pattern (UX-88), and drums played from MIDI keys
(SYN-193). Then step settings drawn on the Roll (UX-89): ratchets as repeats inside the outlined bar, an arrow at the end of a gliding note, a "k" for a
keyswitch, and R opening the step's Ratchet dialog (Ratchet and Ratchet Offset, 3897 A); crops shown to the user
before it lands. Then the tracks' level meters and Arrange's panel of Spectrum, Engine load and MIDI input (UX-92), its drawing
brought to the user first. Then gaps between the Track page's groups of tabs (UX-91), and the cursor's row and column lit on the
Roll, the Kit and the Grid (UX-90, the cursor's cell a frame with a one-dot gap, 3899 A). One Description on
the set and on each song (OTH-119) has landed (f3725cd8c).
Then drums played from MIDI keys (SYN-193), and Speech's preview words and its two bugs (SYN-192), first; then Speech's voices (SYN-191), one run, the voices table's columns built together; and Speech's guide page given its
Voice row, its Spelling section corrected for the dictionary.

Then Speech brought back (SYN-190): the Speech oscillator type and a pattern's Words as 2432e487c removed them,
re-applied onto today's code (its live edits, events at their own samples, the four FX slots), its tests, guide page
and credits back with it, the migration that took Words out of older sets removed; then the discussion of its voices
with the user before any change to how they sound.

Then, for the next synth lane free: the Growl oscillator's character (SYN-180.9), measured before and after;
levels that follow how loud they sound (SYN-186); Mod Matrix routes dropped
with the component they name (SYN-188). Then the chip oscillators (the user, 3732 A, every one approved): the table
oscillators' level and bands (SYN-26), then SID closer to its chip (SYN-27), then Pocket closer to its chip (SYN-28),
SID's Ring and synced triangle (SYN-90) and SID's envelope allocating nothing (SYN-100). Then Drone's motion its own, its slow evolutions and its settings consolidated (SYN-31.23 to
31.26), built when ready without a drawing shown first (the user). Then Glitch1 made its own (SYN-146:
one Wave gauge, Decay and Body, the Roll mode). Then Tape as glue (SYN-159), its new setting's name asked of the
user before that part is built. Then the oscillators'
character (SYN-96, queued by the user), each engine's values from its own notes and the general
chapter (QUALITY_RESEARCH.md), never from Growl's; which engines beyond Basic and Oh3 it covers is asked first.

The synth code-sharing scan is done (scratch/reviews/synth_sharing.md): its S1 to S12 are built in its order, each its
own refactoring landing only with every export byte for byte unchanged and negative measured net lines, S6 and S12
timed before and after (3950 A); S13, the four oldest engines' types, fields and constants moved into their own
folders, with them, the voice loop timed before and after on each of the four, a slowdown brought to the user (3951 B). Before each refactoring, the parts it touches
are covered by recorded answers: where the examples and test sets do not play every engine, filter, envelope, amp,
modulator and effect it touches with its settings moved, a test set that does is added first, its export recorded,
so that the byte-for-byte comparison covers everything the refactoring moves (the user).
Earlier note, now done: when every synth item in this queue is done: a read-only research agent on Fable on where the synth code could share
more, by common methods (possibly with parameters), structs and other changes, the different sounds kept, since each
synth may do things its own way, which can make the code hard to maintain and let it spread (the user); its findings
come to the user as questions.

Next for the first lane to hand back: the check's speed, from scratch/reviews/check_time.md (3936 A, 3937 A, 3938 A):
one rust-analyzer index of the workspace in place of three, run beside the tests in its own build folder; one build
with one set of features that the tests and the tours reuse (no -p llamatron-ux-tauri), clippy in its own folder; the
short steps on one core beside the big ones; the focus carried in each answer; pictures saved only when a record is
asked for; WebKit not reinstalled each run; the main paths walk split into 3 or 4 tests side by side; the Arrange
tour keeps walking all 164 sets in the browser, made faster (3940 A, replacing 3937 A): the focus in each key's answer,
the cursor moved straight to each cell instead of arrows across the page, pictures only when a record is asked for,
the sets split across 3 or 4 browser tests side by side, each saving measured; each test's time recorded (src/.config/nextest.toml), the tests that start a thread per core run alone, and
offline engines given fewer helper threads. Each measured before and after; what the check proves unchanged. Then
unreachable_pub turned on, its own refactoring (3939 A).
Next for lane3 once its run 35 lands (it touches the Roll's drawing): a drum voice's Roll leans on octave 1 (UX-97),
then lane2's run 252 gaps: the Entry field over a drum machine drum's Roll, where Entry size is not offered, and the
line under its Roll describing its gate.
Next for a window lane once lane3's run 35 lands: the artwork under the glass and the llama in the crumbs, as approved
(UX-96, at the next opportunity). From run 40: the "cannot play" dialog shows the plain reason, not the
error's debug text (3916 A); the play head's tests run on a fixed clock so their records repeat (3917 A); the six new
error types stay (3915 A).
For the window lane, first: "(no groove)" first in the Grooves list and every groove picker (UX-94). Then Fracture's
question titled "Uniqueify patterns in indicated clips (count)?" wherever it
asks (UX-86.2), landed. On the Roll, a press on an empty cell followed by a drag draws a note as long as the drag, a
drag from an existing note still moving or stretching it (3913 A). The Grid click building its rows once is dropped
(3911 A: three builds a click, 20 to 30 us to save). Earlier note, no longer to build: a Grid click building the pattern's rows once per input, where it builds them about eight
times (3841, the user: yes; 0.36 to 0.39 ms a click today), measured before and after.

Next for the window lane, after its speed items: a tab's top fields above its columns on every page (UX-81). Then
the track header's two halves (UX-82), drawn and settled (UX-82.3), ready to build. Then Fracture where the cursor
stands (UX-86), after UX-82, so that a track's header halves both fracture the track. Then the track header's halves
redrawn (UX-87): the name on the top row only, the symbols in one column, the chosen row inverted with a bar at the
right edge. Then
the llama for ARRANGE in the crumbs, and the sidebar selecting without opening with Arrange tinting what uses the
selection (UX-83.0, 83.4; the "Used in" line, the call stack and Listen from a pattern dropped, 3881 A): the llama's
drawing brought to the user before building.
Then the on-screen keyboard and preview patterns gone (UX-84): the keyboard's drawing brought to the user first, then
the Chord dialog's and the Scale page's keyboards redrawn with it once the user likes it. Then the scene strip
(UX-85), its drawing brought to the user first. Later: a minimap over the Roll (UX-95).

Speaker safety's rest, for lane: the MultiTap's tail covering its noise's fade-out (3833 A), then land T1 (0334eeb6d
on branch lane) with it; T3, the examples check, dropped (3835, the user doubting that
examples should be used here), its uncommitted code in the lane's worktree removed; the ultrasonic limit read above 20 kHz in place of 18 kHz,
where nobody hears, the guard and duck_blur left as they are (3834 A; trimming it off is normal
practice, since it is wasted space in recordings); the speaker-limit measure also reading a note's first seconds, and
Growl's 6 to 8 Hz closed as fixed (d474f2029), its note-start settle left to the output guard (3839 A). Then an
every-note test (3837 A): every engine at its defaults plays every note of its range a quarter second each, held to a
largest level jump between neighboring notes, tuning within a set number of cents, aliasing under a limit and the
pitch limits, the amounts measured first and brought to the user, with the integration tests only. Each engine declares the range of notes it is made for, shown on
its guide page and labeled "suggested range", the every-note test playing only within it, notes outside it playing as
today (3838 A). A window test may open a demo of examples/ as its input (3836 B).

First once the synthesis notes have left git's history (3743 A to 3746 B): every comment that says what a module is
modeled on, inspired by or "after" removed, a credit of an open-source project with its license kept as only what was
taken and under what license (the compliance rule), with a rule in the code rules that keeps them out. Then the code
width 100 to 120 columns, its own commit (3747 A). Then, each its own refactoring landing only on negative measured
net lines: the holders of parts that hold only their settings given by one shared type, each part keeping only its own
layout (3749 A); the function limits no longer lowered, and functions of three statements or fewer used once folded
into their one caller where their name adds nothing, a function whose name states a question or a meaningful step
staying even when used once (3750 A, 3865 A); the closed lists organized around the choice setting they serve (3760 A): the trait
ClosedSet renamed SettingChoices and moved beside ChoiceKind in core's choice.rs, each enum given one TABLE of case,
file word (a named constant, 3748 C) and label from which its cases, words and labels are read, each enum beside the
object whose setting offers it (objects/choices/ dissolved, as 2318 A says), and the few readers of a value's word
going through its setting; every crate reaching a setting only through its declaration, never by its file key, code
that builds an object's file data by hand (such as the pattern preview's clip) building the object instead (3754 A);
pattern rows declared with the setting kinds plus the facts only a row has, their own value type gone (3756 A); the
plain-value types down to two, Data only where a file is read or written and PlainValue above it, Plain gone with
3756, TemplateValue and Number kept (3757 A). Then the set as one tree of objects of registered kinds (3789 A): one
address type, one registry of kinds (each kind's file key, lists of children, page and sidebar list) and one walk
for finding, renaming, copying, deleting, reading and writing, the five enums of kinds and the 13 address types
replaced, the window's lists reading the registry; a large rewrite, designed and brought to the user first, with core's
crate line changed for the tree's general types.
Then the layer contracts (3784 A, scratch/reviews/code_size_analysis.md section 5's table): each crate's line in
CODE.md gains what it offers and never lets out, its wording brought to the user before it is written; the check of
crate lines refuses file-format paths outside the set crate and the importers, and `Data::` in the session, ux and
drawing, once 3754 has removed today's uses. Then the idioms review's small refactorings
(scratch/reviews/rust_idioms.md), each landing only on negative measured net lines with every export and description
unchanged (3797 A): a let else whose braces hold one statement on one line; loops that fill a new list written with
map, filter and collect; a two-armed match on an Option with a plain None arm as map_or; Data::pairs and Data::items
for the map and list forms of `.as_map().unwrap_or(&[])`, two generator registry lookups for the inline searches,
trait default bodies, one ordering for the three event heaps. The 85 bare bool arguments become two-value enums, as the
rule says (3796 A). The program's own repeated chains named for what they mean (rust_idioms.md section 1, P7a to
P7j but P7d, 3860 A, very important for readability), and the long chains that ask several
questions split into named steps, judged by reading each of the 18 longest (3861 A). A sound part's setting declares how the sound reads it (a Curve on a Knob, as
scratch/reviews/clean_slate_architecture.md A1 shows), in place of the getters that only convert a percent (3788 A).
A sound part's keys, texts and settings in one declaration file in place of constants.rs, text.rs and settings.rs, the
rule "a file holds one responsibility" read as "a part's declaration is one responsibility", its wording brought to the
user before it is written (3790 A).

Then our own checks, in development/checks (scratch/reviews/code_checks_design.md; 3867 A, 3872 A), each in report
mode with every finding fixed before it gates, only ever tightening: the gates the code already passes (no
macro_rules!, no get_ getters, unsafe in its four files, CLAUDE.md's length); each crate using only the crates its
line names; unused items through the code index; a function that can fail returning its crate's error type; one
reader for duplicate functions, repeated matches, repeated program chains (two calls or more) and repeated closures;
no bool parameter; computed questions last, as designed (3869 A). A check may keep a short table of accepted
exceptions, each by its place with a one-line reason (3868 A). The first-comment check holds that a file's first
sentence states its responsibility, more sentences allowed after it (3871 A). The constructors check holds the rule as written, new or from_ and its source, every of renamed so (for example
ObjectSetting::from_setting(&SCALE)) (3870 A).

After the history rewrite: the rule files moved into .claude/rules/ (CODE, WORKFLOW, INTERFACE, TESTING from
.claude/core/, and GLOSSARY from .claude/reference/, 3740 A; KEYMAP and COMMANDS stay; SONG_WIZARD.md from
.claude/features/ and EXAMPLES.md from .claude/format/, each with paths frontmatter loading it only for its own work,
3741 A), CLAUDE.md's imports replaced
by one line, every path naming them moved, with the four faults the drafts found fixed (3752 B, 3742 B).

Live edits, left open: Listen and the held keys hear a sound edit only after the 150 ms wait (gap 5b); the sweep test
cannot hear a destination stepping at its part's control rate nor those unheard at the defaults (gap 8); Stringy and
Organ change with the chunk size, cause unknown, and no test shows a click on them would be caught; no recorded WAV
answer holds a Ladder at Drive 0 (gap 10).

Now, in lanes: the speed of the drawings' and pages' remaining items,
the port's items N left, and the session audit's leftovers (SA), in that order; the speaker safety work (SAFE-1); the
duplication review's plan (DUP below); the tests as a person uses the window (TA below); the scene view (SV, the wiring plan's step 28; its code in scene_notes.rs and
heard_chords.rs is kept for it, 3670 B); Drone's
feedback, then its machine, each heard first (SYN-31.14); the Chorus's Quick, Shimmer, Dimensional and the Ensemble's
lines, each heard first (SYN-106.5), then the Ultrasawrus's chorus moved onto them (SYN-106.3). Waiting on the user:
Tab or PgUp/PgDn for tabs on pages of fields (not to be built until asked); clearing the deleted branches' commits
(reflog expire and gc) once no lane runs. Then a discussion with the user of Reverb 1 and Reverb 2's level as Mix rises (the user,
2026-12-20: their volume falls far as Mix rises, so they seem to need makeup gain, volume compensation or separate
wet and dry levels; which is best is not known yet and is to be discussed); then at once the vactrol work (V below);
then the interface items below, in their order.

Gaps: following the play head not yet watched in the real window; Drone's labels are
placeholders until the user names them (SYN-31.15); a live keyboard's note off arriving more than 3 ms after the next
note on ends a joined drone 30 ms later.

## Now: the window's port, in the work lane's order

The one work lane's queue, in order. The coordinator keeps it; the lane reads it at the start of each run, takes
items from the top, and tells the coordinator what landed. When a run hands back, it says which items are done or
partly done, and the coordinator updates this file. Answers by number are the user's decisions.

Order (the user, 2026-12-15): finish all the rest of the window's port first (B to N below, which include the wiring
plan's remaining steps), then the graphic LCD glass (LCD), then the song wizard (W), then the end of the port (Z).

### P. Profile the slow tests (the user, since Rust is very fast)
For each: where the time goes, the fix, the expected saving. Fixes that change the program go to the user as designs;
fixes inside tests build at once with every assertion kept.
- Left: the loudness test (15 s), which would need two WAV exports at once in one process, which crashes (SIGSEGV, cause unknown;
  question 1618); the track and scene tour (36 s) and the boot test (18 s), not profiled further.

### R. The refactoring's rest (after the port, as "Order now" says)
   From the rust-code-analysis scan (scratch/reviews/rca_report.md): 1704 A, in N3 to N5: the 42 chord kinds (src/model/src/objects/choices/written_chord.rs: ALL, WORDS, shown_name,
   suffix) become one table with a row a kind; the statement operators are declared once in the model
   (src/model/src/file/constants/file_format/draws.rs) and the engine (src/engine/src/statements.rs) reads them, never
   comparing strings while playing.
   From the rustqual scan (scratch/reviews/rustqual_report.md): 1706 A: an optional `make -f Makefile.dev quality`
   target printing only rustqual's findings that compare functions and files (repeated steps, impl blocks outside
   their type's folder, one enum matched in many places), kept out of the commit check, the tool built into scratch/
   on first use; 1707 A (extends 1704 A): every closed set becomes one table, a row a value with its file word, label
   and other texts, ClosedSet reading the table, starting with the chord kinds and GuitarStroke; 1708 A: one function
   for the shared opening steps of PlayableSong's next_pass_start, clip_elapsed and repeats_left
   (src/session/src/playback/realtime/score.rs), and one shared pitch and decay formula for the drums
   (src/synthesis/src/drums/), exports byte for byte. 1714 A, in the
   cleanup, exports byte for byte: the General MIDI channel rule (drums on channel 10, the others in turn) as one
   function, general_midi_channels, used by routes (src/session/src/playback/realtime/transport.rs:647) and
   song_file_of (src/exporters/src/midi.rs:559); scene_notes (src/engine/src/realizer/scene_notes.rs:160) using
   ExportedScene::length and clip_of and one row-starts function shared with the exporter's file_row_starts; the
   pattern rows' kinds as one closed set with its table (with 1707 A), RowKeys::nudge and cell_text reading it; the
   rule that renaming a track renames its pattern group moved from Document::rename_named into the model's track
   rename.
   rustqual on today's main (scratch/reviews/rustqual/now/: all.json, summary.md, other_kinds.md). 2312 A (the user):
   fix, each lane in its own files between its current steps: the 27 fragment groups outside tests, the 5 duplicate
   functions, the 4 repeated matches, the 22 doubled struct constructions and the 34 variant-to-value matches (each
   by a shared function or the enum's one table); the 18 methods that never use self, the 26 needless &mut self, the
   7 impl blocks away from their types, the 2 downcasts and the 7-parameter MidiImport::warnings. First a read-only
   check (scratch/reviews/rustqual_verified.md) of the unused code and types, the unsafe blocks, the structs and files
   doing several jobs, and the error-handling, number, complexity and size warnings; the user sees its list of real
   "several jobs" cases before any split. 2313 (the user): once the cleanup lands, the check fails when any one file
   gains a finding of a kind agreed to be a fault: the baseline is rustqual's findings counted per file and per kind
   (a fragment, a duplicate function, a repeated match, a doubled construction, a variant-to-value match, a method
   never using self, a needless &mut self, an impl away from its type, a downcast, a number typed in code, a
   complexity, long-function or nesting finding, a long file), a file's count of a kind may only fall, a new file
   starts at none; never a global count. Built as a Rust subcommand of the helper reading rustqual's JSON (the
   repository's tools are Rust). The numbers typed in code and the complexity, long-function and nesting findings
   are also fixed, not only held: a plan comes to the user from the read-only check's list. Splitting long files is at
   the queue's end (the user). Error
   handling is left as it is (the user: already good). The read-only check's report:
   scratch/reviews/rustqual_verified.md; its counts were too small, since it dropped tests and treated timing paths as
   exempt, while CODE.md lets a timing path break a rule only for measured time; the scope is all of src/ (rustqual
   runs on src/ only, legacy/ never counted as a use). 2314 A (the user): a number that is the whole of a `let` is
   allowed in tests only; in the program it is a named constant beside its owner, and the named-values check is
   tightened to match. 2315 A (the user): the fragments and the rest of the duplication are fixed on that scope, and
   the numbers, complexity and length findings redone on it; each fix is a named idea a person would recognize, as
   Sweep (a value a knob sweeps from its lowest to its highest by equal ratios) is for the drums, never a helper
   made only to pass the check; a likeness that is not one idea is left, saying why. Before building, the lane lists
   each proposed idea (its name, one sentence of what it is, and the places it replaces), and the list comes to the
   user. Every export byte for byte. 2316 B (the user): no new rule; the judgment stays with this item.
   Gap: move the page back to TypeScript 7 once typescript-eslint supports it.
   2318 A (the user): after C5, the model splits into two crates along its use: a set crate (the objects, the file
   format, values, setting kinds, validation, the music fundamentals, the read and edit scope; what engine,
   exporters, importers, song_writing, playback and document use) and an interface crate (pages, commands, the object
   references now called addresses, fields; what the session and drawing use); objects/choices/ dissolved, each
   closed list beside the object it belongs to and the truly shared ones in the fundamentals; addresses and kinds
   renamed for what they hold. The coordinator writes its design (each crate's line, which files go where, the two
   names) and brings it to the user before anything moves.
   Gaps: note spelling twice (heard_chords.rs, chord_text.rs; the user's 2573); the engine comparing
   guitar strokes as text; DOUBLINGS repeating NoteDoubling's words; the Draws lights from history (before
   2d6679ea7); loop_song test-only; the check blind to methods sharing a name; methods never using self (Setlist::place,
   solo.rs span, guitar.rs sounding_length, roll.rs snap_to_row); impl blocks away from their types (song_writing's
   DrumTrack, FillStyle, KitPieceKind, MemberType, ChosenSection; document's whole_pattern.rs; importers' TimedPitch).
   Gaps: G1 tabs and headings as buttons; G2 CommandKeys a one-field struct; G3
   Menu::commands test-only; 2449 (PatternPage::rows and PatternDrawing::rows still expect); the pattern commands
   &NotBuilt, then UiUserAction, is_built and the fallback go. The duplication beyond the duplication design's groups
   (the spec built from pairs, 12 copies in synthesis's tests; press(window, keys), 4 copies; list_edits'
   type_into_box repeating the reader's type_in_box).
   Gaps for N12: each line of development/checks/src/legacy_uses.txt until the port reaches it; four stale note
   citations (ENVELOPES.md, SYNTH_SAFETY.md, "LS2/LS4 in UX.md") with a fresh dead-code run; ARCHITECTURE.md's wording
   on reads; Setlist::free_name beside new_name (they count differently; merging could change exports).
   Where the scans' items go (coordinator's order): 1714's track rename with H4; 1714's General MIDI channel rule,
   1714's scene_notes and 1708's PlayableSong steps with N4 (playback and exporters); 1704 and 1707 (closed sets as
   one table: chord kinds, GuitarStroke, every ClosedSet, statement operators) and 1714's row kinds with N5; 1708's
   drums formula, 1703 (cognitive complexity limits) and 1706 (the quality target) with N12.
   Last of N12, when all the refactoring is done (the user): every rule file (CLAUDE.md, .claude/core/, .claude/rules/,
   the glossary, the lane skill) loses its "coming", "today", "until N…", "set aside until", pending and gap notes for
   what is now present, each rule then stating only how things are.
- 1599 A: each item only tests use moves into its own file's test module; AudioEngine::sounding, Patch::play,
  ObjectSetting::control and label, and the window's UiDetailsDescription::fields stay behind a testing feature; the
  dead-code list reports such items as "to move into the tests".

### G. Status messages on the page's title bar (the user, 3272, replacing the flash of 1529)
- A status message (a refusal's reason, for example) shows one space after the page's title, as "EDITING SCENE: foo |
  message"; everything that was to go to the flash or the top bar's stripe goes there instead, the bar having plenty
  of room; no flash is built.
- Undo and Redo show no status message (the user).
- The top bar's colored strip shows no status text: color only, except on Arrange the selected or playing scene's full
  name when it fits (the user likes the examples' scene names).
- Gap 1575: D (74f722357) hides "Playing from scene N" by comparing the status text with SetSession::playing_from(index);
  G replaces that with a typed message and removes the comparison.

### Order of the port's pages (1908 A)
No page of the port is built by hand before the design's N5 (the model declaring pages, tabs, blocks, tables, lists,
modes, bars and menus) has landed; each page of E, I, J, L, M, N and the wiring plan's steps is then built on those
declarations. The design's N9 is dropped (the text UI is not built; legacy/ is deleted in Z) and N11 is folded into
LCD.

A fault of the tools (run 222, 2026-12-19): record_main.sh leaves its `.making` folder when a record fails, and two
record-mains at once write into one folder (main_992b1933b held every description twice; removed). Fix: a lock or a
folder of each run's own, and the `.making` folder removed on failure.

### V. SYN-156's vactrol features first (the user, 2026-12-19)
The open-source vactrol models read at once by a Fable research agent, aiming to build SYN-156's vactrol features
apart from its other parts; then a discussion with the user. The vactrol features built; then the rest
of SYN-156. scratch/reviews/vactrol_research.md holds the open
vactrol and low-pass gate models read (the eurorack code, Csound's gate, the 2023 paper, every open VCV Rack plugin;
AGPL and unclear sources excluded), the comparison with our photocell.rs and low_pass_gate/, and the build's design.
No later run of SYN-156 (its vactrol features or the rest) researches the vactrols again: it reads that file. The
user's answers (2026-12-19): 3446 A: a full and a half strike's tails stay
about 1.5 times apart (the tail lingers a little less than today). 3448 A: Memory sets how much
the dose and the cell's history lengthen the fall (0 none, 100 full). 3449 B: accuracy matters more than keeping
earlier work that was inaccurate: the bright-end floor changes the level, and the export answers are recorded
anew. Build on the next free lane, in the research's steps: the cell's law in photocell.rs (two-part rise and fall,
the dose, the exact hyperbola), one law for every lighting, the resistance curve's series floor; each measured against its source, heard through sound_spec, its cost timed.

### N. What the text UI did that the window does not (a read-only scan of 2026-12-19, not the user's requests)
None of these is built until the user says yes to it; the key audit (3269) and the demos (EX33) are the user's own.
2. Labels that read as raw text, one test over every registry: today's test (fa6a84ea0) checks only unfilled
   templates on tracks' pages; it must walk each registry and catch file keys shown as labels.
5. A scale's page with its pickers: Root and Kind open as plain pickers; their declared grouped layouts (root_keyboard,
   kind_pages, the GM sounds' groups) are read only by legacy/; build them and a window test that opens each.
6. Reconfigure (step 23): the text UI's Reconfiguration picker has no match in the window; bring the user what it
   offered before building, since Details and the S and O keys now cover part of it.
7. A MIDI file dropped on the window opens it in Import MIDI (step 26; today a drop goes to open_set_file; the
   session's offer_import can serve it).
8. Step 31: the zoom and the sidebar's width remembered between runs; the startup and shutdown sounds (silent in every
   test); the audit of keys (a table of every key beside the window's action).
9. Rework every demo per EX33 (.claude/format/EXAMPLES.md), starting with 05_voice_leading on its Chords tab's Voice
   leading; compare exports and report any difference before recording; send 05's new sentence first; report which
   examples still use "More Generators", and why.

### Speed of the drawings (the user: exceptionally fast, since how fast they feel matters greatly)
From scratch/reviews/drawing_speed.md and page_speed.md (their tools in scratch/perf/), each measured before and
after. Left, shared causes first: hearing a note without copying the set and writing it to data and back
(preview.rs); the tallest tab's height stored per set revision (details.rs; timed first, since 38077d635's search of
every combination made each build costlier); a Choice field's choices not sent.

### DUP. The duplication review's fixes (scratch/reviews/duplication_review.md, F1 to F38, proposals 1 to 12; 3666 A)
One refactoring plan in the review's order, the safe ones first: one route builder and one "can it sound" question in
playback (no behavior change); a test of F31 (two generators of different kinds sharing a name); one table of General
MIDI sounds and shared genre tables. Each larger fix's design brought to the user first; every fix lands with every
export unchanged. First of the larger ones, a read-only measurement whether FluidSynth can give each track its own
player (its library, memory and cost, the crash two songs at once cause, wav.rs:22), before any design for its second
path (3667 A). One field-input handler in the session serving pages and dialogs alike, every field one object whatever
holds it, the window deciding nothing of what keys do to a field (3669 A). Scene View's code is kept (3670 B).

### WR. From the whole window's review (scratch/reviews/window_review.md), as the user answered
On a field the legend shows `[ ]` Adjust; the keys list does not list typing letters or digits (3677). `Tab` shows the
next tab on every page with tabs and Shift+Tab the one before; PgUp and PgDn scroll a long page (3678 A). Every
picker searches as a person types, narrowing its list (3679 A). On Arrange, deleting a clip, an empty scene or a track
with no clips happens at once, Ctrl+Z bringing it back, as the sidebar's unused items do (3689 A); deleting a generator
something uses asks, naming how many things use it, and Yes also takes it out of them, as a pattern in use does; the
interface rules gain that case (3690 A). Exporting asks before writing over an existing Ableton Live set, the first
time in a session (3691 A). A WAV export in which a track would be silent (one through FluidSynth when FluidSynth is
not installed) fails, with an error dialog saying "N tracks cannot be exported: FluidSynth is not installed" (3692,
3694, its wording given by the user). Opening a set in which tracks cannot play shows a dialog with OK to dismiss it, saying "N tracks cannot play: FluidSynth is not installed" (3693), and for
tracks sending MIDI to a device that is not connected, "N tracks cannot play: MIDI device (name) is not connected"
(3695, its wording given by the user), one line for each device with its own count, in the one dialog with the
FluidSynth line (3696 A); with one track, "1 track cannot play" and "1 track cannot be exported" (3697 A). The review's other findings wait for the user's yes.

### SA. The session audit's leftovers (scratch/reviews/session_audit.md)
Where the cursor goes after an outcome, worked out today by the window describing the page (prompts.rs focus), into
the session; CommandHost and the sidebar row read back from the description (list_row_item) gone; the window's
page_item pass-through removed; the file chooser waiting as one more kind of prompt, not its own `choosing` field
beside PromptState (5c72d2482 left two waiting mechanisms).

### LCD. The graphic LCD glass (1542 A): part of the port, right before the song wizard
Credits (the user, 2026-12-17): once the open non-LCD lanes finish fully (Fades on lane3; the speed item running on
lane), only LCD work runs; Arrange starts now on its own lane, done when Arrange is done. Grouping's counting (not LCD)
and the rest of the speed list wait. Arrange's "glowing" playing scene and clips (the user): the background of the playing scene's
header and its playing clips lit, a steady light, never pulsing, blinking or animated; the play and stop lights (▶ and ■
beside each clip and in the corner) and the sweeping lines stay as they work today. Arrange lands in steps, each whole
and proven (the user's permission). Order: headers, outlines, empty cells and the drum line; the lit background; the
drag look (3356 A: where it came from dashed and dim, a label with icon and name on the pointer, a heavy bar or outline
where it lands, nothing where it cannot, ESC puts it back; one look for every drag, Arrange's and the sidebar's; 3357 A: a pattern dropped on a clip's Patterns list is inserted
where it is dropped, a heavy bar between rows showing where, on "+ Add" at the end; a row of that list dragged to
another place in it reorders it (the user)); the
"+" columns and row; the repeat counts.
Next on the Arrange lane after its current step (3366 A): the record's build-time fixes A to D of
scratch/reviews/record_build_time.md (prune keeps unchanged crates' builds; the record reuses the check's build and
helper; main recorded once per commit from before_lane2, the one main worktree left by 3367 A).
After Arrange, on the one lane (3364 B): the tours cut to the stops that look unique, as scratch/reviews/tour_audit.md
proposes (one mechanism in tour.rs picturing each look once; the pattern drawings at 36 sizes; the three missing window
tests added; drum tabs kept where their fields differ), the tours' time measured
before and after. 3359 (the user): in the drag look's label on the pointer, a track shows its kind's icon and a scene shows its name
alone (a scene icon would add no information). The mockup is scratch/lcd_mockups/project/Arrange.dc.html.
Order of what is left (the user, 2026-12-17): the time signature's lines and Grouping (building); the Roll's taller
rows (3316 A); step 6, Arrange; step 8, the sidebar; then step 5's batch 3 (the keyboards) and batch 4 (dialogs, pickers, tables); the
keyswitch lights and the step dialogs' tour pictures; step 7, the curves (its details to the user first).
Typing in place (the user, 2026-12-18): a double click on a sidebar row (a pattern, and every other sidebar object
that can be renamed) renames it right there in the list, not in a dialog. Every field a person types text or a number
into is typed into in place, without a dialog (as 3375 for a grid's cells), shown so that it is obvious a value can be
typed there. 3417 A (the user): at rest a faint dotted line under a typed field's value; while typing it is boxed with
the cursor's heavy outline and shows a blinking caret; ENTER or a double click starts typing, ENTER keeps the value,
ESC puts it back.
3414 A (the user): a top-bar button removed in a narrow window is skipped by keyboard navigation; a person cannot
select a button that is not drawn (the page tells the session which buttons are shown).
3413 A (the user): a group line is plainly heavier than a beat line (e.g. 3 px), the bar's double line above it;
the same groupings show on the pattern grid (rows view) and the kit editor as on the Roll. 3415 A: the whole song
button is removed at its place in the order. 3416 (the user): the color strip's least width is about 7 characters,
and nothing is printed on it any more (its status text is noise; errors are dialogs); a later display on the
glass's foot only on the user's word.
The Grouping fault: the scan is removed (the user, 2026-12-19); waits for the user's
steps that reproduce it. The heavier group lines (3413 A) stay queued.
The chassis metal (3409 A, the user, 2026-12-18): the black faceplate and the button bars stay exactly as drawn; only
the metal between the glass and the circuit board changes. It is the groovebox's one chassis, drawn once as one
continuous piece attached to the box's outer rim: coming out of the top bar, the same unbroken edge all along the right
side, possibly passing under the main nav; never repeated as an inset around each pane (the sidebar, its search box,
the captions). The glass is seen through the faceplate's openings onto that one assembly.
A fault found by lane3 run 15: src/backend/src/daemon/sending.rs's Linux-only code names
errors::ERR_NO_SUCH_MIDI_DESTINATION, which is not defined, so a Linux build fails.
The boot's speed (3470 A, the user, 2026-12-19): profile the boot and the shutdown whole, every stage and every frame;
find what makes any frame slow (the power stage's longest frame is 80–114 ms alone; the whole-board layer's filter, fade, scale and clipping changing per
frame is the likely cause, unproven); fix each cause, aiming every frame at the normal 16 ms; measure before and
after; then tighten the boot test's 250 ms limit to what is achieved.
A fault on Arrange (the user, 2026-12-19): a click anywhere on the song's tile, its empty space included, selects it,
and a double click opens the song's page, as every other object's tile does; today the tile's empty space takes no
click. Check every tile of Arrange takes a click over its whole area (one rule for every tile). With it (the user):
the song page's field that chooses the song is labeled "Active song", not "Song" (the user). And the song's tile
shows the song's name ("song-1", "foo") in place of the word "SONG", as much of it as the tile has room
for (cut with "…" as other long names are).
Dragging a clip (3457 A): a
clip dragged onto an empty clip cell of a track of its kind moves there, its old cell left empty, as one undo step;
a track of another kind refuses with "<kind> patterns cannot be applied to <kind> tracks".
A clip's Patterns (the user, 2026-12-19): "+ Add" leaves the clip's Patterns box (setting aside, for this list by the
user's word, INTERFACE.md's "Every list a page adds to ends in a new-item row"); a pattern dragged from the sidebar may
be dropped anywhere in the box (below the last row adds it last); an "Add Pattern" button stands below the Patterns box
and above the button bar with Listen and Stop. Its dialog is at most 15 lines tall (scrolling past them): the
pattern's group is picked first, at its top, then the patterns of that group listed below it to pick from.
Global patterns (the user, 2026-12-19; a code design to the user before building): a Global toggle on a pattern's
Details page. Global means the pattern is available to the whole set (today every pattern is, so every existing
pattern starts Global and old sets are unchanged). 3450 (the user): a pattern with Global off belongs to the song it was
made in; 3451 A: a new pattern starts with Global off; 3452 B: turning Global off on a pattern other songs use gives
each of those songs its own copy, keeping the same name, the original staying with
the song it was made in. So a pattern's name is unique within its song and among global patterns, and two songs may
each have their own pattern of one name. 3453 (the user): older sets need no care, the program still being
in development: no compatibility work for patterns made before Global. 3454 B: turning Global on for a pattern whose
name another song's own pattern has renames the pattern turned global to the next free name ("bass-2"), with a status
saying so.
3432 (the user): the sidebar's Delete only
pertains to the sidebar's selection, never the page. 3430 A: Words stays
in its own second column of Details.
A group's page (the user, 2026-12-18): a click on a pattern group's heading in the sidebar opens a page of the group
on the right, where the group can be renamed (renaming it for every pattern in it) and nothing else for now. 3405 A: a
click on the heading's mark folds or opens it; a click on the group's name opens its page; ENTER or Space still folds.
The heading's mark is a right-pointing arrow when folded and a matching down-pointing arrow when open (the user), in
place of "+" and "-"; 3406 A: every heading that folds takes the arrows, the rows view's sections too ("▸ Basics").
A double click on a group's name also folds or opens the group (the user).
The wider sidebar is built with the narrow-window top bar
(3397 B), not by raising the least width.
3398 A: a long pattern name in the sidebar is cut with "…" so its kind icon shows (landed, 32245ccd8). 3399 A: a
pattern opened from the sidebar while a pattern's page is on top replaces that page (the path stays
`ARRANGE > … > PATTERN: pattern-2`; ESC goes to what was under the first). 3400 A: a dimmed button shows in the
lighter ink on every page and dialog (the lane's 4932).
Horizontal scrolling waits on 3390.
Then, after the sidebar's run now going (the user, 2026-12-18), in this order:
1. A fault: a pattern's lines do not follow a change of Grouping. Set a pattern's time signature to 7/8, open the Roll
   (its lines change), go back to Details, set Grouping to 2+3+2, open the Roll again: its lines have not changed.
   Every drawing of the pattern must follow both the time signature and Grouping.
2. 3375 (the user): a cell that takes a typed value (Degree, Octave, Gate, a
   number, the kit's Velocity and Chance lanes) is typed into in the cell itself, not in a dialog.
3. Maximum lengths (3376, the user): a name that does not show in a settings column (a rename dialog's name) takes 30
   characters; for a text field that shows in a settings column, a limit that would widen its column is brought to the
   user first, with what moves.
The runs on the Grouping fault and on the drag look run at high effort (the user, 2026-12-18).
The Keyswitch map (the user, 2026-12-18), after the Grouping fault: the note dialog and its keyboard are removed; the
Keyswitch map's table takes Note and Octave as columns of ordinary fields, set as every field is set, so the system is
simpler. The columns are Note, then Octave, then the description (the keyswitch's name); no note picker dialog
remains. A keyswitch counts (shows where keyswitches show) when its Note is not empty, no longer when its name is set;
its name defaults to "keyswitch-1", "keyswitch-2" and so on, and can be renamed; Octave defaults to 0 (the user,
2026-12-18) (this replaces the user's earlier faults of the note dialog: closing on a note, OK and Cancel without a box).
The Keyswitch map dialog keeps one width whichever of its columns the cursor is in. The LCD item "the Keyswitch
dialogs' keyboard" goes with the keyboard; drawing's line in CODE.md loses it in the same change.
The instrument's buttons (the user, 2026-12-18): Keyswitch map, then a gap, then Preview pattern, Listen and Stop, so
the pattern's button stands with the play and stop buttons; the gap is the model's group gap (bars.rs); 3380 A: every
row of buttons under a page takes a gap about the Stop button's width between groups, the top bar keeping its own; the lane reports whether tabs take gaps the same way.
Arrange's scene time (the user, 2026-12-18): the time in each scene's row (its length, looks/arrange.rs length_text)
counts down toward 0:00 while the scene plays, and shows the scene's length when it is not playing; 3408 A: a scene
whose clips all loop counts down through each pass and starts again from its length, as the clips' bars do.
A fault of every settings page (the user, 2026-12-18, confirmed on a mockup): the fields above the labeled columns (the
Name at the top of a Scene, Track or Pattern page, an Instrument page's Engine) are one column of their own spanning
the page, whose labels take the width of the first column's labels below, so their values start where that column's
values start; a value there runs to the right and moves no column. Name takes 30 characters there.
3377 (the user): Device's value comes from the operating system and is not typed by a person; it takes no limit and
is stored whole; only its display may be cut where a layout needs a limit. Every other one-line text takes 30
characters (the kit voice's name included, its column keeping room for 30).
The code design the lane wrote (run 10) is agreed: 1564 A (build as designed, on the character lattice), 1565 A (all
text drawings change together in one step), 1566 no velocity strip for now (accents are often used instead; velocity
stays editable on the Grid), 1567 B (the Roll's octave boundary takes no line of its own: the rows close up and the
boundary is drawn heavier), 1568 A (the play head a thin white glowing beam, the glass rule's one exception). These are
LCD.11 to LCD.15 in ../llamatron_designs/DESIGNS.md.
The user approved the mockups (https://claude.ai/artifact/MMafGffGvHGjHmMX2SWqNT) and made this the objective; every
later item is built on it. The agreed design is "The graphic LCD glass" (LCD.1–LCD.7) at the end of
../llamatron_designs/DESIGNS.md: read it first. The glass rule in CLAUDE.md now says the glass is a graphic LCD.
- Write the design for the code first and send it to the coordinator, unchanged, before building: how the session
  describes drawings as structure (cells, notes, lines, sections, the cursor) instead of lines of text, shared by the
  Roll, Grid, Kit, scale and draw drawings; how the window draws it (crisp lines and filled shapes in the ink and tints,
  snapped to a dot grid, laid on the character grid so text lines up); what the text UI keeps until it is deleted;
  files, types, tests, the places one new thing is declared, net lines by step, one other way.
- Then build one end to end and show pictures on all four glass colors before the rest: LCD.1 the cursor and LCD.2 the
  Roll first; then LCD.3 the Grid (contents and accordions unchanged) and the Kit; LCD.6 boxes, tables, pickers and
  dialogs; LCD.5 Arrange; LCD.4 the envelope, filter and LFO drawings; LCD.8 the sidebar (with the cursor's outline, its
  groups as accordions), which takes over L's kind icons. The keys off the glass stay as they are (1559 A). LCD.9: icons stay the window's own (icons.tsx).
- Layout rules and tours keep holding: text inside lines, nothing cut, the cursor visible on every page.
- The user, firmly: this is mostly a change of look and feel; breaking what works is not acceptable. Behavior stays
  unchanged (keys, clicks, cursor moves, scrolling, accordions, scale-aware rows, what each cell holds); only how it's
  drawn changes. The tests, main paths, tours, page walk and layout rules keep passing at every step; a rule changes
  only its view of characters that are now lines, and each such change is reported. Record what the page shows and does
  before each step and compare after. Exports byte for byte the same. Land one drawing at a time.
- The user on the grid: look and feel means nothing that works may break, NOT that drawings stay bound to the
  character grid. Drawings may leave the grid's granularity where it helps, the Roll above all (notes, lengths, gates,
  the cursor, the play head at any position and size). The design says which drawings leave the grid and which keep it,
  and how the gauges (lit segments, the cursor on a gauge, the log scale, a value above 0 lighting a block), fields,
  pickers and keys keep exactly the behavior they have now.
- LCD.8 (the sidebar): the mockup's lines were uneven on the right; every line on one right edge, rules of equal weight,
  a layout check that holds it, pictures looked at closely. The foot's Add key goes; the list's "+ Add" row and its key
  keep every way of adding in every mode; the foot's other keys stay, and the tours and keyboard walk still reach them.
- Agreed details: the Roll draws no piano keyboard (its rows scale-aware and labelled as today); the Grid's scale-aware
  lanes stay exactly as now; the envelope, filter and LFO drawings show only their curves (1550 A); icons stay the
  window's own (icons.tsx), tabs included.
- LCD.16: on the Roll a note still starts on a step; dragging its right edge changes its length in 1/64-note
  increments, never finer, down to a 1/64 note (the steps it covers by ties, the rest by the last step's gate); where
  the step size is 1/64 or shorter, one step at a time as today. `[` and `]` change a note's length by one step per
  press (1569 A); a note ending partway through a step first moves to the nearest step boundary in that direction
  (with 1/16 steps, a note 1¼ steps long becomes 2 steps with `]` and 1 step with `[`). Never write "whole step"
  for a step of the pattern: it means an interval in music.
- Folded into it (1908 A): the design's N11, the roles in the drawing crate, each front end mapping a role to its
  style in one place, built as each drawing is redrawn.
- Folded into it: F (the play head is LCD.2's beam) and K (the glow), both drawn the new way. The user (3273): the
  glowing line sweeps across Arrange's playing clips and scene, and across every pattern view (Roll, Grid, Kit) while
  it plays or is listened to.


### WS. The window's size (the user, 3856, 2026-12-17)
The Back to Arrange button is never hidden; the work aims at the average monitor's width, 1920 pixels. So: the
window's least width is the width at which the top bar shows every button whole (Import MIDI's included); the top bar
never hides or scrolls a button; the records and tours take their pictures 1920 wide. 3920 B (Help's keys list shows a chevron at each edge it
scrolls past). 3931 C (a recording opens on Arrange and quits once the music ends). 3957: nothing now (the stripe's text
moves to the page's title bar, item G, 3272).

### SV. Right after LCD (the user, 3260, 3261)
- The scene view (the wiring plan's step 28).
- G, status messages on the page's title bar after its title (3272; it replaces the flash, which is not built).
- The key audit, the wiring plan's step 31 (the user, 3269: after the LCD glass).
- What the wiring plan's steps 25 and 26 add beyond the text UI: the export's progress bar, where the files went,
  Show in Finder, Cancel and its other upgrades; anything of Load MIDI the text UI did not do.

### TA. The tests as a person uses the window (the user, 3267; after the LCD glass)
After the LCD glass work, the tests are checked for whether they use the window as a person does, by the mouse and by
the keyboard, since the testing code appears to take shortcuts and not test every layer properly. Example of the
fault: the "+" column test scrolled the grid itself, so it passed while the right arrow could not reach a drum track's "+" (3262).
The review is scratch/reviews/tests_review.md (findings 1 to 16). One plan (3671 A), in order: the shared reader first
(a button clicked by its word, as the page sends it, region then action; the cursor walked to Arrange's cells and a
pattern's steps by keys; opening by double click and ENTER; reads of kit hits, rows cells and playing; then window()
narrowed); the window's tests converted file by file, arrange_edits_tests.rs first, then tests/mod.rs, list_edits,
field_edit, then the patterns' files; the door fixed (one pointer function that fails when the element is not what is
drawn at its middle, keys to the caret's element, a wheel step, both clicks of a double click, no scroll writes);
counted presses replaced by pressing until the cursor stands on its target; UiPageWalk and UiFieldEditWalk rebuilt on
the reader, their copied helpers deleted. Each step lands with every test passing. No real window in any automatic run
(3674 A): the menu and clipboard tests replaced by headless ones (the menus' description, a stand-in clipboard);
make -f Makefile.dev test-window and measure-window stay as tools run on purpose. Screenshots stay part of the push,
made from the headless record.

### DR. A review for duplication (the user, 3268; after the LCD glass)
A read-only review agent on the Fable model,
writing to scratch/reviews/: types and functions that copy another crate's or module's (as move 2's OpenPicker,
Confirmation and AnswerButton copied the session's PromptState, DialogValues and Reply), functions that only pass a
call on, two paths doing one job, and other poor reuse or sloppy design; its findings brought to the user. It also
lists every place an engine is a special case for listening, previewing, exporting or playing (FluidSynth is a
different engine, but a person expects it to feel the same as any other oscillator and needs the same previewing,
exporting, live playback and everything else), as the text UI's sound picker listened only through FluidSynth.

### W. The song wizard (the wiring plan's step 27)
The port's plan is scratch/reviews/wizard_port_plan.md (steps W1 to W7, then M1 to M4). Decided: the wizard's choices
stay declared in song_writing, its crate line becoming "the song wizard's music, and the choices a song is made from"
(3954 A); ESC with choices not applied asks "Close the song wizard (the song is not added)?" (3955 A); legacy's wizard
folder is deleted in W6, once its 36 tests are window tests (3956 A); the port into the window (W1 to W7) is finished
first, then the choruses and the verses are improved, uninterrupted (3957). The Form and Band tabs show
their list beside the chosen row's settings, as WIZ-59.31 draws (3953 A). The buttons are "Listen", "With band",
"Another take", "Edit notes" and "Apply" (3961 A); Energy shows as a bar in the Form tab's list from the first step
(3962 A); no Back and Next buttons (3964 A); W1 lands on main alone for the user to try (3965 A). The wizard's choices
a song was made with are kept in memory, never in the set file, so the wizard can be opened on that song again with
them while the program runs, and they are gone when it quits (3963); the song's unused WIZARD setting
(src/model/src/objects/song/settings.rs) is removed from the set file's format in that same step (3968 A).
The legend, for the next window lane after the update (3966 A as refined, 3967 A): always at least one line, holding
room for the longest legend any one place on the page can show at the window's current width, so it never moves while
the window keeps its size and is worked out again on a resize; the walk over the page's places that this needs is
measured first (lane run 42's 8310 found the height in widgets.css, .page-legend's min-height of three lines from
--page-legend-lines, carried over from the text UI).
Research running on Fable (2026-12-21), each writing ../llamatron_designs/research/<name>.md with its design draft and
questions, then queued to build in this order once the user answers its questions: BoxBlaster (SYN-169,
boxblaster.md), Shimmer (SYN-171, shimmer.md, a scratch model first), the riser synth (SYN-33, riser.md), the brass
synth (SYN-34, brass_synth.md), the Choir engine (SYN-36, choir.md), and Variance (SYN-56, variance.md); and physically modeled
percussion and plucks (physical_percussion.md: tuned plastic pipes struck different ways, plucks, acoustic drums,
tuned percussion; with SYN-62 Modal and Plucked); and the stereo enhancer (SYN-145, stereo_enhancer.md), the drives
(SYN-118 with SYN-143 and SYN-168, drives.md), the amp models (SYN-119, amp_models.md), and the wavefolder and
waveshaper (SYN-105, wavefolder_waveshaper.md) (3970); and the phase distortion synth (SYN-130,
phase_distortion.md); and Tape Effects, Wow & Flutter renamed with cassette types (SYN-194, tape_effects.md). The earlier notes
(.claude/notes/research/vhs.md, shimmer.md, variance.md) are local and git-ignored, not in the repository's history.
Landed 2026-12-21: lane2 run 253 (a6290bb6c, 0562fdbd9 SYN-193 finished: a drum voice track plays every key in the
set's Drum octave, a built-in kit's key by its place in its octave; ae083387c the Cannot play dialog's plain reason and
the play head tests on a test clock; a97d6cd56); lane run 42 (592812e93, the artwork's spacing, 35% lighter, every page
picture's padding, the tree's ground gone, the llama whole, the Song notes without the clef). 3976 A: the Generator page's tree floats above the rule like every page picture. 3977 A: a key recorded into a drum
voice pattern stays MIDI 36; and where the program names that note it must name it C1 (the user): after the update, a
lane first finds every place a drum voice pattern's note is named or numbered (the drum Roll's rows label MIDI 36 C1, while the Octave row shows 3 and the step displays C3) and brings
the user the one way they would agree, changing nothing before the user's yes, since melodic patterns share the
Octave row. Coordinator's decision 8266 A: the three pattern_mouse right-edge drag tests go on the test clock too, so the record comparison covers them.
First after the user's update (3960 A): Speech's two bugs (SYN-192: the shrill r of "robinson" on a long flat C3,
and MIDI keys playing nothing when the preview pattern holds words), each reproduced by a test first, in a lane; and a
read-only Fable research agent on improving the speech synth for SYN-191's voices (stress, creak, efficient formant
synthesis, licenses named).
Queued for after the user's update (3959): the test audit's T1, T4, T5, T6, T8, T9 and T11
(scratch/reviews/test_audit.md), T1 and T4 first, each test's cores then measured, threads-required set only to what
each was measured to use and kept only if the tests step is faster like for like.
After LCD. As scratch/UX_WIRING_PLAN.md step 27 says. When porting and completing it (the user, 2026-12-17), read and
use the Musician's planned fixes (the queue's "Musician's fixes": 3296 to 3305 in scratch/reviews/musician_review.md,
3310 A, 3311 A; among them, the wizard's drummer never gives way, 3299, and the wizard never fills a Musician's
Sections table, 3300) and Phrasing from the meter (GEN-25), so the songs it writes use them. The Musician's design has changed (3348 A): it has no Instrument role any more, so
the wizard writes each part in its player's range and sets a Musician's Gives way and Notes itself. The work may have been in
the middle of improving the choruses it writes (find where that stood in the wizard's ideas and designs); the user also
wants improved verses.

### Z. The end of the port
The wiring plan's steps 32 (the review of the whole window, brought to the user; nothing deleted before the user's
yes), 33 (the text UI deleted) and 34 (documents and rules).


### P2. Errors prevented instead of refused (1834: after all the window's port work completes)
Run 30's list, each changed so the error cannot happen (a choice greyed or left out, a value held to its range, a key
not offered), each shown to the user before it is built: G1 Munge lists munges whose needs fail (Crop with nothing
after); G2 Load over with no other pattern of its kind; G3 Delete of the song's last scene, or of a scene or track
with clips while playing; G4 Paste among the other kind of track; G5 K on the Roll with no note under the cursor;
G6 Degree stepped past the scale's top or bottom stops at the edge but still refuses; G7 Bksp on a clip's only
pattern; G8 Listen when the instrument plays nothing; G9 New set and Save while the song wizard's notes are open;
G10 dropping an item where nothing of its kind is taken; G11 More generators when the set has none; G12 typed numbers
out of range held to the range, as Size's [ and ] are.

### Order now (the user: the window's port finished first where possible, the refactoring items after it where that needs little rework)
- lane: 2321 (in progress), 2860 B, 2708 A, then G, M, N.4, N.7. lane2: the generator editors (bar, grooves, chords),
  then E, then its items A to F. lane3: its current batch, then N.1, N.2, N.3, N.5, N.6. lane4: the documents as
  features land. Then the LCD design, W, Z, P2. C4 is finished as it stands (2935 A, the user): the window works out a
  page's places and moves the cursor over them, the session storing which place it stands on (CODE.md); the places
  design is deleted. The session audit (scratch/reviews/session_audit.md) and the user's 2936 A: lane, after its
  queued requests, makes moves 1 (one undo-step function), 2 (open dialogs wholly the session's), 3 (a command's result
  and Undo in the session), 5 (one page-address-to-item function, the clip check on Song), 6 (the file chooser a
  prompt); lane2 keeps move 4 (the rows edits into the model) as item F. 3250 A (the user): move 5's one resolver,
  PageAddress::item, serves Delete and Rename on every page standing for a named thing (a generator's Name renames it;
  Bksp on a track's or scene's page deletes it as on Arrange).
  The refactoring's rest (2313, 2318, 2319, N10, N12, the end of the queue) after the port.

### Waiting on the user
- Nothing.

## Now: the song wizard

- OTH-111 Crates that earn their keep: its development tools as two programs with modes first, before the rest of
  OTH-109.
- OTH-109 The file format only behind the API, as self-sufficient objects, before any other work, with OTH-108 in it:
  first the objects, then the pages described by them (declarative).
- OTH-111 Crates that earn their keep, straight after OTH-109.
- OTH-112 The push times its steps, once the refactoring is done.
- OTH-113 Profiling an export, straight after OTH-112.
- WIZ-1 The wizard in Rust, in the order of WIZ-59.58, each step in full, except that everything a person can edit
  and every page's layout come first: every choice the wizard makes given a field, the Form tab's step (its form
  questions, endings, joins, fades, Outro and Drum solo kinds, each working in the made song) and the Composition
  tab's step. Refinements of what the wizard writes that add no field and change no page come after.

When a question about the wizard waits on the user, go on with the wizard's other steps, or synth work that needs no
mockup.

## Next: the synths (finish the outstanding synth work, then the other engines with their demos)

- SYN-174 The Organ's key click improved by research.
- SYN-156 Asheville, OH3 and the filters made warm and alive.
- SYN-157 The reverbs closer to their units.
- SYN-129 Ultrasawrus evolved into a wavetable synth.
- SYN-158 MultiTap's Analog mode closer to the device.
- SYN-169 BoxBlaster (its settings' names and mockup with the user first).
- SYN-171 Shimmer (a scratch model, then its settings' names and mockup with the user).
- SYN-168 A germanium fuzz (designed with the user first).
- SYN-145 Stereo Enhancer (designed with the user first).
- SYN-106 An ensemble effect.
- SYN-128 SyncDrum.
- SYN-124 The Mod Matrix redesigned.
- SYN-31 Drone; SYN-111 Glitch2; SYN-115 Glitch3.
- SYN-130 A phase distortion synth.
- SYN-117 Kick; SYN-113 Spectral; SYN-107 Bucket Brigade Delay.
- SYN-108 The open vactrols read.
- SYN-105 A wavefolder and a waveshaper; SYN-120 A wave multiplier; SYN-118 Better drive effects; SYN-119 Better amp models.
- SYN-52 Bitcrush rebuilt as an 8-bit converter.
- OTH-29 The declarative widget set: OTH-29.35, .30, .31, .23, .24, .26, .25, .27, .28, .32, .33, .29, .36, .37, .34.
- OTH-29 The Rust testing strategy: OTH-29.1, .2, and its page tests.
- OTH-105 The testing of gauges.
- SYN-1 A synth component in one place (designed with the user first).
- OTH-1 Each oscillator its own implementation; OTH-2 The settings pages' shared trait narrowed; OTH-3 The readers on
  their objects, and the Realizer by subject.
- OTH-93 No bare yes or no, and no tuple parameters.
- OTH-104 Named structs for three returned values.
- OTH-94 Settings pages say what each field writes (designed with the user first).
- SYN-50 The rest of the instruments on several cores.
- SYN-73 Steps, a per-frame table for every engine; SYN-74 Glissando and LFO extras.
- OTH-29 Page tests that read the page.
- SYN-48 Stereo.
- OTH-30 The coverage report.
- OTH-33 No YAML in strings.
- OTH-38 One source for each rule of the code; OTH-39 Undo recorded only when the set changed.
- OTH-40 Checked writes and a lock-free sender; OTH-41 Dead code and comments.
- OTH-42 Settings pages by field.
- UX-1 New names without a dash.
- DEM-1 Engines and effects under each synth demo.
- SYN-6 Figures; SYN-7 MultiLFO; SYN-5 Snail's faster mode; SYN-2 New-instrument choices
   (mockup).
- SYN-21 The drum instruments (mockup)
- SYN-55 Spectral; SYN-56 Variance.
- SYN-33 A riser synth; SYN-102 MechaDrum's crash.
- SYN-41 The agreed engines' designs, each with its demo from DEMO_IDEAS (log_garden first, with ComplexOsc).
- SYN-25 Asheville's polyphonic mode; SYN-3 The Engine tab's rest; SYN-4 The Mod Matrix's destinations.
- SYN-160 A gentle bus compressor (designed with the user first).
- OTH-11 Drum-kit sequencing, at the end of all synth work.

When a question waits on the user, do synth work that needs no mockup.

## Then

- GEN-2 A generator as a self-contained plugin.
- UX-6 The wording of everything shown, then the small ones in the file's order.
- OTHER_IDEAS' sections Export, Import and Playback, then The Code.
- OTH-9 Transposition; GEN-8 ChordToNote; GEN-7 Math.

## Bottom

- SYN-36 A Choir engine; SYN-34 A brass synth; SYN-35 Brass and wind.
- DEM-18 The concept examples on the built-in generators; DEM-19 The homages rewritten.
- OTHER_IDEAS' section The Documents and the Tools.
- UX-14 Listening to a drum-track pattern.
- UX-16 Drawing only what changed; UX-17 Smoother gauges.
- UX-60 J for Jump, everywhere.
- UX-61 FluidSynth chosen as a person expects.
- UX-62 Drum pages saying so.
- UX-63 A DRUM column on the Instruments page.
- SYN-69 Sine first on the Basic oscillators.
- UX-64 Drum engines first for a drum instrument.
- SYN-23 Asheville's later-version features; SYN-24 Asheville-Poly.
- SYN-72 The Mod Matrix names each destination by its block.
- Each file's More Ideas section, in the order it stands, alongside the work above where an idea fits it.
- OTH-6 The documents' third concise pass, last of all.
- SYN-81 The drums at a high rate; SYN-83 The Diode's nonlinear circuit; SYN-84 Asheville's mixer, Ring and Feedback;
  SYN-89 Bitcrush rounding at the tick; SYN-92 Smooth controls; SYN-93 The Ladder at 16x when
  driven; SYN-94 Oversampling from what can be reached; SYN-95 A cleaner band-limited step; SYN-98 The tone control's circuit; SYN-99 The bucket brigade's
  short delays.
- UX-68 The play head in a preview pattern.
- SYN-71 New filter characters.
- SYN-125 A noise synth of two oscillators that write each other's tune.
- SYN-135 The costliest oscillators measured and made faster; SYN-136 The costlier effects reviewed for speed.
- OTH-106 Release builds fully optimized.
- SYN-143 Drive's Fold anti-aliased in closed form.
- OTH-107 Each component's strings its own.
- OTH-108 The importer through the model's API.
- GEN-24 A note pushed before its clip's start (discussed with the user first).
- OTH-114 A test of controller sweeps through MIDI.
- UX-72 Icons of llamatron's own.
- Manipulate (the user): Munge is renamed Manipulate wherever a person sees it: the action's title and legend word,
  its dialogs, the keys list, the documents and the glossary. 1886 A: the code's names follow (Munge, munge_groups,
  the munges table and every other), one word everywhere. 1887 A: the key stays M.
- Names review (the user): a Fable agent reviews the names of every struct and function in the program and writes a
  report, in scratch/reviews/, suggesting changes so that each is named as a programmer with musical experience would
  name it.
- Long files (the user): the files rustqual finds long (82 outside tests, such as model/src/objects/pattern/rows.rs at
  947 lines and song_writing/src/writing/mod.rs with 5 independent groups) split where they hold more than one
  responsibility, from the read-only check's list (scratch/reviews/rustqual_verified.md); the per-file baseline of
  2313 holds them from growing meanwhile.
- A blank line between a page's sides and its tabs (the user, 2555; lane with its tabs), for every page with both.
- The pattern editor's vertical gauges by the mouse (the user, 2571, 2572 A; lane2): on the Degree gauge and the
  offsets gauge, a click at a height or a drag up and down sets the step's value there, one undo step; a right click
  deletes it as Bksp does; keys and focus unchanged.
- The generator editors, the next free lane (the user, 2681 A; the WORKFLOW rule that a screen comes with a drawing
  set aside for these editors only): every field drawn ControlKind::OwnEditor gets its editor, ported as the text UI
  had it (legacy/tracker/src/pages/generators/) on the application's existing kinds, opened from the field by ENTER
  or a double click, ESC returning: the Generators list of a track and a scene, the step rows (Arp, Timing), the
  offsets editor, the drift values, Musician's sections, the guitar bar (Accompaniment), the chords editor. The
  step-row editor first, end to end, for the user to try; the guitar bar's and the chords editor's first versions
  shown to the user before they are finished.
- The documents for the application (the user, 2575 A to 2579 A; lane4, a fourth lane, 1907 A set aside for it):
  README.md, docs/, development/developer_docs/ and .claude/reference/KEYMAP.md describe the application as it is,
  never the text UI, nor "the window"; screenshots are the recorder's PNGs of the real page, replacing the 85 SVGs;
  a missing feature says "(not available in the application yet, porting in progress)"; small batches landed on main
  for the user to edit. Cores 4, 4, 4 and 3. The user's answers: 2640 A (a page whose picture the recorder lacks has
  none for now, its old picture deleted; a recorder stop walking every component of each kind, and the songs
  dropdown, Help's keys list, the Export dialog and a playing Arrange, joins the queue for a code lane, lane4 adding
  the pictures after); 2641 A with the user's understanding: screenshots are 1280 by 800 PNGs, kept in git only on
  the gh-pages branch (one commit, force-pushed by publish_docs.sh, no history); on main docs/screenshots/ is in
  .gitignore and made by a development script from the recorder's pictures by one table of names (picture to page),
  which build_docs.sh copies into the site; the 85 tracked SVGs leave main. 2642 A (once KEYMAP and the screenshots
  are rewritten, .claude/rules/DOCS.md's line and CLAUDE.md's KEYMAP line say the screenshots come from the recorder
  and the key map from the key table; the coordinator edits them). 2643 A (below).
- Pictures of every part for the documents, the next free code lane, first (the user: real
  pictures of the synth's parts, and of the other places the user called stale, included now; 2693): a recorder tour
  (src/ux/tauri/tests/end_to_end/) walking the registries, one stop for every component of each kind (each oscillator type, envelope, filter, amp, effect, modulator, drum machine) on its page,
  and the songs dropdown, Help's keys list, the Export dialog and a playing Arrange; never a list kept by hand
  (TESTING.md); then lane4 adds each picture to its page through make_screenshots.sh's table. The generator editors'
  pictures follow their port.
- A text box stops at its value's length limit (the user, 2700; lane): typed or pasted, the limit from the value's
  declaration, once for the text input kind.
- Open's file chooser (the user, 2698; lane): started from a terminal in a checkout, it starts in that folder
  (from the desktop, as today); only files ending in .yml may be chosen. Save As and Export unchanged.
- Every button's tooltip shows its key (the user, 2697): "Back to Arrange (Esc)"; set aside by the user for now
  (2706: Esc goes back one layer, so it reaches Arrange only from a page opened straight from Arrange). Tooltips stay
  WebKit's own (2695: even if they are slow).
- A groove's cells table scrolls sideways (the user, 2710 B: whatever does not fit scrolls).
- The Munge dialog in tabs (the user, 3100 A; lane3 next): tabs in alphabetical order, Clear, Copy, Random, Reverse,
  Roll, Shape, Splice, each tab's munges sorted alphabetically: Clear (clear all except pitch, clear chords, clear
  conditions, clear every Nth step (N), crop); Copy (the four copy before/after to start/end, mirror); Random (humanize
  velocity (N), randomize after, randomize all, randomize before, randomize pitches, randomize rhythm); Reverse (pivot,
  reverse after, reverse all, reverse before, reverse pitches); Roll (roll left (N), roll left at cursor, roll right
  (N), roll right at cursor); Shape (apply voice leading, both; divide long notes; invert melody; join repeated notes;
  smooth CCs; smooth velocity); Splice (interleave (pattern), splice at cursor, splice after, splice before, split into
  new patterns (N)). Every label's "(cursor)" reads "(at cursor)", e.g. "crop (at cursor)", "splice (pattern, at
  cursor)". The groups declared once in the munge table (model/src/objects/pattern/munge_table.rs, labels.rs).
- An edit never stops listening (the user, 2937; lane): opening a dialog or editing the pattern leaves the listening
  playing, the change heard from the pattern's next time round.
- The editors finished as the text UI had them, without asking first (the user, 2933: everything
  completed without asking, kept as it worked before, since it did work then); 2934 B (the row says
  "Step"); 2712 B (a hit with no velocity of its own drawn █, the "?" telling it apart); 2713 A (a click on an active
  Play or Listen button stops it, lane); 2711 A (the Chord dialog changed height moving down a list: reproduce in the
  page, lane).
- Grooves editable by mouse and keys (the user, 3012; lane2, after the guitar bar's first picture): the text UI's
  groove editor on the editor mechanism, with the cells' scrolling and the remarks' wrap.
- The tabs' More marks drawn with Font Awesome's backward and forward icons (the user, 2714; lane3).
- A dialog keeps its size while its values change (the user, 2566; lane): the Chord dialog first, sized to its
  widest and tallest possible content, the rule of the dialog kind.
- L starts and stops listening, Space stops the song only on Arrange (the user, 2561, 2568 A; lane2): an Active
  command takes its own keys and turns itself off (Play by Space on Arrange, Listen by L); Stop keeps no keys and
  stays a button.
- Every dialog with three cells of room on its left and right (the user, 2478 B; lane); the Help dialog's body on
  both tabs lined up with its first tab's label text, no indent of its own (the user, replacing 2477's centering);
  the keys list one row per sidebar mode (2473 A).
- Mouse field entry (the user wants it soon; scratch/reviews/mouse_field_entry.md): a double click is Enter's act on
  every grid's cell, the kit's double-click defect, Degree and Octave's entry (2553, lane2); the Chord dialog's Borrow
  fly-out chosen by one click and the step dialogs' double click flipping twice (2554, lane); the user's answers:
  2550 B (a right click gives a value back, as Bksp, on settings fields (lane) and grid cells (lane2); never on a list
  row), 2551 (no new gauges and no drag for now; a double click on every number field opens its entry box, Stepped
  and StepOnly included: 2558, lane), 2552 B (a right click on a roll note takes it away, lane2), 2475 B (a click on
  the legend's Adjust does nothing). The secondary button reaches every target by one rule in point() (2556, lane2).
- The mouse on the rows view's cells (the user, 2472 B; lane2 with C4): a click on a toggle cell or the accidental
  cell the cursor is already on changes it as Space does; a double click on a cell opens its picker where it has a
  list of values, else its entry dialog (a number without a list, a text). Once for the kind, in the session's grid
  input.
- The model's objects/ reorganized (2319, the user: at the queue's end, planned as proposed): Song (song/mod.rs, about
  1,000 lines, 84 functions) and Pattern (pattern/mod.rs, about 1,000 lines, 67 functions, with notes, chord tones,
  kit hits and edits) split by job, each job its own type and file in the object's folder (the song's arrangement of
  scenes, tracks and clips apart from its settings and its uses; the pattern's storage, notes, edits and checks);
  every loose file of objects/ (fluidsynth_tracks.rs, track_type.rs, fracturing.rs, row_choices.rs, rename.rs,
  naming.rs, ids.rs, built_ins.rs) placed with its owner; pattern/rows.rs's Plain checked against the core's Data and
  made one where it can be. The coordinator writes its design and brings it to the user before anything moves.
- The complexity limit's rest (1703 A; moved to the end of the queue by the user): the worst functions in
  the files other lanes held (ux window/mod.rs, session pattern_page/rows/edits.rs, model pattern_rows/shown.rs, the
  drawing crate, engine and playback, synthesis's asheville sample with its time measured), each crate's limit
  lowered as they are split (scratch/reviews/lane3_left.md lists them).
- A tab's enabled toggle clicked on the tab itself (the user, 3271: a tab's toggle shows whether
  it is enabled but cannot be clicked on the tab; it should also take a click of the mouse there).
- Grouping's counting (3350 A; UX-77's entry holds it): sixteenths in meters
  over a quarter (the tresillo's 3+3+2), the bottom note in eighth meters, "(each beat)" and "(usual)" when unset;
  the picker's short list per meter (3351 A); the new time signatures 5/8, 6/4, 7/4, 10/8, 11/8, 13/8, 15/8 and the
  sorted order (3352 A).
- 3360 A, with Grouping's counting: when a pattern's time signature is changed (its own, or the song's it takes) and
  its length no longer fills whole bars, a dialog asks "Fit (pattern-1) to 9/8?" with buttons for the nearest whole-bar
  lengths at or above the current one ("18 steps (1 bar)", "36 steps (2 bars)") and "Keep 16 steps"; the lengthening
  adds empty steps at the end and never cuts notes; a pattern that fits is never asked about.
- GEN-25, Phrasing from the meter (agreed 3335 A; its ideas file entry holds the design), right after UX-77's lines
  and grouping, which it needs; the three demos using Phrasing sound the same where possible, at least close.
- The chords editor's parts that are choices (Quality, Scale, Tensions) go round at their ends with `[` and `]`, as
  every row of choices does (4011); the Degree stays held at its ends, being a number (4060); docs/generators/CHORDS.md's
  key table changed with it. Left from lane3's run 150, which wrote it and set it aside unlanded.
- The set file format's cleanup (the user, 3337 A, 3343 A: after the LCD work and Fades, before Musician's fixes; one
  feature on one lane, landing whole): the findings 1 to 15 of scratch/reviews/file_format_audit.md (every value plain
  data of its kind; no unit words, packed values or several spellings), with 3340 A (a setting only on or off is `true`
  or `false`; a choice whose word is "off" is written `none` in the file, still shown "Off"), 3341 A (no groove is
  `false` on songs, tracks and scenes; `null` stays "unset, follow the level above"; a groove named "false" is written
  quoted), and the same for every setting that takes a text such as a name and can also be turned off (the user):
  `false` is off, unset is left out (or `null` in a list), a text is the value, one general mechanism for every such
  setting; 3346 A: a track or scene can still turn the song's groove off, its picker showing the song's groove first,
  marked as from above, and "no groove" as a choice), 3342 A (files saved after the switch read by YAML
  1.2's rules; older files read as today). A migration for older files; every export unchanged byte for byte.
- Musician's fixes (the user, 3306 A: fixed for now, without bringing the design): the findings 3296 to 3305
  in scratch/reviews/musician_review.md; 3310 A (a Musician follows Chords from whatever its Instrument, except on a
  drum track); 3311 A (Some and Often about 6 dB and 12 dB softer, Often also drops the notes between the beats, Plays
  in the gaps silent under a tune that never rests); tests that check what is heard. 3348 A: the Musician's Instrument
  (its role) is removed: no range folding (the song wizard writes each part in its player's range), Gives way defaults
  to "none" and Notes to "as written"; no conversion as a file opens (the user): every shipped set with a Musician's
  Instrument is rewritten with the Gives way and Notes it implied, each export that changes named with why. The rule "every setting has a default, so older files load" is set
  aside for this key by the user's instruction: an older file of a person's holding it is refused, naming it.
- UX-78, a file dialog on the glass in place of the system's chooser (the user: at the bottom of the queue; its ideas
  file entry holds what was asked).
- UX-79, the song chooser a dialog on the glass (the user: at the bottom of the queue; its ideas file entry holds what
  was asked).
- The paint roller button (the next glass color) loses its red background color (the user, 2026-12-17: at the bottom
  of the queue).
- The boot's circuit board has one button battery, no more (the user, 2026-12-18, for realism; 2026-12-19: low
  priority, at the end of the queue). The serial adapter centered across the sidebar is dropped (the user, 2026-12-19).
- The clean-slate review's other steps (scratch/reviews/clean_slate_architecture.md section 5), each designed and
  brought to the user before building, in the review's order (3791 A, the user: at the end of the current
  queue): shared genre base records and one General MIDI sound table; the sound parts behind traits, measured for
  speed first; every instrument as one kind of source in the backend; one builder of sets; one type of timed event.
- N.9, the demos reworked per EX33, as port item N.9 says (the user, 3270: at the end of the
  queue): last of everything.
