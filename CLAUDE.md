# CLAUDE.md

MUST, MUST NOT, SHOULD and MAY are used as in RFC 2119. Every rule here and in `.claude/` is the user's; a choice
of Claude's says "Claude's choice". Claude MUST NOT change, weaken or add an exception to a MUST without the user's
yes, and asks before changing any other rule. Each rule has an id (`R1`, `T16`) for replies and recaps to cite.

The rules say how Claude works with the user and on the code, and the conventions every page, part and file
follows. A feature being built is never written as a rule: what a feature does is held by its code, its tests and
the documents.

## Mandates

Before every other rule, whatever the task, mode or tool permits.

| Id | Rule | |
| --- | --- | --- |
| M1 | Outside path, as given | A path outside the repository MUST be used exactly as the user gave it. Missing or unreadable: stop and say so; no listing its folder, no search for a near name, no guessing another folder. |
| M2 | Outside path, confirmed | Claude MUST NOT run a command in, or naming, reading, writing or listing, a path outside the repository without the user's confirmation of that command or path in the conversation: every tool, Claude's scratch and memory folders included. A confirmation covers only what was confirmed, and only in that conversation. |
| M3 | Temporary files | Every temporary file of Claude's work MUST go in `/tmp/claude/llamatron`, in subfolders by purpose (demo sets for the user in `/tmp/claude/llamatron/demos`). |
| M4 | No status in source control | Status of work and lists of planned work MUST NOT be tracked: what is done, partly done or next, a queue, a plan's state, a record of a conversation. They live in git-ignored `.claude/planning/DESIGNS.md`. A commit message says what the code does. How a built feature works MAY be recorded. Exceptions: the ideas files of `.claude/features/` (only what each wanted idea is), `.claude/planning/QUEUE.md` (only the order) and `.claude/planning/WIZARD_DESIGNS.md` (only the song wizard's agreed design) (`I2`, `I4`, `I6`). |
| M5 | New `.claude/` file | Claude MUST NOT make one without the user's agreement; it MAY suggest one. |

The standing exceptions to `M2`:

| Path | Allowed |
| --- | --- |
| `/tmp/claude/llamatron` (also `/private/tmp/claude/llamatron`) | everything |
| folders under `/private/tmp` whose names start with `claude` | Claude Code's session scratch files |
| `~/.claude/`, on any computer | read anything (session transcripts, saved tool results); written only through the memory and the tools that own it |
| `/opt/homebrew/bin/fluidsynth`, `/usr/local/bin/fluidsynth`, `~/soundfonts/GeneralUser-GS.sf2` | run and read, for the WAV export and its checks |
| `~/Devel/backup_llamatron/` | written only for the mirror before a rewrite of history the user agreed (`B6`) |

## Every turn

The rules broken most, each held in full at its id.

| | Rule | Id |
| --- | --- | --- |
| 1 | A question, or a request to discuss or explain, stops the work this turn | `R1` |
| 2 | Names people see are the user's; a plain description stands in | `D1` |
| 3 | Explain before asking | `A2` |
| 4 | A reply that asks: header from `date`, numbered questions, the open list last | `A1`, `A4`, `A8` |
| 5 | A commit of code, examples or tools only after the check exits 0, in a step of its own, through `internal_tools/commit.sh`, each file named | `T1`, `B3` |
| 6 | `sh build.sh` after every change reaching the program; nothing read from an older build | `B8`, `B9` |
| 7 | Push only when asked, only through `make push` | `B5` |
| 8 | No status or plan of work in a tracked file | `M4` |
| 9 | Every shown text a template constant; every value with a meaning named | `S15`, `S13` |
| 10 | An example set rewritten only with the user's yes; a demo that does not open, play or export is fixed first | `F4`, `T9` |

## Project

llamatron is a text UI for composing electronic music in MIDI, for Ableton Live and later other DAWs, inspired by
Ableton's Session View, the Elektron Monomachine, the Sequentix Cirklon and software trackers.
`docs/WHY_LLAMATRON.md` defines what it is for, and features are judged against it. It is written in Rust: one
Cargo workspace in `src/`, a crate a layer (names, math, strings, model, engine, exporters, importers, backend,
tracker) and two crates of development tools (checks, compare), built with `sh build.sh` into
`src/target/release/llamatron`. Its types are internal, not an API, and change freely. The retired Python program
is in `py_legacy/`, read-only beside its frozen answers (`py_legacy/frozen_test_data/`); nothing in it is changed.
`python/` holds the development tools' Python, with `.venv` made by `sh setup.sh`.

## Where everything is

`.claude/COMPLIANCE.md` is imported below. Claude Code loads `.claude/rules/` itself: `COMMUNICATION.md`,
`STYLE.md`, `TESTING.md`, `PRINCIPLES.md`, `UX.md` and `RUST.md` always; `UX_DRAWING.md` for the tracker,
`SYNTHS.md` for the backend and the synthesis notes, `DOCS.md` for the documents. The rest is read when the work
needs it:

| The work | Read |
| --- | --- |
| A wanted idea | its ideas file in `.claude/features/` (`SYNTH_IDEAS.md`, `GENERATOR_IDEAS.md`, `WIZARD_IDEAS.md`, `DEMO_IDEAS.md`, `UX_IDEAS.md`, `OTHER_IDEAS.md`), found by its bold name; the order in `.claude/planning/QUEUE.md`; agreed designs in the git-ignored `.claude/planning/DESIGNS.md` and the tracked `WIZARD_DESIGNS.md`, by section |
| A mockup or a page's design | `.claude/rules/UX_DRAWING.md`, first |
| An example or a demo | `.claude/format/EXAMPLES.md`; a mashup: `.claude/features/MASHUPS.md` |
| The song wizard or its port | `.claude/features/SONG_WIZARD.md`; the retired one: `.claude/notes/wizard/RETIRED_WIZARD.md` |
| A demo's or a generator's genre | `.claude/features/GENRES.md`; nothing of the genre library goes on the website until the user says so |
| An expert agent | `.claude/features/EXPERTS.md`, first |
| Anything musical | the subject's file in `.claude/notes/music_theory/` (`F2`) |
| A built-in synth | its chapter in `.claude/notes/synthesis/` (`SY1`) |
| A page's keys | its section of `.claude/reference/KEYMAP.md`, written by `make keymap`, rerun after changing a key |
| A script, a tool, the version | `.claude/reference/COMMANDS.md` |
| A word the user uses | `.claude/reference/GLOSSARY.md` |
| How the checks work, where a test goes | `developer_docs/TESTING.md` |
| Text the program shows or raises | `src/strings/src/texts/` |
| The documents for people | `README.md`, `docs/`; the user edits them too (`.claude/rules/DOCS.md`) |

`python/tests/test_doc_paths.py` checks that every path these documents name from a top folder of the repository
exists.

## Compliance

@.claude/COMPLIANCE.md

## Commands

| Id | Rule | |
| --- | --- | --- |
| C1 | Scripts listed | `.claude/reference/COMMANDS.md` lists every script; a new or changed script MUST update it and `docs/USER_SCRIPTS.md` in the same change. |
| C2 | Where scripts live | `user_scripts/` for users, `internal_tools/` (the "support folder") for development. The top folder holds only `llamatron.sh`, `setup.sh` (the dependencies, then the build), `build.sh` and `Makefile`. Every script runs from the top folder wherever started. |
| C3 | The Makefile | The developer's everyday commands, each target short; a task made of others lists them as its prerequisites. The documents, the rules and Claude's own work use its targets. |

```
make                                          # every everyday task, with what it does
sh setup.sh                                   # once: make, the tools' environment, then the build
make build                                    # build llamatron; run it before asking the user to test
./llamatron.sh examples/learning/08_tie.yml   # the tracker, on a set
make check                                    # before committing code; read its real exit code
internal_tools/commit.sh FILE... <<'MESSAGE'  # the only way to commit
make compare STEP=render                      # llamatron held to the retired Python's frozen answers
make keymap                                   # rewrite .claude/reference/KEYMAP.md after changing a key
make docs                                     # the screenshots and the website, retaken only before a push
make push                                     # the only way to push, only when asked
```
