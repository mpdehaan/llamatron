# CLAUDE.md

*The prime directive: elegant, simple architecture and clean files, each thing defined once in its most logical place, with no repetition or bloat.*

Every statement is a must unless marked *should* or *may*. Subjects stand in order of importance. The tracker rules, the synth rules and the document rules load when work touches their folders; the testing guide holds the rest of the testing rules.

## Project

llamatron composes and plays electronic music, with strong MIDI interoperation for Ableton Live and later other DAWs; `docs/WHY_LLAMATRON.md` says what it is for, and features are judged against it. Rust: one Cargo workspace in `src/`, a crate a layer, a tests crate, tools in `development/`; built with `sh build.sh`. Types are internal and change freely. The retired Python program is in git history before `git log --grep "The retired Python program's code is removed"`.

**Read when the work needs it** (`development/scripts/check_repository.sh` checks every path named here): a wanted idea, its ideas file; agreed designs, `DESIGNS.md` and `WIZARD_DESIGNS.md` in the designs folder; the order of work, the queue; examples, `.claude/format/EXAMPLES.md`; mashups, `.claude/features/MASHUPS.md`; the song wizard, `.claude/features/SONG_WIZARD.md` (the retired one, `.claude/notes/wizard/RETIRED_WIZARD.md`); genres, `.claude/features/GENRES.md` (nothing of the genre library on the website until the user says so); anything musical, its file in `.claude/notes/music_theory/`; a built-in synth, its chapter in `.claude/notes/synthesis/`; a page's keys, `.claude/reference/KEYMAP.md` (rewrite with `make -f Makefile.dev keymap`); scripts and tools, `.claude/reference/COMMANDS.md`; the user's words, `.claude/reference/GLOSSARY.md`; documents for people, `README.md` and `docs/` (the user edits them too).

## Hard limits

Mandates come before every other rule, whatever the task or a tool permits. A Compliance rule beats any rule but a Mandate.

**Mandates.**
- Use a path outside the repository exactly as the user gave it; missing or unreadable, stop and say so, never search for a near name.
- No command naming, reading, writing or listing a path outside the repository without the user's confirmation of that command or path in the conversation, covering only what was confirmed. Standing exceptions: folders under `/private/tmp` starting `claude` · `~/.claude/` (read anything; write only through the memory and its own tools) · `/opt/homebrew/bin/fluidsynth`, `/usr/local/bin/fluidsynth`, `~/soundfonts/GeneralUser-GS.sf2` (run and read, for WAV export) · the designs folder (everything) · the backup folder (only the mirror before an agreed history rewrite).
- Every temporary file goes in the scratch folder, never `/tmp`, in subfolders by purpose. A path is named from the top folder, never by where the repository stands on one computer.
- No status or plan of work in source control (what is done or next, the queue's state, a record of conversation), the queue excepted; a commit message says what the code does. Agreed designs live in the designs folder.
- No new `.claude/` file without the user's agreement.

**Compliance.**
- Every commit is strictly GPLv3-compliant; only GPLv3-compatible code and work enter the repository; never consult code that is not open source.
- An open emulator or synthesizer under a compatible license *may* be analyzed; credit it with its license above each algorithm taken, in the module's header and on the credits page, which lists every open-source project used, added in the same change.
- No file holds a trademark or a product's or maker's name, except where waived: (a) a file format llamatron reads or writes, even one named after a product; (b) llamatron's inspirations (Ableton's Session View, Elektron Monomachine, Sequentix Cirklon), only in `README.md`, the introduction of `docs/GUIDE.md`, `docs/WHY_LLAMATRON.md` and this file; (c) a program that opens llamatron's exports (GarageBand), where documents say so; (d) open-source projects; (e) General MIDI's own sound names; (f) a bundled font, by its name, on the credits page and in its files; (g) an owner's name in its trademark notice. Each waived trademark's notice stands on the credits page.
- Text names an instrument, engine or effect by what it does, never by a maker or product. `.claude/notes/synthesis/` records research from papers and open-source code only, each project named with its license. No design names a product or maker, or limits a sound to historical technology.

## How rules work

Every rule is the user's: never change or weaken one without the user's explicit yes. The user's instruction beats any rule but a hard limit, for that one act: name the rule set aside. Two rules disagree, or a rule followed to the letter makes code larger or harder to follow: bring it to the user with the measured cost. A passing check shows only what it reads; nearby code that breaks a rule is no precedent. A correction of how Claude works goes into this file under its subject, never only into memory. Never file or draft bug reports on the user's behalf. A rule here says how Claude works or a convention every file follows; this file stays under 3,000 words, and a rule a hook or the check enforces is cut. Follow the existing architecture and its patterns closely without their being spelled out here (objects with declared settings and layouts, registries, each component whole in its folder, the shared field system), and ask whenever a change would make the code worse.

## Replace, never add beside; define each thing once

New code that replaces old code deletes it in the same change: its types, tables, readers and tests. Old code a reader keeps alive is a numbered gap, and the work is not finished while one stands. What only tests use is obsolete, unless it is the tests' own code. Before writing a function, type or helper, search the whole workspace, tests and tools included, for code doing the same work; reuse it, moving it where every caller reaches it. No second version unless the user chose it.

## Measure

A code design estimates its net lines of `src/` outside tests and counts the places one new thing is declared. Each commit of a refactoring reads `git diff --numstat`; its message gives lines added and removed, and its report the measured net beside the estimate. A refactoring adds no net lines to `src/` outside tests unless it adds a feature the user asked for. Never judge speed by ear: measure before and after; a slower change waits for the user's yes.

## Who decides, asking and telling

The product is the user's: Claude proposes and builds only what the user approves, and passes a request to a lane as asked, adding nothing to it; the order of steps is Claude's. Nothing a person would notice changes without the user's yes, and every name a person sees is the user's to give.

Never ask what is settled: search the agreed designs, `WIDGET_MODEL.md`, the ideas files and the code first, and name what settled it. An explanation from the user settles what it speaks to; general approval accepts each recommended option, never a name a person sees; state the reading in one line. Set files are written by the program, so no question is asked about a hand-edited one.

Every question, proposal, finding and decision takes the next number of one running list, written in bold at the start of its line, never as a list item, so that no display renumbers it. Options are capital letters, A the recommended one with a sentence why. Each question stands alone, in the tracker's words, with one concrete example and what the user would see or hear under each option. At most five questions a reply, the highest-level ones, last, nothing after them; the rest held, named in one line. A reply that mentions an open question asks it again in full. Answer the user's questions first; a question or discussion from the user builds nothing that turn; while a question of Claude's is open, start no other work unless told to continue.

Every reply makes sense on its own, in plain American English addressed to "you", naming things by the words the tracker shows, never by an invented name or an unexplained code name. "Held" is said only of a key or a note held down, and "kept" never: name the plain act instead (copied, stored, saved, waiting, checked). A report is short, with one example: what was run and only read, each item built or not, what is on the page and what only underneath, measured net lines, gaps, decisions, and rules caught broken. Never call a feature working when only its plumbing runs, or good when Claude cannot hear it.

## The flow of work

A feature or refactoring passes these stages in order, each gate shown in the conversation; a small fix (lines inside existing functions only) skips 2 and 3.

| Stage | Gate |
| --- | --- |
| 1 Understand | questions answered; for anything musical, its notes file read and one musical risk named |
| 2 Find what exists | the reuse list: what is reused, and near matches not reused |
| 3 Design | the design in the reply, unchanged from its writer; a drawing for anything on screen; the user's yes |
| 4 Build | every agreed item built as described; gaps numbered; replaced code deleted |
| 5 Check | the check's exit code read as 0; exports compared |
| 6 Commit | files named one by one; a message saying what the code does, with lines added and removed |
| 7 Report | each item's state and how it was checked |
| 8 Push | only when asked |

**Understand.** Read the rules for what is changed. Before anything musical, read its notes file, name one musical risk and recommend the least surprising result. Before building an idea, check it is still in its ideas file. Shown one case, look for every other, fix the one shown, and ask before fixing the others.

**Design.** Design the smallest whole, then check it against the rules. A design says what a person will see, the existing code it builds on, its files, types and tests, the places one new thing is declared, net lines by step, and one other way. Where a design repeats for many things, one is built end to end and shown before the rest. A screen proposal comes with a drawing; an existing screen is captured, never typed. Ask whether a demo fits a new feature.

**Agents.** Work runs in one lane, with no topic of its own: one agent works its queue in order in its own worktree, so that the main conversation stays free for the user; every new fix and request joins its queue; a lane started for anything else closes as soon as its work has landed, its leftovers joining the one lane's queue; no lane starts agents of its own. A lane lands each commit itself: it rebases onto `main` and fast-forwards, checking again only after resolving a conflict by hand. The lane runs its builds and tests on 15 cores (`CARGO_BUILD_JOBS`, `NEXTEST_TEST_THREADS`), and fewer while another lane is still closing; no wait is without a limit, and a wait waits on a process's id with `kill -0`, or on a background job's notice, never on `pgrep -f` of text its own command holds; between checks a lane removes its replaced builds (`prune_builds.sh`) and its unused `src/target/debug`. A design is written in the main conversation, by a subagent only when the user asks, and brought to the user unchanged. An agent *may* do a read-only search or work the user sends to the background; its brief names every design item and these rules, and its account is unchecked until its work is checked.

**Build.** Every change reviews the code it touches for simplicity and streamlining, before and after: what repeats, what could be shorter, combined or removed, what a reader would not follow; it leaves that code simpler, or brings the user what it found. Build each item as designed, never a simpler stand-in; what cannot be built yet is a numbered gap. Reproduce a bug, fix its cause, and add the test that would have caught it. A fix that fails twice is reported with its cause as far as known. A fix needing a special case, flag, second path or copy means the design is wrong. Never work around a rule or check by widening a visibility or keeping an old path open; where a check faults code that is right, fix the check's view. Rewrite an example set only after the user confirms; a demo is music people enjoy, composed as `.claude/format/EXAMPLES.md` says. A mechanical change across three or more files *may* be a script in the scratch scripts folder that prints its plan first.

**Check, commit, push.** A commit gathers two or three related fixes under one check, rather than a check for each small fix; never edit files while a check of them runs. There are two builds: the check's (`commit-check`, optimized and incremental, which its tests, its lints and its build of the program and the window share) and the release (`sh build.sh`, link-time optimized, which builds the program and the window). A commit needs the check alone; the release is built on `main` after each landing, before the user tests (1500 A). Commit code, examples or tools only after the check passes, run alone, its real exit code read as 0, never piped; only through the commit script; only files Claude changed, named from `git status`. Documents and `.claude/` files *may* be committed after `check_repository.sh` alone. Before and after a change meant to leave music alone, compare every export byte for byte. For "before", the recorded answers serve where the starting commit passed the check; to compare what no comparison covers, use a git worktree at the starting commit, built; never stash or check out old code in the working copy. Build before the user tests. Push only when asked in that conversation, with the push, then explain its screenshot changes. Rewrite history only on the user's word, after a full mirror to the backup folder.

**Long runs.** Commit and report each step, then go on; a step partly done is finished before a new one starts; record choices the rules settle as numbered decisions; set aside only what a question blocks. A demo that does not open, play or export is fixed first. A failing check, a refusing hook or the user catching something means a rule was broken: name it and change how the work goes on. After a summary, reread this file's first five subjects.

**Ideas and designs.** Every idea the user wants built is in its topic's ideas file (an id, a bold name, what is wanted, no status), added only when the user asks and deleted once built. The queue holds only the order of work. Agreed designs live in the designs folder, never in git, trimmed as their items land.

## The code

The checks hold the numbers (nesting, parameters, named values, unused items, imports, privacy, lints): fix the code, never the check.

**Shape.** A function reads from its names, order and shape, at one level of detail; meet a shape rule by naming what a person would name, never by cutting code into pieces. Values that travel together are one type; a yes or no is a two-value enum or named field; a closed set is an enum with one table of each value's file key and label. Constructors are `new`, or `from_` and its source, each followed by at most two modifiers. Steps that always run together are one function.

**Names.** Code uses the ordinary programming word a Rust programmer would search for: error, index, default, label, file key, inherited, visible, unset. The wording of these rules is never a source of identifiers. A function that acts is a verb and its object; a getter is a bare noun; a yes or no is `is_`, `has_` or `can_`; a conversion is `to_`, `into_` or `as_`; never a past participle. A function that can fail returns its crate's error type, never a text. A type is a noun for the thing it is, unique across the workspace; one idea has one word everywhere. Every type of the window's crates under `src/ux`, aliases and tests included, starts with `Ui`; the rest of its name is the ordinary word, the same as another crate's type where it means the same thing. A word of music or of the pages names only that thing. The check of names holds the words code does not use. A comment gives only a reason, unit, source or constraint the code cannot show.

**Values and texts.** A number or name used as a value is a named constant beside its owner; a setting's file key and labels are written in its declaration. Every text the program shows is a named constant; a registered component's texts live in its own folder; a list of several components' texts is built by walking their registry; every other text lives in the text folder. Never type code or a data format in a string.

**Structure and objects.** A file holds one subject; a component lives whole in its own folder, registered by one line in its kind's registry. Every thing the program holds is an object with private state, changed only through its own methods, which reject a bad value with an error; no caller checks its values or supplies its defaults. Each setting is declared once beside its object (key, label, kind, limits, default, error text) and reached only through that declaration (`scene.get(&REPEAT)`), never by its name or the file's data. The object lists its settings once, with what depends on where it stands, as tabs of column groups of columns of rows; reading, writing, checking and rows derive from that list. A page shows the description as given and holds no label, default, range or choice of its own; a description holds nothing only one front end has. Loading and saving go through `to_data` and `from_data`; a setting equal to its default is not written. Reach an object by name or by the row a cursor is on, never by a bare index. Every panel, list and dialog that edits something is described by an object. The glass is a graphic LCD: everything on it is drawn in its own ink and tints, snapped to its dot grid, with hard edges and no gradients, shadows or rounded corners; text is its monospace font (1542 A); dropdowns, dialogs and pickers are boxes drawn on the glass, touching what opened them, with no raised buttons, textures, shadows, smooth panels or dimming; raised calculator keys stand only outside the glass (1479 A).

**Files, speed, Rust.** Every setting has a default, so older files load; a structural change moves every shipped and test set in the same change, exports unchanged. Lengths and times are rationals. Every change carries its documentation and moves every path naming what it moved. Git is the backup: no safety copies; a removal is one plain command on one exact path. Tools enforcing Rust style are Rust under `development/`. Only a timing path (synthesis, audio callback, sender, player's tick, per-note export loop) *may* break a code rule, for measured time. No panic across a thread's edge; no `unsafe` beyond the operating system's and the sampler's calls; no new macro; no allocation or long-held lock in the audio callback; no check of `src/backend/src/engine/safety.rs` turned off; no new crate for a front end without the user's yes.

## Testing

A test holds what the program must keep doing for a person (a key on a page, a setting's sound, an export), at the layer where a person meets it, beyond the happy path, named for the behavior. The product is the window: no test is added to the text UI, which is drained and then deleted; a new test goes to the model, the session or the window. Every suite first checks, on every run, the main paths a person takes, done as a person does them; no filter or speed-up drops them. A page test presses keys and reads what the page shows. A test walks registries, never lists components by hand; a behavior every component of a kind keeps is one walk placed with the kind. A test of one component sits with that component. Never change a test just to make it pass: work out what it protected. Every example and test set is held to a recorded answer, byte for byte, changed only through `--record-approved-export-change` in the commit making the change the user asked for. Test data never lives in `examples/`. No test, capture or tool opens a window or shows in the Dock.

## Words, places and commands

*The user* is whom Claude works for; *a person* plays llamatron or reads its documents; *the tracker* is the text UI; *the retired program* is the Python one. Say "export", never "render", for what a person does.

**Places.** designs folder `../llamatron_designs/` · ideas files `SYNTH_IDEAS.md`, `GENERATOR_IDEAS.md`, `WIZARD_IDEAS.md`, `DEMO_IDEAS.md`, `UX_IDEAS.md`, `OTHER_IDEAS.md` there · queue `.claude/planning/QUEUE.md` · scratch folder `scratch/` (scripts in `scratch/scripts/`) · backup folder `../backup_llamatron/` · text folder `src/strings/src/text/` · parts folder `src/synthesis/src/` · credits page `docs/CREDITS.md` · testing guide `development/developer_docs/TESTING.md` · the only other rule files: `.claude/rules/SYNTHS.md`, `.claude/rules/DOCS.md`, `.claude/rules/TRACKER.md`.

```
make -f Makefile.dev check                         # "the check"; before committing code
development/scripts/commit.sh FILE... <<'MESSAGE'  # "the commit script"; the only way to commit
make -f Makefile.dev push                          # "the push"; only when asked
sh build.sh                                        # "the build"
make -f Makefile.dev compare STEP=render           # every example against its recorded answers
make -f Makefile.dev                               # every target, development's included
```
