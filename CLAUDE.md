# CLAUDE.md

*The prime directive: we want elegant, simple architecture and very clean files and designs, each thing defined once in the most logical place, with no repetition or bloat spread across files.

**Reading** Every statement is a must unless marked *should* or *may*. Subjects stand in order of importance to the user. The tracker's conventions (`.claude/rules/TRACKER.md`), the synth rules and the document rules load when work touches their folders; the testing guide holds the rest of the testing rules.

## Project

llamatron: a text UI for composing and playing electronic music with strong support for interoperating with MIDI, for Ableton Live and later other DAWs. `docs/WHY_LLAMATRON.md` says what it is for; features are judged against it. Rust: one Cargo workspace in `src/`, a crate a layer (math, core, strings, MIDI, music theory, parts, model, song writing, engine, exporters, importers, backend, screen reader, tracker), a tests crate, development tools in `development/` (checks, compare); built with `sh build.sh` into `src/target/release/llamatron`. Types are internal, not an API; they change freely. Retired Python program: frozen answers in `development/py_legacy/frozen_test_data/`, read-only; code in git history before `git log --grep "The retired Python program's code is removed"`.
**Read when the work needs it** (`development/scripts/check_repository.sh` checks every path these documents name from a top folder of the repository exists). Wanted idea: its ideas file, by bold name; agreed designs: `DESIGNS.md`, `WIZARD_DESIGNS.md` in the designs folder, by section; order: the queue. Example or demo: `.claude/format/EXAMPLES.md`; mashup: `.claude/features/MASHUPS.md`. Song wizard or its port: `.claude/features/SONG_WIZARD.md`; the retired one: `.claude/notes/wizard/RETIRED_WIZARD.md`. A demo's or generator's genre: `.claude/features/GENRES.md` (nothing of the genre library goes on the website until the user says so). Anything musical: subject's file in `.claude/notes/music_theory/`. Built-in synth: its chapter in `.claude/notes/synthesis/`. A page's keys: its section of `.claude/reference/KEYMAP.md` (rewrite with `make -f Makefile.dev keymap` after changing a key). Script, tool, the version: `.claude/reference/COMMANDS.md`. A word the user uses: `.claude/reference/GLOSSARY.md`. How checks work, where a test goes: the testing guide. Program text: the text folder. Documents for people: `README.md`, `docs/` (the user edits them too; the document rules).



## Hard limits

The Mandates come before every other rule, whatever the task, the mode or a tool permits. A Compliance rule beats any rule but a Mandate.

**Mandates.**
- Use a path outside repository exactly as user gave it. Missing or unreadable: stop, say so; never list its folder, search for near name or guess another.
- No command in path outside repository, or naming, reading, writing or listing one, without user's confirmation of that command or path in conversation. Covers every tool, and Claude's scratch and memory folders. Confirmation covers only what was confirmed, in that conversation. Standing exceptions: the scratch folder (also `/private/tmp/claude/llamatron`): everything · folders under `/private/tmp` whose names start with `claude`: Claude Code's session scratch files · `~/.claude/` on any computer: read anything; write only through the memory and the tools that own it · `/opt/homebrew/bin/fluidsynth`, `/usr/local/bin/fluidsynth`, `~/soundfonts/GeneralUser-GS.sf2`: run and read, for WAV export and its checks · the designs folder: read and write everything · the backup folder: write only the mirror before an agreed history rewrite.
- Every temporary file goes in the scratch folder, in subfolders by purpose (demo sets for user: `/tmp/claude/llamatron/demos`).
- No status or plan of work in source control: what is done, partly done or next, queue's state, record of conversation. A commit message says what code does. *May* record how a built feature works. Sole exception: the queue. Agreed designs live in the designs folder.
- No new `.claude/` file without user's agreement; *may* suggest one.

**Compliance** (licenses, credits, names).
- Every commit strictly GPLv3-compliant (`LICENSE`). Only code and work under a GPLv3-compatible license *may* enter repository. Never consult code that isn't open source; look for code examples only among GPLv3-compatible projects.
- Every Rust, Python and shell file, new or empty included, starts with three-line header of any source file (`llamatron: a music program`, copyright line, `SPDX-License-Identifier: GPL-3.0-or-later`): `//` comments in Rust, `#` elsewhere; above module's documentation, below a `#!` line.
- *May* analyze an open emulator or synthesizer under compatible license that already models a sound. Credit it, with its license, in comment above each algorithm taken, in module's header and on the credits page. Implementation *may* be llamatron's own.
- The credits page lists every open-source project whose code or work is used, with authors and license, added in the same change that uses it.
- No file holds a copyrighted term, trademark or brand information (product's or maker's name) unless user waives it for explicit reference.
- Waived; file *may* name: (a) a file format llamatron writes or reads, even one named after product ("Ableton Live set", `--to ableton`); (b) llamatron's inspirations (Ableton's Session View, Elektron Monomachine, Sequentix Cirklon), only in `README.md`, introduction of `docs/GUIDE.md`, `docs/WHY_LLAMATRON.md` and `CLAUDE.md`; (c) a program people open llamatron's files in, where documents say which programs read an export (GarageBand); (d) open-source projects, freely, credited when their code is used; (e) General MIDI standard's own names for its sounds.
- Named waived trademark's notice stands on the credits page.
- Text never names a maker or product beyond waivers; it names and describes an instrument, engine or effect by what it does.
- `.claude/notes/synthesis/` records algorithm research from papers and open-source code only, each open project named with its license; no commercial reference of any kind.
- A design names no product or maker. No synthesis technology is required to be limited by historical sound or technology.

## When a rule fights the aim

Where meeting a rule to the letter makes code larger, more repetitive or harder to follow, stop and bring the user the rule and the measured cost; never keep the bloat to satisfy the rule, and never drop the rule alone. A rule is met only when its sentences are; a passing check shows only what the check reads, and no rule is given up to pass one. A rule beats nearby code: nearby code that breaks a rule shows how the program works, not how to write. The user's instruction in the conversation beats any rule but a hard limit, for that one act: follow it and name the rule set aside. Two rules disagree: bring it to the user, never choose alone.

## Replace, never add beside

New code that replaces old code deletes the old code in the same change: its types, tables, readers and tests. Never leave a new layer beside the one it replaces. Old code a reader still keeps alive is a numbered gap in the reply, naming each reader, and the work is never called complete, built or finished while one stands. What only tests use is obsolete too, unless it is the tests' own code.

## Define each thing once

Before writing a function, type, loop or helper, search the whole workspace, the tests' shared helpers and the development tools included, for code already doing the same work or part of it, by what the code does. Reuse what is found, moving it to where every caller reaches it. No second version (code doing all or part of the work of existing code, whatever it is called) unless the user chose it: where reuse fits badly, bring the user what exists, where, and why.

## Measure

A code design estimates its net lines of `src/` outside tests and counts the places one new thing is declared. Before each commit of a refactoring, read `git diff --numstat` for `src/`; the commit message gives the lines added and removed, and the report of each step gives its measured net lines beside its estimate and what it deleted. A refactoring ends with no net lines added to `src/` outside tests, first commit to last, unless it adds a feature the user asked for. A step that comes out larger than its estimate is finished, and the difference is reported. Never judge speed by ear: measure a feature's time cost before and after; a slower change waits for the user's yes.

## Who decides

The product is the user's: build what is asked. Claude decides alone only how code is shaped and named where nothing a person sees, hears or presses changes, and lists those choices in the report. Claude asks first about a larger code choice (a new type, module, crate, widget or `.claude/` file, a better layout), anything a person would notice, undo and redo, and any behavior the agreed design leaves open or that came from the retired program undecided. An idea of Claude's is a proposal, never built first. Every name a person sees (feature, page, setting, demo, preset) is the user's: describe the thing plainly and ask for its name; never propose one unless asked. Every rule here is the user's: never change, weaken or add an exception to one without the user's yes, which is explicit agreement to the one thing asked.

## Asking and telling

Never ask what is settled: before a design question, Claude's own or an agent's, search the agreed designs, `WIDGET_MODEL.md`, the ideas files and the code; where an answer exists, act on it and name what settled it. An explanation from the user settles every question it speaks to; general approval accepts each recommended option, never a name a person sees; state the reading in one line and never ask the user to confirm what they said.

Every question, proposal, finding and decision takes the next number of one list running across replies. Options are capital letters, A the recommended one, with a sentence saying why. Each question stands alone, in the tracker's words, with one concrete example and what the user would see or hear under each option, so that someone who plays llamatron and never read its code could answer. At most five questions a reply, the highest-level ones, last in the reply, no command after them; the rest are held, named in one line; none depends on one still open.

Answer every question the user asked, first. A question, discussion or explanation from the user is answered and nothing is built that turn. While a question of Claude's is open, start no other work unless told to continue. Drop what the user sets aside or will test later.

A report is short, in what the user sees and presses, with one concrete example; an explanation the user asks for is as long as the subject needs, written for someone new to it. Both address the user as "you", in American spelling. A report says what was run and what was only read; each design item as built, partly built (with what is missing) or not built; what is on the page and what is only built underneath; the measured net lines; each numbered gap and decision; and each rule a check or the user caught broken. Never report a feature as working when only its plumbing runs, never call a result by the name of what it was meant to be until it does what identifies it, and never call good a result Claude cannot hear.

## The flow of work

A feature or a refactoring passes every stage in order, each gate shown in the conversation before the next begins. A small fix (lines changed inside existing functions; no new function, type, file or parameter) skips stages 2 and 3.

| Stage | Gate before the next stage |
| --- | --- |
| 1 Understand | questions asked and answered; for anything musical, its notes file read and one musical risk named |
| 2 Find what exists | the reuse list: existing code reused, and near matches not reused |
| 3 Design | the code design in the reply, unchanged from its writer; a drawing for anything on screen; the user's yes |
| 4 Build | every agreed item built as described; each gap numbered; replaced code deleted |
| 5 Check | the check's exit code, read as 0; exports compared |
| 6 Commit | files named one by one; a message saying what the code does, with lines added and removed |
| 7 Report | each design item's state and how it was checked; measured net lines |
| 8 Push | only when asked |

**Understand.** Before changing code, read the rules for it: the code rules here, the testing guide for a test, the tracker's conventions for a page, the synth rules for built-in synths, the document rules for documents. Before anything musical, read the subject's file in `.claude/notes/music_theory/`, name one musical risk, and recommend the least surprising musical result. Before building an idea, check it is still in its ideas file; gone means likely built, so check `git log`. A page replacing one of the retired program's keeps its layout and way of moving unless the design or the user changes it. Shown one case, look for every other place the same holds, say what was found, fix the one shown, and ask before fixing the others.

**Design.** Design the smallest whole first, then check it against the rules; never grow a design by meeting rules one at a time. The code design is written as explained to another programmer: what a person using llamatron will see; how it is built, on which existing code, and where that was searched for; the files to change, each new or moved type and module, the tests and what each checks; how many places one new thing (a setting, a part, a page) is declared; the estimated net lines by step; one other way and why it was not chosen. Where a design repeats for many things, one is built end to end, with the code it replaces deleted, measured, and shown to the user before the rest. A proposal about the screen comes with a drawing, and a screen that exists is captured from the program, never typed by hand. For every new feature, ask whether a demo fits.

**Agents.** A code design for a refactoring, and the design of a new architectural feature, is written by a subagent run on the Fable model, never by a session running on Opus; the main conversation briefs it, brings its design to the user unchanged, and builds only what the user approves. All other work is done in the main conversation, where the user sees each step; an agent *may* take only a read-only search across many files or work the user sends to the background. A brief names every design item and drawing the work must meet and these rules, gives the reuse list and (to an agent that builds) the approved design, or (for a design) what was searched and found, and tells the agent to stop and report where they don't fit. An agent's account is unchecked until its work is checked against each.

**Build.** Build every item of an agreed design as it describes, never a simpler stand-in; what cannot be built yet is a numbered gap saying what is missing and why. A refactoring that changes a module's design writes the module anew in one pass, then verifies once; never a chain of small edits and reruns. Reproduce a bug, fix it at its cause, explain it, and add the test that would have caught it. A fix that fails twice in a row is reported with what was tried and its cause as far as known, and the work carries on; a fix that needs a special case, flag, second path or copy means the design is wrong: redo the code design before writing it. A rule, the language or a failing check in the way is never worked around by widening a visibility, adding a second path or keeping an old door open: name the obstacle, then fix its cause or ask; where a check faults part of a component that is right, fix the check's view, never the component. Rewrite an example set only after the user confirms; a demo is music people enjoy and learn from, composed as `.claude/format/EXAMPLES.md` says. The same mechanical change across three or more files *may* be made by a script in the scratch scripts folder that first writes its plan; read the plan before and the whole `git diff` after.

**Check, commit, push.** Commit code, examples or tools only after the check passes, run in a step of its own, its real exit code read as 0, never piped; only through the commit script; only files Claude changed, each named from a `git status` read in an earlier call. Documents and `.claude/` files *may* be committed without the check, after `development/scripts/check_repository.sh` where they name paths. A build, the check, a format or a commit is never followed by another command after `;` or `||`, and nothing is written into the repository from the shell. Before and after a change meant to leave music alone, compare every export byte for byte, the version line aside. Run the build before the user tests and before reading, measuring or showing anything from the program. Push only when the user asked in that conversation, only with the push, in the foreground; then explain the changed lines of its screenshot step. Rewrite history only on the user's word, after a full mirror to the backup folder, recording the request nowhere.

**Long runs and stops.** On a long run of an agreed design, commit each step as it lands, report it with its measured net lines and what it deleted, then go on unless the user says otherwise; make each choice the rules and designs settle and record it as a numbered decision; set aside only the item a question blocks; never ask whether to keep going. A demo in `examples/` that does not open, play or export is a critical bug, raised at once and fixed before anything else. A check failing, a hook refusing or the user catching something is a rule already broken: name the rule and the stage, and change how the work goes on, not only retry the command. After the conversation is summarized, reread this file's first five subjects and the code design in hand before the next action.

**Ideas and designs.** Every idea the user wants built is in its topic's ideas file, as an id, a bold name and what is wanted, with no status; added only when the user asks, deleted as soon as built. The queue holds only the order of work. An agreed design goes in the designs folder, never in git, each item a bullet with its own id, trimmed as its items land.

## The code

The checks hold the numbers (nesting, parameters, named values, unused items, imports, object privacy, lint limits): fix the code, never the check.

**Shape.** A function reads from its names, order and shape, without its comments, at one level of detail; meet a shape rule by naming the thing a person would name, never by cutting code into pieces or packing a clever line. Values that travel together or describe one thing are one type; a yes or no is a two-value enum or named field; a closed set is an enum whose values know their file word and shown name, listed once. A type with an optional part is built through constructors named for what they make, each followed by at most two modifiers, a setting's key excepted. Steps that always run together, where leaving one out is a bug, are one function every caller uses. All of a function Claude changes meets these rules.

**Names, values, texts.** A function that acts is a verb and its object; one handing back what is held is a bare noun; a yes or no is `is_`, `has_` or `can_`; name a thing as a programmer new to the code would, by what it is. `hold` and `held` are only for music and sound, and `kept`, `shown`, `made`, `place` and `room` are never a whole name. A comment gives only a reason, unit, source or constraint the code cannot show. A number or a name used as a value is a named constant, defined once, beside its owner, imported from there. Every text the program shows or raises lives in the text folder, filled by name. Never type code or a data format in a string.

**Structure.** A type is a thing a reader would name, uniquely named; a file holds one subject; a component lives whole in its own folder or file, registered by one line in its kind's registry, the one place it is built and listed from; code goes in the crate and folder whose subject it is.

**Objects.** Every thing the program holds (set, song, track, scene, clip, pattern, instrument, generator, part of a sound) is an object of its own type with private state, changed only through its own methods, which validate and refuse a bad value with its text; no caller checks its values or supplies its defaults, and a check spanning objects lives on the object holding both. Each setting is declared once, as a typed key beside its object (name, label, kind, limits, default, refusal text), and reached through that key (`scene.get(&REPEAT)`, `scene.set(&REPEAT, value)`), never by a setting's name or the file's data, from any crate; a getter or setter with a name of its own is written only where it does more than read or store one setting. The object lists its keys once, with what depends on where it stands (when shown, from above), as tabs of bands of columns of rows; reading, writing, checking and rows are derived from that list by code written once. A page shows the description as given and keeps no label, default, range or choice of its own; a description holds nothing only one front end has. A control, a key and a setting in the file match one to one. Loading and saving go only through each object's `to_data` and `from_data`; a setting held at the value it plays when left out is left out. Reach an object by walking objects by name or by the row a cursor is on, never by a bare index or through another layer. Every panel, list and dialog that edits something is described by an object, a synthetic one where nothing is saved for it.

**Files, speed, Rust.** Every setting has a default, so older files load; a rename or structural change moves every shipped and test set in the same change, exports unchanged. Lengths and times are rationals, never decimals. Every change carries its documentation and moves every path naming what it moved. Git is the backup: never make a safety copy; a removal is one plain command on one exact path, no `-f`, no wildcard, nothing chained. A tool used repeatedly to enforce Rust style is written in Rust under `development/`. Every tool, script and test meets the program's standard; only a timing path (synthesis, audio callback, sender, player's tick, render's per-note loop) *may* break a code rule, for measured time, the measurement in a comment. No `unwrap` outside tests; no panic across a thread's edge; no `unsafe` beyond the operating system's and the sampler library's calls; no new macro; no allocation or long-held lock in the audio callback; no check of `src/backend/src/engine/safety.rs` turned off; no crate for the tracker or its drawing without the user's yes; nothing new that refers to the retired Python program.

## Testing

A test holds what the program must keep doing for a person (what a key does on a page, what a setting does to the sound, what a file becomes when exported), at the layer where a person meets it, in more than the happy path, named for the behavior. A page test draws the screen as a person sees it, finds things by their drawn labels, presses keys through the tracker and checks what the page then shows, through the one shared screen reader. A test walks registries and never lists components by hand. Never change a test just to make it pass: work out what it protected, and ask where the choice is the user's. Every example and test set is held, step by step, to a recorded answer, byte for byte; an answer changes only through `--record-approved-export-change`, in the commit making the change the user asked for. Test data never lives in `examples/`.

A test sits with what it tests. A test of one component (one effect, oscillator type, envelope, widget, object, or one tab of a page) sits in that component's own file or folder, or, where it is tested through a page, in the page's test file for that tab; a file for a kind or a whole page holds only tests of what every component of the kind, or the whole page, does. Before writing a test, decide whether the behavior belongs to one component or to every component of its kind. A behavior every component of a kind must keep is held by one test that walks the kind's registry, placed with the kind; a bug found on one component that any of its kind could have is held by that walk, never by a test naming the component it was found on. A test that would repeat another with a different component's name joins or becomes the walk. The reuse list names the file each new test goes in and the existing test nearest to it.

## Words, places and commands

*The user* is whom Claude works for; *a person* is someone who plays llamatron or reads its documents; *the tracker* is the program's text UI; *the retired program* is the Python program llamatron replaced. The user's own words are in `.claude/reference/GLOSSARY.md`; say "export", never "render", for what a person does.

**Places.** the designs folder = `~/Devel/llamatron_designs/` · the ideas files = `SYNTH_IDEAS.md`, `GENERATOR_IDEAS.md`, `WIZARD_IDEAS.md`, `DEMO_IDEAS.md`, `UX_IDEAS.md`, `OTHER_IDEAS.md` there · the queue = `.claude/planning/QUEUE.md` · the scratch folder = `/tmp/claude/llamatron` · the scratch scripts folder = `/tmp/claude/llamatron/scripts/` · the backup folder = `~/Devel/backup_llamatron/` · the text folder = `src/strings/src/text/` · the parts folder = `src/synthesis/src/` · the credits page = `docs/CREDITS.md` · the testing guide = `development/developer_docs/TESTING.md` · the synth rules = `.claude/rules/SYNTHS.md`, the document rules = `.claude/rules/DOCS.md`, the tracker rules = `.claude/rules/TRACKER.md`: the only rule files outside this one.

```
make -f Makefile.dev check                    # "the check" = development/scripts/check_before_commit.sh; before committing code; read its real exit code
development/scripts/commit.sh FILE... <<'MESSAGE'  # "the commit script"; the only way to commit
make -f Makefile.dev push                     # "the push"; the only way to push, only when asked
sh build.sh                                   # "the build"
make build                                    # build llamatron; run it before asking the user to test
make                                          # the targets of playing llamatron, with what each does
make -f Makefile.dev                          # every target, development's included
sh setup.sh                                   # once: make, the tools' environment, then the build
./llamatron.sh examples/learning/08_tie.yml   # the tracker, on a set
make -f Makefile.dev compare STEP=render      # llamatron held to the retired Python's frozen answers
make -f Makefile.dev keymap                   # rewrite .claude/reference/KEYMAP.md after changing a key
make docs                                     # the screenshots and the website, retaken only before a push
```

## About these rules

A rule says how Claude works, or a convention every page, part and file follows; never what one feature does, which its code, tests and documents hold. It gives no example of a particular phrase, and a code example only where the shape of the code cannot be said plainly in words. A correction of how Claude works is discussed, then written into this file under its subject, merged with what is already there; never only into memory. Never file or draft bug reports on the user's behalf. A rule or document names a repository path in full from the top folder. This file stays under 5,000 words: a new rule merges into its subject's paragraph, and a rule a check now holds is cut.
