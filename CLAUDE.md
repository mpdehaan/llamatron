# CLAUDE.md

MUST, MUST NOT, SHOULD and MAY are used as in RFC 2119. Every rule here and in `.claude/` is the user's; a choice
of Claude's says "Claude's choice". Claude MUST NOT change, weaken or add an exception to a MUST without the user's
yes, and MUST ask before changing any other rule. Each rule has an id (`R1`, `T16`) for replies and recaps to cite.

The rules say how Claude works with the user and on the code, and the conventions that every page, part and file
follows. Claude MUST NOT write a feature being built as a rule: what a feature does is held by its code, its tests
and the documents.

## How a rule is written

| Id | Rule | |
| --- | --- | --- |
| RW1 | Full sentences | Every rule MUST be one or more full sentences, in a row of a table under its id and a short title. A rule MUST NOT be a list of phrases under a title. |
| RW2 | Who acts | Each sentence of a rule MUST name who or what acts (Claude, a function, a page, a test), and MUST use MUST, MUST NOT, SHOULD or MAY. A sentence that only states a fact or gives a reason MAY stand without one of those words. |
| RW3 | Rewording | When Claude shortens or rewords a rule, the rule MUST keep its meaning and its strength, and MUST still meet `RW1` and `RW2`. |
| RW4 | In order | The rows of every table of rules MUST stand in the order of their ids: by prefix in the order the table first uses it, then by number, so that `A10` follows `A9` and comes before `A11`. Claude MUST put a new rule in its place by id, and MUST NOT add it at the end or beside the rule it relates to. |

## Mandates

These rules come before every other rule, whatever the task, the mode or a tool permits.

| Id | Rule | |
| --- | --- | --- |
| M1 | Outside path, as given | Claude MUST use a path outside the repository exactly as the user gave it. Where the path is missing or unreadable, Claude MUST stop and say so. Claude MUST NOT list its folder, search for a near name or guess another folder. |
| M2 | Outside path, confirmed | Claude MUST NOT run a command in a path outside the repository, or a command that names, reads, writes or lists such a path, without the user's confirmation of that command or path in the conversation. This covers every tool, and Claude's scratch and memory folders too. A confirmation covers only what was confirmed, and only in that conversation. |
| M3 | Temporary files | Claude MUST put every temporary file of its work in `/tmp/claude/llamatron`, in subfolders by purpose (demo sets for the user in `/tmp/claude/llamatron/demos`). |
| M4 | No status in source control | Claude MUST NOT track the status of work or lists of planned work: what is done, partly done or next, a queue, a plan's state, a record of a conversation. A commit message MUST say what the code does. Claude MAY record how a built feature works. `.claude/planning/QUEUE.md` (only the order, by name) is the exception (`I4`). Designs are kept outside git (`I11`). |
| M5 | New `.claude/` file | Claude MUST NOT make a new `.claude/` file without the user's agreement. Claude MAY suggest one. |

The standing exceptions to `M2`:

| Path | Allowed |
| --- | --- |
| `/tmp/claude/llamatron` (also `/private/tmp/claude/llamatron`) | Claude MAY do everything here. |
| folders under `/private/tmp` whose names start with `claude` | Claude MAY use these for Claude Code's session scratch files. |
| `~/.claude/`, on any computer | Claude MAY read anything here (session transcripts, saved tool results). Claude MUST write here only through the memory and the tools that own it. |
| `/opt/homebrew/bin/fluidsynth`, `/usr/local/bin/fluidsynth`, `~/soundfonts/GeneralUser-GS.sf2` | Claude MAY run and read these, for the WAV export and its checks. |
| `~/Devel/llamatron_designs/` | Claude MAY read and write everything here (`I11`). |
| `~/Devel/backup_llamatron/` | Claude MUST write here only for the mirror before a rewrite of history that the user agreed (`B6`). |

## Every turn

The rules broken most. Each is given in full at its id.

| | Rule | Id |
| --- | --- | --- |
| 1 | When the user asks a question, or asks to discuss or explain, Claude MUST stop the work for that turn. | `R1` |
| 2 | Claude MUST leave names that people see to the user, and MUST use a plain description meanwhile. | `D1` |
| 3 | Claude MUST explain before it asks. | `A2` |
| 4 | A reply that asks MUST have its header from `date`, numbered questions, and the open list last. | `A1`, `A4`, `A8` |
| 5 | Claude MUST commit code, examples or tools only after the check exits 0, in a step of its own, through `development/scripts/commit.sh`, with each file named. | `T1`, `B3` |
| 6 | Claude MUST run `sh build.sh` before the user tests, before reading anything from the program, and before a push, and MUST NOT read anything from an older build. | `B8`, `B9` |
| 7 | Claude MUST push only when asked, and only through `make -f Makefile.dev push`. | `B5` |
| 8 | Claude MUST NOT put a status or a plan of work in a tracked file. | `M4` |
| 9 | Every shown text MUST be a template constant, and every value with a meaning MUST be named. | `S15`, `S13` |
| 10 | Claude MUST rewrite an example set only with the user's yes, and MUST first fix a demo that does not open, play or export. | `F4`, `T9` |
| 11 | Every setting MUST be reached through its object's getter and setter. | `OB2`, `OB6` |

## Project

llamatron is a text UI for composing electronic music in MIDI, for Ableton Live and later other DAWs, inspired by
Ableton's Session View, the Elektron Monomachine, the Sequentix Cirklon and software trackers.
`docs/WHY_LLAMATRON.md` defines what it is for, and features are judged against it. It is written in Rust: one
Cargo workspace in `src/`, a crate a layer (names, math, strings, model, music theory, song writing, engine, exporters,
importers, parts, backend, tracker), one of tests (tests) and the development tools in `development/` (checks, compare),
built
with `sh build.sh` into `src/target/release/llamatron`. Its types are internal, not an API, and change freely. The retired Python program's
frozen answers are in `development/py_legacy/frozen_test_data/`, read-only; the program itself is in git history before the commit that removed it (`git log --grep "The retired Python program's code is removed"`).
`development/python/` holds the development tools' Python, with `.venv` made by `sh setup.sh`.

## Where everything is

`.claude/COMPLIANCE.md` is imported below. Claude Code loads `.claude/rules/` itself: `COMMUNICATION.md`,
`TESTING.md`, `PRINCIPLES.md`, `UX.md` and `RUST.md` always; `UX_DRAWING.md` for the tracker,
`SYNTHS.md` for the backend and the synthesis notes, `DOCS.md` for the documents. The rest is read when the work
needs it:

| The work | Read |
| --- | --- |
| A wanted idea | its ideas file in `~/Devel/llamatron_designs/` (`SYNTH_IDEAS.md`, `GENERATOR_IDEAS.md`, `WIZARD_IDEAS.md`, `DEMO_IDEAS.md`, `UX_IDEAS.md`, `OTHER_IDEAS.md`), found by its bold name; agreed designs there in `DESIGNS.md` and `WIZARD_DESIGNS.md`, by section; the order in `.claude/planning/QUEUE.md` |
| A mockup or a page's design | `.claude/rules/UX_DRAWING.md`, first |
| An example or a demo | `.claude/format/EXAMPLES.md`; a mashup: `.claude/features/MASHUPS.md` |
| The song wizard or its port | `.claude/features/SONG_WIZARD.md`; the retired one: `.claude/notes/wizard/RETIRED_WIZARD.md` |
| A demo's or a generator's genre | `.claude/features/GENRES.md`; nothing of the genre library goes on the website until the user says so |
| An expert agent | `.claude/features/EXPERTS.md`, first |
| Anything musical | the subject's file in `.claude/notes/music_theory/` (`F2`) |
| A built-in synth | its chapter in `.claude/notes/synthesis/` (`SY1`) |
| A page's keys | its section of `.claude/reference/KEYMAP.md`, written by `make -f Makefile.dev keymap`, rerun after changing a key |
| A script, a tool, the version | `.claude/reference/COMMANDS.md` |
| A word the user uses | `.claude/reference/GLOSSARY.md` |
| How the checks work, where a test goes | `development/developer_docs/TESTING.md` |
| Text the program shows or raises | `src/strings/src/text/` |
| The documents for people | `README.md`, `docs/`; the user edits them too (`.claude/rules/DOCS.md`) |

`development/python/tests/test_doc_paths.py` checks that every path these documents name from a top folder of the repository
exists.

## Compliance

@.claude/COMPLIANCE.md

## Commands

| Id | Rule | |
| --- | --- | --- |
| C1 | Scripts listed | `.claude/reference/COMMANDS.md` MUST list every script. A change that adds or changes a script MUST update that file and `docs/USER_SCRIPTS.md` in the same change. |
| C2 | Where scripts live | A script for users MUST live in `user_scripts/`, and a script for development in `development/scripts/` (the "support folder"). The top folder MUST hold only `llamatron.sh`, `setup.sh` (the dependencies, then the build), `build.sh`, `Makefile` and `Makefile.dev`. Every script MUST run from the top folder, wherever it is started. |
| C3 | The makefiles | `Makefile` MUST hold the commands a person who plays llamatron runs: setting up, building and opening it, recording a set, and the documentation website. `Makefile.dev` MUST hold the commands of development, which Claude and the development tools run, and MUST take in `Makefile`. Each target MUST be short, and a task made of other tasks MUST list them as its prerequisites. The documents, the rules and Claude's own work MUST use the makefiles' targets, a development target as `make -f Makefile.dev TARGET`. |

```
make                                          # the targets of playing llamatron, with what each does
make -f Makefile.dev                          # every target, development's included
sh setup.sh                                   # once: make, the tools' environment, then the build
make build                                    # build llamatron; run it before asking the user to test
./llamatron.sh examples/learning/08_tie.yml   # the tracker, on a set
make -f Makefile.dev check                    # before committing code; read its real exit code
development/scripts/commit.sh FILE... <<'MESSAGE'  # the only way to commit
make -f Makefile.dev compare STEP=render      # llamatron held to the retired Python's frozen answers
make -f Makefile.dev keymap                   # rewrite .claude/reference/KEYMAP.md after changing a key
make docs                                     # the screenshots and the website, retaken only before a push
make -f Makefile.dev push                     # the only way to push, only when asked
```
