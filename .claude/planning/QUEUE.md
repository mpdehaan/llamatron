# Work Queue

The order of work, and nothing else: not a master file, since the ideas files decide what is wanted. Each line names an
idea by its ID and bold name; the ID's prefix names its ideas file in `../llamatron_designs/` (SYN for SYNTH_IDEAS, GEN for
GENERATOR_IDEAS, WIZ for WIZARD_IDEAS, DEM for DEMO_IDEAS, UX for UX_IDEAS, OTH for OTHER_IDEAS), where what it is lives.
Before starting a line, check its idea is still in its file; if it is gone, it was likely done on another computer: check
`git log` and drop the line.

## The order of work (the user, 2026-12-19, 2026-12-20)

Then, for the next synth lane free: Grain made audible (SYN-184); Asheville's sub levels and sine waves (SYN-185);
the Growl filter's defaults (SYN-180.8); the Growl oscillator's character (SYN-180.9), measured before and after;
levels that follow how loud they sound (SYN-186); Mod Matrix routes dropped
with the component they name (SYN-188). Then the chip oscillators (the user, 3732 A, every one approved): the table
oscillators' level and bands (SYN-26), then SID closer to its chip (SYN-27), then Pocket closer to its chip (SYN-28),
SID's Ring and synced triangle (SYN-90) and SID's envelope allocating nothing (SYN-100). Then the oscillators'
character (SYN-96, the user: "lets put it in the queue"), each engine's values from its own notes and the general
chapter (QUALITY_RESEARCH.md), never from Growl's; which engines beyond Basic and Oh3 it covers is asked first.

When every synth item in this queue is done: a read-only research agent on Fable on where the synth code could share
more, by common methods (possibly with parameters), structs and other changes, the different sounds kept (the user:
"it seems that every synth is possibly very much doing its own thing. The different sounds are important, but this may
cause maintaince headaches and code sprawl"); its findings come to the user as questions.

Next for the window lane, after its speed items: a tab's top fields above its columns on every page (UX-72).

Next for the first lane free: the Low-pass gate type removed from the Filter and the Amp, the Vactrol envelope and the
photocell kept (3686 A); no older set is converted (3687, the user); the one demo using it, Zap swing kapow
(examples/mashups/electronic/zap_swing_kapow.yml), deleted with every page and recorded answer naming it (3688, the
user: "just delete this example demo").

Now, in lanes: the legend back in the glass (3621 A, 3622 A), then Growl's edge (SYN-180.5); Drone's grit and
Parameter drift (SYN-31.20, 31.21); a fresh play seed for every play (3630 A). Next: Home by position on the page (the
user: on an instrument page's Wave, Home goes to Track); live edits heard at once, starting with MIDI keys on the
instrument page (SYN-182); Global settings with Audition velocity (GLOBAL-1); Drone's Growl band at 4 times (SYN-180.6, 3664 A); the Growl oscillator type, its research first (SYN-180.1); the speed of the drawings' and pages' remaining items,
the port's items N left, and the session audit's leftovers (SA), in that order; the speaker safety work (SAFE-1); the
duplication review's plan (DUP below); the tests as a person uses the window (TA below); the scene view (SV, the wiring plan's step 28; its code in scene_notes.rs and
heard_chords.rs is kept for it, 3670 B); Drone's
feedback, then its machine, each heard first (SYN-31.14); the Chorus's Quick, Shimmer, Dimensional and the Ensemble's
lines, each heard first (SYN-106.5), then the Ultrasawrus's chorus moved onto them (SYN-106.3). Waiting on the user:
Tab or PgUp/PgDn for tabs on pages of fields (not to be built until asked); clearing the deleted branches' commits
(reflog expire and gc) once no lane runs. Then a discussion with the user of Reverb 1 and Reverb 2's level as Mix rises (the user,
2026-12-20: "effects Reverb 1 and Reverb 2 appear to need either a makeup gain, volume compensation, or seperate
wet/dry levels as the volume goes way down as the mix is increased. I'm not sure what is best but we need to
discuss"); then at once the vactrol work (V below; the user: "after that, then immediately do the
Vactrol work"); then the interface items below, in their order.

Landed: a part's columns keeping the tab's height (6822c6356, 3583 A); Drone's first mode (a17a6e6c6, decisions 7400
to 7404); Home (d8b6ba0d8); every drawing of the pattern editor following the play head on Listen (430973802, 3565 A;
decisions 7330 to 7335); Drone's swarm (590edf30e) and its loosening (8b7f0cc82); the Chorus's Slow (d4052f642);
Growl (f873e71de); Texture Space (f41ca1122); four effect slots, dragged (a909ffba4, c52e10b37, ccd88b570). Gaps: following the play head not yet watched in the real window; Drone's labels are
placeholders until the user names them (SYN-31.15); a live keyboard's note off arriving more than 3 ms after the next
note on ends a joined drone 30 ms later.

## Now: the window's port, in the work lane's order

The one work lane's queue, in order. The coordinator keeps it; the lane reads it at the start of each run, takes
items from the top, and tells the coordinator what landed. When a run hands back, it says which items are done or
partly done, and the coordinator updates this file. Answers by number are the user's decisions.

Order (the user, 2026-12-15): finish all the rest of the window's port first (B to N below, which include the wiring
plan's remaining steps), then the graphic LCD glass (LCD), then the song wizard (W), then the end of the port (Z).

### S. The commit check's speed (1571 B)
Items 1 to 3 landed (91bd3c69a). Item 4's design (count pattern uses in one pass, store the sidebar like the page, one
route context per Mod Matrix table; about +23 lines) is decided with the window review
(scratch/reviews/window_efficiency.md) in one plan (1591 A); nothing of it is built before.

### T. Test levels (1576 A, 1577 A, the user, 2026-12-15), after S and C, before B
The coordinator writes the rules (WORKFLOW.md); the work lane builds the tools. Bring the design to the coordinator first.
- Design written (run 13: test_scope.sh, src/tests/folder_crates.txt with check-test-folders, land.sh, the stamps, the
  texts for WORKFLOW.md and the testing guide); waiting on the user (question 1617). Nothing of T is built.
- Unit tests: the module being changed, rerun while iterating. Functional tests: before each commit on the work lane's
  branch. Integration tests: everything, once per landed batch (one item or many); only `make -f Makefile.dev land`
  moves main. Push: unchanged.
- Functional scope, safe by construction: the tests of each crate changed since the branch left main and of every crate
  that depends on it (nextest `rdeps()`, from `cargo metadata`, never a hand list of crates). Window work runs only the
  window's crates; synth work runs the synth crates and everything that uses them. The tests crate (src/tests: synths,
  playing, reading, registries, wizard, command_line), which depends on everything, is split by module in one table
  naming the crates each module exercises.
- The window's functional tests leave out the page walk and the tours (integration only) and keep the main paths
  (1577 A). Export comparisons stay scoped by crate.
- The commit script takes the functional tests' stamp on the work lane's branch; main takes only `land`'s.
- Fewer, larger commits: a commit gathers more work between functional runs (the user).
- The rules are written: .claude/core/TESTING.md, "Which tests run when". Build the tools to match it, and with them
  rewrite .claude/core/WORKFLOW.md's "Check, commit, push" paragraph (gap 1585) and the testing guide's "Running the
  Checks" for the new targets; bring both texts to the coordinator.
- Gap 1582: about 50 code comments cite CLAUDE.md by section ("Lints", S2, "Objects" ...), many naming sections that no
  longer exist; each cites the rule file and section that now holds the rule.
- Pictures (1584): look at them while developing a change on the screen, and when the user asks for a report; never as
  a step of testing.

### P. Profile the slow tests (the user: "Rust is amazingly fast"), after T
Profile and report before changing: the main paths and tours (75 s), the page walks, the loudness test (15 s), the
remaining tests over 2 s (scratch/timing/tests.log). For each: where the time goes, the fix, the expected saving. Fixes
that change the program go to the user as designs; fixes inside tests build at once with every assertion kept.
- Done (run 13, in 7fd3a189e): the test door finishes slides at once; every test run 48.7 s to 19.2 s. Left: the
  loudness test (15 s), which would need two WAV exports at once in one process, which crashes (SIGSEGV, cause unknown;
  question 1618); the track and scene tour (36 s) and the boot test (18 s), not profiled further.

### R. The window review's cleanup: before ALL other work but T and P (the user, 2026-12-15)
Lanes (1907 A, 1909 A): up to three lanes at once, each on work that touches none of another's files, sharing 15
cores; they keep running while the user is away. First item of lane2, before any second lane lands anything else:
land.sh made safe for several lanes: one landing at a time (a lock in scratch/, a second landing waiting for the
first), the branch rebased onto main before the integration tests so that what lands is what was tested, and main
moved forward only if it has not moved since the rebase (else the landing runs again). The lane plan, by the files each piece touches (the coordinator keeps it current):
- Phase 1, now. lane: the rest of N3 (the session's pattern_page/, document/, chord and keyswitch dialogs, the
  window's edit and key files), then 1852's hook (development/helper), then N4 (the document and playback crates cut
  from the session). lane2: the landing lock, then N5 (the model's layouts and declarations, the window's looks and
  per-page files), keeping off lane's files and off the song's, track's and instrument's own settings until B lands;
  N5's lists and modes wait for N3. A third lane starts when N3 lands: B, Velocity (the model's song, track,
  instrument and pattern rows, the engine's players, the Grid's rows drawing, examples/), then the FluidSynth track
  limit (the model's track operations).
- Phase 2, after N4 and N5. lane: N6, N7 and N8 in order, one lane only, since each reaches every page of the session
  and the window. The other lanes take only work outside the session and the window's pages: Load MIDI's importing
  and the export flow on playback's thread (the wiring plan's 25 and 26, their engine and file sides), the
  TypeScript lint's tooling (1753, fixes only in files no lane holds), the demos' rework (N.9, examples/, each set's
  sentence first to the user).
- Phase 3, after N8. The port's pages in parallel, each lane on its own pages' folders: the generator editors, the
  set's small pages, the scene view, E, I, J, L, M, the rest of N; then LCD drawing by drawing, one lane per
  drawing, after its design; then W, Z, P2.
- A step that moves or renames across many files (N4's crate cuts, the Munge to Manipulate rename) runs only while
  no other lane has unlanded work in those files: the coordinator has the other lanes land first and keep off them
  until it lands.
- Before starting a lane, the coordinator names in its brief the folders it may change and the folders other lanes
  hold; a lane that needs a held file asks the coordinator first.
The user: "I want all of these items done before any other work in the queue, it is vital that we cleanup errors made
in the UX port implementation." T and P (test speedups) may come first. The review: scratch/reviews/window_efficiency.md
(E1 to E15, M1 to M10), checked in part by the coordinator; its line numbers may be off by a few.
1. DONE (7fd3a189e, net +118 in src/ outside tests against an estimate of about +23 for a to c). Speed, nothing
   visible changes (approved as designed, with its net lines): the work lane's design from run 12 (a) count
   pattern uses in one pass, (b) store the sidebar as the page is stored, (c) one route context per Mod Matrix table;
   E2's other half (build only the group shown); E3 (store the song's lengths with the revision; lights read the stored
   page); E4 (the page's table of lights); E5 (skip regions whose description did not change); E14 (the test door
   built only for tests). Measure each input of the review's table before and after on trooping_trolls and duck_blur.
2. The model's job back in the model (UX-74): M2 ids for tabs and fields (no field, tab or section found by the words
   drawn); M1 one registry of pages, one declared line per object; M3 one builder of fields, the core's layout gaining
   what src/session/src/document/sound_tabs.rs adds (boxes, joined columns, blank lines, a table), the second layout
   model deleted; then M4 (Reconfigure's pickers from their declarations), M5 (no file words or direct setting reads in
   the window), M6 (a sidebar mode declared once), M8 (sizes stated once), M10 (no words or rules in the page's code).
   Each of M2, M1 and M3 is a design brought to the coordinator first, unchanged, for the user; nothing a person sees
   changes. Report the window crate's lines before and after (13,446 outside tests at the review).
3. The page's smaller costs: E6 (the cursor sent beside the regions, not inside the page), E7 (a click in one round trip;
   the menu bar set only where it changed), E8 (measure once, not on every draw), E9 (folded sections not sent), E11,
   E12, E13, E15.
4. M7 (1600 A, now, with the cleanup): the session describes each drawing's cells with their roles (cursor, blocked,
   lit and the like) and the window reads those roles, never the text UI's styles; nothing a person sees changes. E10 (long jobs on the player's thread):
   a measurement while the largest example plays, brought to the user to listen.
5. The architecture review (scratch/reviews/window_architecture.md, A1 to A15), joined to this work (the user), in its
   order: A4 (an action returns nothing; the export calls choose_file) first; then A2 (one subwindow enum), A3 (one
   question type; a picker's row carries what choosing it answers), A5 (one refusal type, the core's Refused, and one
   finish in the window); then A1 (the edits' conversations move to the session, one type for an edit's next step;
   Munge first, end to end, one conversation at a time); A7 (one address of an arrangement's objects in the session),
   A8 (a sidebar mode registry, folding BESPOKE_PAGES and FIELD_PAGES), A9 (a setting's picker and stepping of choices
   in the session) and A10 (Default and constructors for descriptions; one trait for places and a cursor; the target
   table stored with the page) designed together with M1 to M3; A12 (one enum of target ranges, with a test), A13 (the
   arrows' measures as Rust constants, not read from tokens.css), A14 (one undo step per gesture, in the document), A15
   (one type of the bars' cursors); A6's small form (a visit's per-kind state in one enum; one shown_pattern). A11 (1602 A:
   keys as an enum with one table of names, the one conversion to text where a key is handed to the session). A1's and A5's designs come to the coordinator first.
6. The full audit (scratch/reviews/window_behavior_audit.md, B1 to B22) joins this work in place of A1's narrower list
   (1605 A). Decided: 1607 A (the session holds where the person is: the open pages, the cursor, where the keys go);
   1614 A and 1619 A (the model declares every bar as a thing, with its groups, their order and which action each button
   is: the top bar's navigation, file, global, playback, and help and cosmetic groups; the sidebar's modes, each mode's
   list organization and foot buttons; each page's bar; each dialog's buttons; the session runs the actions; the view
   places and draws each kind of bar once, generically, so every bar of a kind looks the same). Also decided:
   1612 A (CODE.md's layer rule reworded), 1613 A (the arrows between fields stay exactly as today, decided by the
   window from placement; the cell widths stated once in Rust, not read from tokens.css), 1615 A (a text box's keys:
   one standard rule per kind of box in the session's table, each box saying only its kind), 1616 A (keys that only
   change how things look, such as Control with + for the glass's size, become actions in the one table and the keys
   list), 1617 A (T built first in the cleanup, as designed). 1618: the export crash is fixed last of all (the queue's last line). The implementation plan for all of R: scratch/reviews/implementation_plan.md
   (steps S0 to S9). 1635 A: S0 to S3 go ahead as planned; before the designs of S4 to S7, Fable reviews the session
   (scratch/reviews/session_review.md) and the model (scratch/reviews/model_review.md); S5, S6 and S7 are then each
   designed as general mechanisms over declarations, held to one test: a new edit, kind or action needs only a
   declaration, not code of its own; a step that adds to the session nearly what it removes from the window is moving
   cases, not replacing them, and comes back to the user. Line counts are a warning sign, not the goal (the user: this
   is about clear, easy to work on, elegant architecture). Decided: 1630 A (the plan is carried out in its order, each
   design brought to the user first); 1631 A (every bar looks exactly as today; each difference between bars becomes a
   named style of the bar kind, declared once; the list of differences, with pictures, goes to the user before S8);
   1632 A (a second work lane, in its own worktree, only for the plan's section 6 table: S0's tools during S1; S3c
   during S3b, S3d, S3e; M7 and 1600 A, E8, E11, E12, E15's measuring, M10 and S8's style sheets during S4 to S6; it
   closes when they land; the rule of one lane is set aside for this by the user); 1633 A (the glass-size actions are
   named "Larger Type" and "Smaller Type"); 1634 A (a difference between pages found while folding keys into one rule
   for a kind stays exactly as today, is declared as a fact of that thing, and is listed for the user to decide later).
7. 1650 A (the user, 2026-12-15: "We always want things to be architecturally correct and not just adapted into
   whatever is the easiest"): the session is UI state and input handling only (navigation state, focus, modal and
   prompt state, the command table and dispatcher, input handlers per widget type, clipboard, status). Today's session
   is a source of parts, not a template. A Fable design of the target crate structure (model, a playback crate, the
   session, the view; now in the designs folder as WINDOW_ARCHITECTURE.md) comes to the user before anything moves; S0 and S1
   continue; S3 to S9 wait and are rewritten from the design. Judged by clear responsibilities and no duplication,
   never by line growth. Coordinator's decisions: 1643 (the navigation state is its own type with its own methods,
   owned by the session); 1644 (the key enum is made in the session, so it moves once; the model's command enum with
   its titles lands before the prompts); 1645 (the first commits converting edits fix how munges, Reconfigure and the
   list edits are defined, H2 to H4, before their prompts are declared). The design: ../llamatron_designs/WINDOW_ARCHITECTURE.md
   (steps N0 to N12; agreed, so it lives in the designs folder, trimmed as its steps land). Answered: 1672 (the user: "we must complete the song wizard, but I think it
   would be nice to avoid extra work with the text UI. You need to basically move it to a legacy directory so you can
   still read the code, but consider it removed already. Note that the app does not 'work' yet until all the other UX
   features are complete, but we are correcting major architectural problems first."); 1674 A (a drawing crate);
   1675 A (a command's keys in the session's command table). The move (1680 A: right after S0 and S1 land, before N1, as one step):
   - 1676 A: `llamatron` and ./llamatron.sh start the window; new_llamatron.sh goes; command-line features (export
     without opening anything, listings) are unavailable until the port rebuilds them (N.6).
   - 1677 A: before the move, the "edits" export comparison applies its edits through the model's operations, with
     the same recorded answers; src/tests/registries/described.rs reads the model; the command-line tests wait for
     1676's program.
   - 1678 A: the push stops retaking screenshots and rewriting the key map until the window has its own tools; the
     documents keep their pictures and key map, marked out of date; docs/HOTKEYS.md moves to the legacy folder.
   - 1679 B: .claude/rules/TRACKER.md moves to the legacy folder with the code, and Claude does not load it (the
     user); CLAUDE.md's places stop naming it.
   - 1655 is dropped: the text UI's own rules are no longer followed.
   1673 A: the open set and its undo history live in a new `document` crate, below the session and playback.
   1671 (the user: "just build, don't show me, I don't know what I would look at"): the design is built in its order,
   the text UI's move first, then N1 to N12, taking A for 1637 to 1641; the cases built end to end first are still
   built first and checked by the work lane, but not brought to the user; questions still come when something is
   unclear, and each landing is reported as usual.
   Run 14 landed S0 (the test levels, gap 1582) and part of S1 (A4, A12, A14, part of A10, shown_pattern()).
   Coordinator's decisions 1681 to 1683: the rest of S1 is superseded by the design (A2, A3, A10's trait and stored
   target table, A6's per-kind enum are replaced by the session's Modal, PromptState and Navigation in N3 and N6);
   A5 is built in N3; 1599's moves and four stale note citations (ENVELOPES.md, SYNTH_SAFETY.md, "LS2/LS4 in UX.md")
   go to N12 with a fresh dead-code run. Still to do: .claude/reference/COMMANDS.md lines for land.sh, test_scope.sh
   and `make -f Makefile.dev land`, and check_before_commit.sh's and commit.sh's two levels (with the move's run).
   DONE (run 15, 9bcea7c14): the text UI is in legacy/ and llamatron is the window; COMMANDS.md updated; 1684 A: the
   text UI's own items deleted, 157 items the port needs named in development/checks/src/legacy_uses.txt. Gaps: the
   command-line tests in legacy/tests/command_line wait for a program; the user scripts that export or record fail
   and docs/EXPORTING.md, DEMOS.md and MIDI_OUTPUT.md (MIDI_SETUP.md until the MIDI input feature lands) describe commands that are gone until the port rebuilds them;
   the screenshot test is set aside; each legacy_uses.txt line is a gap until the port reaches it; the new
   legacy_uses reading has no test of its own; the export kinds and the silent-instruments warning come back in
   N3/N4. DONE N1 (run 16, ba9ad8835): the session's Key enum, keys decoded once in the window, Command keys on
   their actions, Larger Type and Smaller Type (Ctrl++ and Ctrl+- in the keys list, after Glass Color). Decisions
   1686 to 1689 (the run's D-1 to D-4). Gaps: four unused key names in legends.rs (N12); the type size keys not yet
   pressed in the running program. Next: N2.
   N2 (run 17): (a) 1f2ff6b67 the model's folders; (b) ad8f9d85c music/ placed; (d) 3196e0852 the drawing crate.
   Decisions: 1690 (N2(c): the addresses and the set's readers take the set and the current song's name and move to
   the model now; the session passes them in); 1691 (theory over the model's chord words stays in the model's
   fundamentals/, since music_theory sits below the model); 1692 (FieldEdit goes to the model beside the shown values;
   typed.rs to the core); 1693 (new file names as run 17 chose); 1694 (genres under objects/song/); 1695 (the factory
   grooves in the model, so the drawing crate needs neither the engine nor the session). Gaps: the window depends on
   the engine directly for Lengths::estimate until the session answers it (N6 or N8); the session depends on the
   drawing crate until N7. Next: N2(c), then N3.
   DONE N2(c) (run 18, fd16269a8): addresses, SettingRows, shown values and FieldEdit in the model; typed.rs in the
   core; ReadScope beside EditScope (1696); set-reading tests moved to the tests crate (1697); listed generators moved
   with GeneratorOwner (1698). Gaps: ARCHITECTURE.md's wording on reads (N12); listening.rs's own gm_name. Next: N3,
   first moving chord_scale from engine/src/realizer/scene_notes.rs to the model (it reads only model data), then the
   munges' table (H2) end to end.
   From the rust-code-analysis scan (scratch/reviews/rca_report.md): 1703 A: clippy's cognitive_complexity lint on in
   every crate's clippy.toml, each limit set at the crate's current worst function and only lowered (no new tool);
   1704 A, in N3 to N5: the 42 chord kinds (src/model/src/objects/choices/written_chord.rs: ALL, WORDS, shown_name,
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
   (src/synthesis/src/drums/), exports byte for byte; 1709 A: the hand review is done (scratch/reviews/shape_review.md);
   the user then removed the coordinate-or-compute rule as too strict, so no check of it is built. 1714 A, in the
   cleanup, exports byte for byte: the General MIDI channel rule (drums on channel 10, the others in turn) as one
   function, general_midi_channels, used by routes (src/session/src/playback/realtime/transport.rs:647) and
   song_file_of (src/exporters/src/midi.rs:559); scene_notes (src/engine/src/realizer/scene_notes.rs:160) using
   ExportedScene::length and clip_of and one row-starts function shared with the exporter's file_row_starts; the
   pattern rows' kinds as one closed set with its table (with 1707 A), RowKeys::nudge and cell_text reading it; the
   rule that renaming a track renames its pattern group moved from Document::rename_named into the model's track
   rename.
   N3 (run 19, ae3f46e80): chord_scale in the model as pattern_chord_scale; H2, the munges as one table
   (munge_table.rs); decisions 1715 to 1718. 1719 A: Reconfigure stores through the setting's general edit and refuses
   in the setting's own words; ERR_BAD_TIME_SIGNATURE shows the typed text in parentheses, not quotes (the wording
   rule), everywhere it is used. Next: H3, H4, then N3's step 3 (Command, Operation, Prompt, Outcome, the prompt state
   machine with Munge first, the one prompt builder, Refused everywhere, the export kinds, the silent-instruments
   warning); gaps 1 to 4 of run 19 close there.
   Run 20 (b0dd152e6): H3 landed; decisions 1720, 1722, 1724 (a scene reached by its row). 1725 A: M on Arrange
   refuses to unmute when the FluidSynth tracks are full, as the Mute field does. The user on names: "Scene names
   are meant to be comments, we don't need unique scene names, I would implement them as having internal IDs that
   the user does not see. The same is true for tracks. Each has an order which is important, but the names are never
   important. Two tracks named 'bass' is not a problem, for instance, nor are two scenes called 'intro'." So 1726
   (scene name rules) is replaced: no track or scene name is refused for being taken. How the set file refers to a
   track or scene without names: 1727 (the coordinator, under the user's "you can restructure the file as needed,
   provided example output (wavs) do not change"): every track and scene has a hidden id in the set file; everything
   in the file that names one (a clip's track, an instrument's other_track, a clip's grab track, and any other
   reference) uses the id; names are comments, never unique, never referred to; order is the file's order; ids are
   never shown. Every example and test set is rewritten once by a script, no migration code. Every example's WAV
   export byte for byte the same (the user's condition), and the MIDI and Live exports too; only the file's own
   comparisons (load, layout, migrate, save, edits) are recorded anew with --record-approved-export-change, which the
   user's message allows. No track or scene name is refused for being taken. Done before H4. The user: "you can
   then store the clips as the a list of tuples the first scene id, then track id, then clip object": a song's clips
   are one list in the file, each entry the scene's id, the track's id, then the clip's own settings. The user: "new
   objects can reuse the first ID that is free of that type": a new track takes the lowest track id no track has, a
   new scene the lowest scene id no scene has. Run 21 (uncommitted, finished by run 22): decisions 1728 to 1734.
   1735 (the user): "the text box would still work, it would just show them as 'foo (1)' and 'foo (2)' in the UI and
   this would help users disambiguate, where the numbers would be the appearance order. Clearly this must sort of be
   surfaced by the backend, as something like a display_id, which is basically only used if there are duplicates, and
   is not the same as the object ID." The model gives each track and scene a display name: the plain name, or
   "name (n)" when another of its kind in the song shares the name, n its place in order of appearance; used wherever
   a track or scene name is shown or typed, by one function; the Generators page's track fields stay text boxes. 1736
   A: a bare name two or more share, typed, is refused, the message naming the choices ("foo (1)" or "foo (2)"). The
   user then: "I think with scene and track selections using a sorted picker is in fact appropriate": choosing a track
   or scene is a picker of display names (run 21's pickers stay). 1737 B (the user): "show them in the order things
   appear in arrange, for both scenes and tracks": tracks in Arrange's column order, scenes in its row order. 1738 A:
   the hidden stored ids stay (not the list index, which would need every reference renumbered on each insert,
   delete and move). Run 22 (uncommitted): display names, pickers in Arrange's order, ids in the window; decisions
   1739 to 1741; 1742 A: the MIDI and Live exports write the display name ("bass (1)", "bass (2)") where tracks
   share a name. LANDED: dcf0e649b (the ids). Next, before H4, 1743 A (the user: "it should have been done this way
   when I first introduced the feature"): a clip always stores its patterns as a list (`patterns: [mary]`); the
   `pattern:` shortcut's reading, writing and both-keys refusal go; every set rewritten once; WAV, MIDI and Live
   exports byte for byte the same. LANDED: b15ea0813 (run 23; decisions 1745 hand-written test sets in the canonical
   form with header comments kept, 1746 set-level generators map names to ids through the set's one song). Next: H4,
   then N3's step 3. LANDED H4: 982fba012 (run 24; decisions 1747 to 1751). Gaps: Arrange's copy of a track or scene
   still goes through the clipboard's pastes (N3); where the cursor goes after a rename or delete is decided per kind
   in the window (Outcome's focus_after, N3); the sidebar tour's mode presses find no element (the mode icons are not
   under `.sidebar`), so its "one click on a row just after a mode changes shows its page" test protects nothing: fix
   the test with N3's first batch; Setlist::free_name beside new_name (they count differently; merging could change
   exports: N12); move_onto's false for two kinds; Arrange's cut functions turn Refused into text (N3). Next: N3's
   step 3. The user: string case labels in the page's TypeScript (41 in end_to_end/door.ts, 3 in
   widgets/FieldRow.tsx, 3 in looks/Look.tsx) break "a number or name used as a value is a named constant": each
   declared once (from the generated types where it names a Rust variant), fixed in run 25's batch.
   1753 A, right after N3 (before N4): the page's TypeScript is checked as the Rust is: Prettier (formatting, as
   rustfmt), ESLint with typescript-eslint (linting, as clippy), configured in src/ux/tauri/web; no checks written
   by hand (the user: "I don't want us to waste time writing checks that are NOT provided by the lint tools"), only
   the tools' own rules, chosen from https://github.com/andredesousa/typescript-best-practices (MIT; its TSLint names
   mapped to today's): tsconfig strict, noImplicitReturns, noUnusedLocals, noUnusedParameters,
   noFallthroughCasesInSwitch, forceConsistentCasingInFileNames; typescript-eslint's strict type-aware set,
   no-explicit-any, switch-exhaustiveness-check, naming-convention (is/has/can for booleans), no-magic-numbers,
   only-throw-error; core eqeqeq, prefer-const, no-var, curly, prefer-template, prefer-spread, prefer-object-spread,
   no-new-wrappers, no-array-constructor, no-new-func, no-eval, no-implied-eval, no-with, no-extend-native, no-void,
   no-throw-literal, prefer-promise-reject-errors, default-case-last; max-depth, max-params, max-lines-per-function
   and complexity each set at the page's current worst and only lowered; no-restricted-syntax selecting a string
   `case` label. Not default-case (it conflicts with the exhaustive switch). No other plugins (1755). Run in the
   commit check when the page changes; the page reformatted once; each package on the credits page.
   LANDED (run 25, a4d5b7b23): the sidebar tour's presses reach the window through the door's own pointer events
   (headless WebKit misplaced Playwright's real presses, so no headless sidebar press had ever reached the window);
   the 48 TypeScript case labels are named constants (generated union tags); N3's prompt state machine with Munge end
   to end (model commands/: Operation, Target, Request, Prompt, Outcome; session prompts.rs; one prompt builder in
   the window). Decisions 1760 to 1764. 1767 A (coordinator): the command list is one list: UiActionId moves into
   the model as Command with its titles in N8; until then an operation names its command by title; no second list.
   Gaps: other presses of every tour checked the same way (do they reach the window?) next; the check's clippy does
   not lint the end-to-end test target (three old faults: keyboard.rs:71, lists.rs:161, main_paths.rs:284): make the
   check lint it and fix them; ESC on a prompt leaves the waiting prompt (N6); status, focus and notice applied by the
   window until N6; other string literals in the page's TypeScript held by ESLint after N3; net +317 repaid as the
   other questions convert. Next: the rest of N3 step 3.
   LANDED (run 26): 0a834b8a4 the check's clippy lints the end-to-end tests (faults fixed; every tour press checked
   and found to reach the window); cb9042a78 Size, Load over and Reconfigure are operations, the export kinds one
   enum (ExportKind). Decisions 1770 to 1774. 1775 A (coordinator): go on converting, repaying run 25's +317 and run
   26's +84 as the old window questions go; the net for all of N3 is reported when N3 ends. Next, in order: Arrange's
   pastes and cuts (FocusAfter Scene and Track; the clipboard's state stays in the window until N6), the cursor after
   a rename or delete, Refused everywhere (41 functions, 13 refusal_text calls), the remaining question variants;
   Reconfigure's four prompts from the settings' declarations (Prompt::Field). The silent-instruments warning waits
   for the rebuilt export flow (1771).
   LANDED (run 27, abfd17cc9): Arrange's Cut and Paste are operations in the model (song/clipboard.rs); decisions
   1780 to 1783. Net lines owed by N3 so far: +443 (317 + 84 + 42), to be repaid as the remaining questions and
   their window code go; if the next batch does not lower it, the coordinator brings it to the user. Next: the
   cursor after a rename or delete; Delete and Rename as operations (list_edits.rs with them; the current song
   following its own rename or deletion; a page showing a deleted item closing); the track moves joining the model
   with the list's Move; Refused everywhere; the other 18 question variants; Reconfigure through Prompt::Field.
   LANDED (run 28, 9d89fde8c): Rename and Delete are operations (addresses/listed_operations.rs), the cursor after
   them by focus_after, the track and scene moves are the model's Move; net -20 (N3 owes +423). Decisions 1790 to
   1794. 1795 B (the user: "if this adds code to implement, it's not really worth it"): any accepted change marks
   the set unsaved, even one that changed nothing; no code is added to tell them apart. 1796 A: a page open on an
   item follows that item's rename (decision 1791 stands). Next (drafted, not built: scratch/worktrees/lane/scratch/messages/run28_b.txt):
   Delete of a clip folded into the one DELETE; then Refused everywhere (8 refusal_text calls, 50 functions), the
   other 16 question variants, Reconfigure through Prompt::Field; section_words goes with N5's lists registry.
   LANDED (run 29): 0e7b5624c clip Delete in the one DELETE, Fracture an operation; 247a25c44 Add track and Reset part
   operations. N3 owes +491. Decisions 1800 to 1805. 1813 is replaced by the user: "please make saving, exporting,
   and everything else that needs a confirmation dialog with options, an ok, a yes no, or a choice, uses this same
   action system": Save, Save as copy, Overwrite, Quit, New set, Export and every other asking dialog run through the
   operations and the prompt state machine in N3, an Outcome able to carry a request to the program (a file chooser,
   quitting, writing a file), designed once in the mechanism. The user: "this implies the rendering of dialogs on the
   view should also be standardized to accept only the different types of dialogs the actions can present": the
   window describes, and the page draws, an action's dialog only from the model's prompt kinds, one description and
   one drawing for each kind.
   LANDED (run 30): ca08dd1fc operations declare their question (immediate, asks_yes_no, chooses_once, types_once,
   asks_each), the all-or-nothing copy made once by the state machine, operations in their objects' files;
   1b1e0356d every refusal the core's one Refused, shown by one show_refusal (a titled one in a dialog). N3 owes +428.
   Decisions 1815 to 1819. Gaps: about 66 functions still return a text error (file loading and validation,
   name_refusal, check_references, step_checks); preview.play_note turns a refusal back into text; Save's questions
   still use SaveDialog; check-unused-items on a list of files misreports show_failure. Run 30's list of errors that
   could be prevented instead of refused (G1 to G12) waits on the user (1834). Next: step 3 (every asking dialog an
   operation, an Outcome able to carry a request to the program, the view drawing only the prompt kinds: the Quit
   choice, Save as copy, Overwrite, New set, Open over unsaved changes, the list edits' boxes, Add clip and Add
   pattern, New song, Row, Entry size, Lane number), then Reconfigure through Prompt::Field.
   LANDED (run 53): cd114a5c6 the rest of N6: a field's focus by identity (FieldId over the model's new RowsAddress;
   Focus::Section by RowSection; the window's UiFieldEdit and FieldName gone; undoing a voice's rename now keeps the
   cursor on it), Navigation::open, is_open, follow_renames, close_from. +89; N6 +353 in all. Decisions 2220 to 2223.
   Gaps 2211 (bar cursors, C3), 2212 (PageVisit and SidebarState private, with the design's input handling), 2213
   (UiWindow::open and the opening cursor wait for Placement). 2226 (coordinator, from gap 2224): when the set's page
   closes, the keyboard focus goes to the page now shown, through Navigation::close_page, as for every page; a fix
   (today the focus stays on the closed page's Save and Save As buttons). 2225 A (the user): the clipboard and the
   status message move into the session in step C2. N6 COMPLETE; next: the approved design COMMANDS_AND_DIALOGS.md,
   C1 to C5, and C6 (2227 A, the user): the pattern page's and Chord dialog's drawing and describing to the drawing
   crate and the window, the Arrange cell's and About text to the model, saving and the random source to the document
   crate (the pattern drawings' move, in N7's row, had been dropped from the new design by the coordinator's mistake).
   In the commit that completes C6 (the user): CODE.md's "Today" notes on the session's and ux's lines in "Crates"
   are brought up to date, each note naming only what still stands, and removed where nothing does; each of C2 to C6
   also takes out of those notes what it settles, in its own commit.
   The user: no struct may only translate between the model and the window without adding anything; the read-only
   review (scratch/reviews/translation_layers.md) found 9, about 232 lines. 2228 A (the user: remove every redundant
   translation layer): core, model and session derive Serialize and TS for their own small types behind a feature
   only ux turns on, and the window's copies go: UiTabId with looks/tab_ids.rs (the window's tab table, a tab missing
   from it silently left off); UiKeyRegion (window/input.rs, the session's KeyRegion); UiModeId and the window's
   MODES order (the model's sidebar modes and their order); UiPageColor (the model's PageGroup; the page's own Home
   kept only if nothing in the model can carry it); UiFieldChoice and UiFieldChoices (the model's PickerChoice and
   FieldPicker); UiTextArea (core's TextArea); UiListCell; UiListGroup; and the FocusAfter-to-Focus translation in
   window/prompts.rs moves into the session with C2. Decisions 2132, 2201 and 2202, which kept mapping tables, are
   withdrawn. With it, character_grid (looks/bespoke/mod.rs) stops working out a drawing's cell marks from style
   strings and cell text and reads the drawing crate's TextRole. lane does it as its own batch right after C1.
   The lane plan, revised by the files each part changes (2229, the user: the plan approved, the names review left at
   the queue's end; the user is saving credits, so no work beyond the refactoring and the port): lane: C1, the
   translation layers, C2's first part (the dispatcher, the key table, the clipboard and the status), then C2 for
   actions/window.rs and arrange.rs, C3, C5. lane2: C6 now (its files are none of lane's), then C2 for
   actions/pattern.rs and C4's pattern grids once C2's first part lands. lane3: the port items that add no input
   handling and touch none of the refactoring's files, now: the documents' FluidSynth sentence (2064 A), H, I, J, L,
   N.2, N.3, N.5 and the TypeScript lint tooling (1753 A); then C4's Arrange grid. The port items that add input
   behavior (E, G, M, the wiring plan's pages) wait for C2 to C5.
   LANDED (lane3, run 56): 944275ade 2064 A (INSTRUMENTS.md's limit in the dialog's words); fb33566d4 H, not
   reproduced: the Arrange tour now drops every set on the window and checks a "+" column for each kind, a "+" row and
   each "+" whole and centred (a DropFile step in the test door); fc5d86e9c I (the marks at the cell's right edge,
   2303 B; the ban icon on a muted track; the kinds Melodic, Drum voice, Drum kit in the table, the kit pattern's
   caption, the refusals and 12 documents) and N.5 (2304 A); cf5b87da7 J (three octaves); fa6a84ea0 N.2 and N.3
   (2305 A: Tap 1, Tap 1 time, Tap 1 level; a test that no label or value holds a placeholder). Decision 2308. Gaps
   2309 (Boot.tsx compares a mode as a string), 2310 (the kind labels' constants keep their old names, MSG_NORMAL_KIND
   and the others: renamed with lane3's next run). Left for lane3: 1753 (2306 A: TypeScript 6.0.3 until
   typescript-eslint supports 7, a gap to move back; 2307 A: held files ignored until lane's batch lands; the trial
   config and findings in scratch/worktrees/lane3/scratch/lint_trial), then L after lane's translation-layer batch.
   2311 A (the user): ARRANGE.md's paste paragraph keeps its own words for the limit.
   LANDED (lane2, run 58): b60ccc79f C6 item 1a and the steps grid: the session's RowsViewInputs is the model's
   PatternRows (model/pages/pattern_rows/), its texts the model's shown values; the steps grid in drawing/src/pattern/
   steps.rs; the steps view's unreached layout deleted (2341); the session no longer uses synthesis. -114 outside
   tests (commit message's totals wrong). Describing pattern pages measured no slower. Decisions 2340 to 2344. Gaps
   2345 to 2347 (items b to e, written out in lane2's hand-back: the Roll, header, describing, scroll math and Kit to
   drawing/src/pattern/; PatternView split with drawing's PatternScroll stored by the window, joining the page cache's
   key; the Chord dialog's drawing; CODE.md's Today notes; PatternPage.opened_track removed).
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
   LANDED (lane3, run 57): b96ea4329 (2310, the kind label constants renamed); b9b7ec2c6 (1753 A: the page's
   TypeScript checked by TypeScript 6.0.3, ESLint, typescript-eslint and Prettier in the check's page step, 0.81 s to
   4.55 s); d4592debb (lane's former files linted); 7954d077d (L: each Patterns row's kind icon, TrackType::icon).
   Decisions 2320, 2322, 2323. Gaps: move the page back to TypeScript 7 once typescript-eslint supports it; 2321 the
   page still compares Rust case names as typed strings in Subwindow, PageFrame, apply, Details, CharacterGrid, door,
   Sidebar, ButtonBar, input and Boot (fixed with lane's 2362 constants). 2324 (coordinator, settled by the user's
   names for the kinds in every shown text): the Patterns list's Kind column and the status line show the kinds'
   own labels from TrackType::label; MSG_NORMAL_KIND_COLUMN and its two siblings go.
   2318 A (the user): after C5, the model splits into two crates along its use: a set crate (the objects, the file
   format, values, setting kinds, validation, the music fundamentals, the read and edit scope; what engine,
   exporters, importers, song_writing, playback and document use) and an interface crate (pages, commands, the object
   references now called addresses, fields; what the session and drawing use); objects/choices/ dissolved, each
   closed list beside the object it belongs to and the truly shared ones in the fundamentals; addresses and kinds
   renamed for what they hold. The coordinator writes its design (each crate's line, which files go where, the two
   names) and brings it to the user before anything moves.
   LANDED (lane3, run 64): 41881950f (the repeated matches as tables: TimingPartSettings, RiffMaterial, GridSteps,
   TrackTypeTraits, DoublingTraits; the engine's and importers' doubling through NoteDoubling, gap 2388; 2324 the
   Kind column by TrackType::label; the render cache's Memo; press_keys and box_input in the window tests),
   2d6679ea7 (the unused-items check counts items; everything it found deleted, test-only or listed; the Draws
   lights chain deleted; MidiImport's ImportMade), ced71675f. src/ outside tests about -400. Descriptions: only
   "TYPE normal" to "TYPE Melodic" and "TYPE kit" to "TYPE Drum kit" (2324); 4 pictures differ, unread. Decisions
   2460 to 2465. Gaps: note spelling twice (heard_chords.rs, chord_text.rs; the user's 2573); the engine comparing
   guitar strokes as text; DOUBLINGS repeating NoteDoubling's words; the Draws lights from history (before
   2d6679ea7); loop_song test-only; the check blind to methods sharing a name; methods never using self (Setlist::place,
   solo.rs span, guitar.rs sounding_length, roll.rs snap_to_row); impl blocks away from their types (song_writing's
   DrumTrack, FillStyle, KitPieceKind, MemberType, ChosenSection; document's whole_pattern.rs; importers' TimedPitch).
   Left for lane3: the boot (2246), Choke (2567 A), items 5 and 6, those gaps.
   LANDING (lane, run 65): 5b025c212, C3's part: bars and menus declared in the model (model/src/commands/bars.rs,
   menus.rs; ux's actions/bars.rs and menus.rs gone; the Export menu tree deleted as a copy of ExportKind's table);
   2470 A and 2473 A (six mode commands keyed 1 to 6, tooltips "Patterns (1)", the keys list one row a mode, the
   window's letter table and ChooseMode gone); 2474 (a click on a legend entry performs its command, cursor kept).
   src/ outside tests -51; C1 to C5 at +571. Descriptions differ in 40 tests only by those three; pictures identical.
   Decisions 2600 to 2602, 2479 (tabs and headings as buttons with C4). Gaps: G1 tabs and headings with C4; G2
   CommandKeys a one-field struct; G3 Menu::commands test-only. Left for lane: C5 (2557 A, one mechanical commit, a
   draft in the lane's scratch/scripts/lane/dialog.rs), then 2550 B fields, 2554, 2555, 2558, 2478 B, 2559, 2566.
   LANDED (lane2, run 63): 9cb06e8fe gap 2389 (the session no longer uses drawing; -2), 7b967347d C4's first part
   (the model's PatternCursor and KitCursorRow; the session's Grid, GridMove, GridPlace; Focus::GridCell; +27),
   fcc51684e C4's keys on a cell (gap 1921: Grid::act giving a CellAct; session/pattern_page/grids.rs with StepCells,
   RollCells, KitCells; the window's act_of, press_on_row/roll/kit, kit_key_of, UiKitKey gone; PatternPage::pattern an
   Option; +15). Run net +40. Decisions 2442 to 2445. Gaps: 2446 (RowKeys::edit, the steps grid's edits, still in the
   session, to become model operations), 2447 (clicks on pattern cells still the window's), 2448 (Focus's other kinds
   for C3, Arrange's grid for lane3), 2449 (PatternPage::rows and PatternDrawing::rows still expect). Left for lane2:
   2472 B on 2447, Roll::of an Option with 2449, C2 for actions/pattern.rs (2247), press_keys, then 2446.
   LANDED (lane, run 62): 41a15be2b C2 items 1a, 1c and 3 (each command's action in the model's table,
   model/src/commands/action.rs; the session's CommandDispatcher::perform doing what it holds and CommandHost, which the
   window implements, the rest; each export kind naming its command; actions/window.rs, arrange.rs, instrument.rs,
   lists.rs, modes.rs, sections.rs, sidebar.rs gone; src/ outside tests +269), then the duplication design's ClipPosition
   (4f82a25d7), Transport::launch (f293a20d4), PatternPreview::play_one_clip (989287065) and BackendAnswers (bcf7e0fec),
   +24 together. C1 to C5 so far +622 against the design's about -600 (the window's large reduction comes with C3 to
   C5). Decisions 2420 to 2427 (Edit, Answer and NotBuilt actions; ProgramRequest for host requests; exports choose a
   folder; ClipPosition without the row's place; Cancel is Back). Gaps: 1b (FocusAfter to Focus stays in
   window/prompts.rs until C4); the window's CommandHost one-line adapters (run_operation, play_here, listen_here) until
   C4 and C5; the pattern commands &NotBuilt until lane2's conversion (2247), then UiUserAction, is_built and the
   fallback go. Left for lane: C3, then C5.
   LANDED (lane3, run 61): 13 commits, 853813912 to 68e0d89ce, the duplication design's program and test ideas (the
   design's Sweep named KnobSweep, since Sweep names the oscillators' sweep restart; held_to_next in music_theory's
   tune.rs; last_second_spectrum; chip_release; the scenario's rendered song, first clip, heard chords, player and MIDI
   file; a rendered channel by OutputChannel; level change; an effect with settings; the loudest sample; the cursor's
   drawn cell; walking an object's settings; clicking a sidebar row; typing an answer; a flipped tension or slot; a
   wizard's hook lines), 48 fewer lines, every export byte for byte. Decisions 2400 to 2406. Left for lane3: the
   repeated matches (its findings: TimingPartSettings, RiffMaterial, DoublingNames, TrackTypeTraits, GridSteps tables;
   Shape::details_name and its three marks unused, deleted; ChordQuality and KeyKind need none; no pair is one closed
   set named twice); 2324; and the duplication beyond the design's groups (the spec built from pairs, 12 copies in
   synthesis's tests; press(window, keys), 4 copies; list_edits' type_into_box repeating the reader's type_in_box).
   LANDED (lane2, run 60): a7855f9a6 C6 COMPLETE: the pattern page's Roll, Kit, header and scrolling and the Chord
   dialog drawn by drawing/src/pattern/ and drawing/src/chord_dialog.rs; the model's PatternHeaderCells,
   step_description, ChordList; PatternView keeps only the cursor, the window stores each open page's PatternScroll
   (in the page cache's key); NoteDoubling::doubled the one statement of a doubling's notes (2317 A's doubled
   positions); the session no longer uses music_theory; CODE.md's Today notes updated. +272 (C6 about +158).
   Decisions 2380 to 2387. 2390 A (coordinator, settled by the user's 2214 C accepting the refactoring's growth): C6's
   lines stand; C4's one cursor type takes back the window's cursor conversion. Gaps 2388 (the engine's and the
   importers' doubled positions, lane3's share), 2389 (the session uses drawing for the Keyswitch dialog's toggle
   mark).
   LANDED (run 59): d067d7a62 C2's first part: the model's Availability, Fact, CommandContext, CommandScope and
   AvailabilityRule (model/src/commands/availability.rs), each command's scope and rule in the definitions table; the
   session's CommandDispatcher (session/src/commands/dispatcher.rs); the window's command_context.rs gathering the
   facts; the clipboard (session/src/clipboard.rs) and status message (session/src/status.rs) in the session (2225
   A); a button's availability (2361) and the generated <Type>Values constants (2362). +277; C1 to C5 so far +353
   against the design's about -600. Decisions 2360 (the context is named facts the front end gathers, until the
   cursor and tabs are the session's in C4), 2363. Gaps: C2 item 1's CommandAction performed by the dispatcher, the
   FocusAfter-to-Focus translation into the session, the export commands' pairing declared once; the facts computed
   from the window's descriptions until C4; UiWindow::is_enabled for the menu bar.
   2317 A (the user): the design ../llamatron_designs/DUPLICATION.md is approved, its rendered channel taking the
   channel as a choice (left or right), not the left alone. lane3: Sweep, held_to_next, last_second_spectrum, the chip
   release, every test idea, then the repeated matches; lane (after C2): ClipPosition, Transport::launch,
   PatternPreview::play_copy, BackendAnswers::channel; lane2 (with its drawing work): the doubled positions. The names review stays at the queue's end.
   LANDED (lane2, run 55): 4ed495863 C6 items 2 to 4 (ClipSlot::marks; the About lines in model/pages/about.rs;
   saving in document/src/saving.rs; Document::random), -3; 3636c5326 item 1's first part (Roll in
   model/objects/pattern/roll.rs, RowSection in model/pages/row_sections.rs), +6. Decisions 2280 to 2285. Gaps 2287
   (the rest of item 1: a. RowsViewInputs and RowName to the model, their texts as shown values, the Degree gauge
   rows and fitting.rs to drawing; b. the pattern drawings, header, describing and scrolling math and the kit's drawing
   to a pattern folder in the drawing crate; c. PatternView split by 2286 A, the scroll as the window's
   UiPatternScroll per visit; d. chord_dialog/drawing.rs to drawing; e. CODE.md's Today notes), 2288 (the session
   uses drawing until then). Estimate for a to e: about 2,500 lines moved, net about -50.
   LANDED (run 54): 478f763ac 2226 (the set's page closed from the gear gives the keyboard focus to the page shown);
   e1d19b4e3 C1 (the model's Command with its text and icon; the session's key table), +207; 0abb68fbc 2228 A (core,
   model and session types readable by the page behind a typescript feature; nine window copies gone; one Icon enum in
   core, declared by each command, tab and sidebar mode), -131; d4c9d9398. C1 to C5 so far +76 against the design's
   about -600. Decisions 2260, 2262 to 2267. Gaps: character_grid still parses style strings (lane2 after C6, since its
   drawing Text carries the roles); the sidebar modes' hint letters (C3); FocusAfter to Focus (C2); each export
   command's pairing with its export kind's label written twice (the model's ExportLabel and the window's exported
   action: C2).
   LANDED (run 51): eb5119845 gap 2103 (NoteGlide, Off or IntoNext, across the engine's notes), +13; 822848805 N6's
   first part: Navigation in the session (src/session/src/navigation/: the page trail of visits by address, tab by
   TabName and focus; the sidebar; the key region; the bar cursors); the window's page_trail.rs, page_address.rs,
   cursor_place.rs, sidebar_state.rs and their methods deleted; J's target the session's (2044); gap 1849/1905 closed
   (an unanswered prompt closed by ESC, Cancel, a click outside or NO). +248. Decisions 2200 to 2209. Gaps 2210 (focus
   on a field by its drawn words, not its address and setting: with N7's field handler), 2211 (bar cursors by
   position: with N8), 2212 (PageVisit and SidebarState public fields: with N7), 2213 (the window still opens pages
   and moves the cursor itself: N7). Left of N6: a field's focus by identity; page opening and closing in Navigation;
   private visit and sidebar state; bar cursors by identity with N8. The refactoring's measured growth so far: N3
   +732, N4 about -34, N5 +339, N6 so far +248. 2214 C (the user): the growth is accepted as the cost of the new
   structure; the refactoring goes on. N7 (the user): no input handler is built before the user sees and approves
   the list of widget kinds; the input handlers reuse as much code as possible, steps shared between kinds written
   once as shared helper functions. 2216 A (the user, replacing 2215): one input runner, written once, over widget
   kinds declared by their properties (movement, edge, ENTER, edits offered, search, "+ Add" row, typed text, every
   move heard), with a small trait of default methods overriding only what a property cannot express (the pattern
   grids' cell values, Arrange's cells, dragging onto a cell), each override a numbered exception; the design's
   mechanism 2 and N7 row rewritten so. Replaced by 2219 A and 2218 A (the user: fields drive their own editing;
   buttons are placed commands taking the command's text and icon; dialogs are made of fields and buttons, with no
   page per dialog, common dialogs built from strings, and every dialog looking as today), written as the design
   ../llamatron_designs/COMMANDS_AND_DIALOGS.md, its names revised to natural programming names (the user), and
   approved: 2250 A. It replaces N7 and N8: steps C1 (Command and its definitions table in the model), C2 (each area's
   availability and action into the model and the session's CommandDispatcher), C3 (bars and menus in the model; tabs
   and section headings as buttons), C4 (the four focus kinds, the shared movement, the grid cells' trait), C5 (the
   dialog description and its constructors), each landing proven unchanged.
   LANDED (lane2, run 52): 8cbc3c959 1999 B: when FluidSynth is full, [ and ] on a track's Engine step over Sampled
   (FluidSynth) by the general rule that stepping skips a row's unavailable choices (the Engine now declares
   .unavailable(unavailable_engines)); choosing it in the picker still opens the dialog. +11. Decision 2180 (the
   refusal reads the same list). lane2 rests until work outside the session and the window is free.
   LANDED (lane2, run 50): 0207ee084 N5 COMPLETE (the bars and menus with N8, 2133): one ListRows field; one generic
   PageTab::all_placed replacing 8 hand-written placed functions; each layout declares its tabs whole (the clip's Name,
   the instrument's Engine, the scale's and draw's one tab); sound_tabs.rs's lookups and rows built once; page_color
   an exhaustive match; the groove's and Mixers pages declared (gap 2144); the step dialog's color declared (2145);
   shown_named_group (2146). +1. N5's own 11 commits: 4138 added, 3799 removed, +339 in src/ outside tests (TabName's
   new identities +179 the largest; the sound tabs the largest saving). Decisions 2160 to 2166. Gaps 2167 (the
   Instrument side's tabs called by the window, not a declared tab source), 2168 (every_matrix_column rebuilt per lane,
   not measured slow), 2169 (UiModeId and MODES' keys wait for N8). Run 51 (lane) started N6.
   LANDED (lane2, run 49): e40159b64 gap 2046 (the scale's, draw's and pattern's pages declared; TabSource::Drawings
   names Kit, Roll and Grid), gap 2047 by 2132 (PageStripe of PageGroup and PageCaption; the window maps a group to
   its color by one table, looks/page_colors.rs), gap 2129 (the Patterns list's groups declared, ItemList::groups).
   +145 (the model +288, the window -210 or so); N5 at about +297. Decisions 2133 (coordinator, 2140 B: the bars and
   menus wait for N8), 2141 to 2143. Gaps 2144 (the groove's and the Mixers page's captions still the window's), 2145
   (the step dialog's stripe color written in the window), 2146 (shown_pattern_group's name). Left of N5: the review
   of every file N5 added (candidates: one ListRows field; one generic placed for TabSource::Own; all_placed folded
   in; sound_tabs.rs's twice-found tab and twice-built InstrumentRef; pattern_groups' closure), with gaps 2144 to 2146.
   LANDED (lane2, run 48): 7efbd8d16, +61, N5 at about +152 (gap 2128): gap 2084 (PageKind gone; each page a named
   static; PageTab::all_placed builds an object's and the current song's tabs once); gap 2086 (the track's sides in
   the model's page); the lists and sidebar modes declared in the model (pages/lists.rs, pages/sidebar_modes.rs),
   the session's document/ folder and its engine use gone (gap 2025 closed); 2121 A and 2122 A built (seconds_at in
   music_theory/tempo.rs; clock_text and clock_from_rational in the model, playback's clock using them); S3d in part
   (FieldPicker::of and stepped_key in the model; the window's picker_of and stepped_choice gone; the Songs picker's
   rows from the model); S3f (the cell measures named constants, measures.css generated); the FluidSynth dialog's
   three window tests (picker, M, C then V); gap 2087. Decisions 2120, 2123 to 2127; 2124 accepted by the coordinator
   (a list row's name is its item's identity; gap 2085 closed). 2132 (coordinator, gap 2047): the model declares each
   page's group, and the window maps the group to its color by one table, as tab_ids.rs does for icons; a page's
   caption is the model's. Left for lane2: gap 2046 (the scale's page, the draw's page and the pattern's Details tab
   declared, the pattern's drawn tabs Kit, Roll and Grid a tab source naming them); 2047 by 2132; the Patterns list's
   grouping in the model (gap 2129); the sidebar mode keys (gap 2130, with N8's command table); the bars and menus;
   the Export picker's rows wait for N8 (2125, gap 2131).
   LANDED (run 47): 11e8da3c8 the hook refuses a build, the check, a format, a fix or a commit chained by ;, && or ||
   alike (gap 2072); 4af38f67f 2100 A: the engine's note always holds its velocity (the step's, else the track's, else
   the song's Default velocity); the "plays at 127" stand-ins, Playable::Degree, degree_note and both resolve_degree
   copies gone; no export changed (measured first: no note ever reached the stand-ins, so 1993 already held), -116.
   Decisions 2101 (ClipEvent::loudness's Option means a rest), 2102. Gap 2103 Playable::named_note takes its glide as
   a plain bool. Decisions 2121 A and 2122 A (coordinator, lane2): seconds_at moves to music_theory's units and
   clock_from_rational to the model's shown_numbers.rs, playback's clock using that one formatter. lane rests until
   lane2's N5 is complete; then N6, N7 and N8 in one lane, with 2103.
   LANDED (lane2, run 46): 0b84717b9 the pages declared (run 44's commit), +89, describing each page measured no
   slower; ac38f5735 TabName (S3a; gaps 2004 and 2048 closed: every tab one identity, key, label and place, found by
   it, never by its words), +149. N5 at about +91. Decisions 2080 (a mixer's tab is SUBMIXER.at(index)), 2081 (the
   model re-exports the parts' tab names as part_tabs), 2082 (tab keys in each crate's constants folder), 2083 (Help's
   dialog tabs carry no TabName). Gaps: 2084 PageKind mirrors PageObject and TabList's label and heading repeat
   (about -20 lines to take back); 2085 the Mixers page reaches a mixer by the sidebar row's words (with the lists'
   registry); 2086 the track's two sides listed in the window (TRACK_SIDES), belonging in the model's page
   declaration; 2087 cargo warns tests/Cargo.toml's unused llamatron-exporters. Not started: the Scales list and mode
   with the registries, S3d, S3f, the FluidSynth window test, gaps 2046 and 2047.
   LANDED (run 45): c9d813370 the hook follows every cd (gap 2007); ea9aa7177 Song::check_clip_kind, one check for a
   dropped pattern and a pasted clip (gap 1928); 234b30604 the test of git add in a worktree mid-rebase (2030);
   163c15ebc N4 the playback crate (Playback with private transport and preview, each launch taking &Document; the
   session holds and stops it in one place), +76; 1416d74a5 2063 A (the backend hands back samples; the exporters
   alone write the WAV format; read_wave and the backend's WAV writer gone), -110; 500c766b3; 2778f12f9 2066 (no
   re-export: the window names ExportKind from the exporters, read only, its Today note says so). N4 COMPLETE.
   Decisions 2060 to 2064, 2066 to 2071. Gaps: 2067 the single play(target) and listen(target) entry points for N8;
   the session still uses the engine in document/lists.rs (seconds_at), with the lists in N5; the hook does not
   refuse a command chained with && after cargo fmt, a build or the check (gap 2072).
   LANDED (lane2, run 44, finished in run 46): 0b84717b9, formerly e967eb6b0, the track's, scene's, clip's, generator's and set's pages declared in the
   model (PageObject, the PAGES registry, TabSource Own/CurrentSong/Generators/List, PageTab::head; the window's
   clip_page.rs, generator_page.rs, listed_generators.rs, set_page.rs deleted), +89 (N5 about -58), its check passed;
   stopped mid-rebase onto daa68223b, its use-line conflicts resolved, because the hook refuses the 1969 A git add in a
   worktree (the rebase state is in .git/worktrees/lane2/); 2030 (coordinator): lane fixes the hook first, then lane2
   stages the nine files (src/ux/src/looks/{bespoke/pattern.rs, bespoke/scale.rs, clip_page.rs, details.rs,
   generator_page.rs, listed_generators.rs, pages.rs, set_page.rs, track_page.rs}), continues, re-records main,
   compares, measures describing a page, and lands. Decisions 2040 to 2044. Gaps 2046 (the scale's and pattern's pages
   put their name above the first tab by their own code), 2047 (each page's caption and color are the window's),
   2048 (tabs found by their words until TabName). Not started: TabName (the mixers' tab labels built from their
   number need a design choice), the Scales list and mode with the registries, S3d, S3f, the FluidSynth window test.
   Answered: 1999 B (the user): when FluidSynth is full, [ and ] on a track's Engine step over Sampled (FluidSynth);
   the dialog opens only when it is chosen in the picker. 1993 (settled by B, the user: every note with no velocity of
   its own plays at its track's Default velocity, else the song's): generator notes with no velocity of their own
   follow it, with the "plays at 127" stand-ins (timing.rs twice, guitar.rs, shapes.rs) made one method; exports
   recorded. Both for lane3 once N4 has left the engine and lane2 the instrument's settings. 2063 A (the user): the
   backend's offline render hands back samples and writes no WAV file (a raw-sample handoff if it needs a file between
   processes); the exporters alone own the WAV format (its layout, the 16-bit writing, the normalizing); read_wave and
   the backend's write_stereo and constants::wav go; STEREO stays in the backend as an audio constant; the crate map
   stands. N4's step after the playback crate.
   LANDED (run 43): 9e25916de gap 1934 (the hook splits commands at newlines; heredoc bodies skipped). LANDED after the go-ahead
   as b7856dadf and 545d4c03d: N4's first batch, 261b5865e (the shared note timing into
   engine/src/song_events.rs, SongEventKind an enum; exporters::midi only writes bytes; +9, gap 2028) and da426b835
   (the document crate: Document, history, whole_pattern; Document::rendered to the session's testing/ as
   rendered_song, 2022; version.rs to model/src/file/, 2024 accepted by the coordinator; the list rows a ListedRows
   trait in the session until N5, gap 2025; the session's fixtures and set_path stay, gap 2026; +2). Its message is
   out of date after the rebase (gap 2027: the session's document/ keeps only the lists); it lands unchanged, the
   correction recorded here. Decisions 2020 to 2024. N4 still to do (run 43's hand-back, in full): the playback crate
   (the session's playback/ moved; launches.rs as Playback's methods on a Playback struct holding transport, preview
   and fluidsynth_installed; the offline renderer from wav.rs; callers in 9 window files, the helper and the tests;
   play(target) and listen(target) with Refused, or a gap for N8), then the export kinds' table and offers and the WAV
   file's writing to exporters (H11, D3), the crate map's lines in the same commits.
   LANDED (lane2, run 42): df165bd2c the rest of S3c: one walk for every page of fields over the model's PageTab
   (src/model/src/pages/page_tab.rs; rows each carrying their own rows source), the sound tabs and the mixers' tabs
   built in the model (pages/sound_tabs.rs), the Mod Matrix table in the model (pages/matrix_table.rs, its route
   context built once), row labels from each address (SettingRows::labels, 1980 A); the session's sound_tabs.rs,
   matrix_columns.rs and SoundPage and the window's UiShown* types deleted. -345; N5 at -147. Describing a sound tab
   measured no slower (Oscillators 1.44-1.56 to 1.09-1.21 ms). Decisions 2000 to 2003. Gaps 2004 (the Engine column
   found by its tab's label, waits for TabName), 2005 (the clip page's Patterns tab filled by the window), 2006 (the
   built-in generator tabs assembled in the window's track_page.rs and clip_page.rs). Next for lane2: the clip's and
   generator's pages (plan in its hand-back: TabSource::BuiltIn, Page::tabs, GeneratorAddress::tab, CLIP_PAGE, the
   PAGES registry), then the track's and set's pages and TabName (S3a) now that lane3's settings files are free, then
   the Scales list and mode and the registries, S3d, S3f, and a window test of the FluidSynth dialog on the Engine
   field, Mute and Paste. Rule caught: lane2 ran sed -i inside its worktree and the hook let it, since
   scratch/worktrees/ sits under scratch/: gap 2007, the hook treats every worktree's files under scratch/worktrees/
   as repository files.
   LANDED (lane3, run 41): 196cb115c B, Velocity (done); abb299305 the FluidSynth limit (done: the dialog "FluidSynth
   Limit Reached" on the Engine field, unmuting and Paste of a copied track; Load MIDI and Add track unchanged), +8;
   830b4ce2f the ten sets' typed velocities scaled by 100/127 (1990 B, 1992; in 24_musician 16 pairs of notes 1 to 4
   apart swap order, from the "plays at 127" stand-ins). Decisions 1995 (the Engine field always offers FluidSynth and
   refuses it with the dialog), 1996, 1997 (the loudness order is measured against the answers before Velocity), 1998.
   Gaps: no window test drives the FluidSynth dialog (the per-page test files are lane2's); the "plays at 127"
   stand-ins (timing.rs twice, guitar.rs, shapes.rs) to become one method on NoteSound, after N4 (which moves the note
   timing into the engine). Open with the user: 1999 (stepping the Engine with [ and ] onto a full FluidSynth), 1993
   (generator notes with no velocity of their own still play at 127). lane3 rests until work that touches none of N4's
   or N5's files is free.
   LANDED (run 40): e46932fa3 the shell command hook refuses git add, git rm, git reset, python3 -c, pgrep, and echo,
   printf or a heredoc redirected into a file (1852 A done); 9514772a0 Mute and a groove or scale dropped on Arrange
   through the one field path (1929), -24; 56c34dca5 git add allowed only while a rebase is stopped (1969 A).
   Decisions 1930 to 1933. Gaps: 1934 commands_of does not split at newlines, so a second line's forbidden command is
   missed; 1935 the field path's change and undo step (change_field) and the choice of the field a dropped groove or
   scale sets (naming_field) are in the window: 1938 (coordinator) they move with N7's field input handler; 1936
   inline_writes still lists python3 (harmless). 1937 (coordinator): N4 starts in lane's next run once lane3's
   Velocity is on main, leaving in place every file lane2 holds (sound_tabs.rs, matrix_columns.rs and the sound
   page's describing code), lane2 asked for its list first.
   LANDED (lane2, run 39): 4e1922e15 one page walk (describe_sourced_page for every page of fields; describe_layout_page
   and UiLayoutPage gone), -63; 021182c8c the track and scene tour stops on the Instrument side under Off, MIDI, the
   General MIDI player and another track's instrument (6 new pictures), +5; 81e676c34 the Engine's column counted
   from the declarations (engine_column_lines, can_show), each Modulators slot a block (TabBlock::headed, one
   item_block for effects and slots), matrix_lanes off SoundPage, +93; 30d449b96 follow_voice_name off SoundPage, -1.
   N5 at +198. Decisions 1970 to 1974. Gaps: 1975 sound_tabs.rs, describe_shown_page and the UiShown* types stand: the
   Settings tab, Voice, Oscillators (a kit's voices), Envelopes, Filter, Amp, the Mod Matrix table and the mixer's tab
   each become a declaration read by the one walk (rows each carrying its own rows source and setting, blocks, a
   table; each address giving its own row labels); 1976 the Mod Matrix route's context built twice until then; 1977
   engine_column_lines finds the Settings tab by its label (waits for TabName); 1978 not started: the clip's and
   generator's pages, S3d, S3f, the Scales list and mode and the registries. 1980 A (coordinator): lane2 may change
   src/model/src/addresses/ for the one method giving each row's labels (SettingRows), replacing the session's
   item_labels, VoicePartRef::labels and SoundRef::labels, so that every row is labelled by its own address.
   LANDED (run 37): f7efa5123 N3 COMPLETE: Insert scene, Solo, a pattern dropped on a cell, Bksp on a clip's
   patterns, Move by drag, Copy, Add on Scales and Grooves, Bksp on More Generators, a kit voice's rename and Rename
   from a Name field are model operations; their session and window shapes deleted. N3's total: +732 in src/ outside
   tests. Decisions 1925 (the cursor goes where an outcome says only if the page or sidebar shows that place), 1926
   (the drop and a clip's Bksp reuse Target::Arranged). Gaps: 1927 Mute (switch_mute) and a groove or scale dropped on
   Arrange (set_named_item) change the set directly; 1929 (coordinator): both go through the model's one field
   mechanism (SettingRows::edit), as every field does. 1928 the check that a clip suits its track's kind is written
   twice (clip_patterns.rs drop_pattern and clipboard.rs clip): one function both use. 1924 (coordinator): lane2
   changed matrix_columns.rs and, after this landing, follow_voice_name in instrument_side.rs.
   NOT LANDED (lane3, run 38): B, Velocity, committed as f42ddd931 on lane3 (its check passed), stopped mid-rebase
   onto d9e1759a1 at one conflict in preview.rs's test imports, resolved by hand in the worktree, waiting on 1969 (a
   lane staging only to finish a rebase). After it: re-record main and compare before landing. Decisions 1961 to 1965.
   24 of 98 sets' exports change (answers recorded); 84 sets type velocities 100 to 127
   (scratch/worktrees/lane3/scratch/records/lane3_typed_velocities.txt). Gaps: the "no velocity plays at 127"
   fallback stands in timing.rs (twice), guitar.rs and shapes.rs, to be one method on NoteSound; instrument and scale
   previews play at the song's Default velocity; blank_number serves Velocity alone; generator notes with no velocity
   still play at 127. The FluidSynth item is not built (the build plan is lane3's hand-back, waiting on 1966 to 1968).
   Answered: 1969 A (a run stages only the files it resolved to finish a stopped rebase); 1966 (the user: the title
   "FluidSynth can be used on at most 15 melodic tracks", 15 from MOST_FLUIDSYNTH_TRACKS); 1967 A (Load MIDI keeps
   switching tracks past 15 to Off with the summary); 1968 A (unmuting a 16th opens the same dialog). 1990 B (the user):
   the 10 sets whose typed velocities now sound above blank parts (edm_density, minimal_techno, learning 07, 09, 12,
   13, 16, 18, 24, 28) are lowered now to keep their loudness order; 1992 (coordinator): every typed velocity in them
   multiplied by 100/127, rounded, at least 1, by lane3 after Velocity lands. 1991 (the user, replacing 1966's title):
   the title "FluidSynth Limit Reached", the text under it "FluidSynth can be used on at most 15 melodic tracks".
   Earlier open with the user: 1966 (the FluidSynth dialog's title), 1967 (Load MIDI past 15 melodic tracks), 1968 (unmuting a
   16th: the same dialog).
   LANDED (lane2, run 36, continued): fda3d73dc the Effects tab as a block (the core's TabBlock: head rows choosing
   what it holds, foot rows; EffectBlock::block(); the window places every block by one rule), +58; N5 so far +164.
   Decisions 1952 (TabBlock, since Block is taken in development/checks), 1953 (a block's foot rows show only while
   something is chosen), 1954 (npm ci with each worktree's own scratch/npm_cache). Gaps: no tour stop shows the
   General MIDI player's or the MIDI engine's sound tabs; the page walk is built twice (describe_layout_page and
   describe_sourced_page); TabName (S3a) not built, tabs still found by their words (tab_ids.rs, the trail's tab).
   N5 still to do: the Engine's column (ENGINE_COLUMN_LINES replaced by the tallest engine counted from the
   declarations); the rest of S3c (the Modulators' slots as blocks, the other sound tabs, then sound_tabs.rs,
   describe_shown_page and the UiShown* types deleted); the clip's, generator's, track's and set's pages declared and
   their hand-built files deleted (the track's and set's after B, which holds the song's, track's and instrument's
   settings); S3d pickers and stepping; S3f sizes stated once; the lists' and modes' registries (after N3); the bars
   and menus. 1923 (coordinator): N4 leaves src/session/src/document/sound_tabs.rs where it is for lane2's S3c to
   delete, so that no file is both moved and rewritten.
   LANDED (lane2, run 36): 7d040b0fb the landing lock; 8266258b4 N5's first case, the scene's page declared in the
   model (src/model/src/pages/) and drawn by one walk, its hand-built page gone, +106. Decisions 1950 (the PAGES
   registry comes with the second page), 1951 (TabName waits for the song's, track's and instrument's settings, held
   for B). Lane2 goes on with the Effects tab as a block.
   LANDED (run 35): 71cfe7435 the acts on a pattern's notes, hits and steps are model operations (note_edits.rs,
   hit_edits.rs, step_rows.rs with one WRITE_STEP for the rows view and the Chord and Keyswitch dialogs, INSERT_STEP,
   REMOVE_STEP); 1906 done (a new Arp leaves Order out); gap 1902 closed by a model test (1910 A). +182; N3 owes +650
   (judged by responsibilities and no duplication, never by line growth: this section's opening). Decisions 1911 to
   1915. Gaps: 1916 the rows view's key logic (RowKeys::edit) is still the session's; it is input handling, so it goes
   with N7's input handler for the pattern's grids (coordinator, 1921). 1917 N3's items 8 to 16 unconverted: Insert
   scene and Solo (session document/arrangement.rs), a pattern dropped on a cell (document/clip_slots.rs), a track or
   scene moved by drag (window dragging.rs calling ListedItem::move_onto directly), Add on the Scales and Grooves lists
   (document/adding.rs), Copy on a list (document/named.rs copy_named), Rename from a page's Name field (window
   field_edit/mod.rs rename), Bksp on a page's list (window page_lists.rs remove_listed), renaming a kit voice (window
   instrument_side.rs rename_voice, a text error). 1919 Document::change_pattern stays for the preview's copy. 1920
   the hook's plan: one table of forbidden commands (program, optional word, message: git add, git rm, git reset,
   python3 -c, pgrep; after VAR= settings; -C dir skipped); echo, printf or a heredoc redirected into any file but
   /dev/null or a descriptor refused, even in scratch/; the commit script's own git and its MESSAGE heredoc allowed;
   each refusal its own test. Run 35's landing ended with a missing build_started marker after main moved: its
   worktree still held the land.sh from before the lock (the script runs before its own rebase), so two release
   builds overlapped once; the release on main checked current (check-stale-build 0).
   LANDED (run 34): 66292635d Add on the Generators list and Export are the model's operations (ADD_GENERATOR,
   EXPORT with the export kinds offered by the session from the exporters' table); 160068235 Row and the kit's lane
   number asked through the model's prompt kinds (1884 A, still the session's questions until N8), More Generators'
   Add the operation LIST_GENERATOR, the window's question type gone, model tests of runs 32's and 33's operations;
   10fc9d80f Reconfigure removed (1885 A, the user, replacing 1883), Entry size asked through Prompt::Field. N3 owes
   +468. Decisions 1890 to 1896. Gaps 1897 to 1905. 1906 (coordinator, gap 1897): a new Arp's Order is set to Up by
   a special case in Setlist::add_generator, though Up is already ORDER's default, so the set writes a value equal to
   its default against CODE.md; the special case is removed, exports compared unchanged. Gap 1898 is not a
   regression: before run 34 too, every export kind's action only asked for a folder; the chosen kind reaching the
   export waits for the export flow (with 1618). Next: what N3's row in the design still names unconverted (the acts
   on a pattern's steps, notes and hits, and anything else), each an operation; gap 1902 (a window test that a wrong
   time signature typed on the Details tab is refused with the text in parentheses); 1906; then N3's total; then
   1852 A (the hook).
   LANDED (run 33): 9127fc1f9 the list edits' boxes (Add pattern, Group, Rename group, Copy group; the patterns'
   groups and blank patterns now in the model, setlist/pattern_groups.rs), New song, Arrange's Add clip, Add pattern
   and Blank pattern, and a clip page's Add pattern are operations; naming::check_name the one refusal of a typed
   name. Net -17; N3 owes +528. Decisions 1855 to 1859, 1862. 1869 (coordinator, for gap 1864): the Export picker is
   a model operation whose rows the session supplies from the exporters' one table as facts, as it does SetFile; the
   answer is a program request carrying the chosen kind's file key, looked up in that table. Next, in order: gap 1865
   (Add generator's kind picker, add_listed_generator into the model first), Export (1869), Row, Entry size and Lane
   number with Reconfigure through Prompt::Field (1863, 1867), then the window describing and the page drawing a
   dialog only from the prompt kinds (1866); model-level tests of each new operation's refusals (1868).
   1852 A (the user), right after N3: the shell command hook (development/helper/src/shell_command.rs) also refuses
   git add, git rm and git reset outside the commit script, a heredoc, printf or echo redirected into a file,
   python3 -c, and pgrep, each with its test.
   LANDED (run 32): b9a047b49 the proof tools are helper subcommands (record-window, compare-records; 1831 A done);
   68ec3aaee Save, Open, New and Quit are operations, an outcome carrying a request to the program (carry_out), the
   set's file described by the model's SetFile. N3 owes +545. Decisions 1840 to 1845; gaps 1846 to 1850. 1851 A
   (coordinator, from the user's "saving, exporting, and everything else"): the Export picker converts too, a choose
   prompt whose answer asks the program for the folder chooser. Next: the list edits' boxes (the document's
   pattern-group and blank-pattern edits into the model first), Add clip and Add pattern, New song, Row, Entry size,
   Lane number, Export; the window describing and the page drawing a dialog only from the prompt kinds; Reconfigure
   through Prompt::Field.
   1831 A, next after run 30's batch: the proof tools (scratch/scripts/lane/record.sh, record_tool.py,
   compare_records.sh) rewritten in Rust as helper subcommands `record-window` (the record of descriptions and the
   pictures of every tour stop) and `compare-records`, committed in development/ with their lines in COMMANDS.md; the
   recordings themselves are never committed; the scratch copies deleted once the subcommands replace them. 1812 A: before converting more, an
   operation declares its question (Operation::asks_yes_no, choose once, type once), "ask once, then apply" written
   once in the mechanism, the all-or-nothing copy of the set made once by the state machine for every operation,
   operations kept in the file of the object they change; only operations that ask more than once write prompt code.
   1810 A: a refusal with a title always opens a dialog (field edits, Play and operations alike), one function
   showing every refusal. The user: "We are starting to not have a good space for error messages, and the app
   should mostly not cause too many of these to occur. The user is unlikely to see anything in the status lines and
   the status line may eventually go away."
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
- "we don't need the flash. We can print everything on the status bar one space after the part that normally would
  say things like "EDITING Scene: foo" like "EDITING Scene: foo | status message" if there ever was a status message.
  Anything planning to go there can go to this new location instead. We have PLENTY of space on that bar."
- So: a status message (a refusal's reason, for example) shows after the page's title, as "EDITING SCENE: foo |
  message"; everything that was to go to the flash or the top bar's stripe goes there instead; no flash is built.
- Undo and Redo show no status message (the user: ""undone" does not need to be a status message, nor redone").
- The top bar's colored strip shows no status text: color only, except on Arrange the selected or playing scene's full
  name when it fits (the user likes the examples' scene names).
- Gap 1575: D (74f722357) hides "Playing from scene N" by comparing the status text with SetSession::playing_from(index);
  G replaces that with a typed message and removes the comparison.

### I. Arrange
- ∞ and repeat counts right-justified in each clip cell, with extra space before them.
- A muted track shows the icon font's red "ban" icon instead of the red light.
- "Drum" and "Drum kit" everywhere a drum voice track or kit track is named or offered; send the list of places.
- Pictures of Arrange.

### Order of the port's pages (1908 A)
No page of the port is built by hand before the design's N5 (the model declaring pages, tabs, blocks, tables, lists,
modes, bars and menus) has landed; each page of E, I, J, L, M, N and the wiring plan's steps is then built on those
declarations. The design's N9 is dropped (the text UI is not built; legacy/ is deleted in Z) and N11 is folded into
LCD.

URGENT, next on the interface lane (found by Speech run 2, 2026-12-19, unchecked): a pattern's fades may never be
saved. The file writer's pattern keys are a hand-written list (PATTERN_SETTINGS in src/model/src/file/writing.rs)
holding no fade keys. Reproduce first: a pattern with Fade in set, saved and opened again (a files test reading it
back). If lost: the writer's keys derived from the pattern's one settings list (CODE.md: reading, writing, checking and
rows derive from that list), not a second hand-written list, and every object checked for the same fault.
A fault of the tools (run 222, 2026-12-19): record_main.sh leaves its `.making` folder when a record fails, and two
record-mains at once write into one folder (main_992b1933b held every description twice; removed). Fix: a lock or a
folder of each run's own, and the `.making` folder removed on failure.

### V. SYN-156's vactrol features first (the user, 2026-12-19)
"you should read the open source vactrol models right now anyway, do this as a Fable research agent with a mind to
implementing the Vactrol features of SYN-156 separately from the other parts of SYN-156. We will then discuss, then
implement these, then do the rest of SYN-156." Research running (read-only, Fable, findings in
scratch/reviews/vactrol_research.md); then a discussion with the user; then the vactrol features built; then the rest
of SYN-156. THE VACTROL RESEARCH IS COMPLETE (2026-12-19): scratch/reviews/vactrol_research.md holds the open
vactrol and low-pass gate models read (the eurorack code, Csound's gate, the 2023 paper, every open VCV Rack plugin;
AGPL and unclear sources excluded), the comparison with our photocell.rs and low_pass_gate/, and the build's design.
No later run of SYN-156 (its vactrol features or the rest) researches the vactrols again: it reads that file. The
user's answers (2026-12-19): 3446 A: a full and a half strike's tails stay
about 1.5 times apart (the tail lingers a little less than today). 3447 (the user: "The LPG is the core of the vactrol
sound I am interested in, and should share most with the vactrol filter / envelopes"): the low-pass gate's own
circuit is built with the cell, sharing the cell with the vactrol filter and envelopes. 3448 A: Memory sets how much
the dose and the cell's history lengthen the fall (0 none, 100 full). 3449 B: "accuracy is more important than any
work you already did that was inaccurate": the bright-end floor changes the level, and the export answers are recorded
anew. Build on the next free lane, in the research's steps: the cell's law in photocell.rs (two-part rise and fall,
the dose, the exact hyperbola), one law for every lighting, the resistance curve's series floor, then the gate's own
circuit (P7); each measured against its source, heard through sound_spec, its cost timed.

### N. What the text UI did that the window does not (a read-only scan of 2026-12-19, not the user's requests)
None of these is built until the user says yes to it; the key audit (3269) and the demos (EX33) are the user's own.
Checked against main at 3656fd541 (scratch/reviews/landed_check.md): 1 (fe37ec5e7) and 4 (fc5d86e9c) are built.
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
Built and removed (2026-12-19): modulators, Preview pattern, the generators' editors (21), a groove's cells, the
draws' slots, the Notes, Munge and its tabs, Size, Load over, Export (25), Import MIDI's dialog (26), recording (30),
Multitap's labels and second column, remembered folders, export from the command line, choosing the sound output, the
Offsets and Arpeggio strips, Help wider and sorted; 29 (visualizers) dropped by the user.
9. Rework every demo per EX33 (.claude/format/EXAMPLES.md), starting with 05_voice_leading on its Chords tab's Voice
   leading; compare exports and report any difference before recording; send 05's new sentence first; report which
   examples still use "More Generators", and why.

### Speed of the drawings (the user: "make them exceptionally fast, this feeling amazing is important")
From scratch/reviews/drawing_speed.md and page_speed.md (their tools in scratch/perf/), each measured before and
after. Built (scratch/reviews/landed_check.md): the play head's glow (b4e9edea7), the command context once per input
and the menu items set only when changed (b9d193d74), a new description only when a lit thing changes (46dcf5484).
Left, shared causes first: the roll laid out only when its page cache's key changes (lay_out_roll runs on every
description); hearing a note without copying the set and writing it to data and back (preview.rs); a cursor move
sending only what changed, the cursor out of the page cache's key (UiShownVisit) as its own part; the pointer's hover
without a probe element (room.ts characterSize); a Grid click finding its cell without redrawing every step
(view_on_cell); the tallest tab's height stored per set revision (details.rs; timed first, since 38077d635's search of
every combination made each build costlier); a Choice field's choices not sent; the page fitting rows only when their
items or cursor change (useFittedRow); the Instrument side answering from declared tab names (shows_instrument_side);
Arrange's place read from the cursor (arrange_place); the sidebar's cursor and foot as their own parts.

### DUP. The duplication review's fixes (scratch/reviews/duplication_review.md, F1 to F38, proposals 1 to 12; 3666 A)
One refactoring plan in the review's order, the safe ones first: one route builder and one "can it sound" question in
playback (no behavior change); a test of F31 (two generators of different kinds sharing a name); one table of General
MIDI sounds and shared genre tables. Each larger fix's design brought to the user first; every fix lands with every
export unchanged. First of the larger ones, a read-only measurement whether FluidSynth can give each track its own
player (its library, memory and cost, the crash two songs at once cause, wav.rs:22), before any design for its second
path (3667 A). One field-input handler in the session serving pages and dialogs alike, every field one object whatever
holds it, the window deciding nothing of what keys do to a field (3669 A, the user: "They should use the same field
objects"). Scene View's code is kept (3670 B).

### WR. From the whole window's review (scratch/reviews/window_review.md), as the user answered
On a field the legend shows `[ ]` Adjust; the keys list does not list typing letters or digits (3677). `Tab` shows the
next tab on every page with tabs and Shift+Tab the one before; PgUp and PgDn scroll a long page (3678 A). Every
picker searches as a person types, narrowing its list (3679 A). On Arrange, deleting a clip, an empty scene or a track
with no clips happens at once, Ctrl+Z bringing it back, as the sidebar's unused items do (3689 A); deleting a generator
something uses asks, naming how many things use it, and Yes also takes it out of them, as a pattern in use does; the
interface rules gain that case (3690 A). Exporting asks before writing over an existing Ableton Live set, the first
time in a session (3691 A). A WAV export in which a track would be silent (one through FluidSynth when FluidSynth is
not installed) fails, with an error dialog saying "N tracks cannot be exported: FluidSynth is not installed" (3692, 3694, the user's
words). Opening a set in which tracks cannot
play shows a dialog with OK to dismiss it, saying "N tracks cannot play: FluidSynth is not installed" (3693), and for
tracks sending MIDI to a device that is not connected, "N tracks cannot play: MIDI device (name) is not connected"
(3695, the user's words), one line for each device with its own count, in the one dialog with the FluidSynth line
(3696 A); with one track, "1 track cannot play" and "1 track cannot be exported" (3697 A). The review's other findings wait for the user's yes.

### SA. The session audit's leftovers (scratch/reviews/session_audit.md; its six moves have commits)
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
The user, 2026-12-17, on Arrange being drab on green: (1) the red and white glasses are removed, leaving green and blue;
(2) track and scene headers a lighter shade than the glass; (3) the lit state drawn as a glowing white rectangle inside
the box's inner margin (on both glasses), since the lighter headers no longer stand out by a fill; (4) the play head
on Arrange, a glowing line sweeping across each playing clip and the playing scene, as on the Roll; (5) each track's
kind (keyboard for melodic, drum for drums) as an icon in its header, right-justified. 3358 is moot (white removed).
A fault the user found (2026-12-17): the play head does not move for the directions that jump (Brownian, Either way
and the other random or jumping orders); it must sweep each step played and jump with the order, on the Roll, Grid,
Kit and Arrange. Next on the lane after the build-time fixes.
Next on the Arrange lane after its current step (3366 A): the record's build-time fixes A to D of
scratch/reviews/record_build_time.md (prune keeps unchanged crates' builds; the record reuses the check's build and
helper; main recorded once per commit from before_lane2, the one main worktree left by 3367 A).
After Arrange, on the one lane (3364 B): the tours cut to the stops that look unique, as scratch/reviews/tour_audit.md
proposes (one mechanism in tour.rs picturing each look once; the pattern drawings at 36 sizes; the three missing window
tests added; drum tabs kept where their fields differ; the Low-pass gate under Filter and Amp), the tours' time measured
before and after. 3359 (the user): in the drag look's label on the pointer, a track shows its kind's icon and a scene shows its name
alone ("no need for a scene icon as it would not add any information"). The mockup is scratch/lcd_mockups/project/Arrange.dc.html.
Order of what is left (the user, 2026-12-17: "arrange and the sidebar sooner than dialogs and the keyboards. arrange
before the sidebar also"): the time signature's lines and Grouping (building); the Roll's taller rows (3316 A); step 6,
Arrange; step 8, the sidebar; then step 5's batch 3 (the keyboards) and batch 4 (dialogs, pickers, tables); the
keyswitch lights and the step dialogs' tour pictures; step 7, the curves (its details to the user first).
Typing in place (the user, 2026-12-18): a double click on a sidebar row (a pattern, and every other sidebar object
that can be renamed) renames it right there in the list, not in a dialog. Every field a person types text or a number
into is typed into in place, without a dialog (as 3375 for a grid's cells), shown so that it is obvious a value can be
typed there. 3417 A (the user): at rest a faint dotted line under a typed field's value; while typing it is boxed with
the cursor's heavy outline and shows a blinking caret; ENTER or a double click starts typing, ENTER keeps the value,
ESC puts it back.
The sidebar's group filter removed (the user, 2026-12-18): the group headings do its work, so the filter beside the
search box goes, with everything only it used; the search box takes the row; the headings always show where the set
has a named group (they showed only under "(all)").
The sidebar's Copy button (the user, 2026-12-18): the sidebar's foot gains Copy, right after Add, in every mode whose
list can copy (for Patterns: Add, Copy, Group, Delete); dimmed where the row under the cursor cannot be copied; it does
what the list's C does; declared in the model's SIDEBAR_FOOT.
The top bar's buttons (the user, 2026-12-18): every top-bar button is one height; the mode buttons above the sidebar
are drawn as tall as the others, such as Back to Arrange.
3418 (the user): the refusal of a pattern dropped or pasted on a clip of another kind reads "<kind> patterns
cannot be applied to <kind> tracks", the pattern's kind and the track's kind from the kinds' own names, no
parentheses (the user), e.g. "melodic patterns cannot be applied to drum tracks"; one text for Arrange's paste and drop and a
clip's Patterns list, replacing MSG_PASTE_CLIP_AMONG_ITS_KIND.
3414 A (the user): a top-bar button removed in a narrow window is skipped by keyboard navigation; a person cannot
select a button that is not drawn (the page tells the session which buttons are shown).
3413 A (the user): a group line is plainly heavier than a beat line (e.g. 3 px), the bar's double line above it;
the same groupings show on the pattern grid (rows view) and the kit editor as on the Roll. 3415 A: the whole song
button is removed at its place in the order. 3416 (the user): the color strip's least width is about 7 characters,
and nothing is printed on it any more (its status text is noise; errors are dialogs); a later display on the
glass's foot only on the user's word.
The Grouping fault: the scan is removed (the user, 2026-12-19: "I will tell you if I can reproduce it with specific
steps"); waits for the user's steps. The heavier group lines (3413 A) stay queued.
The chassis metal (3409 A, the user, 2026-12-18): the black faceplate and the button bars stay exactly as drawn; only
the metal between the glass and the circuit board changes. It is the groovebox's one chassis, drawn once as one
continuous piece attached to the box's outer rim: coming out of the top bar, the same unbroken edge all along the right
side, possibly passing under the main nav; never repeated as an inset around each pane (the sidebar, its search box,
the captions). The glass is seen through the faceplate's openings onto that one assembly.
A fault of copying (the user, 2026-12-18): copying the groove "8th swing 58" makes "8th swing 59", changing a number
that means something (its swing); a copy is named with a number in parentheses, "8th swing 58 (2)", then
"8th swing 58 (3)"; the model's naming (src/model/src/objects/naming.rs) makes it. Corrected by the user
(2026-12-19, 3434; it replaces 3396 A, which the coordinator's question had widened): everywhere a name is made
unique, "verse", "verse-1", "verse-2" (a hyphen and a number); the parentheses only for grooves, an exemption
because a factory groove's name ends in a number that means something. 3433 A (copies skip shown names too) is moot
with hyphens, since shown places use parentheses. NEXT on the sidebar lane, a fault (the user, 2026-12-19; INTERFACE.md's rule 3439): the song's page has no Delete of
its own since the sidebar's foot acts only on the sidebar. Every page whose shown object can be deleted, copied or
renamed (only the pages that had such an action through the foot before run 224 and lost it, given back exactly
what they had: "you don't give it one if it didn't have it before", the user; the set page's Song tab first) gets
that action in the page's own bar and its keyboard shortcut, acting on what the page shows; the sidebar's actions
never reach the page, nor the page's the sidebar's selection.
Next on the interface lane (3445 B, the user, 2026-12-19; landed fdc277a2a built "main1-1"): a copy of a name ending
in a plain number counts that number up: "main1" copies to "main2", "bass 2" to "bass 3" (as before fdc277a2a); a
name ending in "-N" counts N up ("verse-1" to "verse-2"); a name with no number takes "-2" ("verse" to "verse-2"),
and copied again it gives "-3" ("verse" copied again to "verse-3", the next free number; the user's correction);
grooves keep parentheses. One rule in naming.rs, the next free name.
A fault found by lane3 run 15: src/backend/src/daemon/sending.rs's Linux-only code names
errors::ERR_NO_SUCH_MIDI_DESTINATION, which is not defined, so a Linux build fails.
A fault of the text boxes (the user, 2026-12-19): typing "ff" in the Words box (and other edit boxes) shows the two
letters joined into one character (a font's ligature); never join letters: ligatures turned off once, for every text
the page draws (font-variant-ligatures: none, in the page's base style), with a test that a box typed "ff" shows two
characters' width.
A fault of the kit editor (the user, 2026-12-19): a hit added to a voice's lane shows "?" in its cell; the "?" (the
velocity taken from above) shows only in the Velocity lane, never in a voice's cell, where a hit shows as a hit.
The boot's speed (3470 A, the user, 2026-12-19: "but look at speed in general too and not just the power stage
frame"): profile the boot and the shutdown whole, every stage and every frame; find what makes any frame slow (the
power stage's longest frame is 80–114 ms alone; the whole-board layer's filter, fade, scale and clipping changing per
frame is the likely cause, unproven); fix each cause, aiming every frame at the normal 16 ms; measure before and
after; then tighten the boot test's 250 ms limit to what is achieved.
A fault on Arrange (the user, 2026-12-19): a click anywhere on the song's tile, its empty space included, selects it,
and a double click opens the song's page, as every other object's tile does; today the tile's empty space takes no
click. Check every tile of Arrange takes a click over its whole area (one rule for every tile). With it (the user):
the song page's field that chooses the song is labeled "Active song", not "Song" (the user). And the song's tile
shows the song's name ("song-1", "foo") in place of the word "SONG", as much of it as the tile has room
for (cut with "…" as other long names are).
A fault, NEXT on the interface lane (the user, 2026-12-19; gap 2 of run 218): in a clip's Patterns box listing one
pattern twice ("pattern-9, pattern-1, pattern-9, foo"), the arrow keys cannot reach the second "pattern-9" or any row
after it, because rows are reached by name. Each row of a clip's Patterns is reached by an identity of its own (never
its name, never a bare index), so the cursor, Bksp, a drag and the cursor after a drop act on the row they stand on.
Reproduce with a window test first.
Deleting (the user, 2026-12-19; INTERFACE.md "Dialogs" now says so): an unused item in any sidebar list is deleted
without a question (3456: for a pattern, unused means not used in the current song and not global); a pattern in use
asks "Delete pattern (bass)?" with the second line "Used in 3 clips", YES deleting it and taking it out of those clips
as one undo step (3455 A); anything else in use is refused, listing its uses, as before. Dragging a clip (3457 A): a
clip dragged onto an empty clip cell of a track of its kind moves there, its old cell left empty, as one undo step;
a track of another kind refuses with "<kind> patterns cannot be applied to <kind> tracks".
Deleting a pattern group (the user, 2026-12-19): Bksp on a group's heading in the sidebar asks to delete every
pattern in the group: titled "DELETE Pattern Group (name)?" (the user's words; the name in parentheses as every
message shows a name), with the warning line "Warning: patterns are used in N clips" when any of its patterns are;
YES deletes them all as one undo step (what happens to the clips follows 3455's answer); NO changes nothing.
A clip's Patterns (the user, 2026-12-19): "+ Add" leaves the clip's Patterns box (setting aside, for this list by the
user's word, INTERFACE.md's "Every list a page adds to ends in a new-item row"); a pattern dragged from the sidebar may
be dropped anywhere in the box (below the last row adds it last); an "Add Pattern" button stands below the Patterns box
and above the button bar with Listen and Stop. Its dialog is at most 15 lines tall (scrolling past them): the
pattern's group is picked first, at its top, then the patterns of that group listed below it to pick from.
After a deletion in the sidebar (the user, 2026-12-19): the cursor goes to the next row in the list, if there is one
(every sidebar list, one rule); with none after it, the row before; with the list empty, the foot's Add (3401 A).
Global patterns (the user, 2026-12-19; a code design to the user before building): a Global toggle on a pattern's
Details page. Global means "the pattern is available to the whole set" (today every pattern is, so every existing
pattern starts Global and old sets are unchanged). 3450 (the user): a pattern with Global off belongs to the song it was
made in; 3451 A: a new pattern starts with Global off; 3452 B: turning Global off on a pattern other songs use gives
each of those songs its own copy, keeping the same name ("it doesn't need to be renamed"), the original staying with
the song it was made in. So a pattern's name is unique within its song and among global patterns, and two songs may
each have their own pattern of one name. 3453 (the user): older sets need no care ("the program is still in
development"): no compatibility work for patterns made before Global. 3454 B: turning Global on for a pattern whose
name another song's own pattern has renames the pattern turned global to the next free name ("bass-2"), with a status
saying so.
The sidebar's Group button becomes "Add Group" (the user, 2026-12-19): it asks for a new group's name and makes a new,
empty pattern group, doing nothing to the selected pattern (patterns join a group by dragging, landed 5f61421c0).
Today a group exists only as a name on its patterns; an empty group needs the set to hold its groups (the model's
change, its file key, a set saved and opened again keeping an empty group). Ctrl+J (3404) is the button's key.
3427 (the user, 2026-12-19): Copy is disabled on a group's heading (the foot's Copy dimmed, C there does nothing), so
Copy group goes with the group filter; 3437 (the user): N on a group's heading renames it, and a double click on the group's name edits it in place as
other typed fields do (3417 A); 3438 A (the user): a double click on a group's name edits it in place,
replacing the earlier "a double click also folds or opens the group"; folding is a click on the ▸ or ▾ mark, ENTER or
Space. 3432 (the user): the sidebar's Delete only
pertains to the sidebar's selection, never the page. 3430 A: Words stays
in its own second column of Details.
3435 (the user, 2026-12-19): a copy of "verse" is "verse-1"; a copy of "verse-1" is "verse-2" (the number after the
hyphen counts up); the only special case is grooves, whose factory names end in a number that means their timing, so a
groove's copy takes parentheses ("8th swing 58 (2)"). 3436 B: the refusal on the drum tracks' "+" reads "melodic
patterns cannot be applied to drum tracks".
Patterns dragged between groups (the user, 2026-12-18), with the drag look (3369 A): a pattern dragged in the sidebar
and dropped on a group's heading or among its patterns joins that group; dropped under UNGROUPED it leaves its group;
the heading's outline shows where it would land; one undo step.
A group's page (the user, 2026-12-18): a click on a pattern group's heading in the sidebar opens a page of the group
on the right, where the group can be renamed (renaming it for every pattern in it) and nothing else for now. 3405 A: a
click on the heading's mark folds or opens it; a click on the group's name opens its page; ENTER or Space still folds.
The heading's mark is a right-pointing arrow when folded and a matching down-pointing arrow when open (the user), in
place of "+" and "-"; 3406 A: every heading that folds takes the arrows, the rows view's sections too ("▸ Basics").
A double click on a group's name also folds or opens the group (the user).
3404 (the user): in the sidebar, Ctrl+N adds (Add) and Ctrl+J groups (Group), in the one key table, shown in the keys
list and KEYMAP.md; while a text box has the keys, Ctrl+N stays the box's.
3403 A (the user): a group may not be named "ungrouped" (any case); the refusal reads, in the user's words:
the name (ungrouped) is reserved (parentheses, as INTERFACE.md's wording rule has every name; the user, no exception). The wider sidebar is built with the narrow-window top bar
(3397 B), not by raising the least width.
3398 A: a long pattern name in the sidebar is cut with "…" so its kind icon shows (landed, 32245ccd8). 3399 A: a
pattern opened from the sidebar while a pattern's page is on top replaces that page (the path stays
`ARRANGE > … > PATTERN: pattern-2`; ESC goes to what was under the first). 3400 A: a dimmed button shows in the
lighter ink on every page and dialog (the lane's 4932).
3387 A (the user): the scroll mark replaces the ▲ and ▼ arrows on every list and tab box that scrolls, not only the
sidebar's list, and on every drawing that scrolls (the pattern grid's rows view shows arrows with no mark of where it
stands: the user, 2026-12-18); after the header path; horizontal scrolling waits on 3390.
Then, after the sidebar's run now going (the user, 2026-12-18), in this order:
1. A fault: a pattern's lines do not follow a change of Grouping. Set a pattern's time signature to 7/8, open the Roll
   (its lines change), go back to Details, set Grouping to 2+3+2, open the Roll again: its lines have not changed.
   Every drawing of the pattern must follow both the time signature and Grouping.
2. A fault: a gauge column takes the room of its widest choice (INTERFACE.md, settings pages). The Fades tab's second
   column moves when Over changes, because a gauge measures only its current text.
3. The pattern grid's and the kit editor's clicks (3373 B, 3374 A): one click on a choice cell (the accidental, dot,
   inversion and the like) opens its choices in a list right under the cell, like a combo box, and moves the cursor
   there; a double click does the same; one click on a toggle cell flips it wherever the cursor is and moves the cursor
   there; the Chord dialog stays as it is. 3375 (the user): a cell that takes a typed value (Degree, Octave, Gate, a
   number, the kit's Velocity and Chance lanes) is typed into in the cell itself, not in a dialog.
4. Maximum lengths (3376, the user): a name that does not show in a settings column (a rename dialog's name) takes 30
   characters; for a text field that shows in a settings column, a limit that would widen its column is brought to the
   user first, with what moves.
Then the drag look (3369 A, as designed in the conversation of 2026-12-17).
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
A fault of every settings page (the user, 2026-12-18): in a column, every field whose ENTER opens a picker draws its
mark (▼) at the same place, the column's right, each field as long as the column's widest value so the marks line up
(today Section's ▼ stands left of Scale's and Groove's, whose ⤵ inherited mark pushes theirs right).
A fault of every settings page (the user, 2026-12-18, confirmed on a mockup): the fields above the labeled columns (the
Name at the top of a Scene, Track or Pattern page, an Instrument page's Engine) are one column of their own spanning
the page, whose labels take the width of the first column's labels below, so their values start where that column's
values start; a value there runs to the right and moves no column. Name takes 30 characters there.
3377 (the user): Device's value comes from the operating system and is not typed by a person; it takes no limit and
is stored whole; only its display may be cut where a layout needs a limit. Every other one-line text takes 30
characters (the kit voice's name included, its column keeping room for 30).
3378 A (the user): the patterns in no group are "(no group)" everywhere: the sidebar's heading, the Group picker and G's
picker.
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
- The user, firmly: this is MOSTLY a change of look and feel; breaking what works is not acceptable. Behavior stays
  unchanged (keys, clicks, cursor moves, scrolling, accordions, scale-aware rows, what each cell holds); only how it's
  drawn changes. The tests, main paths, tours, page walk and layout rules keep passing at every step; a rule changes
  only its view of characters that are now lines, and each such change is reported. Record what the page shows and does
  before each step and compare after. Exports byte for byte the same. Land one drawing at a time.
- The user on the grid: "look and feel" means nothing that works may break, NOT that drawings stay bound to the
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
- Folded into it: F (the play head is LCD.2's beam) and K (the glow), both drawn the new way. The user (3273): "this
  work should include the glowing line indicator for the sweeping playback heads on arrange and in pattern views": the
  glowing line sweeps across Arrange's playing clips and scene, and across every pattern view (Roll, Grid, Kit) while
  it plays or is listened to.


### WS. The window's size (the user, 3856, 2026-12-17)
"You are not allowed to hide "back to arrange" ... The average person's monitor width is 1920 pixels and you can
assume we are working towards that, and you should now take wider screenshots. You should not allow the window to
shrink beyond a size where the icons would disappear or scroll on the top button bar." So: the window's least width is
the width at which the top bar shows every button whole (Import MIDI's included); the top bar never hides or scrolls a
button; the records and tours take their pictures 1920 wide. 3920 B (Help's keys list shows a chevron at each edge it
scrolls past). 3931 C (a recording opens on Arrange and quits once the music ends). 3957: nothing now (the stripe's text
moves to the page's title bar, item G, 3272).

### SV. Right after LCD (the user, 3260, 3261)
- The scene view (the wiring plan's step 28).
- G, status messages on the page's title bar after its title (3272; it replaces the flash, which is not built).
- The key audit, the wiring plan's step 31 (the user, 3269: "do the key audit after the LCD glass feature").
- What the wiring plan's steps 25 and 26 add beyond the text UI: the export's progress bar, where the files went,
  Show in Finder, Cancel and its other upgrades; anything of Load MIDI the text UI did not do.

### TA. The tests as a person uses the window (the user, 3267; after the LCD glass)
"for after the LCD glass work is done, we need to look at our tests and see if they are interacting with the UX the
way the user would interact, both via the mouse and with the keyboard, it appears the testing code is taking
shortcuts and is not testing the full stack properly." Example of the fault: the "+" column test scrolled the grid
itself, so it passed while the right arrow could not reach a drum track's "+" (3262).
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
"you should look for other duplications exactly like this, but generically ... This can be a Fable review to find
architectural duplication and other poor code reuse or sloppy design." A read-only review agent on the Fable model,
writing to scratch/reviews/: types and functions that copy another crate's or module's (as move 2's OpenPicker,
Confirmation and AnswerButton copied the session's PromptState, DialogValues and Reply), functions that only pass a
call on, two paths doing one job, and other poor reuse or sloppy design; its findings brought to the user. It also
lists every place an engine is a special case for listening, previewing, exporting or playing (the user: "FluidSynth
is not really significantly different than any other oscillator, but it's a completely different engine. The user
is going to expect them to feel basically the same, and has the same needs of previewing, exporting, live playback,
and everything else"), as the text UI's sound picker listened only through FluidSynth.

### W. The song wizard (the wiring plan's step 27)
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

### Order now (the user: "please prioritize completing the UX port where possible if we can come back to the refactoring items when done without a lot of rework")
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

- UX-74 The window reads the objects' layouts, first after the settings refactoring and the window spike are both
  merged into main, before any other window work.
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
- SYN-159 Tape as glue.
- SYN-169 BoxBlaster (its settings' names and mockup with the user first).
- SYN-171 Shimmer (a scratch model, then its settings' names and mockup with the user).
- SYN-172 Texture Space (its settings' names and mockup with the user first).
- SYN-168 A germanium fuzz (designed with the user first).
- SYN-146 Glitch1 made its own.
- SYN-145 Stereo Enhancer (designed with the user first).
- SYN-106 An ensemble effect.
- SYN-128 SyncDrum.
- SYN-124 The Mod Matrix redesigned.
- SYN-31 Drone; SYN-111 Glitch2; SYN-115 Glitch3.
- SYN-130 A phase distortion synth.
- SYN-117 Kick; SYN-113 Harmonics; SYN-107 Bucket Brigade Delay.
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
- OTH-32 The tracker's tables named for what they are.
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
- SYN-68 The envelopes let go of the LPG.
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
- FluidSynth tracks (the user): adding a melodic FluidSynth track beyond the 15 that have channels
  (MOST_FLUIDSYNTH_TRACKS) is refused with a dialog saying why, wherever a track is added or its sound engine changed.
- FluidSynth's limit in the documents (2064 A, the user): docs/INSTRUMENTS.md's sentence "A song can have at most 15
  unmuted Normal tracks on FluidSynth" says what the dialog says: "FluidSynth can be used on at most 15 melodic
  tracks; muted tracks are not counted".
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
- Pictures of every part for the documents, the next free code lane, first (the user: "if you can include real
  pictures for the various parts of the synth now, or elsewhere, where I said they were stale, I would like them to
  be included"; 2693): a recorder tour (src/ux/tauri/tests/end_to_end/) walking the registries, one stop for every
  component of each kind (each oscillator type, envelope, filter, amp, effect, modulator, drum machine) on its page,
  and the songs dropdown, Help's keys list, the Export dialog and a playing Arrange; never a list kept by hand
  (TESTING.md); then lane4 adds each picture to its page through make_screenshots.sh's table. The generator editors'
  pictures follow their port.
- A text box stops at its value's length limit (the user, 2700; lane): typed or pasted, the limit from the value's
  declaration, once for the text input kind.
- A new set's first song is "song-1", not "untitled" (the user, 2699; lane3): named by the model's naming as a new
  song is; Save As's untitled.yml unchanged.
- Open's file chooser (the user, 2698; lane): started from a terminal in a checkout, it starts in that folder
  (from the desktop, as today); only files ending in .yml may be chosen. Save As and Export unchanged.
- Every button's tooltip shows its key (the user, 2697): "Back to Arrange (Esc)"; set aside by the user for now
  (2706: Esc goes back one layer, so it reaches Arrange only from a page opened straight from Arrange). Tooltips stay
  WebKit's own (2695: "if it's slow, it's slow").
- The export status shorter (the user, 2707 A, 2708 A; lane): "exported {kind} to {folder}", the words "Live set",
  "stems", "MIDI file", "clips", "General MIDI file", "WAV file", the folder only.
- Titled refusals and notices get an OK button (the user, 2860 B; lane).
- A groove's cells table scrolls sideways (the user, 2710 B: "anytime something doesn't fit we have to scroll").
- 7 goes back to Arrange from every page (the user, 3093, replacing 2938 A; lane after move 1; INTERFACE.md changed:
  A to G never a key that works everywhere, A still adds on lists); the docs and KEYMAP.md follow (lane4). 3092 A: the
  one undo-step function at 0.77 ms a field edit. Also 3090 A (an edit that changes nothing leaves the unsaved mark),
  3047 A (CODE.md's session line names Open's folder), 3049 A (the command line's refusal says "opening llamatron").
- The Help dialog wider (the user, 3098; lane next): "the about/help screen should be wider, please add 5 spaces
  between columns and increase margins on the left and right by another 5 spaces": on both tabs (Keyboard Navigation
  and About), the keys list's columns 5 cells further apart, and the room on each side 5 cells more than every
  dialog's 3; Help alone. And (3099) "please sort all help keys in the help menu by the description (not the key)":
  each column of the keys list sorted by its command's description, ignoring case.
- Scale length removed entirely (the user, 3102 B; lane2): the setting, its writing on new patterns and Invert
  melody's fallback; with no scale Invert melody is refused; older sets still load; docs/PATTERNS.md's row goes
  (lane4).
- The Roll's bar lines from the time signature (the user, 3141; lane2): a bar line every (bar length ÷ step size)
  steps, the pattern's time signature else the set's, one rule for every pattern view. 3101: Step size only plays
  the steps longer or shorter (lane2's test confirms it is heard).
- The Munge dialog in tabs (the user, 3100 A; lane3 next): tabs in alphabetical order, Clear, Copy, Random, Reverse,
  Roll, Shape, Splice, each tab's munges sorted alphabetically: Clear (clear all except pitch, clear chords, clear
  conditions, clear every Nth step (N), crop); Copy (the four copy before/after to start/end, mirror); Random (humanize
  velocity (N), randomize after, randomize all, randomize before, randomize pitches, randomize rhythm); Reverse (pivot,
  reverse after, reverse all, reverse before, reverse pitches); Roll (roll left (N), roll left at cursor, roll right
  (N), roll right at cursor); Shape (apply voice leading, both; divide long notes; invert melody; join repeated notes;
  smooth CCs; smooth velocity); Splice (interleave (pattern), splice at cursor, splice after, splice before, split into
  new patterns (N)). Every label's "(cursor)" reads "(at cursor)", e.g. "crop (at cursor)", "splice (pattern, at
  cursor)". The groups declared once in the munge table (model/src/objects/pattern/munge_table.rs, labels.rs).
- The modes and Arrange by Ctrl (the user, 3104 A, replacing 3093 to 3095 and 3103): Ctrl+P Patterns, Ctrl+L Scales,
  Ctrl+M Mixers, Ctrl+D Draws, Ctrl+G Generators, Ctrl+V Grooves, Ctrl+A Arrange; the glass color Ctrl+K.
- Keys for the top bar's buttons (the user, 3096; lane next): the set's file settings (the gear) Ctrl+F, Export
  Ctrl+X, the glass color Ctrl+G, the song wizard Ctrl+W once it is built; Ctrl only, no Command (3097 A); in the
  session's key table, the tooltips and keys list reading them.
- A dropdown's list shows its choices whole (the user, 3120; lane3 next): "the dropdown that lets you choose a song is
  clipping the song names VERY short ... It should show full length song names (and the combo box part may need to be
  wider below the actual control than the control itself to make this possible)": every dropdown's open list is as
  wide as its longest choice (a name's 30 characters at most), at least the control's width, touching the control,
  scrolling where the glass is narrower (2932 A); the top bar's song dropdown first.
- An edit never stops listening (the user, 2937; lane): opening a dialog or editing the pattern leaves the listening
  playing, the change heard from the pattern's next time round.
- The editors finished as the text UI had them, without asking first (the user, 2933: "just complete everything
  without asking me trying to keep it like what it worked before, because it DID work before"); 2934 B (the row says
  "Step"); 2712 B (a hit with no velocity of its own drawn █, the "?" telling it apart); 2713 A (a click on an active
  Play or Listen button stops it, lane); 2711 A (the Chord dialog changed height moving down a list: reproduce in the
  page, lane).
- Grooves editable by mouse and keys (the user, 3012; lane2, after the guitar bar's first picture): the text UI's
  groove editor on the editor mechanism, with the cells' scrolling and the remarks' wrap.
- The tabs' More marks drawn with Font Awesome's backward and forward icons (the user, 2714; lane3).
- C4's rest after a design of where a page's places are declared (the user, 2931 A): the coordinator writes it.
- Words of the retired text UI left in code (lane4's finding; the next code lane with the files free): the model
  crate's description says "the tracker" (it feeds ARCHITECTURE.md's generated crate table), and
  src/ux/src/window/arrange_edits.rs's first comment names "the tracker's Arrange".
- The command-line exports back (the user, 2643 A; lane, after the Export fix 2682): llamatron takes --to, --out and
  --replace to export a set without opening the application, through the exporters' one ExportKind::write, so
  user_scripts' demos_to_live_sets.sh, demos_to_midi.sh and demos_to_wavs.sh and make demos-live, demos-midi and
  demos-wav work again; record.sh's --launch-for-recording stays with the recording port item.
- A drum's Choke a choice field (the user, 2567 A; lane3 next): "none", then "group 1" to "group 16", opened by its
  picker, in place of the 0 to 16 gauge (synthesis/src/synth/oscillators/drum_voice.rs CHOKE); the file's value
  unchanged, every export byte for byte.
- A dialog keeps its size while its values change (the user, 2566; lane): the Chord dialog first, sized to its
  widest and tallest possible content, the rule of the dialog kind.
- The kit's lanes (the user, 2562 to 2565, 2569 A, 2570 A; lane2): the Velocity, Accent and Chance lanes show the
  voice a hit was last put on; a hit may have no velocity of its own (Space and a click put one; it plays at the
  inherited Default velocity, shows "?" in its lane and a solid square above; the file writes its Velocity null);
  Accent or Chance set on a step with no hit puts one there.
- L starts and stops listening, Space stops the song only on Arrange (the user, 2561, 2568 A; lane2): an Active
  command takes its own keys and turns itself off (Play by Space on Arrange, Listen by L); Stop keeps no keys and
  stays a button.
- The Help dialog closed by the mouse (the user, 2559; lane): a click on the glass outside it closes it as every
  dialog's does; its X back in the upper right corner, closing it as ESC does. The top bar's part dropped (2560).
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
- The legend clickable (the user, 2474; lane with C3): a click on any page's legend entry performs its command as its
  key does, the cursor and focus left where they are; one mechanism for every legend.
- The mouse on the rows view's cells (the user, 2472 B; lane2 with C4): a click on a toggle cell or the accidental
  cell the cursor is already on changes it as Space does; a double click on a cell opens its picker where it has a
  list of values, else its entry dialog (a number without a list, a text). Once for the kind, in the session's grid
  input.
- The boot without the llama (the user; 2246, lane3 next): after the circuit board's self-test the backlight rises
  straight into the window; the title screen (the llama, art/title.txt) and the splash (the letters and the scanner)
  deleted with all that only they use (description/boot.rs's splash, drawing's title_card.rs, BootDots.ts' title,
  the helper's title screen, their texts, tests and documents); the board and the shutdown unchanged.
- Timing owned by the engine (2321 A, the user; for lane after C5; scratch/reviews/playback_engine_timing.md): the
  row's tempo map (playback's RowClock repeating the engine's row_seconds_at), a scene's and the song's seconds
  (score.rs, lengths.rs and estimates.rs, with the scene repeats counted two ways), a pattern pass's start (score.rs
  dividing clip seconds by the repeat), the pattern editor's read head (transport.rs, the base tempo only), the
  default tempo restated as WHOLE_NOTE_SECONDS_AT_FIRST_TEMPO, and the order of events at one instant (score.rs and
  timeline.rs) each stated once in the engine, playback asking it. What a person sees changes, as the user chose: a
  scene whose clips all loop shows on Arrange the length the playing clock shows; Clip restart on a looping clip, or
  one a draw cuts short, waits for the pattern's pass; the pattern editor's lit step follows a tempo ramp. Every
  export byte for byte. The WAV export's rounding to MIDI ticks and an empty scene's bar in exports stay.
- The model's objects/ reorganized (2319, the user: at the queue's end, planned as proposed): Song (song/mod.rs, about
  1,000 lines, 84 functions) and Pattern (pattern/mod.rs, about 1,000 lines, 67 functions, with notes, chord tones,
  kit hits and edits) split by job, each job its own type and file in the object's folder (the song's arrangement of
  scenes, tracks and clips apart from its settings and its uses; the pattern's storage, notes, edits and checks);
  every loose file of objects/ (fluidsynth_tracks.rs, track_type.rs, fracturing.rs, row_choices.rs, rename.rs,
  naming.rs, ids.rs, built_ins.rs) placed with its owner; pattern/rows.rs's Plain checked against the core's Data and
  made one where it can be. The coordinator writes its design and brings it to the user before anything moves.
- The complexity limit's rest (1703 A; the user: "move complexity limit work to end of queue"): the worst functions in
  the files other lanes held (ux window/mod.rs, session pattern_page/rows/edits.rs, model pattern_rows/shown.rs, the
  drawing crate, engine and playback, synthesis's asheville sample with its time measured), each crate's limit
  lowered as they are split (scratch/reviews/lane3_left.md lists them).
- A tab's enabled toggle clicked on the tab itself (the user, 3271: "on various tabs there is a toggle icon showing
  whether it is enabled or not, this toggle is not something you can actually click on the tab. It would be nice to
  actually be able to click it there with the mouse on the tab as well").
- UX-77's lines (3329 A, the user: "Make this happen soon"), next on lane2 once the alignment fix lands: first the bug
  that a 3/4 pattern draws 4/4's lines; then four weights of line (bar, group, beat, step) from the time signature and
  its grouping, the default groupings, and Grouping as a choice on the song and on a pattern's Details (the pattern's
  taken from the song's while their time signatures match); its ideas file entry holds the
  examples. A test pictures 4/4, 3/4, 6/8, 7/8 and 11/8.
- Grouping's counting (3350 A; UX-77's entry holds it), next on lane2 once UX-77's lines land: sixteenths in meters
  over a quarter (the tresillo's 3+3+2), the bottom note in eighth meters, "(each beat)" and "(usual)" when unset;
  the picker's short list per meter (3351 A); the new time signatures 5/8, 6/4, 7/4, 10/8, 11/8, 13/8, 15/8 and the
  sorted order (3352 A).
- 3360 A, with Grouping's counting: when a pattern's time signature is changed (its own, or the song's it takes) and
  its length no longer fills whole bars, a dialog asks "Fit (pattern-1) to 9/8?" with buttons for the nearest whole-bar
  lengths at or above the current one ("18 steps (1 bar)", "36 steps (2 bars)") and "Keep 16 steps"; the lengthening
  adds empty steps at the end and never cuts notes; a pattern that fits is never asked about.
- GEN-25, Phrasing from the meter (agreed 3335 A; its ideas file entry holds the design), right after UX-77's lines
  and grouping, which it needs; the three demos using Phrasing sound the same where possible, at least close.
- A Back button in the top bar right after `←A` (the user, 2026-12-17): the arrow alone, its tooltip "Back (Esc)", doing
  exactly what ESC does, defined once with ESC's command; drawn dim and doing nothing where ESC does nothing (3314 A);
  the window's least width measured with it and any change brought to the user. Next on lane2 after its run 168.
- The top bar's buttons all as tall as the sidebar mode buttons (the user, 2026-12-17: "They are currently slightly
  smaller and harder to read"), set once where the top bar's buttons are styled, their tops and bottoms on one line
  across the whole bar ("they should line up horizontally in a clean way"); with the Back button.
- The chords editor's parts that are choices (Quality, Scale, Tensions) go round at their ends with `[` and `]`, as
  every row of choices does (4011); the Degree stays held at its ends, being a number (4060); docs/generators/CHORDS.md's
  key table changed with it. Left from lane3's run 150, which wrote it and set it aside unlanded.
- OTH-118, Fades on the Scene and Pattern pages (the user: "feature idea to put at end of queue"; its ideas file entry
  holds the answers).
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
- Musician's fixes (the user, 3306 A: "just fix it for now", without bringing the design): the findings 3296 to 3305
  in scratch/reviews/musician_review.md; 3310 A (a Musician follows Chords from whatever its Instrument, except on a
  drum track); 3311 A (Some and Often about 6 dB and 12 dB softer, Often also drops the notes between the beats, Plays
  in the gaps silent under a tune that never rests); tests that check what is heard. 3348 A: the Musician's Instrument
  (its role) is removed: no range folding (the song wizard writes each part in its player's range), Gives way defaults
  to "none" and Notes to "as written"; no conversion as a file opens (the user: "just go ahead and convert any example
  files that use musicians"): every shipped set with a Musician's Instrument is rewritten with the Gives way and Notes it
  implied, each export that changes named with why. The rule "every setting has a default, so older files load" is set
  aside for this key by the user's instruction: an older file of a person's holding it is refused, naming it.
- UX-78, a file dialog on the glass in place of the system's chooser (the user: "add to bottom of queue"; its ideas
  file entry holds what was asked).
- UX-79, the song chooser a dialog on the glass (the user: "Add to bottom of queue"; its ideas file entry holds what
  was asked).
- The paint roller button (the next glass color) loses its red background color (the user, 2026-12-17: "to bottom of
  queue").
- The boot's circuit board has one button battery, no more (the user, 2026-12-18, for realism; 2026-12-19: "a low
  priority item (end of queue)"). The serial adapter centered across the sidebar is dropped (the user, 2026-12-19).
- N.9, the demos reworked per EX33, as port item N.9 says (the user, 3270: "do demos reworked at the end of the
  queue"): last of everything.
