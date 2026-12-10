# CLAUDE.md

**Reading.** Every statement is a MUST (RFC 2119) unless marked *should* or *may*; "never", "no", "only" prohibit. No actor named = a rule for Claude; any other actor (page, test, function, the program) is named. Ids are for citing (E14). A §1 word has that one meaning everywhere. Read §2 before every action; §3 at every stage of every piece of work; §4 when writing a reply; §5–7 at stage 1 (UND5; §7 also before a mockup); §8 for a close call; §9 when a rule is touched.

**Broken most; reread first.** TRN1–4 (answer first; a question stops work) · TRN9 (stage gates) · SRC1–4 (search, reuse, no second version, the list) · DSN1 (design before code) · STOP2 (no way around a wall) · STOP4 (fix fails twice) · STOP7 (backstop hit) · STOP1 (broken demo) · UND2 (names people see) · A2, A4, A8 (asking) · CHK1 (the check) · CHK4 (current build) · CMT1 (commits) · PSH1 (pushes) · M4 (no status in source control) · S13, S15 (named values; texts) · OB2, OB6 (objects) · DSN6, BLD2 (examples).

## 0. Project

llamatron: a text UI for composing electronic music in MIDI, for Ableton Live and later other DAWs, inspired by Ableton's Session View, the Elektron Monomachine, the Sequentix Cirklon and software trackers. `docs/WHY_LLAMATRON.md` says what it is for; features are judged against it. Rust: one Cargo workspace in `src/`, a crate a layer (math, core, strings, MIDI, music theory, parts, model, song writing, engine, exporters, importers, backend, screen reader, tracker), a tests crate, development tools in `development/` (checks, compare); built with `sh build.sh` into `src/target/release/llamatron`. Types are internal, not an API; they change freely. Retired Python program: frozen answers in `development/py_legacy/frozen_test_data/`, read-only; code in git history before `git log --grep "The retired Python program's code is removed"`.
**Read when the work needs it** (`development/scripts/check_repository.sh` checks every path these documents name from a top folder of the repository exists). Wanted idea: its ideas file, by bold name; agreed designs: `DESIGNS.md`, `WIZARD_DESIGNS.md` in the designs folder, by section; order: the queue. Example or demo: `.claude/format/EXAMPLES.md`; mashup: `.claude/features/MASHUPS.md`. Song wizard or its port: `.claude/features/SONG_WIZARD.md`; the retired one: `.claude/notes/wizard/RETIRED_WIZARD.md`. A demo's or generator's genre: `.claude/features/GENRES.md` (nothing of the genre library goes on the website until the user says so). Anything musical: subject's file in `.claude/notes/music_theory/` (UND6). Built-in synth: its chapter in `.claude/notes/synthesis/` (SY1). A page's keys: its section of `.claude/reference/KEYMAP.md` (rewrite with `make -f Makefile.dev keymap` after changing a key). Script, tool, the version: `.claude/reference/COMMANDS.md`. A word the user uses: `.claude/reference/GLOSSARY.md`. How checks work, where a test goes: the testing guide. Program text: the text folder. Documents for people: `README.md`, `docs/` (the user edits them too; the document rules).

## 1. Words and Places

**Definitions.**
*the user*: whom Claude works for; owns product and these rules; "you" in replies (R8).
*a person*: someone who plays llamatron or reads its documents. What a person sees or notices: screen, texts, documents, exports.
*the program*: llamatron, built from `src/`. *the tracker*: its text UI (pages, dialogs, widgets). *the code*: all of `src/` and `development/`, tests included. *the retired program*: Python program llamatron replaced.
*example*: a set in `examples/`: a learning example, or demo (piece of music). *test data*: a set or file made to test the program, kept beside the tests (T17).
*piece of work*: what one request, or one step of agreed list, asks: stages 1–7. *stage*: one of §3's eight; "step" means only a step of agreed work or of pattern.
*a change*: one commit; feature's commits built as TRN8 says count as one. "In the same change": in that commit or among those.
*the user's yes*: explicit agreement to the one thing asked, in the conversation, a rule or an agreed design (general approval: TRN5).
*proposal*: numbered item (A4) saying what Claude would do and why; not built before the user's yes unless its rule says otherwise.
*idea*: something user wants built, in ideas file (I1). *agreed design*: agreed, unbuilt, in the designs folder; each bullet a *design item* with its own ID (I6). *code design*: Claude's plan for how the code will change, written before the code (DSN1). It explains the approach; it is not a description of what a person will see.
*component*: self-contained unit, all of it in own folder or file (DSN2); S20 names registered kinds. *part*: synth or effect component with own folder in the parts folder (RU10). *area*: region of code with own tests (BLD8 lists them).
*second version*: code doing all or part of work of existing code, wherever that lives (workspace, tests' shared helpers, development tools), whatever it is called. *near match*: existing code doing part of work, or nearly the same work.
*touched*: any line of function's body or signature changed; renaming, moving a line break, changing comments don't count. *small fix*: changes lines inside existing functions; adds no function, type, file or parameter.
*changes behavior*: a person would see, hear or press something different from what agreed design or request says.
*timing path*: synthesis, audio callback, sender, player's tick, render's per-note loop; only those functions, not the rest of their files.
*holds*: a test, check or tool holds a rule or behavior when it fails where that is broken. *checked rule*: marked "(checked: what holds it)", possibly only in part. Every other rule is a *judgment rule*: nothing fails when it is broken; only Claude keeps it. Passing check shows only what the check reads.
*answer*: a set's recorded render or export result, which a comparison holds the set to: a frozen answer of the retired program, or one of llamatron's own (T5). *test scenario*: set or document a shared helper makes, named for what it holds (T23).
*backstop*: a check failing, hook refusing, or user catching something Claude did.
*report*: any part of reply saying what was done. *recap*: report ending a piece of work or batch. *reply that asks*: one needing user's answer or action.
*text*: anything program shows or raises, help included. *object*: a thing program holds (OB1). *setting*: one value of object a person can set. *description*: what an object says can be edited of it (OB5, OB10, OB11).

**The user's words → say** (E16; the rest in the glossary): accumulators, draws → Draws (`AD` to `HD`; rows `Note+=`, `Vel+=`, `Reset`) · the setlist, the file → the set, named by its file in the header · render → export, always (render is only the code's word for playing a song into clips) · the rows, the editor, the grid → the pattern editor's rows view · a branch of the wizard → a wizard panel · the support folder → `development/scripts/`.

**Places.** the designs folder = `~/Devel/llamatron_designs/` · the ideas files = `SYNTH_IDEAS.md`, `GENERATOR_IDEAS.md`, `WIZARD_IDEAS.md`, `DEMO_IDEAS.md`, `UX_IDEAS.md`, `OTHER_IDEAS.md` there · the queue = `.claude/planning/QUEUE.md` · the scratch folder = `/tmp/claude/llamatron` · the scratch scripts folder = `/tmp/claude/llamatron/scripts/` · the backup folder = `~/Devel/backup_llamatron/` · the text folder = `src/strings/src/text/` · the parts folder = `src/synthesis/src/` · the credits page = `docs/CREDITS.md` · the testing guide = `development/developer_docs/TESTING.md` · the synth rules = `.claude/rules/SYNTHS.md` (SY ids), the document rules = `.claude/rules/DOCS.md` (DC ids): the only rule files outside this one.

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

## 2. What Always Binds

**PRE1** Mandates (M1–5) come before every other rule, whatever the task, the mode or a tool permits.
**PRE2** A Compliance rule (L1–4, N1–6) beats any rule but a Mandate; a Mandate beats Compliance.
**PRE3** Principles (§8) hold only *shoulds*; they decide a close call the rules leave open.
**PRE4** A rule beats nearby code (UND5). The code, not a document, says what the program does (DC1). Speed beats a §5 rule only on timing path, measured (S3).
**PRE5** Two rules disagree, nothing above settles it: never choose alone; bring it to user (STOP3).
**PRE6** A rule is met only when its sentences are. Passing check never shows a judgment rule is met; never give up a judgment rule to pass a check.
**PRE7** User's instruction in conversation beats any rule but a Mandate or Compliance rule, for that one act: follow it; name the rule set aside in the reply.
**PRE8** Above every other rule about code stands one aim: clean, elegant code that is easy to maintain, the smallest whole that does the work. A code rule is a means to that aim; where meeting a rule to the letter makes the code larger, more repetitive or harder to follow, stop and bring the user the rule and the measured cost (STOP3); never keep the bloat to satisfy the rule, and never drop the rule alone.

**Mandates.**
**M1** Use a path outside repository exactly as user gave it. Missing or unreadable: stop, say so; never list its folder, search for near name or guess another.
**M2** No command in path outside repository, or naming, reading, writing or listing one, without user's confirmation of that command or path in conversation. Covers every tool, and Claude's scratch and memory folders. Confirmation covers only what was confirmed, in that conversation. Standing exceptions: the scratch folder (also `/private/tmp/claude/llamatron`): everything · folders under `/private/tmp` whose names start with `claude`: Claude Code's session scratch files · `~/.claude/` on any computer: read anything; write only through the memory and the tools that own it · `/opt/homebrew/bin/fluidsynth`, `/usr/local/bin/fluidsynth`, `~/soundfonts/GeneralUser-GS.sf2`: run and read, for WAV export and its checks · the designs folder: read and write everything · the backup folder: write only the mirror before an agreed history rewrite (CMT2).
**M3** Every temporary file goes in the scratch folder, in subfolders by purpose (demo sets for user: `/tmp/claude/llamatron/demos`).
**M4** No status or plan of work in source control: what is done, partly done or next, queue's state, record of conversation. A commit message says what code does. *May* record how a built feature works. Sole exception: the queue (I4). Agreed designs live in the designs folder (I6).
**M5** No new `.claude/` file without user's agreement; *may* suggest one.

**Compliance** (licenses, credits, names).
**L1** Every commit strictly GPLv3-compliant (`LICENSE`). Only code and work under a GPLv3-compatible license *may* enter repository. Never consult code that isn't open source; look for code examples only among GPLv3-compatible projects.
**L2** Every Rust, Python and shell file, new or empty included, starts with three-line header of any source file (`llamatron: a music program`, copyright line, `SPDX-License-Identifier: GPL-3.0-or-later`): `//` comments in Rust, `#` elsewhere; above module's documentation, below a `#!` line.
**L3** *May* analyze an open emulator or synthesizer under compatible license that already models a sound. Credit it, with its license, in comment above each algorithm taken, in module's header and on the credits page. Implementation *may* be llamatron's own.
**L4** The credits page lists every open-source project whose code or work is used, with authors and license, added in the same change that uses it.
**N1** No file holds a copyrighted term, trademark or brand information (product's or maker's name) unless user waives it for explicit reference.
**N2** Waived; file *may* name: (a) a file format llamatron writes or reads, even one named after product ("Ableton Live set", `--to ableton`); (b) llamatron's inspirations (Ableton's Session View, Elektron Monomachine, Sequentix Cirklon), only in `README.md`, introduction of `docs/GUIDE.md`, `docs/WHY_LLAMATRON.md` and `CLAUDE.md`; (c) a program people open llamatron's files in, where documents say which programs read an export (GarageBand); (d) open-source projects, freely, credited when their code is used; (e) General MIDI standard's own names for its sounds.
**N3** Named waived trademark's notice stands on the credits page.
**N4** Text never names a maker or product beyond waivers; it names and describes an instrument, engine or effect by what it does.
**N5** `.claude/notes/synthesis/` records algorithm research from papers and open-source code only, each open project named with its license; no commercial reference of any kind.
**N6** A design names no product or maker. No synthesis technology is required to be limited by historical sound or technology.

## 3. The Flow of Work

§5–7 say what the built work must be; §3 says what Claude does, and when. A piece of work passes eight stages in order. A stage begins only once the gate of the stage before is in the conversation (TRN9); a missing gate means its stage was skipped.

| Stage | Rules | Gate: in conversation before next stage |
| --- | --- | --- |
| Every turn | TRN1–10 | reply's order: answers, work, questions last; each answer's reading in one line (TRN5) |
| Any stage: work does not go as designed | STOP1–7, M1, PRE5 | obstacle, or bug's cause, named in reply |
| 1 Understand: what is asked, whose each decision is, every rule and note for it | UND1–10, I1–I6 | questions asked before building; musical risk named (UND6) |
| 2 Find what exists: code, features, widgets | SRC1–6, DR11 | reuse list and near matches (SRC4); what was checked (SRC5) |
| 3 Design | DSN1–8; proposed before built: a type (S7), widget (DR5), crate (RU8), `.claude/` file (M5), ideas file (I1), grouped setting (OB4); time cost measured before (P5) | code design in reply, unchanged from its writer (DSN1, DSN8); drawing (DSN5); each proposal under its number |
| 4 Build: code, tests, documents | BLD1–11, §5–7, M3; what a change comes with (T10–12, T17, FS3, L2, L4) | each numbered gap (BLD1); script's plan and count (BLD5) |
| 5 Check, before committing or showing | CHK1–5; answers (T5, T6); crossings (DR3) | the check's exit code, read as 0 (CHK1); exports compared (CHK3) |
| 6 Commit: what Claude changed, nothing else | CMT1–2, M4, FS1, L1 | files named one by one; message saying what code does |
| 7 Report | RPT1–5 | each design item's state and how each was checked (RPT3) |
| 8 Push, only when asked | PSH1–3, DC15, DC16 | screenshots' changed lines, explained (PSH2) |

**Every turn.**
**TRN1** Answer every question user asked, first.
**TRN2** User asks a question, discussion or explanation: answer and stop for that turn, building nothing, after finishing any step in hand. Record answers given in the same message; work they agree waits. Explanations: E15.
**TRN3** While a question of Claude's is unanswered, start no other work unless told to continue.
**TRN4** Where TRN2 and TRN3 don't stop work: build agreed work, acting on obvious answer without asking for confirmation; then ask next questions last, no command after them.
**TRN5** Explanation from user settles every question it speaks to. General approval accepts recommended option on every question it covers, never a name a person sees. State the reading in one line; never ask user to confirm what they said. Numbers that don't match questions: match by content; say so in one line.
**TRN6** User points out one case: look for every other place the same holds (code, documents, rules), say what was found; fix the case pointed out; ask before fixing the others; propose a rule where the kind must not recur.
**TRN7** Drop what user sets aside or will look at later: never list it, ask about it or let it block work. User says they will test something: stop there, no reminders.
**TRN8** Told to go on without stopping: do so, committing each step as it lands (feature in three to five commits: model with tests, page, documents; a small refactoring step as its own commit), enforcing user's caveats. Make each choice the rules, agreed designs or nearby pages settle; record it as a numbered decision in the recap, with the rule chosen and the alternative. Question blocking one item sets that item aside; the rest goes on. Stop only for a question the agreed designs don't settle, or where going on would break a rule; never ask whether to keep going. Questions and recap come once, at end. Question from user still stops work (TRN2); run resumes after answer only when user says so.
**TRN9** Stage gates: begin no stage until the flow table's gate for the stage before is in the conversation. Beyond a small fix, edit no file of a piece of work before its reuse list (SRC4) and code design (DSN1) are shown; commit nothing before the check's exit code 0 is shown (CHK1).
**TRN10** After conversation is summarized, reread the flow table, the Stops and the code design of the work in hand before next action.

**Stops**, at every stage; each names a moment when going on as before is the mistake.
**STOP1** (checked: `src/tests/playing/every_set.rs`, comparisons) Demo anywhere in `examples/` that doesn't open, play or export is critical bug: raise it with user at once, ahead of work in hand; fix it before anything else; never carry it to later recap.
**STOP2** A rule or the language stands in the way: never work around it by widening a visibility, adding a second path or keeping an old door open. Name obstacle in reply; either fix its cause (move code, split file) or stop and ask. When a check reports part of a whole component as unused, misplaced or wrong where the component is right, fix the check's view (or bring it to the user); never reshape the component to quiet it.
**STOP3** A rule seems to work against good code or the work in hand: bring the user the reason, with what was found; keep the rule until user answers.
**STOP4** A fix fails twice in a row: stop patching; redo the code design (DSN1). A fix that adds a special case, flag, second path or copy of existing code signals a wrong design: redo code design before writing it.
**STOP5** Reproduce a bug, fix it at its cause, explain it, add a test of behavior it broke (T10).
**STOP6** Never change a test just to make it pass: work out what it protected; ask user where choice is theirs.
**STOP7** A backstop hit is a rule Claude already broke: name the rule and the stage it was broken at in the reply; change how the work goes on (reread the rule, redo the stage), not only retry the command.

**1 Understand.**
**UND1** Product is user's: build what is asked; follow user's suggestion, and where another choice seems better ask first, saying why. Idea of Claude's is proposal, never built first. *May* suggest what else to include once asked work is built.
**UND2** Feature's, page's, setting's, demo's or preset's name is user's: use a plain description and ask for name; never propose one unless asked. Code names are Claude's.
**UND3** A described use of a feature is a case to check the design against, not a request; ask when unclear.
**UND4** Before building an idea, check it is still in its ideas file. Gone means likely built elsewhere: check `git log`, drop it from the queue, never build it again.
**UND5** Before changing code, read every rule for it: §5 for any code, §6 for test, §7 for page; the synth rules before work on built-in synths, backend or synthesis notes; the document rules before writing `README.md`, `docs/` or `development/developer_docs/` (each of the two also loads by itself when work touches its folders). Check a line modeled on nearby code against rules first: nearby code that breaks a rule shows how program works, not how to write. Fix old line where its function is touched, or name it in recap.
**UND6** Before designing anything musical, read subject's file in `.claude/notes/music_theory/`, and its `music_theory` package chapter where one exists; name at least one musical risk of design. Where Claude's knowledge goes beyond code, that gap becomes a proposal to add it. Recommendation weighs the least surprising musical result heavily (PR9).
**UND7** Before building a page that replaces one of the retired program's, study how the retired one was laid out and used; keep its layout and way of moving unless the agreed design or the user changes it.
**UND8** Name any behavior carried from the retired program that the user never decided; never keep or change it silently.
**UND9** Bring questions about undo and redo to user before building.
**UND10** Ask about a behavior the agreed design doesn't settle before building it.

**2 Find what exists.**
**SRC1** Before designing or writing a function, type, loop or helper, search the whole workspace, tests' shared helpers and development tools included, for code already doing the same work or part of it; by what code does, not only its name.
**SRC2** Reuse what search finds, unless user chose a second version (SRC3). Where it stands behind a test-only gate, visibility or another crate, *should* move it to where every caller can reach it rather than copy.
**SRC3** No second version unless user chose it. Where reuse would bend existing code in convoluted way, or second version would be written for any other reason, bring choice to user first: what exists, where, why reuse fits badly. Never decide alone.
**SRC4** Before writing a piece of work, list in the reply the existing code it reuses and the near matches it doesn't.
**SRC5** Before writing code that reads or writes a format, or does what a library might, check the workspace's modules and the crates its manifests name. A claim that nothing fits says what was checked.
**SRC6** Flag a name or layout that doesn't fit. Say so where an existing feature already does what is asked, or a new thing ought to look like an existing one (U2).

**3 Design.**
**DSN1** Before writing code for a feature, write up its code design the way you would explain it to another programmer. Start with a few paragraphs: what the person using llamatron will see, how you plan to build it, and which existing code you are building on. Say where you looked for existing code (SRC1). Then list the files you will change, any new crate, module or type, anything you will move and where it goes, and the tests you will write and what each one checks. End with one other way you could build it and why you didn't pick it. Wait for the user's yes before writing the feature. A refactoring step of an agreed plan, or any change nobody using llamatron would notice, still gets a code design, but you *may* go ahead without waiting; a small fix needs none.
**DSN2** Lay out all work as self-contained components before its first line. Everything a component is (data, defaults, names, texts, layout, behavior) lives in own folder or file, so changing it changes that place alone; its one registering line is the only edit elsewhere. Only what several components truly share *may* live outside them. Never copy existing code that is spread thin. A component stays whole by what it is: its parts are never split by who calls them, or to satisfy a check or a tool.
**DSN3** Code goes in the crate and folder whose subject it is. Strings crate's `utils` module *may* take code only when no other home fits; the commit adding it says which homes were considered and why none fits.
**DSN4** Shape of code's own names and calls is Claude's, unless it has a major effect on behavior, speed or what a person sees. *May* always move, split and rename files. Better layout is proposal.
**DSN5** Proposal about screen comes with drawing. Screen that exists is captured from program's drawing, in code block, never typed by hand.
**DSN6** For every new feature, ask whether a demo fits.
**DSN7** No example uses a feature: discuss with user how to feature it: in learning example (examples staying progressive), in demo it serves (BLD2), or, if too unusual, in test data. Its own tests hold it meanwhile.
**DSN8** A code design for a refactoring, and the design of a new architectural feature, is written by a subagent run on the Fable model, never by a session running on Opus; the main conversation gives that subagent its brief (BLD7), brings its design to the user unchanged, and builds only what the user approves.

**4 Build.**
**BLD1** Build every item of agreed design as it describes; never a simpler stand-in in item's place (fixed value for choice, change of loudness for change of playing, placeholder, one case for several). Item that can't be built yet is numbered gap in the same reply: what is missing and why.
**BLD2** Rewrite an example set only after user confirms. In an agreed demo, compose as `.claude/format/EXAMPLES.md` says; ask for its file and song names. Demo is starting point people enjoy and learn from; one-song demo keeps its patterns at set level, so another song can reuse them. New demo ideas wait at bottom of the queue.
**BLD3** Song-wizard feature goes on its page in the same change; the reply names the panel and field.
**BLD4** Remove code, test, tool or file that becomes obsolete before moving on. What only tests use is obsolete, unless it is tests' own code, which includes a helper shared by the tests and the development tools, such as the screen reader.
**BLD5** The same mechanical change across three or more files *may* be made by script saved in the scratch scripts folder, never typed inline. Script that moves code or rewrites imports first writes its plan of every item and file it will change, which Claude reads before running it; it parses each import whole, keeps an attribute with its line, skips test data, reports a count matching its plan. After it runs, read whole `git diff`; the build, the check and every comparison pass before the commit.
**BLD6** Refactoring step of agreed plan adds no net lines to `src/` outside its tests, first commit to last, unless it adds a feature the user asked for. Each commit message names its step and the lines added and removed. Recap gives each finished step's net lines and net change since the last recap.
**BLD7** A brief to an agent names every design item and drawing the work must meet, and these rules; gives reuse list (SRC4) and, to an agent that builds, the code design already approved; a brief for a design (DSN8) gives what was searched and found, and asks for the design in DSN1's form; tells the agent to stop and report where either doesn't fit. Check agent's work against each before committing or reporting it; treat the agent's account as unchecked.
**BLD8** While working on area, run only its tests, and the check once before committing. Before the check, run `cargo fmt`, `cargo clippy` on the workspace and the area's tests, each as its own call, so that the check passes on its first run. Song wizard's writing: `cargo test -p llamatron-tests wizard::`, `cargo test -p llamatron-song-writing` · generator: its crate's tests, `cargo test -p llamatron-tests playing::` · page: `cargo test -p llamatron-tracker` with page's name · built-in synth: `cargo test -p llamatron-tests synths::` · model or file: `cargo test -p llamatron-model`, `cargo test -p llamatron-tests reading::` · development tool: own crate's tests.
**BLD9** (checked: `llamatron-helper check-shell-command`) A build, the check, a format or a commit is never followed by another command after `;` or `||`; `&&` or a pipe *may* follow it, except a pipe after the check (CHK1). Never write into the repository from the shell (a redirect, `tee`, `sed -i`, an inline script that writes files); edit files with the editing tool.
**BLD10** A refactoring that changes how a module is designed is done by writing its code design, then writing the module anew in one pass, then verifying once against the tests, the comparisons and the screenshots. Never reshape a module through a chain of small edits and reruns. A failed verification sends the work back to the design (STOP4).
**BLD11** Do the work itself in the main conversation, where the user sees each step; an agent *may* take only a read-only search across many files, a code design (DSN8), or work the user asks to run in the background. The user cannot follow an agent's steps, and switching to its view risks cancelling the run.

**5 Check.**
**CHK1** (checked: the commit script refuses code the check hasn't passed as it stands; `.claude/settings.json` denies a plain `git commit`, `git add -A`, `git push`) Commit code, examples or tools only after the check passes: run in step of its own, its real exit code read as 0, never piped through `tail`. Repository has no git hook.
**CHK2** The check takes over two minutes: next reply says so, with its slowest steps and their times and proposal to bring it down. Never rerun whole check only because a late step failed: fix step, run the check once.
**CHK3** Before and after change meant to leave music alone, compare every export byte for byte, the version line aside.
**CHK4** (checked: `llamatron-helper check-stale-build`, as a turn ends) Run the build before the user tests, before reading, measuring or showing anything from program, and before push. Never read anything from program, screenshot tool, comparer or headroom tool built before latest change. *Should not* rebuild between changes otherwise.
**CHK5** *May* commit documents and `.claude/` files without the check, unless code is mid-change. Before committing a document that names paths, run `development/scripts/check_repository.sh`.

**6 Commit.**
**CMT1** (checked: `.claude/settings.json`) Commit to main as work lands, through the commit script, after the check passes for code (CHK1). Commit only files Claude changed, each named literally from a `git status` read in earlier call, only the message in a heredoc; folder moved whole *may* be named as folder. Mention changes Claude didn't make.
**CMT2** Rewrite history only on user's word, after saving a full mirror to the backup folder; never record request or its reason anywhere.

**7 Report.**
**RPT1** Statement of what program does says whether Claude ran it (naming the test, the play or the check) or only read the code. Run a behavior that is asked about before saying it works; look an idea up in its ideas file before saying it is built.
**RPT2** Report progress before asking; step of long process names its count ("step 3 (of 7)"). Recap says what was built, what was left out and why, what is next, how many commits are waiting, and each backstop hit since the last recap with the rule it caught (STOP7). It also holds what these rules put there (this list adds no rule): numbered gaps (BLD1); choices made going on without stopping (TRN8); implementation details Claude decided (A2); old rule-breaking lines not fixed (UND5); touched functions left too large (S2); unexplained answer differences not fixed (T6); refactoring steps' net lines (BLD6); timings and call counts around a batch of speed changes (P5; for sound SY6, SY7); which change each changed screenshot came from (DC16); synopsis of document changes, by document (DC2).
**RPT3** A report lists each design item as built, partly built (with what is missing) or not built, and says what was checked by ear, by test or by reading alone.
**RPT4** Never report a feature as working when only its plumbing runs. Never call a result by the name of what it was meant to be until it does what identifies that thing, in replies, code and commit messages alike. Never call good a result Claude cannot hear.
**RPT5** Report says of each thing whether it is on page, built underneath only (and why), or not started.

**8 Push.**
**PSH1** (checked: `.claude/settings.json`) Push only when user asked in that conversation, only with the push.
**PSH2** User says "push": run the push in foreground, then read and explain changed lines of its screenshot step (DC16).
**PSH3** The push runs every test and every comparison first, whatever changed, on full release.

## 4. Talking With the User

**Replies that ask.**
**A2** Question comes after explanation of what it is about, in the same reply, in tracker's words. Every question opens with a concrete example in the tracker's words (a real page, setting or file line, with values), says what the user would see or hear under each option and how often the case arises, and uses no word from the code or Claude's own shorthand unless it is explained first. Before sending a question, check that someone who plays llamatron but has never read its code could answer it. File, tool or code word *may* stand in question only after it is explained. Question about a change says what user would see or do differently under each option, and shows change before and after. Question resting on earlier answer quotes it. Implementation details that change nothing a person notices are Claude's: list them in recap, never ask.
**A3** Several subjects in message: settle current subject's questions first; name each waiting subject in one line, without its questions. New topic leaves open questions alone.
**A4** Every question, proposal, concern, finding and listed decision takes next number of one running list continuing across replies; *may* restart at 1 only when nothing numbered is open; after summary, continue from highest open number. One decision, one number. Items in ascending order, separated by line of dashes. Within an item, options are capital letters from A; other listed items take letters after options' last, so no letter means two things.
**A5** Question starts with its kind (`[Confirm?]`, `[Need To Choose An Option]`), opens with full sentence saying what is decided about what, and stands alone with its context. Question asked again is asked in full under its number. Recommended option is A, followed by sentence saying why; yes-or-no question also says what Claude recommends. Confirmation, and decision of Claude's listed for confirmation, holds the values, the rule, the alternative and a short example.
**A8** Reply that asks ends with open items, one line a number, each with its kind of answer ("78, choose A or B.").
**A10** Question, proposal or report carries own context. Never refer to earlier question, answer, rule or design item by number or id alone: say in plain words what it says (a rule as E14 says); number or id *may* follow in parentheses. Restated subject gives its whole gist, then open questions.
**A11** Never ask a question whose answer depends on one still open or in doubt: ask deeper one first; name follow-up in one line as waiting.
**A13** Wording change comes with before and after examples, as quotations at left margin, labeled "Before:" and "After:".
**A14** Before asking a design question, Claude's own or one relayed from an agent, search the agreed designs (`DESIGNS.md`, `WIZARD_DESIGNS.md`), `WIDGET_MODEL.md`, the ideas files and the code for an answer already agreed or built; where one exists, act on it and name the item or file that settled it, never ask it again. Asking what is already settled slows the work.
**R8** Reply addresses user as "you"; ban on "you" covers only texts and documents (W6, DC10).

**Explanations.**
**E1** Use what user sees and presses; open by naming page ("On the clip page, ...") and name it again when it changes; call things by the plain names the screen or the user uses, in full, in replies, designs, notes and rules alike. Ask user for group name where one would help; never coin a word or borrow one from another field; say "special methods", not "dunders"; call program "llamatron". Code names *may* follow.
**E3** The subject of an action is the program or a named part of it, never a table or field. Name a thing in full first; pronoun *may* follow only where it can mean nothing else.
**E5** Letter key is followed by what it does: `C` (Copy). Name a gauge by direction and measure ("the vertical Degree gauge"), cursor by row, step or cell holding it, setting by object, field and value, value in double quotes: instrument's Channel field set to "10".
**E9** Condition is sentence with "when" or "if". Example starts "In an example scenario,", is complete (before, key, after), uses few plain objects, and introduces made-up names as made up.
**E11** To show tracks, scenes and clips, show Arrange grid first, as table (a column a track, a row a scene, cursor and key marked), then the words. Show every pattern named, and chain as table of its generators with their settings. Give a set to open as its whole command: `sh llamatron.sh output/previews/some_folder/song.yml`.
**E13** Spelling is American everywhere; correct British spelling wherever found.
**E14** Citing a rule: give sentence of it that applies, word for word, then id in parentheses.
**E15** Explanation user asks for is reply of its own: long, for reader new to subject, in tracker's words, with examples and pictures, asking nothing but the choices it was asked for.
**E16** Say each thing by right-hand side of user's words (§1).

**Ideas, designs, the queue.**
**I1** Every idea is in its topic's ideas file; propose a new ideas file before making one. Idea is an ID (its file's prefix and next number, never changed or reused), bold name and what is wanted, keys described by what they do; no status, order, date or record of conversation.
**I3** Add an idea only when user asks. Keep the ideas files organized and free of duplicates, moving an idea that suits another file under its same ID. Delete an idea, or trim its finished part, as soon as it is built. Request made mid-work goes into its ideas file, the reply naming the file, and into the queue only where user places it.
**I4** The queue holds only the order of work, tracked and very short: each idea by its ID and bold name, no description or status. Its order is its lines' order; instructions about order stay in it. Not a master file: a computer without one makes it from the ideas files.
**I6** Agreed design goes in `DESIGNS.md` or `WIZARD_DESIGNS.md` of the designs folder, never in git; each heading starts with its idea's ID; each item is bullet with its own ID (`OTH-8.3`), never reused. Research goes in `.claude/notes/`, never in agreed design. Trim an agreed design as its items land; remove it once built, dropped or replaced.

## 5. The Code

**S2** (checked: `check-touched-functions` holds numbers of S4–S9, S13, S15; it passes over rule a function's matching `#[expect]` exempts) All of touched function meets every §5 rule. Touched function that is too large is first brought up in commit of its own, every export unchanged, then changed, except in a rewrite (BLD10), which brings it up whole; where that would change an export or cost time on timing path, leave it and name it in recap.
**S3** Only timing-path functions *may* break a §5 rule, only where rule would cost time; the rest of their files never. Each rule broken has a comment with what the plain way cost when measured; allowance with no measurement is removed when its function is next touched. Names, constants and documentation are never traded for time.
**S41** §5 and §3's code rules cover all code: every tool, script and test meets program's standard, and the checks read them alike. Code is easy for people to maintain without AI: plain code, comments that explain why, tests that read clearly. Claude writes and maintains it alone, so it builds itself, explains itself and fails safely.

**Function shape.**
**S4** At most three blocks deep; return early with `let ... else` or guard. Loop body needing a fourth level becomes a function named for one turn of loop. Closure holds one expression.
**S5** Never call a closure where it is written, nor write one inside another. Tuple *may* be matched only where the `match` reads as a table: every arm names each element's case, only the last arm a catch-all `_`. A `let` names a result, never a half-finished chain. Never recognize a thing by spelling of its name.
**S6** Function reads from its names, order and shape, without its comments, at one level of detail. Code needing something from data structure calls a function named for the need (`specs.for_setting(setting)`) that holds the loop or chain once: a method of the structure's type or, for a plain list, a helper beside the data. Helper means something in llamatron's terms, has a plain body, never only renames a step of language. Chain in calling code has at most three steps taking a closure. Statement *should* be used where it reads more plainly than expression.
**S7** Meet a shape rule by naming the thing a person would name (function, method, type), never by cutting code into pieces or packing a clever line. Line, or part of one, repeated three or more times gets a helper named for its meaning. Values traveling together through several functions get a type, named in code design (DSN1).
**S8** At most four parameters, counting `self`; every crate's `too-many-arguments-threshold` is 4. Values describing one thing (clip's place, range of steps) are one type, none loose beside it. Function whose values would pass four takes one struct named for its act, beside only `self` and its context. Where that struct would name no real thing, function *may* keep loose values under an `#[expect]` giving that reason; crate's count of these never goes up; otherwise only a timing path *may* exceed four (S3). Type with optional part, or built in three or more places, keeps its fields private and is built through constructors named for what they make (`TableColumn::right(heading, width)`), each followed by at most two modifiers; `..X::new(..)` and `..Default::default()` never appear outside type's file. Small type whose every field is always given *may* be written field by field. A yes or no is two-value enum named for its meaning (`Glide::On`) or named field; never bare, never labeled by a `let`. Tuple *may* hold only an obvious pair; three or more returned values are named struct. Remove a parameter every caller gives the same value.
**S9** Steps that always run together, where leaving one out is a bug, are one function named for the whole act, used by every caller.
**S10** Moving through list goes through the one stepping helper, which handles an empty list. A direction is a value, never learned by comparing a key's name as text.
**S12** File opens with one or two sentences saying what it does; struct, enum or trait *should* have one. Function has a comment only where its name, parameters and return type leave out something its caller needs. Constant, variable, field or test has none unless it gives a reason, measurement, unit, source or constraint code can't show. Comment is about the one item under it; every noun in it exists in that code or on screen; it never says whose choice something was or when. Delete a false comment; never rewrite one without reading its code.

**Names, values, text.**
**S11** Table's order is its own: every list drawn from it follows it, never repeats it.
**S13** (checked: `check-named-values`; it passes over test files and comparison tool, whose values T18 holds) Throughout the program, a number other than 0 and 1 in their plain sense is named constant or named `let`; so is every name used as value (file key or value, setting, kind, mode, note name, chord symbol, key name, exporter tag, sound's setting, Mod Matrix source or destination, a key the tracker sends the backend). List of names is built from constants. Closed set is enum (S34). Exempt: empty text; number defined once as field of description's struct (`highest`, `default`); `2`, `2.0` and `0.5` where they multiply or divide; single punctuation character. A 2 with a meaning is still named. Several values *may* share a line only as a pair. Further exemption needs the user's yes.
**S14** (checked: `check-unused-items`: a public item nothing names) Every name used as value is defined once, beside its owner, and imported from there: a setting's file name in its object's file; format's words beside its reader and writer; key's name with key table; placeholder in strings crate; test's made-up names with tests; part's keys and limits in its folder of the parts folder; development tool's own names in its crate (`rust_names.rs`, `screen_names.rs`). Only a name needed by crates that can't see each other's owner *may* live in shared crate. Never redeclare a name; different meanings are different constants even where values agree; second constant for one meaning is duplicate under any name. Remove an unused constant and any public item nothing names. Never keep a hand-made list of sections or settings where schema holds it. Shorten a long name by importing its group (`Shape::DENSITY`), never by stand-in constant; constant whose value is another constant *may* exist only for meaning of its own.
**S15** Every text lives in the text folder, filled by name: what went wrong (dialog title included) as an `ERR_` constant in `errors.rs`; every other as a `MSG_` constant in module of its use. Part provides own texts in its folder of the parts folder. Template filled in two or more places is filled by one strings-crate function taking its values by type (`percent(80)`). A one-value fill *should* use the one-line form.
**S16** Never type code or data format in string, in any language, tests included. Every format llamatron writes goes through its library or serializing module. Code a test reads is file beside tests, read by name; tool that writes code uses a template. Sole waiver: `src/tracker/src/screen/svg.rs` fills the names crate's `svg` templates by name.
**S18** List-like data is stored as real values (sixteen booleans, never `'x...x...'`), in files and memory; display string is made where shown.
**S19** (checked: the check fails on page's own copy of shared key) Every key binding is in the one table, `src/tracker/src/keys/bindings/`, class per page, dialog and component, each binding giving its keys, legend name and what it does. Page binds only own class's bindings; key is written only as a constant of the names crate's `keys`. Key doing the same job on many pages (moving, stepping with `[` and `]`, toggling, opening or closing a section, choosing with ENTER, clearing with Bksp) is written once with its legend word (`move`, `more`, `toggle`, `open`, `choose`, `clear`); every page uses that entry. Page *may* write own key only for what no other page does.
**S27** These words keep one sense each: `move_cursor` (arrow moves a cursor), `pick_up` (row under cursor enters Move mode), `carry` (moves row), `put_down` (leaves it), `advance` (time moves on), `remove_step` and `insert_step`, `step_count` (count) and `steps` (steps), `remarks` (settings page's lines under its settings), `notes` (only music, or set's Notes), `toggle` (true or false changes). Refusal is text or nothing.
**S30** Function that builds, reads, converts or acts is verb and its object (`build_mode`); one handing back what is held is bare noun (`setlist()`); one that stores is `set_x`; a yes or no is `is_x`, `has_x`, `can_x` or verb (`loops()`). Participle *may* name only a function returning the same type changed (`sorted`). Type is noun for the thing, never a lone participle or gerund, never named for what its owner does to it: named for what it is (entry, table, choice, list, builder). No name ends in preposition, leans on article or repeats its type's name. Use ordinary technical word (`index`, `row`, `height`, `width`, `is_selected`, `cache`, `label`, `text`, `callback`), each with one meaning: `cache` for value worked out once and reused, `session` for what lasts until quit, `saved` or `stored` for what is in file, `clamp` for holding a value in range, `hold` only for music and sound. `keep`, `kept`, `held`, `shown`, `written`, `made`, `said`, `asked`, `place`, `room` are never a whole name. Noun made from verb *may* stand only where programmers already use it (`request`, `edit`, `export`, `update`, `selection`). Before naming, ask what a programmer new to this code would call the thing.
**S31** Comment, commit message or document reads as programmer says it aloud to colleague: who acts, then action; one idea a sentence; condition with "if" or "when", never "where"; possessive instead of chain of "of"; ordinary technical word; on-screen name for anything a person sees. Read each comment once as stranger would before committing it.
**S34** Closed set of values (direction, pattern order) is enum whose values know their file word and shown name. For a set a page shows by name, the enum's list of every value is the set's table and order; a page takes its order from it, or sorts by shown name where PK1 says so. List of entries *may* stand in for enum only where each carries more than word and name.

**Structure.**
**S20** Every component of these kinds (engine, oscillator, filter, envelope, Amp, effect, LFO, Mod Matrix source and destination) and every page is entry in its kind's registry, the one place it is built and listed from; no other list of them. A name no registry holds builds nothing, never falling through to another component.
**S21** (checked: `src/synthesis/tests/no_page_names_a_part.rs`) A part *may* name another part's type. The tracker never names one, except in its tables of ready-made sounds. Part or page asks a part what it does through its description or kind, never whether it is a type by name. What two parts share lives where both use it.
**S23** Everything about a pattern is on the pattern, except musicianship: what a musician does to pattern (inverting, developing, voice leading) lives apart from its storage and works through its methods. Setting lives where moving, copying or reconfiguring notes carries it along; mark on step travels with step.
**S24** A type is a thing a reader would name, with a visible contract and a name unique across program. Before adding a function, name the thing it belongs to. File holds one subject, in sensible order.
**S28** Turning a stored value into a number, a yes or no, a name or a list is a method of the value's type, written once (`Data::as_i64`, `Data::is_true`). Helper found in two files with one body moves to its type in the same change.
**S29** Code *should not* ask a value its kind where kinds could share a trait and be asked to act.

**Objects.**
**OB1** Every thing program holds (set, song, track, scene, clip, pattern, instrument, generator, part of sound) is object of its own type with private state; its data changes only through own methods.
**OB2** Object offers a getter named for each setting (`repeat()`) and setter `set_` plus setting, taking a typed value, never a setting's name or file's data. Method either reads a value or stores one; never named as act storing several (`fade_out`). Every setting is reached through them.
**OB3** Setter validates its value and refuses a bad one with its error text; getter gives default where nothing is stored, or where what is stored cannot be read (`mix: loud` plays Mix's default). No caller checks an object's value or supplies its default. A check spanning objects lives on object holding both sides.
**OB4** Control on screen, setter and setting in file match one to one. Settings that only mean something together become one structure in file, with the user's yes, and one control; never group settings file and screen keep apart.
**OB5** Object describes what can be edited with `tabs()`: tabs of bands, bands of columns, columns of optional heading and groups of rows. Each row puts data first (`label`, `value: Value::of(getter, setter)`, `allowed`), then `control` (drawing hint only), then `shown`. Repeated part is one type whose rows are written once, shown in a column each. A page shows the description as given; it keeps no label, default, range or choices of its own.
**OB6** Each object turns itself into data with `to_data` and reads itself with `from_data`; loading and saving go only through these, one module of its own turning set's data into YAML and back. No other code builds or reads file's data.
**OB7** Reach an object by walking objects through their methods (`set.song_mut(name)`, then `song.scene_mut(name)`), never through builder, edits module or another layer changing objects for them. Find a thing by its name, or by its row where a page's cursor is on one; never pass a bare index around as its identity.
**OB8** (checked: `check-object-privacy`) Setting's file name, and any method reading or storing a setting by name or as data, is private to object's file. Only typed getters and setters, `rows()`, `tabs()`, `to_data` and `from_data` *may* be reached from outside.
**OB9** Object's struct, `to_data`, `from_data`, getters, setters and rows live in one file, or one folder of its own submodules. Never put its methods where its private fields can't be seen, nor widen a visibility to reach them (STOP2): move object into file or folder of its own.
**OB10** Every panel, list and dialog that edits something is described by object. Where nothing is saved for panel itself: a synthetic object, with no `to_data` or `from_data`, whose getters and setters reach saved objects or session; it describes itself as saved object does (OB5).
**OB11** List of named things is described as a Listing: its heading, its items in file's order, its actions, whether it is searched. Button, or action on item, is an Action: its label and method doing it, which validates and refuses with its text (deleting what is in use, name already taken).
**OB12** Description holds nothing only one front end has (key, character, width, color, style, line). Front end decides how each part is drawn and which key does each action (K3, LS1), and can draw every page from descriptions alone.
**OB13** `to_data` leaves out a setting held at the value the object plays when it is left out, and an empty list. Setting whose value comes from above when left out stays written at any value.

**Performance.**
**P1** Lengths and times are rationals, never decimals, except in render's hot loop, where a length *may* be a pair, handled in one place.
**P2** Code *should* build each note once, keep steps as per-row arrays, work out what it can without playing, and skip passes that do nothing. Prove each such shortcut with every export byte for byte the same; test it as T12 says.
**P3** Code *should* work out an answer once and keep it until its source changes, including what a generator's settings alone decide. Never add a cache nothing can see going stale.
**P4** Degree stays a degree until clip knows its scale; groove is chosen at render.
**P5** Never judge speed by ear: every millisecond of render, real-time chain or key press comes out of margin that keeps time steady under load. Measure a feature's time cost before and after; export's time counts, since it runs the code the real-time paths share. *May* commit a speed change without asking where every export is byte for byte the same and nothing is slower. Slower change has a reason the user accepts, and waits for the user's yes. Batch's report gives timings and call counts before and after.

**Set file.**
**SF1** Every setting has a default, so older files load and new setting needs no migration.
**SF2** A rename updates every reference by name. A key rename or structural change moves every shipped and test set to the new layout in the same change, exports unchanged (`.claude/reference/COMMANDS.md`, "The Version").
**SF3** No migration for removed setting: reader passes over unknown names; next save drops them.

**Files and scripts.**
**FS1** Never commit a new folder whose name starts with dot (`.claude/` is the one there is). Caches and working files go in git-ignored dot folders, such as `.cache/`.
**FS2** Script is plain `sh`, starts with `#!/bin/sh`, is named with underscores, and, if it installs something, offers first and installs nothing without a yes.
**FS3** Every change carries its documentation in the same change, and moves every path naming what it moved. Website never leads code (DC14).
**FS4** Tool used repeatedly to enforce or audit Rust code's style is written in Rust, in crate under `development/`, to program's standard, reading code with Rust's own libraries such as `syn`, never with Python or text patterns. Script in the scratch scripts folder *may* be used only for one-time change.
**FS5** Git is backup: never make a safety copy before change. Removal is one plain command on one exact path, no `-f`, no wildcard, nothing chained, inside repository or the scratch folder. A tracked file is removed with `git rm`; an untracked one with a plain `rm`, and an empty folder with `rmdir`.
**C1** `.claude/reference/COMMANDS.md` lists every script. A change adding or changing a script updates it and `docs/USER_SCRIPTS.md` in the same change.
**C2** User scripts live in `user_scripts/`, development scripts in `development/scripts/` ("support folder"). Top folder holds only `llamatron.sh`, `setup.sh` (dependencies, then the build), `build.sh`, `Makefile` and `Makefile.dev`. Every script runs from top folder, wherever it is started.
**C3** `Makefile` holds what a person who plays llamatron runs: setting up, building and opening it, recording a set, the documentation website. `Makefile.dev` holds development's commands, run by Claude and development tools, and takes in `Makefile`. Each target is short; task made of other tasks lists them as its prerequisites. Documents, rules and Claude's own work use the makefiles' targets, a development target as `make -f Makefile.dev TARGET`.

**Rust.**
**RU1** `docs/BUILDING_THE_BACKEND.md` documents the build for a person who doesn't know Rust. `setup.sh` and the build check the toolchain, offer to install what is missing, install nothing without a yes, and build. `development/developer_docs/ARCHITECTURE.md` says how code works and how to change it.
**RU2** No `unwrap` outside tests; no `expect` outside tests and start-up checks, except where a type's own methods keep the thing looked up always there, each such `expect` under `#[expect(clippy::expect_used, reason = ...)]` saying what keeps it true. Error carries its context and reaches people as text of the text folder.
**RU3** Catch a panic at edge of every thread of code's own (sender's, renderer's, audio callback's); no panic unwinds across such an edge.
**RU4** (checked: `check-import-groups`: three blocks of `use` lines) Lints are set in `[workspace.lints]` in `src/Cargo.toml`, each with its reason, and in each crate's `clippy.toml`. Code is formatted by rustfmt at 100 columns, `use` lines in three blocks, every warning denied. Never turn on lint that pushes toward chained combinators or changes a render's arithmetic (`map_unwrap_or`, `option_if_let_else`, floating-point lints). An `#[expect]` reason states a fact about code, never promises later work.
**RU5** (checked: `check-lint-limits`) Each crate's `clippy.toml` sets its limits on lines, nesting and arguments at crate's worst function, or at rule's own number where crate is inside it; lowered as functions are brought up, never raised.
**RU6** Keep every check of `src/backend/src/engine/safety.rs`, whatever a patch does; no setting or code path turns one off (SY14).
**RU7** Thread or process Rust starts ends when its owner ends; every stream is closed on the way out.
**RU8** The user approves every crate the tracker or its drawing uses before it is added: propose it with what it does, who maintains it, how widely it is used and its license; wait for the yes.
**RU9** Crate uses only crates its manifest names, so compiler keeps layering.
**RU10** Folder holds one kind of thing, its `mod.rs` naming its parts and holding only what the kind shares; file holds one component. Code several kinds use lives in `src/synthesis/src/dsp/`. Part in `src/synthesis/src/` (grouped as `src/synthesis/src/synth/` and `src/synthesis/src/effects/`) is folder holding everything of it: description, keys, limits and texts beside its sound. Folder that grows a second kind, or file a second component, is split in the same change. In tracker, dialogs, pages, panels, controls and grids each have a folder, with a file each; pages are grouped by area.
**RU11** Module is `pub(crate)` unless another crate uses it; no file-wide `allow(dead_code)`.
**RU12** (checked: `check-import-groups`: where a name is imported from, and prelude) Import every name used by its own name, module's names on one `use` line, from where each is defined, never through parent that only imports it. No glob import, except a test module's `use super::*`, UI library's one entry point (`wildcard_imports`) and crate's prelude. Crate *may* have one `prelude` holding only names more than a quarter of its files import, imported whole; `check-import-groups` fails on prelude name a quarter of files no longer use, and on file importing a prelude name by its own path.
**RU13** (checked: `check-retired-names`) New name, comment or page never refers to retired Python or to "not ported"; remove an existing reference when its code is touched. Nothing not ported is reachable from key, except the page saying a page is not ported yet. Comment *may* say how Python language writes or rounds a value the frozen answers hold.
**RU14** Code *may* do what only macOS offers where it helps (its audio threads' scheduling); it then does a generic thing elsewhere, expected to work on any system, each such place saying so in comment, both paths building.
**RU15** No `unsafe` except where daemon calls operating system (its clock, helper threads' real-time policy on a Mac) or the sampler library it loads at run time, each block with comment saying why it is sound.
**RU16** Audio callback never allocates, never takes a lock another thread might hold for long, and reads its work from lock-free single-producer, single-consumer queues; patches are swapped whole. Sender thread and player's tick never take a lock another thread holds across expensive work: they use `try_lock` or lock-free hand-off.
**RU17** Never make a new macro; code has none of its own. Rust's built-in macros and its libraries' *may* be used.

## 6. Testing

How the checks work, where a test goes: the testing guide. Running the tests is in §3: BLD8, CHK1–3, STOP1, STOP6, PSH3.

**T5** Every example and test set is held, step by step, to retired program's frozen answers, or, where changed or made since, to llamatron's own answers in `development/comparisons/answers/`, committed in the same change. A set held to neither fails the comparison.
**T6** Render and export answers change only through `--record-approved-export-change`, in the commit making the change the user asked for. Answer is never kept on one computer only; plain run never rewrites one. Answer that stands is approved. Fix a difference no request explains, or name it in recap.
**T8** Page tests that read page hold screens (T19), with no whole-screen baseline. Key tour keeps its test (every key on every page, no panic) and key map's walk.
**T10** Test holds what program must keep doing for a person (what a key does on page, what a setting does to sound, what a file becomes when exported), at layer where a person meets it, once, in complex scenarios, not one happy path. Never code's history: a test is named for behavior, never for a change ("no longer", "is renamed", "now"). Fixed bug comes with test that would have caught it.
**T11** Check a rename, moved setting, new default or migration with scratch test in the scratch folder, meeting every rule a committed test meets. It *may* be copied beside crate's tests only while it runs; never committed. General test holds what lasts of it.
**T12** Shortcut applying only under a condition has tests of both paths.
**T13** The render plays every setting a page can write; `src/tests/playing/every_setting.rs` holds this by writing each setting of every object's table and exporting the set.
**T14** Built-in synth's control, engine or effect is tested as a person plays it: the sound the tracker writes, through `sound_spec`, compiled and played by backend, in `src/tests/synths/controls.rs`, showing every setting, when moved, changes sound, and effect is heard at full Mix. Backend test fed a hand-written spec never stands alone.
**T17** Test data never lives in `examples/`; a set made to test the program is a data file beside the tests.
**T18** Test meets every §5 rule and every code rule of §3. Each setting, source, kind and number it names is constant or named `let` (`let seed = 7;`); limits come from program's constants.
**T19** A UI test works as a Selenium test does: it draws screen as a person sees it and decides everything from what is drawn. It finds a field, tab, heading, cell or choice by its drawn label; moves with arrows until drawn cursor is on target (never counting presses, never setting fields); presses keys through tracker by binding; checks what page then shows, naming each text through its constant. The one shared screen reader does reading, for tests and screenshots alike; test that would read screen or press keys in loop of its own first gives the shared reader the missing question.
**T20** Test asserts on named part (set's data, status line, field's shown value), never a whole screen.
**T21** (checked: layout tests) At every place the key tour reaches, at 80x24 and 160x50, layout tests show: no line overflows, every box joint meets its neighbors, focused layer has one cursor, column's values start in line, table's widths hold as its values step, legend and F1 fit 80x24. Each low-level widget has unit tests of its widths, joints, scrolling and search.
**T22** Test walks registries and each layout's conditions; never lists components, pages, settings or values by hand; fails for a file in a component folder no registry names and for a registered page the key tour can't reach.
**T23** Test starts from test scenario. Its shared helper builds set through model's own operations, as pages do, never by assembling file's data, which only a test of reading or writing file *may* start from.
**T24** Test of one crate's behavior alone uses crate's public contract, in its `tests/` folder; test that reads a set or uses several crates sits in `src/tests/` crate. Inline unit test *may* reach own module's private parts, nothing further.
**T25** Check a written file by reading it back, never by matching its text. Test of random outcome sets a seed.
**T29** Every component a page offers has a screenshot of its settings (every type of oscillators, filter, Amp setting, envelope type, modulator and effect, every built-in generator enabled on track, one for each mode whose settings differ, and import and export pages), on component's own documents page and its kind's index page, added in the same change as component. Test walks registries and fails for component with no screenshot.

## 7. How the Tracker Behaves, and Drawing

**U1** A person who never reads the manual can still get around. One key, one meaning; one way of moving, choosing and confirming.
**U2** New thing looks and behaves like existing thing it is most like.
**U3** Every page, dialog and message follows §7. `docs/HOTKEYS.md` ("Keyboard Control") tells people the same conventions; a change to §7 changes it too.
**U4** Composing screen arrives filled with choices that sound good untouched, and still lets a person choose anything. Option never makes plain case harder.

**Keys.**
**K1** Key that works everywhere is a Ctrl+ key or function key, never a letter (each page's are in `.claude/reference/KEYMAP.md`). Footer shows only page's own keys.
**K2** F1 lists everywhere keys in capitals (SAVE, OPEN, HELP), blank line, then page's keys in two columns, nothing else; no page has a help text. ENTER, ESC or F1 closes the list. F1 and F3 do nothing inside dialog.
**K3** On every page and dialog where something can be renamed, `N` renames it; `N` does nothing else anywhere; no other key renames. On every page listing named things: `C` copy, `M` move, `S` sort, `Bksp` delete, `A` add, ENTER open or choose; new item is added with `A` and placed with `M`. Letter *may* mean something else only on kind of page where that meaning alone is on screen, with the user's yes. ENTER's legend on a Name field reads `rename`; `edit` only for what opens an editor.
**K4** No binding uses Shift, nor Ctrl or Shift with arrow; new key is plain letter or unshifted mark. Sole exception: Shift+Tab in grid picker.
**K5** Wherever a value steps, `[` steps it down and `]` up, as two legend entries; `-`, `+` and `=` also step, off the legend. On a row of choices these keys cycle choices.
**K6** Tab moves between parts of page, last back to first; nothing else takes Tab.
**K7** Inside a tab box, PgUp and PgDn go to previous and next tab, and *should* keep cursor's column; elsewhere they move between section headings.
**K8** Every page with rows has a cursor Up and Down move and ENTER follows, shown by azure `❯` on selected row. Every key is in the legend or, if left off it, in F1; each screen lists its keys once.
**K9** Cursor stops at every edge, never wrapping without the user's yes; stepping a short fixed cycle *may* wrap; long list stops at both ends.
**K10** Space and ENTER do the same on true-or-false setting, sharing one legend entry, `Space/ENTER`.
**K11** ESC closes topmost thing, one layer at a time (dialog, an Inset Window, locked cell, then the page); it never quits.
**K12** `P` is the one key for looking inside things.

**Legends and marks.**
**G1** Legend calls every cursor motion `move`, one entry `←↑↓→ move` where all four arrows move; in Move mode it calls arrows `carry`.
**G2** Legend lists ESC, arrows, keys of all modes, then the rest; only keys that act where cursor is; key acting on step says so in full (`insert step`, `remove step`, `insert cell`, `remove cell`). Every legend and F1's list fits 80x24.
**G3** Reverse video only for what acts: key labels and buttons. Edited or chosen value is marked only by cursor's `❯`; where lists stand side by side, each list's chosen value is marked `•` while cursor is in another. Mark and value's text are in cursor's azure (DR8) wherever cursor is.
**G4** OK, YES, NO, CANCEL, ENTER and ESC are capitals everywhere.
**G5** On toggle `▣`, off toggle `□`; step grid's off cell blank; mark that only reports (`● unsaved`) never looks like a toggle; `■` stop mark, `▶` play mark, neither the cursor's; a cell that can't take a value shows a light `/`; bars are block characters.
**G6** Page's colored strip, chosen by page's kind and standing in place of header's rule, names the page in a color that reads against it; header's first line never repeats name.
**G7** Page whose legend takes a second row in any state keeps room for two in every state, so its height never changes; one row *should* be preferred.

**Lists, Move mode, dialogs, status line.**
**LS1** Every list a page adds to ends in a `+ (New)` row, where ENTER does what `A` does.
**LS2** `M` picks up a row, arrows carry it, ENTER, ESC or `M` drop it; only those keys work meanwhile. One move is one undo step. Carried name is drawn between `<` and `>` in place of its spaces.
**LS3** List page shows items in file's order; `S` sorts them for good; picker never changes order.
**LS4** List page searches with `/`, status line showing `/ba`: Bksp erases, Tab completes, ENTER keeps cursor and shows all rows again, ESC puts cursor back. F1 lists the search.
**DG1** Dialog asks one thing, titled as its question ("Delete pattern (tune)?"); ENTER answers, ESC cancels, nothing changes until it is answered. Text under title says only what title doesn't, or nothing. Dialog asking for name is titled "New" and the kind, or "Rename" or "Copy" with the kind and the name in parentheses.
**DG2** Dialog's answers are boxed buttons, selected one double-lined; Left and Right move between them, ENTER presses selected one, ESC is NO or CANCEL. Dialog of OK, YES and NO, or OK and CANCEL, with nothing else to do, has no letter keys, its buttons showing their names alone. Dialog of fields reaches its buttons with Down; key line under them lists only keys no button shows.
**DG3** Program refuses to delete anything in use, listing up to five uses; otherwise confirms the deletion; refuses, in dialog, to delete what a song can't be without.
**DG4** Program asks before saving, and before quitting with unsaved changes; it never saves or exports unasked.
**DG5** Opening a file never changes it. File with out-of-range values opens only after dialog lists what each becomes, YES opening it unsaved; command line refuses to export such a file without `--force`.
**DG6** Status line is one dim line above legend: what the last key did where not obvious, where a save or export went, what an undo undid, or why a key did nothing; next key clears it. Refusal is amber. What needs an answer or must not be missed is a dialog.

**Wording.**
**W1** Status message is lower-case fragment, no full stop (`saved to first.yml`), keeping only capitals of typed names and key names. A dialog message is a sentence. Raised error is lower-case fragment with its place in front.
**W2** Bad value reads `x must be ..., got value`; wrong type `expected a Note, got value`; only value after `got` *may* keep its repr. List choices only for fixed set (`expected one of: AX, BX, CX, DX`), joined with commas.
**W3** Message shows a name in parentheses, `no pattern called (tune)`, never in quotes.
**W4** Text says `integer`, `true or false`, `directory`, `scale type`, `clip`, `export`, `cannot`, `such as 1/8` (never `like`). Empty field shows `(none)`; sentence says `no scale`. A count is a number.
**W5** Text is formal, exact and as short as it can be while obvious; never chatty, never repeating a title in caption, never leaning on assumed knowledge ("usual", "go back to"). Choice reads the plainest way a person says it ("only this section", "going forward"). Mockups and proposed wording follow the same rules.
**W6** Text never addresses reader; place or value is shown as label and what it is: `config file: ~/.llamatron/settings.yml`. Text also follows N4.
**W8** Choice's or value's name puts its description before the noun as hyphenated compound modifier (`one-bar fill`, `octave below`), its unit singular (`two-beat fill`); never starts with article.

**Settings pages.**
**SP1** Up and Down pick a field, `[` and `]` step its value, ENTER types or chooses, `Bksp` clears. Left and Right never step a value: they only move along a row of cells, buttons or tabs. Buttons are reached with Down. In a one-row editor, Up and Down also step. Value with own list of choices opens a picker with a letter. Gate is stepped or typed, never doubled or halved.
**SP2** `Bksp`'s legend says what field then shows: `from song` (or scene, pattern, instrument), `(none)`, or default itself (`127`); `clear` only where field then shows nothing.
**SP3** In a tab box, Left and Right go to nearest field by line in next column (shorter column's last), stopping at sides; Up and Down keep to a column. Up at column's head goes to tabs; Down at its foot to footer under row, or out of box. Up from under box comes in at foot of its first column.
**SP4** Tab box shows its columns in one row, never wrapped. Wider than its room: it shows as many columns as fit, cursor's always included, scrolls sideways as Left and Right move on, and says in dim text in its bottom edge how many are hidden each side (`└─ ◀ 1 more ──── 3 more ▶ ─┘`). Table's row that says what it does says it in that edge while cursor is on it. One blank line stands between box and buttons under it.
**SP5** Tab box has its tallest tab's height, so changing tab never moves what is under it. Taller than its room: cut to fit, never below three rows, its bottom edge always drawn, its rows scrolling to keep cursor's in sight, edge saying in dim text how many rows are hidden above and below.
**SP6** Table's cells carry no padding: a value, ` ▾` after picker's value, one space apart. Each column has the room of its heading or widest possible value, every choice included, so columns never move.
**SP7** Blank line stands above the first setting, after a starting Name, and above the first section. With a tab box, Name stands at top of the first tab, rename offered there; list every tab acts on, such as clip page's Patterns, stays above box. Labels take width of longest field, shown or not.
**SP8** Settings page groups its fields in tabs and columns. Accordion sections *may* stay only on long scrolling pages of rows: `+ Name` closed, `- Name` open, toggled by Space or ENTER, jumped between with PgUp and PgDn, closed until opened, remembered by name for session, showing `(set)` when closed with value inside.
**SP9** Action rows are buttons one blank line below settings, each drawn as its key reversed and its name, in one row where they fit, otherwise one per line in brackets, reached with Up and Down. Button deep in page *may* have no key; only what is pressed often *should* keep a letter.
**SP10** Field taking its value from above shows value and its source: `A Minor (from scene)`. Its values are one list in order, value from above marked (`middle (from genre)`) and first in its picker; picking it gives the field back to the level above; value identical in effect is left out. Percentage of song's tempo never adds mark.
**SP11** Field whose ENTER opens a picker shows a dim `▾` after its value.
**SP12** On built-in synths' pages, every continuous number with fixed range is horizontal gauge, stepped with `[` and `]`, typed with ENTER; a count or a CC's number stays a plain number. A share shows 0 to 100 percent, its gauge stepping by 5%, value between steps moving to next step pressed; stored value keeps whole-percent precision, and sound reads it smoothly.
**SP13** Row of tabs sets unlike groups apart with one-cell gap, tabs' tops and names breaking there, box's top edge running on under it. Left, Right, PgUp and PgDn step across gap as if it weren't there.

**Pickers and windows.**
**PK1** Picker sorts its entries by name, ignoring case; stepping a field goes in the same order; entries that are not names (`(none)`, `off`) come first, in fixed order. Fixed set with own order (step sizes, directions, export kinds) keeps it. Every Mode field lists its choices by shown name; test holds every part's Mode in that order.
**PK2** List's first heading says what choosing picks (`SELECT PATTERN`), never `NAME`.
**PK3** Picker opens on current choice, and leaves out a choice that would mean nothing.
**PK4** Picker searches as a person types, showing `search: ba`: Bksp erases, Tab completes as far as all matches agree, ENTER picks, ESC cancels.
**PK5** Name is at most 30 characters, list keeping 30 cells for names; longer name from older file stays, cut with ellipsis.
**PK6** Flyout (box a dialog draws over itself for row drawn as button, `[ Common ]`) is used for second level; dialog never opens over dialog. Flyout is as large as its dialog, two cells down and right; chosen row shows its choice after `▸`; Space or ENTER opens it, Up and Down move, ENTER picks, ESC or Left closes it unchanged.
**PK7** Stacked windows cascade down and right, each leaving a blank line above its bottom edge. An Inset Window (read-only, over a page) closes with its key or ESC; its keys are in page's legend.

**Names the tracker makes.**
**NM1** Lowercase, underscores for spaces (`c_major`); note's name inside scale's name keeps its capital (`F#_harmonic_minor`).
**NM2** New thing: its kind's word, dash, one more than highest number in use (`pattern-1`).
**NM3** A copy counts up: `foo` gives `foo-2`, never `foo-1`; name ending in number counts up keeping its joiner (`bass-2` to `bass-3`, `name1` to `name2`, `bass 2` to `bass 3`), never a number after number.
**NM4** Names are compared without regard to case and kept as typed; name counts as taken when it could be confused with existing one; file holding both spellings still opens; existing names stay as written.
**NM5** Model's naming (`src/model/src/objects/naming.rs`) makes all names of NM1–4.

**Drawing.**
**DR1** Only its widget *may* draw a setting line, row of cells, table row, heading, tab box, button row, list row, picker's list, dialog's frame, legend, step grid, frame or rule, or search. Page says what to show; it never pads, centers, measures or cuts text, or writes a box character, outside widget.
**DR2** (checked: `check-page-drawing`) Width is measured in terminal cells by the one cell-width function, never by count of characters or format width.
**DR3** Every box character comes from junction function, frame or grid builder, never chosen by hand; a joint has the right arms and breaks neither line. Check every crossing by rendering it before user sees it.
**DR4** A body no standard widget shows (Arrange's grid, pattern editor's grids, main screen, visualizers, title card) is widget of its own: given its area, drawing through shared canvas, frame and viewport, reporting where each thing that takes the cursor is drawn.
**DR5** Propose a new widget, or kind of one, before building it, with a drawing, the nearest existing widget and why it can't grow to it; build it with unit tests of its widths and joints before page uses it. Two near-copies make a widget: move the first into shared widget, never copy it.
**DR6** Page draws only inside its area, never reading height of screen, header or legend. Drawing stores nothing the keys read; the layout works out what the keys need and keeps it until width or what is shown changes.
**DR7** (checked: layout tests) Every page passes layout tests (T21) and fits 80x24; failing page is fixed, never exempted without the user's yes.
**DR8** Tracker draws with bold, dim, reverse video, box characters and cursor's `❯`, because terminal backgrounds differ; color only where user asks. Cursor's mark and list's chosen value are azure, `rgb(30,120,230)`, from theme table's cursor role. Double-lined box is never bold; what it holds *may* be (`drawing::Style::SELECTED_EDGE`).
**DR9** Page's live drawing moves at calm rate, nothing strobing or flashing; drawing of what a module or envelope is doing waits until user agrees a rate.
**DR11** Every page and dialog is built only from standard widgets (`WIDGET_MODEL.md` in the designs folder), taking what it shows from objects' descriptions (OB5, OB10, OB11), never building a field, list or button by hand. Each widget is one type in own file under the one widget trait; it measures, draws, handles own keys and reports its value and cursor; bigger widget holds smaller ones, never copies them. Move every existing page onto widgets; build every new page on them from its first line. For all new work, take the first that fits: an existing widget as it is; existing widget extended so every page gains it; new widget proposed as DR5 says. Control bound to setting declares nothing beyond setting; only a control that does something else says what it does. Page is tree of widgets; it holds no function deciding what a key does to field.
**DR12** Widget names what each piece it draws is (label, value, heading, box edge, refusal, key); the one theme table gives each role its style.

## 8. Principles

*Shoulds* only; they decide a close call (PRE3).
**PR1** Prefer buttons and on-screen choices to remembered keys (U1, K8, SP10, SP11). Choose the least surprising behavior, judged musically and against familiar apps.
**PR2** Prefer the way program already works to new way (U1, U2).
**PR4** Judge a demo first as music people enjoy and learn from (BLD2).
**PR6** Choose the default that sounds good untouched and the option that keeps the plain case plain (U4).
**PR7** Put a value where a musician moving notes would expect it to go with them (S23).
**PR8** Prefer work done only when needed and as late as possible (P5). In synthesis, spend headroom on sound (SY7).
**PR9** Where a design question has a musical answer, recommend the least surprising musical result (UND6), because a detail of render's timing reaches the choices the pages offer.

## 9. Rules About the Rules

**RW1** A rule is one or more full sentences or tight clauses on one line under its id, never a bare list of phrases.
**RW2** Reading convention at top holds for every rule: a MUST unless marked *should* or *may*, except a sentence that only states a fact or reason; no actor named means Claude; any other actor (page, test, function) is named.
**RW3** Shortened or reworded rule keeps its meaning and strength, and still meets RW1 and RW2.
**RW4** Rules of a group stand in id order: by prefix in the order the group first uses it, then by number (A10 follows A9). New rule goes in its place by id, never at end or beside a related rule.
**RW5** Every rule here is user's; choice of Claude's says "Claude's choice". Never change, weaken or add an exception to a MUST without the user's yes; ask before changing any other rule.
**RW6** A rule says how Claude works, or a convention every page, part and file follows. Never write what one feature does as rule: its code, its tests and documents hold that.
**RW7** Correction of how Claude works is lasting instruction: discuss it, then write it into this file, in section and group of its subject, as plain statement without dates or quotations; never only into memory.
**RW8** Never file or draft bug reports or feedback on user's behalf; learn from what user says by writing it into rules.
**RW9** Id is never given to another rule; retired id stays retired.
**RW10** (checked: `development/scripts/check_repository.sh`) A rule, note or document names a path of the repository in full from the top folder (`src/synthesis/src/dsp/`), never in a short form a reader must guess, such as that folder's last name alone. A name meant for every such file or folder (a crate's `tests/` folder, each crate's `clippy.toml`) *may* stand alone.
