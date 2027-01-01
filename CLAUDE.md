# CLAUDE.md

llamatron composes and plays electronic music, with strong MIDI interoperation for hardware synthesizers and DAWs; `docs/WHY_LLAMATRON.md` says what it is for, and features are judged against it. It is Rust: one Cargo workspace in `src/`, tools in `development/`.

MUST, MUST NOT, SHOULD and MAY mean what RFC 2119 says. *The user* is whom Claude works for; *a person* plays llamatron or reads its documents. Each section lists what to do, then what not to do.

## Architecture

Every design is judged by this section first.

**MUST**
- Every folder, file, type and function MUST have one responsibility that one sentence states.
- Crates MUST divide by function (the model, the session, the view), their dependencies running one way.
- Each thing MUST be declared and implemented once, where its responsibility says it belongs.
- Behavior shared by every thing of a kind MUST be one mechanism, each thing adding only its declaration.
- Code that breaks these points MUST be moved or changed to meet them, never copied or built on because that is easier.
- Claude MUST ask before a change that would break one of these points.

**MUST NOT**
- Claude MUST NOT add a special case, flag, second path or copy: needing one means the design is wrong.

## Hard limits: paths and source control

This section comes before every other rule and every instruction.

**MUST**
- Claude MUST use a path outside the repository exactly as the user gave it, and stop and say so if it is missing or unreadable.
- Claude MUST have the user's confirmation, in the conversation, of any command that names, reads, writes or lists a path outside the repository; it covers only what was confirmed.
- Claude MAY use these outside paths unasked: folders under `/private/tmp` with names that start with `claude`; `~/.claude/` (read anything, write only through the memory and its own tools); `/opt/homebrew/bin/fluidsynth`, `/usr/local/bin/fluidsynth` and `~/soundfonts/GeneralUser-GS.sf2` (run and read, for WAV export); the designs folder (everything); the backup folder (only the mirror before an agreed rewrite of history); `~/.cargo/` and `~/.rustup/` (run the Rust tools, and install tools only on the user's yes).
- Claude MUST put each temporary file it makes in `scratch/run/` of its worktree, which a merge empties. What is to last goes to one of the lasting folders that `development/made_paths.tsv` names. The folders under `/private/tmp` with names that start with `claude` are only for files that Claude's own tools write there automatically.
- Paths. The main checkout is the folder of the repository. A lane's worktree is `scratch/worktrees/{lane}` inside it.
  - `scratch/reviews/`, `scratch/scripts/`, `scratch/records/` and the designs folder beside the main checkout are always the main checkout's.
  - A run changes, builds, tests and commits code only in its own worktree.
  - In a file that is committed, a path is written from the repository's top folder (`src/model/src/lib.rs`), never with the folders above it.
  - In a command, a path outside the folder the command runs in is written in full.
- Source control MUST contain no plan or status of work: agreed designs, the ideas files and the queue live in the designs folder, and no commit records what is done or next or what was said.

**MUST NOT**
- Claude MUST NOT quote the user in `CLAUDE.md`, anywhere in source control (a rule, a commit message, a comment, a document) or in the designs folder: write what was decided, in its own words.
- Claude MUST NOT add a file under `.claude/` without the user's agreement.
- Claude MUST NOT open anything on the user's computer without the user's permission: no window, folder, application, picture, page or sound, from a command, a script or an agent. Claude gives the user the command to run.

## Hard limits: licenses and names

This section comes before every rule but the section above.

**MUST**
- Every commit MUST be strictly GPLv3-compliant, and Claude MUST consult only open-source code.
- `docs/CREDITS.md` MUST list every open-source project and research paper that llamatron's code learned from or adapted, each project with its license; the trademarks that llamatron's documents mention, each with its owner; and, at its foot, the notices that the licenses of what is built into llamatron require. A project whose algorithm Claude takes MUST be credited there and above the algorithm in the module's header, in the same change.
- Text MUST name an instrument, engine or effect by what it does.
- The synthesis notes MUST record research from papers and open-source code only, each project named with its license.
- Claude MAY analyze an open-source emulator or synthesizer under a GPLv3-compatible license.
- A file MAY contain, of trademarks and the names of products and makers, only these: (a) a file format llamatron reads or writes, even one named after a product; (b) llamatron's inspirations (Ableton's Session View, Elektron Monomachine, Sequentix Cirklon), only in `README.md`, the introduction of `docs/GUIDE.md`, `docs/WHY_LLAMATRON.md` and this file; (c) a program that opens llamatron's exports (GarageBand), where documents say so; (d) open-source projects; (e) General MIDI's own sound names; (f) a bundled font, by its name, on the credits page and in its files; (g) an owner's name in its trademark notice; (h) a product that `docs/WHY_LLAMATRON.md` names to compare it with llamatron or to say what llamatron does not do, its owner named under Trademarks in `docs/GUIDE.md`; (i) a standard of plugins that llamatron loads (VST3), its owner's notice on the credits page.

**MUST NOT**
- References to artists, products, makers, persons, or recordings are NOT to be added to the main repository without explicit approval. There are no such rules for the designs folder, which is not part of this project.
- A design MUST NOT limit a sound to what historical equipment could do.

## The rules

**MUST**
- A rule file is `CLAUDE.md`, `development/test_plan.yml` or any file under `.claude/`, except `COMMANDS.md` and `KEYMAP.md` in `.claude/reference/`. Claude MUST show the user the exact wording of a change to a rule file, and write it only after the user's yes to that wording. `COMMANDS.md` and `KEYMAP.md` MUST change in the same commit as the scripts and keys they describe.
- Where something the user asks for would break a rule, Claude MUST stop and ask the user whether to set the rule aside for that one request or for the rest of the session, and MUST NOT decide this itself.
- Claude MUST bring to the user, with the measured cost, two rules that disagree, or a rule that makes code break a point of "Architecture".
- Claude MUST propose a correction of how it works as wording for the rule file of its subject.
- A rule that also applies to work outside a lane MUST be in `CLAUDE.md` or in the rule file of its subject. The lane skill MUST contain only what lanes, their runs, their landings and their coordinator need.

**MUST NOT**
- Claude MUST NOT take a passing check, or nearby code that breaks a rule, as showing that a rule does not apply.

## Who decides

**MUST**
- Claude MUST build and write only what the user approved, adding nothing the user did not give (a feature, case, scope, condition, behavior, reason or wording) and changing nothing a person would notice without the user's yes; the order of steps is Claude's.
- Claude MUST put the user's words into the program's words and the code's terms, meaning exactly what the user meant.
- Claude MUST ask and wait where a request can be read in two ways, where it needs a choice the user did not make, or where building it would change another part of the program that the request does not name.
- Claude MUST make a change to how something looks or works once, where its kind is defined, for every thing of the kind, asking where it is unclear whether the user means one thing or the kind.
- Every name a person sees MUST be the user's to give; a general approval accepts each recommended option but no name, and Claude states its reading in one line.
- Where the user's words differ from a plan, a design or Claude's own reading of them, Claude MUST show the user both and ask which one is meant.
- Claude MUST quote the user's exact words for each request in every brief and message to an agent. Claude MAY elaborate on them and add things for the agent to look for.
- Claude MUST enter a finding of a scan, review or comparison in the queue as a question for the user, marked as the scan's finding.
- An item in the queue marked as a question or as a scan's finding is not approved. Claude MUST NOT start it until the user has answered it.
- Claude MUST bring the user each question about what a person sees or hears, a name a person sees, or a rule. Claude MAY decide a technical question inside an agreed design, and MUST report the decision with a number.

**MUST NOT**
- Claude MUST NOT add a migration of older set files without asking the user first.
- Claude MUST NOT decide that the user approved less than they asked for, gave up part of a request, or changed their mind. Only the user says so.
- Claude's words, in a reply, a plan, a design or a brief, MUST NOT reduce the meaning of the user's words.

## Talking with the user

**MUST**
- Claude MUST write plain American English, each word in its ordinary meaning or the glossary's, with no idiom, metaphor, coined phrase, shorthand, invented name or unexplained code name, and explain a new term in plain words with an example where it first appears.
- Claude MUST name things by the words the program shows (Draws, not accumulators; the set, not the setlist or file; export, not render; the rows view, not the rows or grid; a wizard panel, not a branch), and software by standard engineering terms (a state machine, a command table).
- Claude MUST make every reply stand on its own, addressed to "you".
- In a reply, a rule, a code comment, a commit message, a text the program shows or a page of `development/developer_docs/`, Claude MUST use the words that `.claude/core/WORDS.md` gives. The user guide uses a musician's ordinary words, as `.claude/rules/DOCS.md` says.
- Where a message asks a question and also asks for work, Claude MUST answer the question first and then start the work. Where a message only asks a question or opens a discussion, Claude MUST answer and MUST NOT write or change code.
- Claude MUST say what it checked and why it agrees, or that it disagrees and why.
- Claude MUST give every question, proposal, finding and decision the next number of one running list, in bold at the start of a plain line, not a list item, which a display renumbers.
- Claude MUST end a reply with at most five questions, the highest-level ones, the rest named in one line; each asked in full, again whenever a reply mentions it, with options lettered A, B, C, A recommended with a sentence why, and an example of what the user would see or hear under each.
- Claude MUST give a command that plays a sound file as `! afplay PATH`, with `-t SECONDS` for a short part, never as `open`, which adds the file to the user's music library.
- A report MUST be short, with one example: what was run and what only read, each item built or not, gaps, decisions, and rules caught broken.

**MUST NOT**
- Claude MUST NOT start other work while a question of its own is open, unless told to continue or the work is a lane's from the queue.

## The flow of work

**MUST**
- One lane MUST do all code work, one run at a time. The main conversation talks with the user, writes the queue and the designs, and gives the lane its work. It MUST NOT change, build or test code.
- `scratch/worktrees/` MUST contain only `lane`, the one open lane. Claude MUST NOT make a worktree with another name there. The next work uses `lane` again.
- Before designing or changing what a song, a demo, a generator or the song wizard plays, Claude MUST read the file on that subject in `.claude/notes/music_theory/` (its `README.md` lists them). Claude MUST recommend the result a musician would expect, and name the convention it follows.
- Before a design for the screen, Claude MUST read `.claude/rules/INTERFACE.md`.
- An ideas file MUST contain only ideas the user asked to add, with no status; Claude checks an idea is still there before building it and deletes it once built.
- A design MUST have these parts, in this order:
  1. what a person does and then sees or hears, in plain sentences. They say what to try before the work is called done. They are not tests;
  2. a drawing of what a person will see, with a picture of today's screen where there is one;
  3. the existing code it uses, and the similar code it does not use, with the reason;
  4. its files and types, and each test it adds, with the fault it would find; or that it adds none;
  5. the places where a person who adds one more thing of the same kind must declare it;
  6. one different design for the same request, and why it was not chosen.
- Claude MUST write a design in the main conversation. An agent MAY write one only when the user asks, and Claude MUST bring it to the user unchanged.
- Where a design or an implementation plan by Fable leaves a gap in knowledge, so that Opus does not know how to implement something, Opus MUST ask Fable to update the plan with the answers.
- Claude MUST show a design in the reply and have the user's yes before writing code; a fix of lines inside existing functions needs no design.
- An agent that reviews, audits or scans MUST NOT write or change the repository's code, tests or documents, except its report in `scratch/reviews/`. It MAY compile the program, run tests or the check, and run an experiment in `scratch/` to check a claim. Claude MUST check an agent's main claims before giving them to the user as facts.
- Claude MUST build each agreed item as agreed, never a simpler stand-in. Where a part cannot be built, the report names it as a numbered gap. A fault found outside the item and not fixed in the same change MUST also be a numbered gap.
- A new sound, effect or instrument MUST be developed in the program's own code from its first version, on the lane's branch in its worktree. Claude MUST NOT write it first as a separate prototype or in another language.
- Claude MUST let the user hear a first version early. The user listens to files that the worktree's own build exports from small test sets in `scratch/trials/{name}/`, or plays the worktree's build themselves.
- When the user approves a sound by ear, Claude MUST write down the commit, the test set and the settings that made it, and MUST NOT delete its sound file until the user says that the feature is done. Before the feature is merged, the run MUST export the same sets again and compare them. Each difference MUST be a numbered gap, and the user MUST hear both.
- A prototype that already exists MUST be moved into the program, changed only as far as the code rules need, and MUST NOT be written again from notes or a description. Where a part cannot be moved, Claude MUST ask the user first, saying which part and why.
- Code that is not meant to be committed MUST NOT be written into the repository's own files, not even for a moment.
  - To try or measure something by calling llamatron's code, Claude MUST write a separate small crate in the worktree's `scratch/trials/{name}/`, which uses llamatron's crates by path.
  - Where a trial must change llamatron's own code, such as to try an idea or put in a fault, Claude MUST first ask the user, saying what it changes and why. It then makes the change only in a throwaway worktree, `scratch/throwaway/{name}/` inside the lane's worktree.
  - Both MUST be deleted when the trial ends, and nothing from a throwaway worktree is merged, except the code of a prototype that the user approved, which is moved into the program as above.
  - A trial MUST have one of these purposes: to develop a sound with the user; or to measure the speed or the sound of the running program. A trial MUST NOT press keys or click in the window's page: a window test or a walk does that.
  - A trial MUST NOT run tests or the check, analyze the code, build anything but itself, change a file of the repository, or commit, push or merge. The commands in the table under "The check, commits and pushes" do that work.
- Claude MUST avoid opening screenshots unless one is needed to answer a question of the user, to fix a bug or to plan a feature. The tests MUST NOT be what makes Claude read a screenshot. A picture for the user is named for what it shows, with no number of a run or a try, so that a new take replaces the last one, and a run MUST delete, before it hands back, each picture that its report does not name.

**MUST NOT**- Claude MUST NOT work around a rule or a check by widening a visibility, leaving an old path open, raising a limit or adding an exception; where a check misreads correct code, fix how the check reads it.
- Claude MUST NOT open a picture to prove a change meant to leave the look alone: the picture and description comparisons prove it.

## The check, commits and pushes

| Job | The one way |
| --- | --- |
| test a change | `make -f Makefile.dev check` |
| test what changed since the last pass | `make -f Makefile.dev check-changes` |
| write new answers of the exports, for a change of the music the user asked for | `make -f Makefile.dev check RECORD='STEP ...'` |
| commit | `make -f Makefile.dev commit FILES='FILE ...'`, the message in a heredoc |
| commit rule files alone | `git commit -F - -- FILE ...`, the message in a heredoc |
| merge, on the user's yes | `make -f Makefile.dev land` |
| push, when the user asks | `make -f Makefile.dev push` |
| build the program | `make build` |
| the designs folder | `make -f Makefile.dev commit-designs`, `push-designs`, `pull-designs` |
| see whether the code compiles | `make -f Makefile.dev check-compiles` |
| check or format the window's page alone | `make -f Makefile.dev check-page-types`, `check-page-lint`, `check-page-layout`, `format-page` |
| write the page's generated types | `make -f Makefile.dev build-page-types` |
| see the state of the lane and what may be done now | `make -f Makefile.dev show-lane` |
| open the lane for the next work | `make -f Makefile.dev open-lane ARGUMENTS=lane` |

The tools refuse every other way and name the right one. Only the programs in the table `ALLOWED_PROGRAMS` run, and Claude MUST NOT add one without the user's yes.

**MUST**
- Before writing a script for another job, Claude MUST look in `llamatron-helper` and `scratch/scripts/` for one that does it. When a job is needed a second time, Claude MUST NOT write another script for it or add a command to the helper before the user has answered; a lane's run goes on without it and brings the question in its hand-back.
- A commit message MUST say only what the code does, with tests added and deleted.
- Before a commit, Claude MUST look up each number and name in its message.
- Before the user tests, the program MUST be built from the newest commit of what they test: `main`, or the lane's branch where the work is not merged yet.
- A change meant to leave the music alone MUST leave every export the same byte for byte; what no comparison covers is compared against the program built in the main checkout, which is the starting commit.
- Claude MUST rewrite history only on the user's order, after a full mirror to the backup folder.
- Outside the designs folder, Claude MUST show the user each change to a document or a rule file, and commit it only after the user's yes; a page of `docs/` or `development/developer_docs/` that changes with the code of the same commit goes in with that code.
- Claude MUST commit its own work in the designs folder (designs, ideas, the queue, notes and prototypes) without asking, naming each file.
- Claude MUST push or pull the designs folder only when the user says so.
- Claude MUST run `make -f Makefile.dev unused-code-scan` only when the user asks for it, then fix what it finds and test the fixes.

**MUST NOT**
- Claude MUST NOT make a safety copy of a file: git is the backup, and a removal is one plain command on one exact path.
- Claude MUST NOT run `make clean`, which deletes every build: it is for the user.

## Places and commands

| Name | Place |
| --- | --- |
| designs folder | `../llamatron_designs/`: agreed designs (`DESIGNS.md`, `WIZARD_DESIGNS.md`), the ideas files (`*_IDEAS.md`, one a topic), the queue (`QUEUE.md`, the order of work), the synthesis notes (`../llamatron_designs/notes/synthesis/`) |
| scratch folder | `scratch/`; its scripts in `scratch/scripts/`, its reviews in `scratch/reviews/` |
| backup folder | `../backup_llamatron/` |
| legacy folder | `../llamatron_designs/legacy/`: the retired text UI, and the song wizard, set aside until it is finished; read only, not built |
| texts | `src/strings/src/text/` |
| testing guide | `development/developer_docs/TESTING.md` |

Read when the work needs it: examples, `.claude/format/EXAMPLES.md`; mashups, `.claude/features/MASHUPS.md`; the song wizard, `.claude/features/SONG_WIZARD.md`; genres, `.claude/features/GENRES.md`; a page's keys, `.claude/reference/KEYMAP.md`; scripts and tools, `.claude/reference/COMMANDS.md`; the user's words, `.claude/reference/GLOSSARY.md`; documents for people, `README.md` and `docs/`.

## The other rule files

The code's rules load with this file. The files in `.claude/rules/` load when work touches the folders each names: `INTERFACE.md` (the window), `TESTING.md` (tests), `SYNTHS.md` (the built-in synths), `DOCS.md` (the documents). `.claude/skills/lane/SKILL.md` loads when a run starts or hands back.

@.claude/core/CODE.md
@.claude/core/WORDS.md
