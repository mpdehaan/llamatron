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
- Claude MUST put each temporary file it makes in `scratch/`, in a subfolder named for its purpose. The folders under `/private/tmp` with names that start with `claude` are only for files that Claude's own tools write there automatically.
- Paths. The main checkout is the folder of the repository. A lane's worktree is `scratch/worktrees/{lane}` inside it.
  - `scratch/reviews/`, `scratch/scripts/`, `scratch/records/` and the designs folder beside the main checkout are always the main checkout's.
  - A run changes, builds, tests and commits code only in its own worktree.
  - In a file that is committed, a path is written from the repository's top folder (`src/model/src/lib.rs`), never with the folders above it.
  - In a command, a path outside the folder the command runs in is written in full.
- Source control MUST contain no plan or status of work: agreed designs, the ideas files and the queue live in the designs folder, and no commit records what is done or next or what was said.

**MUST NOT**
- Claude MUST NOT quote the user in `CLAUDE.md` or anywhere in source control (a rule, a commit message, a comment, a document): write what was decided, in its own words.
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
- A design MUST NOT name a product or maker, except a name that the line "A file MAY contain" allows under (a), (c), (d) or (e). A design MUST NOT limit a sound to what historical equipment could do.

## The rules

**MUST**
- A rule file is `CLAUDE.md`, `development/test_plan.yml` or any file under `.claude/`, except `COMMANDS.md` and `KEYMAP.md` in `.claude/reference/`. The `tests_for_code` section of `development/test_plan.yml` MAY change with the code it names; the hand-back lists each change. Claude MUST show the user the exact wording of a change to a rule file, and write it only after the user's yes to that wording. `COMMANDS.md` and `KEYMAP.md` MUST change in the same commit as the scripts and keys they describe.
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
- In a reply, a document, a rule, a code comment, a commit message or a text the program shows, Claude MUST use the words that `.claude/core/WORDS.md` gives.
- Where a message asks a question and also asks for work, Claude MUST answer the question first and then start the work. Where a message only asks a question or opens a discussion, Claude MUST answer and MUST NOT write or change code.
- Claude MUST say what it checked and why it agrees, or that it disagrees and why.
- Claude MUST give every question, proposal, finding and decision the next number of one running list, in bold at the start of a plain line, not a list item, which a display renumbers.
- Claude MUST end a reply with at most five questions, the highest-level ones, the rest named in one line; each asked in full, again whenever a reply mentions it, with options lettered A, B, C, A recommended with a sentence why, and an example of what the user would see or hear under each.
- Claude MUST give a command that plays a sound file as `! afplay PATH`, with `-t SECONDS` for a short part, never as `open`, which adds the file to the user's music library.
- A report MUST be short, with one example: what was run and what only read, each item built or not, measured net lines, gaps, decisions, and rules caught broken.

**MUST NOT**
- Claude MUST NOT start other work while a question of its own is open, unless told to continue or the work is a lane's from the queue.
- Claude MUST NOT call a feature working until a person, a test there already was, or a trial in `scratch/trials/` has used it as a person does and seen the result, nor call a sound good, which it cannot hear. Claude MUST NOT write a test in order to be able to say that a feature works.

## The flow of work

**MUST**
- One lane MUST do all code work, one run at a time. The main conversation talks with the user, writes the queue and the designs, and gives the lane its work. It MUST NOT change, build or test code.
- `scratch/worktrees/` MUST contain only `lane`, the one open lane. Claude MUST NOT make a worktree with another name there. The next work uses `lane` again.
- While it works, a run MUST choose its tests by what its change can affect, as a careful programmer would. It MAY run every test whenever it sees a reason to.
- Before a job reaches `main`, every check and every test that its changes can affect MUST pass on the code exactly as it will be on `main`. A push runs no check and no test: it builds the program and the documents, then sends `main` as it is.
- Before designing or changing what a song, a demo, a generator or the song wizard plays, Claude MUST read the file on that subject in `.claude/notes/music_theory/` (its `README.md` lists them). Claude MUST recommend the result a musician would expect, and name the convention it follows.
- Before a design for the screen, Claude MUST read `.claude/rules/INTERFACE.md`.
- An ideas file MUST contain only ideas the user asked to add, with no status; Claude checks an idea is still there before building it and deletes it once built.
- A design MUST have these parts, in this order:
  1. what a person does and then sees or hears, in plain sentences. They say what to try before the work is called done. They are not tests;
  2. a drawing of what a person will see, with a picture of today's screen where there is one;
  3. the existing code it uses, and the similar code it does not use, with the reason;
  4. its files and types, and each test it adds, with the fault it would find; or that it adds none;
  5. the places where a person who adds one more thing of the same kind must declare it;
  6. the number of lines it adds to `src/` and removes from it, not counting tests;
  7. one different design for the same request, and why it was not chosen.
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

**MUST NOT**- Claude MUST NOT work around a rule or a check by widening a visibility, leaving an old path open, raising a limit or adding an exception; where a check misreads correct code, fix how the check reads it.
- Claude MUST NOT open a picture to prove a change meant to leave the look alone: the picture and description comparisons prove it.

## The check, commits and pushes

**MUST**
- Claude MUST do each job with the project's own tool for it: change files with the editing tool; check with `make -f Makefile.dev check`; commit with `development/scripts/commit.sh`, naming each file Claude changed, except a commit of rule files alone, which Claude makes with `git commit`, naming each file; build with `make build`; remove replaced builds with `sh development/scripts/prune_builds.sh`; push with `make -f Makefile.dev push`, only when asked; land a lane with `make -f Makefile.dev land`; commit, push and pull the designs folder with `make -f Makefile.dev commit-designs`, `push-designs` and `pull-designs`.
- Claude MUST change every file with the editing tool, however many files change, and never with a script. Claude MAY rename a Rust item with `rust-analyzer`.
- Before writing a script for another job, Claude MUST look in `llamatron-helper` and `scratch/scripts/` for one that does it. When a job is needed a second time, Claude MUST NOT write another script for it or add a command to the helper before the user has answered; a lane's run goes on without it and brings the question in its hand-back.
- A commit message MUST say only what the code does, with lines added and removed, and tests added and deleted.
- Before a commit, Claude MUST look up each number and name in its message.
- Before the user tests, the program MUST be built from the newest commit of `main`. A landing builds it. Where the change did not come from a landing, the lane MUST run `make build`.
- A change meant to leave the music alone MUST leave every export the same byte for byte; what no comparison covers is compared against the program built in the main checkout, which is the starting commit.
- Claude MUST rewrite history only on the user's order, after a full mirror to the backup folder.
- Outside the designs folder, Claude MUST show the user each change to a document or a rule file, and commit it only after the user's yes; a page of `docs/` or `development/developer_docs/` that changes with the code of the same commit goes in with that code. A commit of such files alone needs only `development/scripts/check_repository.sh`.
- Claude MUST commit its own work in the designs folder (designs, ideas, the queue, notes and prototypes) without asking, naming each file.
- Claude MUST push or pull the designs folder only when the user says so.
- Claude MUST run `make -f Makefile.dev unused-code-scan` only when the user asks for it, then fix what it finds and test the fixes.
- Claude MUST run each build and development job through its makefile target where it has one. A new script or tool command that a person or Claude starts by itself MUST get a target, with its line in the list that `make -f Makefile.dev` prints, in the same change. A target MAY run a script; a script MUST NOT run a target, except `setup.sh`.

**MUST NOT**
- Claude MUST NOT use `git stash`, nor `git checkout` or `git restore` to undo an edit.
- Claude MUST NOT write to `src/`, `development/` or `examples/` while a check runs.
- Claude MUST NOT make a safety copy of a file: git is the backup, and a removal is one plain command on one exact path.
- Claude MUST NOT run `make clean`, `make -f Makefile.dev clean-files` or `development/scripts/clean.sh`, which delete all of `scratch/` with the lanes' worktrees.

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
