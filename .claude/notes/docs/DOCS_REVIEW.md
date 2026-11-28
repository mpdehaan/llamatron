# Documentation Review

These are suggestions only. No file was changed. I read `README.md`,
`docs/GUIDE.md`, `docs/INSTALLING.md`, every page under `docs/` (I skimmed the
planned engine stubs and the per-genre demo pages) and the text of every SVG
in `docs/screenshots/`. I read each SVG by pulling the lines a person sees out
of it, the same way `shot_lines` in `src/compare/src/main.rs` does. I checked
each shot against the `shots()` list in that file.

Shot names are given as in `docs/screenshots/`. The shot sets are
`SHOT_SET` (`examples/by_genre/electronic/minimal_techno.yml`), `ARP_SET`
(`15_complex_gifts_chain`), `PROGRESSION_SET` (`06_chord_progression_generator`),
`HOCKET_SET`, `SWELL_SET`, `DRIFT_SET` (`volcano`), `DENSITY_SET`
(`edm_density`), `GLIDE_SET` (`12_acid_glide`) and `SYNTH_SET`
(`src/compare/sets/synths.yml`).

---

## A. The Screenshots as a Whole

1. **Fourteen shots show the wrong screen.** The text around each one
   describes a screen the shot does not show. Most of these come from the
   keys in `shots()` going out of date as the program changed:
   - `chain_editor.svg` shows an **arpeggiator** (`shred_up`), not a chain.
     `to_generator(SHRED, 1)` presses Down once past `shred` (the chain) and
     lands on `shred_up`. The count should be 0.
   - `chords_generator.svg` shows the **chain editor** of the chain
     `pop voice-led`, not a Chords generator's settings. The count after
     searching `pop` is off by one the other way.
   - `chords_editor.svg` shows the chain editor's **"Add to chain" picker**,
     not the chord editor. It follows from the wrong start above.
   - `hocket_editor.svg` shows the chain `trade hocket`, not the Hocket's
     Source track. `to_generator(TRADE, 1)` should be 0.
   - `shapes_editor.svg` shows the chain `hits swell`, not the Shapes settings.
     `to_generator(HITS, 1)` should be 0.
   - `timing_editor.svg` shows **Arrange with the "Pattern for this clip"
     picker**: the arrows land on an empty cell of `12_acid_glide`. It should
     show a clip's Timing tab.
   - `clip.svg` shows **Arrange with the "Pattern for this clip" picker**:
     `A`, Right, ENTER lands on scene 1's empty bass cell. It should show the
     clip page. (`chain_list.svg` is in fact the clip page; see 3 below.)
   - `scene_view.svg` shows **Arrange alone**. The keys press `P`, which now
     pastes; Scene View is `V`.
   - `scene_view_played.svg` shows Scene View **as written** (its title says
     "WRITTEN"), because it needs `V` twice.
   - `arrange_details_locked.svg` shows an **empty cell with `+ add`**, not a
     clip locked into its details with a chain picked. The arrows land on an
     empty cell. The details key is also sent as
     `file_format::GateModifier::DOTTED`, which only happens to be the letter
     `d`.
   - `filter_low_pass_gate.svg` shows a Filter tab whose Type is `(none)`, with
     no settings, so it shows nothing of the low-pass gate.
   - `wizard_band`, `wizard_player`, `wizard_chords`, `wizard_melody`,
     `wizard_hooks`, `wizard_section_melody`, `wizard_riffs`,
     `wizard_riff_assign`, `wizard_section_players`, `wizard_form`,
     `wizard_section` and `wizard_apply` **all show the Genre tab**. Four of
     them have a "New song" name dialog over it. Only `wizard_genre.svg` is
     right (see A2).

2. **The wizard shots are not in `shots()` at all.** No `WIZARD_*` entry
   exists in `src/compare/src/main.rs`. The 13 wizard SVGs were last written by
   commit `0d9ca0631` from some other walk, so `internal_tools/screenshots.sh`
   never retakes them, and the next push will not fix them.
   `.claude/rules/DOCS.md` says `docs/WIZARD.md` shows each panel with a
   screenshot. Each panel needs an entry: open the wizard with `W`, choose a
   genre and subgenre (for example Rock, folk rock), then move with PgDn and
   the arrows to the panel the section describes.

3. **`chain_list.svg` is the clip page, used in the wrong place.** It shows
   `ARRANGE › clip: (pop, voice-led, snare)` on its Chords tab. `CLIPS.md`
   puts it under "Clip Chains", which describes the More Generators list.
   Use it, or a better one, as the clip page's picture at the top of
   `CLIPS.md`. Take a new shot for the generators list: the More Generators
   tab, ENTER on Generators.

4. **`file.svg` publishes the author's home folder.** The Path, Exports to and
   Config file lines show `~/Devel/llamatron/...` and
   `~/.llamatron/settings.yml`, and these go onto the public
   website. The version is already swapped for `$VERSION`; the home folder
   could be swapped for `~` in the same way. Exports to is also cut short
   (`minimal_techno_minimal techno.als …`).

5. **Two unused shots.**
   - `chains.svg` is a page that no longer exists (CHAINS). It is no longer in
     `shots()` and nothing links to it; it can be deleted.
   - `synth_oscillators.svg` (wobble lead, Basic, Detune -7) is taken but
     never shown. Either show it at the top of `synths/OSCILLATORS.md` as "the
     Oscillators tab", or drop it from `shots()`, since it repeats
     `synth_basic.svg`.

6. **Two captions name the wrong thing.**
   - In `ARRANGE.md`, the details-view picture's alt text says
     "mainstreet_hoedown", but the shot is `volcano.yml`.
   - In `CLIPS.md`, "A clip's chains" sits over a picture of the Chords tab.

7. **Some shots show too little.**
   - `pattern_editor_advanced.svg`: the Advanced section is open, but only
     Probability fits. Ratchet, Ratchet Offset and Grab are cut off because
     Timing is open above it. Close Timing first, or open only Advanced.
   - `pattern_editor_cc.svg`: one row, `CC 1 (off)`, all dots. Use a clip of a
     set whose track gives CC numbers and whose pattern holds values and a
     Slide, so the row label `CC 1 (74)` and a sweep are visible.
   - `chord_selector.svg`: the Common flyout covers the selector, so the five
     lists, the chord line and the keyboard that `PATTERNS.md` describes are
     hidden. Keep it for the flyout paragraph and add a shot of the selector
     with no flyout, cursor on a quality, a seventh chord chosen.
   - `groove_editor.svg` shows a factory groove, which is read-only: the
     legend is only `ESC back ←→ move`, while the page's key table describes
     editing. Show a copied groove (`C` on `swing 58`, then ENTER) instead.
   - `patterns.svg`: the first tab, `bass`, holds one pattern. A group with
     several shows the columns better.

---

## B. Getting Started (`docs/GETTING_STARTED.md`)

8. **The Main Screen table describes keys that no longer exist.** It lists
   `T` "Real Time, a switch", which is not on `main.svg` (`.claude/rules/UX.md`
   says there is no Real Time switch). Arrange's row says "where the song
   plays while Real Time is on". The prose says the bottom bar holds
   "Import", but the screen says `L Load MIDI`. Make the table match the
   screenshot right above it.

9. **First Song is out of date with Arrange.**
   - Step 1 and step 4 name the starting track `track-1`. `ARRANGE.md` says a
     new song starts with `main1` and `drum1`.
   - Step 4 says to "move to the `+` after the last track's name and press
     ENTER". Arrange now adds with `I` and draws no `+` column.
   - Step 5 puts the kick on a second melodic track. It should go on the drum
     track, since a drum pattern only goes on a drum track.
   - Step 3's `R` drum on may also have changed: the drum-ness now comes from
     the track. Check this against the program.

10. **First Song has no pictures where a beginner most needs them.** Suggested
    shots:
    - Step 2: the piano roll of a new pattern with the four notes drawn. A new
      set opened with no file, `P`, `A`, then the notes. `pattern_editor.svg`
      would do at a pinch.
    - Step 4 or 5: Arrange of the new song with the cursor's box on an empty
      cell showing `+ add`, so the reader sees what "cell" means.
    - Step 5: the "Pattern for this clip" picker. It is exactly what the
      current `clip.svg` shows by accident.

11. **Settings Pages contradicts itself.** It says `[`, `]`, `-`, `+` and `=`
    step a value, "and so do Left and Right on a settings page". Later in the
    same paragraph, and in UX.md, it says Left and Right never change a value
    on a settings page. The first statement looks out of date.

12. **Screen Layout would read better beside a picture.** Show `arrange.svg`,
    or a pattern editor shot, here and name its parts in a caption: header with
    crumbs, set and save mark, page, status line and legend. Better still, use
    a shot whose status line holds a message, for example after `Ctrl+S` on a
    protected demo.

13. **Global Keys: show the F1 dialog.** The text describes F1 as two columns
    with the everywhere keys in capitals. A shot of F1 on Arrange
    (`minimal_techno`, `A`, `F1`) would show the reader what to expect.

14. **Opening and Saving: a shot of the Open page** (`Ctrl+O`) showing
    `learning/` and the other folders with trailing slashes. Check first that
    it shows no absolute home path; if it does, see A4.

15. **The Screen Map leaves out pages.** It says it is generated, but it has
    no Wizard, Scene View, generator editors, Draws label (`D`), Notes, offsets
    editor or chord editor. A reader using the map to find their way will miss
    them. This is a generator change (`internal_tools/make_diagrams.py`), not
    a text change.

16. Smaller points:
    - The paragraph after the song shot begins every line with one space.
    - "Ctrl+C" sits between Ctrl+Y/F1 and F2 in the Global Keys table. UX.md
      orders them S, O, X, T, Z, Y, F1, F2, F3, Ctrl+C.
    - The page and the Main Screen table say "Chains" belong to the set as if
      it were a page. Chains live in Generators now.

## C. Object Model (`docs/OBJECT_MODEL.md`)

17. **The Song page table is out of step with `song.svg`.** It lists **Seed**,
    which the page does not show, and which I found nowhere in `src/model` or
    `src/names`. It does not list **Visualizer**, which the page shows.
    `WHY_LLAMATRON.md` (Controlled Chance, "the song's seed") and
    `generators/GUITARIFY.md` ("drawn from the song's seed") also rest on the
    seed, while `GENERATORS.md` ("Chance") says every play draws afresh. These
    need to be made consistent once the user says which is true.

18. **The last heading, "File/Globals", is the wrong name.** The section is
    about the file format, so something like "File Format" fits. Its migration
    claims (files before 1.0.39 and 1.0.30 converted on load) should be
    checked. `CLAUDE.md` says `migrations.rs` keeps only its first migration.

19. **The File/Global description disagrees with `file.svg`.** It says the
    page shows Notes' first line "or `not set`", but the shot shows `(none)`.
    It describes "two buttons save and open" after first naming four (New,
    Open, Save, Save As), and the shot shows four.

20. **Notes page: no shot.** The text describes reading and editing modes, the
    Save and CANCEL buttons, and `Tab`. Suggested shot: a demo with Notes,
    File/Global, Down to Notes, ENTER.

21. The paragraph "A file is a set of songs ..." repeats almost word for word
    in `GUIDE.md`, `GETTING_STARTED.md`, `WHY_LLAMATRON.md` and here.
    DOCS.md says each thing is described on one page only; keep it here and
    in WHY, and link from the others.

## D. Patterns (`docs/PATTERNS.md`)

22. **Missing shots where the words describe a dialog or grid:**
    - The **Munge** dialog (`M` on `b tumble`), one heading open, to show the
      eight headings and the `(cursor)`, `(N)` and `(pattern)` suffixes.
    - The **Reconfigure** list (`R`).
    - A **drum pattern's rows**, with the Note row of letters and no gauge:
      `minimal_techno`, `P`, the `kick` tab, ENTER.
    - The **Stop When / Mute When** rows with a statement stood on end in
      `c1` to `c5`: `examples/learning/28_draws.yml`, on a pattern that holds
      one.
    - The **Use Draws** rows (`Note+=AD`, `Vel+=AD`, `Reset AD`), from the same
      set.
    - The piano roll's **Keyswitch dialog** (`K`), on an instrument with a
      Keyswitch Map. This needs a set with a map, which the synths test set
      could hold.

23. **Munge is under Reconfigure.** It is `### Munge` inside `## Reconfigure`,
    but it is its own key (`M`). Make it `## Munge`.

24. **The page order makes a reader hunt.** The rows are explained in
    "Rows View", then come "Editor Keys", "Reconfigure" and "Munge", and only
    then "Rows and Sections" and the row tables. Suggested order: Rows View,
    Rows and Sections, the row tables (Basics/Timing, Chords, Keyswitches,
    Advanced, CCs, Use Draws, Stop When...), then Editor Keys, Reconfigure,
    Munge, Play Directions, Chord Selector.

25. `patterns.svg` sits above the `## Patterns Page` heading. Move it under
    the heading, as every other page does.

26. Smaller points: "labelled" and "labeled" are both used; the project rule is
    American spelling. The text's example `steps 1-11 ›` doesn't match the
    shot's `steps 1-15 ›`, which is harmless. "### The Pencil" has an article,
    which the heading rules forbid ("Pencil").

## E. Arrange (`docs/ARRANGE.md`)

27. **One sentence is out of date.** "Under the track names a `+` column holds
    nothing, so the arrows pass over it" contradicts the paragraph above
    ("the grid draws no `+` row or column"). "A set saved before this" is
    history language in a user page.

28. **The keys table has no `Z` (visualizer).** The legend in `arrange.svg`
    shows it. Add a row linking to Visualizers.

29. **New shots:**
    - **Cut** (`T`) on a scene, showing the green box. The text describes the
      colour change.
    - **Mute and solo**, a muted column dim with an amber `M` and a soloed
      track's green `S`. The colours don't show in words.
    - The details-locked shot, fixed (A1): `volcano`, `D`, the arrows onto a
      clip that runs a chain, `Tab`.

30. The Fracture section has a stray blank line above it, and it comes between
    Keys and Clip Marks. Moving it after Scene View keeps the page reading from
    the grid outward.

## F. Clips (`docs/CLIPS.md`)

31. **"The pattern editor opened with `P` from a clip" is wrong now.** It is
    `J` (jump to pattern) on Arrange and on the clip page (see the legend in
    `chain_list.svg`).

32. **"Clip Chains" is thin and out of date.** "A clip's sections set its own
    shapes" (they are tabs now), and it repeats the Generators row of the
    table above. Either fold it into that row with the new shot (A3), or make
    it a short "Generators on a Clip" section that shows the list and its keys
    (`A`, `M`, `Bksp`).

33. **The tab-box keys are described twice.** "On the row of tabs, ← and →
    ..." repeats `GETTING_STARTED.md`'s Settings Pages paragraph almost
    exactly. `SCENES.md` and `TRACKS.md` link here for the keys, so one of the
    two should link to the other.

34. **The Settings tab tables can follow the page.** The page lays out two
    columns, Order and Playing, and the tables already split that way. Saying
    "Order (left column)" and "Playing (right column)" lets a reader match
    them against a Settings-tab shot.

## G. Scenes, Tracks, Instruments

35. **Scenes: "Section Shapes" is very thin and uses an old word.** It says
    "the Scene page's sections" where the page now has a Shapes tab. The
    settings table lists **Ramp In, Ramp Out** twice, once for Tempo Ramps and
    once for Velocity; prefix the tab ("Tempo Ramps: Ramp In, Ramp Out").
    "Generators" in the table is on the **More Generators** tab, so name it.

36. **Scenes: add a Tempo Ramps tab shot.** `minimal_techno`'s last scenes
    climb in tempo, as the text says, so open one of them and move to the
    Tempo Ramps tab.

37. **Tracks: Kind is described with an old key.** It says Kind is "set when
    the track is made on Arrange by the `+` it was added from"; it is now set
    by which group `I` inserts into. The table also follows no order a reader
    sees: Instrument is near the bottom, though it is first on the page.
    Order the rows as the Settings tab does (Routing, then Notes), then MIDI
    CCs, then Generators.

38. **Tracks: add a MIDI CCs tab shot** next to the CC 1 to CC 4 row, so the
    link to the pattern's CC rows (`CC 1 (74)`) is visible.

39. **Instruments: a few contradictions.**
    - "A new set has no instruments until you add them" vs `ARRANGE.md`'s
      "each new track comes with an instrument of its own".
    - Listen says "its Kind Off" where the field is **Engine** Off.
    - The rows "Oscillators, Envelopes, Filter … See Built-in Instruments
      above" should link straight to `synths/OSCILLATORS.md` and the other
      synth pages. The Amp tab is missing from the tab lists here and in
      `SYNTHS.md`.

40. **Instruments: new shots.**
    - The **Keyswitch Map** dialog and its **Note Picker**. Both are described
      key by key and have no picture.
    - A **MIDI instrument** (Engine MIDI, Device, Channel, Latency,
      Keyswitch lead), which also serves `MIDI_SETUP.md`'s "llamatron Setup".
      A port name kept in the set, such as `IAC Driver Bus 1`, is offered even
      when disconnected, so the shot is the same on any computer.
    - The **GM sound picker** with its sixteen families.

## H. Scales, Grooves, Draws

41. **Scales contradicts itself on naming.** The key table says `A` adds a C
    major scale "named after what it is", while Named Scales says a new scale
    is named `scale-2` and so on (as UX.md also says).

42. **Scales: add a Kind Picker shot.** It is described in words, two pages
    with `Tab ▸`, while the Root Picker already has text art. Suggested shot:
    `Z`, ENTER on F Minor, Down to Kind, ENTER.

43. **Draws has no screenshot at all**, though it describes sections, the strip
    of boxes and the violet lit slot. Suggested shot:
    `examples/learning/28_draws.yml`, `D`, AD opened with Space, cursor on the
    strip. It would sit under "The Draws Page". That heading should also lose
    its article to match "Patterns Page" and "Scales Page".

44. Draws: "Draws in Conditions" talks of "conditions" while
    `PATTERNS.md` and the next section say "statements". Use one word, keeping
    "Conditions redraw" as the setting's on-screen name. A double blank line
    sits inside "Statements About the Draws".

## I. Generators and Their Pages

45. **The kinds of generator in `WHY_LLAMATRON.md` are from an older
    program.** It lists Ratchets, Progressions, VoiceLeading, Strums,
    Densities, Swells and Articulates, Timing, Drifts and Hockets. The
    Generators page lists Arpeggiator, Chain, Chords, Drift, Guitarify,
    Hocket, Musician, Phrasing, Shapes and Timing. Since WHY says what the
    program is for, a reader meets the wrong names first.

46. **`GENERATORS.md` repeats what belongs elsewhere.**
    - "Generators as Paint" repeats WHY's paint paragraph.
    - "Shapes" (settings table included) repeats `generators/SHAPES.md` and
      still says "`+ Density` and `+ Articulate`" sections of the Scene and
      clip page, which are now the Shapes tab.
    - "Rows of Steps" describes the Timing generator alone, so it belongs on
      `generators/TIMING.md`, which already links back to it.

47. **Built-in tabs are not mentioned where they should be.**
    - `ARPEGGIATOR.md` says "Like every generator, it is put to work through
      a chain", but clips and tracks now have an Arp tab, as its own last
      section says.
    - `CHAIN.md` "Placement" and `CONCEPTS.md` "Chord Progressions" send the
      reader to a "Generators field" for something the Chords tab now does
      directly. CONCEPTS' five steps could shrink to "switch on the clip's
      Chords tab, Mode Progression, ENTER on Chords, `H`".

48. **`CHORDS.md` uses a code name.** "FollowChords reads the chords ..."
    should read "Follow Progression mode reads ...".

49. **`SHAPES.md` and `TIMING.md` describe `+ Density`/`+ Rush` sections.**
    They also say the Scene and clip Shapes tabs show them "the same way",
    but `scene_density.svg` shows columns (Density, Articulate). Check what
    the generator pages draw today and make the words match.

50. **Generator shots to retake or add** (after fixing A1):
    - Chain editor: `shred`, count 0.
    - Chords generator in Progression mode: the `pop` Chords generator,
      count 0.
    - Chord editor: Down to Chords, ENTER.
    - Hocket settings: `trade`, count 0.
    - Shapes settings: `hits`, count 0.
    - A clip's Timing tab: `12_acid_glide`, a clip that runs Timing.
    - New: the **Guitarify bar editor**, which `GUITARIFY.md` describes at
      length (`examples/learning/21_guitarify.yml`).
    - New: the **Musician's Kinds of Section table**
      (`examples/learning/24_musician.yml`).
    - New: the Generators page's **kind picker** after `A`, which `CHAIN.md`
      refers to as "Chain under the Chains heading".
    - The offsets shot could use `shred_up` (0 2 4 7), whose bars show the
      gauge better than two steps.

51. `ARPEGGIATOR.md`: "`Bksp` goes back to `(pattern)`" should match the shown
    value, `(from pattern)`.

## J. Song Wizard (`docs/WIZARD.md`)

52. **Retake every panel shot and add them to `shots()`** (A1, A2). This is the
    page whose pictures are most wrong. Each section's prose already says what
    the shot should show: "the rhythm guitar" for Players, "the first verse"
    for Sections, and so on.

53. Add a **Wizard Layout** shot with the cursor in a tab with parts (Band),
    the list at the left and the part's settings at the right, since that
    paragraph explains the two-pane layout in words alone.

54. "The wizard is in progress ... will get a page of its own" is status
    language. A reader is helped more by a one-line pointer to the first thing
    to do.

## K. Exporting, Importing, Playing Live, MIDI Setup, Visualizers, Recording

55. **Exporting: show the `Ctrl+X` dialog** with the `MIDI …` window open. The
    text describes a "small window of its four kinds over the list".

56. **Importing: show the import dialog**, with its settings and the summary
    line that changes as settings change, using `examples/midi/wellerman.mid`.
    The file picker starts in the home folder, so the shot should start after
    the file is chosen (see A4).

57. **Playing Live: "These are llamatron's only colours" is no longer true.**
    Arrange has green frames and light blue lines, and there are a magenta
    keyswitch light, a violet draw slot, and purple and blue Scene View
    borders. Link `arrange.svg` here for the `▶ song` corner and the clip
    `▶`. A shot of the lights would need the harness to show a playing state;
    worth asking whether the tour can draw one.

58. **MIDI Setup is out of date.** "Adding the first instrument turns the
    main screen's **Real Time** switch on" (see 8). "The test tool is coming
    back to llamatron, which is now written in Rust" is followed by
    instructions for the tool, so the reader cannot tell whether it works.
    "Asking Claude for Help" tells users to run an iac_check.sh in the support folder, which is not there,
    and write to `/tmp`; it reads like a development note in a user page.

59. **Rewrite history language as present tense.** Several pages open with the
    port: `VISUALIZERS.md` ("coming back to llamatron, which is now written in
    Rust", naming 5 modes that "play now" before a table of 17),
    `RECORDING.md` ("Recording is back ..., Still to come back ...") and
    `MIDI_SETUP.md` (above). Each could say plainly which modes or features
    work today, and mark the others in the table, such as "(planned)" as the
    engine pages do.

60. **Two pages are both titled "Recording".** `RECORDING.md` and
    `INSTALLING_RECORDING.md` show as "Recording" in the sidebar and in search.
    The second could be "Recording Setup" (the GUIDE row already reads that
    way).

61. **Visualizers: names that may need a waiver.** "MilkDrop" is the name of a
    released plugin, and "Mystify" and "the old screensaver's pipes" point at a
    commercial operating system's screensavers. `.claude/COMPLIANCE.md` waives
    neither; ask the user, or describe the modes by what they do, as the
    program's other names are.

## L. Synths

62. **The GUIDE's synth tables disagree with the synth pages.**
    - Asheville is marked "Planned" in the GUIDE, but `ASHEVILLE.md`,
      `SYNTHS.md` and `synth_asheville.svg` show it built.
    - Effects reads "Drive, Bitcrush and the effects planned", but `EFFECTS.md`
      describes Bax and MultiTap as built.
    - Basic is "Up to three band-limited oscillators" in the GUIDE but "one
      oscillator" in `BASIC.md`.
    - FM Drums is planned in `FM_DRUMS.md` and the GUIDE, but unmarked in
      `SYNTHS.md`'s list.
    - `FILTERS.md`'s "Planned" list still names Ladder, Diode and OTA, which
      are built on the same page.

63. **`SYNTHS.md` "Choosing a Synth" uses an old setting.** It says "set its
    Kind to Built-in", but `synth_engine_field.svg` shows Engine `LlamaSynth`.
    It also says a vactrol shows "Cell, Memory, Age and Stability", but the
    vactrol shot shows Trigger, Trigger time, Response, Memory, Age and
    Stability.

64. **`synths/OSCILLATORS.md` has no Asheville section**, though Asheville is
    built; add one with `synth_asheville.svg`. Note that `synth_asheville.svg`
    shows `1 more ▶` because its three columns do not fit 112 columns.

65. **`synths/AMP.md` has no screenshot.** Suggested shot: wobble lead's Amp
    tab (`synth()` with the Amp tab's first field), and one with Type
    Low-pass Gate for the "Low-pass Gate" section. That shot may also be the
    right fix for `filter_low_pass_gate.svg` (A1), since `FILTERS.md` says the
    gate also stands in the Amp's place.

66. **`synths/LFOS.md` is titled LFOs but describes the Modulators tab**, which
    also holds Snail, which is not an LFO. The GUIDE row reads "The
    Modulators tab: four LFOs". A title matching the tab ("Modulators") would
    match the screen. This is the user's naming, so it is a proposal.

67. The 28 planned-engine stubs fill most of the Synths group in the sidebar.
    DOCS.md asks for a page each, so keep them. A "(planned)" mark in the
    GUIDE's link text, as `SYNTHS.md` already does, would let a reader see at
    a glance which engines can be played.

## M. Guide, README, Installing and Other Pages

68. **GUIDE.md:** the Concepts row and the Credits row sit under single-page
    `###` headings ("Concepts", "Credits"), each a one-row table. Merging Intro
    into one table, as the other groups are, reads more simply; the sidebar
    builder (`GROUPED`) may need the headings, so check first. The YouTube
    visualizer video sits under Advanced, after the Backend row; it belongs
    with Visualizers or the intro.

69. **README.md** (the user's own writing, so typos only):
    - "additons" should be "additions".
    - "rending" should be "rendering".
    - "midi" should be "MIDI".
    - "Youtube" should be "YouTube".
    - "Understanding of what llamatron is is best understood" reads twice.
    - It capitalizes "Llamatron" where every other page writes "llamatron".

70. **INSTALLING.md** is clear. It could end with a one-line pointer to
    `BUILDING_THE_BACKEND.md`'s "Problems" for a failed build.

71. **BACKEND.md headings break the heading rules** (no pronoun, no articles or
    possessives): "Why It Stands Apart", "How It Runs", "The Sender", "Placing
    a Note on Its Sample", "The Code's Folders", "The Voice", "Never Left
    Behind". Also `USER_SCRIPTS.md` "The Corpus" and `DRAWS.md` "The Draws
    Page". The per-genre demo pages hold 14 more headings with articles; they
    are generated, so the fix belongs in their generator, demo_summary.py, which is not in the support folder now.

72. **Mixed spelling.** "colour" (VISUALIZERS, ARRANGE, GETTING_STARTED,
    INSTALLING), "labelled" and "licence" sit beside "license" (F3 row). The
    project's rules ask for American spelling. Agree one spelling for the
    documents with the user.

73. **Prose over 78 columns** (DOCS.md asks for wrapping): `PATTERNS.md` (12
    lines), `CLIPS.md` (10), `RECORDING.md` (8), `README.md` (7), `LFOS.md`
    (7), `ARRANGE.md` (6), `EFFECTS.md` (6) and the demo pages, which are
    generated.

74. **A key reference page for people.** `.claude/reference/KEYMAP.md` is
    written from a walk of the program and is exact. A copy under
    `docs/` (for example "Key Map", under Advanced or Intro) would give
    readers one page to search for a key, kept current by the same script.

---

## Top Ten

1. **Retake the 14 wrong shots (A1).** Most need only a corrected count in
   `to_generator(…)` or a corrected key path in `shots()`: chain, chords,
   chord editor, hocket, shapes, timing, clip, both Scene Views, details
   locked and low-pass gate.
2. **Put the wizard panels into `shots()` and retake all 12 wrong ones (A2,
   52).** They all show the Genre tab, and the next push will not fix them.
3. **Mask the home folder in `file.svg` (A4).** It is on the public website.
4. **Bring Getting Started up to date (8, 9, 11).** Remove the Real Time switch
   and `track-1`, use `I` and the drum track, and fix the Left/Right
   contradiction.
5. **Settle the seed question across five pages (17).** OBJECT_MODEL, WHY,
   GENERATORS, GUITARIFY and CONCEPTS disagree.
6. **Bring the GUIDE's synth tables and `SYNTHS.md` up to date (62, 63).**
   Asheville, Bax, MultiTap, Basic's oscillator count, the FM drums, the
   Planned filters and "Kind to Built-in" are wrong.
7. **Update WHY's list of generator kinds (45)** and remove the repeats in
   `GENERATORS.md` (46), so each thing is on one page.
8. **Add the missing shots where words describe a screen** (13, 22, 40, 43,
   50, 55, 56): the Draws page, the Munge and Reconfigure dialogs, the drum
   rows, the F1 dialog, the Keyswitch Map, the export dialog, the import
   dialog and the Guitarify bar editor.
9. **Fix the old keys and words** in CLIPS (`P` to `J`), TRACKS (Kind via
   `+`), MIDI_SETUP (Real Time), SCENES/SHAPES/CONCEPTS (`+ Density`
   sections), CHORDS (FollowChords) and Playing Live ("only colours").
10. **Fix the headings (18, 23, 60, 71).** "File/Globals", Munge under
    Reconfigure, the two "Recording" titles and the BACKEND headings. Also
    raise the visualizer names that may need a waiver (61).
