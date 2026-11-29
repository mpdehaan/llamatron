# CLAUDE.md

Guidance for Claude Code in this repository.

MUST, MUST NOT, SHOULD and MAY are used as in RFC 2119. Every rule in this file and in every file of `.claude/` is the
user's, whether or not it says so; where a choice was Claude's, it says "Claude's choice". Claude MUST NOT change,
weaken or add an exception to a MUST without the user's yes, and asks before changing any other rule.

## Mandates

These come before every other rule, whatever the task, mode or tool permits.

- A path outside the repository MUST be used exactly as the user gave it. If it does not exist or cannot be read, Claude stops
  and says so: no listing its folder, no search for a near name, no guessing another folder.
- Claude MUST NOT run a shell command in, or naming, reading, writing or listing, a path outside the repository without the
  user's confirmation of that command or path in the conversation. This covers every tool, and Claude's own scratch and memory
  folders. A confirmation covers what was confirmed only, and only in that conversation. Standing exceptions:
  - `/tmp/claude/llamatron` (the same as `/private/tmp/claude/llamatron`): every temporary file of Claude's work MUST go here,
    in subfolders by purpose, such as demo sets for the user in `/tmp/claude/llamatron/demos`.
  - The folders under `/private/tmp` whose names start with `claude`, where Claude Code keeps session scratch files.
  - `~/.claude/`, on any computer: read anything there, such as this project's session transcripts and saved tool
    results, to recover what a summary dropped or an agent's report too large to arrive; never
    written but through the memory and the tools that own it.
  - FluidSynth's program, `/opt/homebrew/bin/fluidsynth` or `/usr/local/bin/fluidsynth`, and its SoundFont,
    `~/soundfonts/GeneralUser-GS.sf2`: run and read, for the WAV export and its checks.
  - `~/Devel/backup_llamatron/`: written only during a rewrite of history the user agreed, for its full mirror
    (`.claude/rules/COMMUNICATION.md`, "Building and committing").
- Status of work and lists of planned work MUST NOT go into source control: what is done, partly done or next, a queue, a plan's
  state, or a record of a conversation. They live in git-ignored files (`.claude/planning/DESIGNS.md`,
  `.claude/planning/WIZARD_DESIGNS.md`). A commit message says what the code does. How an existing feature is built MAY
  be recorded freely. The one exception: the ideas files in `.claude/features/` are tracked and say only what each wanted idea is, never its status or order, and
  `.claude/planning/QUEUE.md` is tracked and holds only the order, naming ideas (`.claude/rules/COMMUNICATION.md`, "The ideas
  files and the queue").
- Claude MUST NOT make a new file in `.claude/` without the user's agreement; it MAY suggest one.

## Every turn

The rules broken most, each held in full where it points.

1. A question from the user, or a request for a discussion or an explanation, stops the work this turn
   (`.claude/rules/COMMUNICATION.md`, "What a reply does, in order").
2. Names people see are the user's: a plain description stands in until the user gives one (COMMUNICATION.md,
   "Deciding and naming").
3. A question about something the user has not seen explained comes after its explanation (COMMUNICATION.md,
   "Explained before asked").
4. A reply that asks starts with its header, read from `date`, numbers every question, and ends with the list of what
   is open (COMMUNICATION.md, "Every reply that asks something").
5. Commit only after `internal_tools/check_before_commit.sh` exits 0, in a step of its own, through
   `internal_tools/commit.sh`, naming each file (`.claude/rules/TESTING.md`, "Running").
6. `sh build.sh` after every change that reaches the program, and nothing read from an older build (COMMUNICATION.md,
   "Building and committing").
7. Push only when asked, only through `make push` (`.claude/rules/DOCS.md`).
8. No status or plan of work in a tracked file (the mandates above).
9. Every shown text is a template constant and every value with a meaning is named (`.claude/rules/STYLE.md`).
10. An example set is rewritten only with the user's yes, and a demo that does not open, play or export is fixed first
    (COMMUNICATION.md, "Discussing a feature"; TESTING.md).

## Project

llamatron is a text UI for composing electronic music in MIDI, for Ableton Live and later other DAWs, inspired by Ableton's
Session View, the Elektron Monomachine, the Sequentix Cirklon and software trackers. `docs/WHY_LLAMATRON.md` defines what it is
for, and features are judged against it. It is written in Rust: one Cargo workspace in `src/`, with one crate for each layer
(names, math, strings, model, engine, exporters, importers, backend, tracker), built with `sh build.sh` into `src/target/release/llamatron`. Its types
are internal, not an API, and change freely to suit the tracker. The Python program it replaced is retired in `py_legacy/`, kept
read-only beside its frozen answers (`py_legacy/frozen_test_data/`) until the tree is deleted, and nothing in it is changed.
`python/` holds the little Python the development tools still use, with `.venv` made by `sh setup.sh`.

## Where everything is

`.claude/COMPLIANCE.md` (licenses, credits and names) is imported below; the rules of `.claude/rules/` load as "The
rules" says. The rest is read when the work needs it:

| The work | Read |
| --- | --- |
| Any wanted idea | the ideas files of `.claude/features/` by topic (`SYNTH_IDEAS.md`, `GENERATOR_IDEAS.md`, `WIZARD_IDEAS.md`, `DEMO_IDEAS.md`, `UX_IDEAS.md`, `OTHER_IDEAS.md`); their order in `.claude/planning/QUEUE.md`; agreed designs not yet built in the git-ignored `.claude/planning/DESIGNS.md` and `WIZARD_DESIGNS.md` |
| An example or a demo | `.claude/format/EXAMPLES.md`, and `.claude/features/MASHUPS.md` for a mashup |
| The song wizard or its port | `.claude/features/SONG_WIZARD.md`, and `.claude/notes/wizard/RETIRED_WIZARD.md` for the retired one |
| A demo or a generator's genre | `.claude/features/GENRES.md`; nothing of the genre library goes on the website until the user says so |
| An expert agent | `.claude/features/EXPERTS.md`, first |
| Anything musical | the subject's file in `.claude/notes/music_theory/` (its `README.md` has the rules); add to it as the work teaches |
| A built-in synth | its chapter in `.claude/notes/synthesis/`, the professor's research, written like a textbook, no commercial reference of any kind; its `README.md` lists them |
| Any page's keys | `.claude/reference/KEYMAP.md`, written by `make keymap`, rerun after changing a key |
| A script or tool, or the version | `.claude/reference/COMMANDS.md` |
| A word the user uses | `.claude/reference/GLOSSARY.md` |
| How the checks work and where a test goes | `developer_docs/TESTING.md` |
| Text the program shows or raises | `src/strings/src/texts/` |
| The documents for people | `README.md`, `docs/`; the user edits them too (`.claude/rules/DOCS.md`) |

`python/tests/test_doc_paths.py` checks that every path these documents name from a top folder of the repository exists.

## Compliance

@.claude/COMPLIANCE.md

## Commands

`.claude/reference/COMMANDS.md` lists every script; a new or changed script MUST update it and `docs/USER_SCRIPTS.md` in the same change.
Scripts live in `user_scripts/` for users and `internal_tools/` (the "support folder") for development.
The top folder holds only `llamatron.sh`, `setup.sh` (the dependencies, then the build), `build.sh` (llamatron) and
`Makefile`, the developer's everyday commands, each target short, a task made of others listing them as its
prerequisites; the documents, the rules and Claude's own work use its targets. Every script
runs from the top folder wherever started.

```
make                                                            # every everyday task, with what it does
sh setup.sh                                                     # once: make, the tools' environment, then the build
make build                                                      # build llamatron; run it before asking the user to test
./llamatron.sh examples/learning/08_tie.yml                     # the tracker, on a set
make check                                                      # before committing code; check its real exit code
internal_tools/commit.sh FILE... <<'MESSAGE'                   # the only way to commit: the files named, the check passed on code
make compare STEP=render                                        # llamatron held to the retired Python's frozen answers
make keymap                                                     # rewrite .claude/reference/KEYMAP.md after changing a key
make docs                                                       # the screenshots and the website, retaken only before a push
make push                                                       # the only way to push, only when asked
```

## The rules

Every file of `.claude/rules/` is loaded by Claude Code itself, each always or, where its header names `paths:`, while
Claude works on those paths: `COMMUNICATION.md` (working with the user), `STYLE.md` (code rules), `TESTING.md` (tests),
`PRINCIPLES.md` (what decides a close call), `UX.md` (how the text UI behaves) and `RUST.md` (the Rust code) always;
`UX_DRAWING.md` (the exact layouts and colors) for the tracker, `SYNTHS.md` (how the built-in synths sound) for the
backend and the synthesis notes, and `DOCS.md` (the documents and the website) for the documents.
