# CLAUDE.md

Guidance for Claude Code in this repository.

MUST, MUST NOT, SHOULD and MAY are used as in RFC 2119. Every rule in this file and in every file of `.claude/` is the user's, whether or not it says so; where a choice was
Claude's, it says "Claude's choice". Claude MUST NOT change, weaken or add an exception to a MUST without the user's
yes, and asks before changing any other rule.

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
  `.claude/planning/WIZARD_DESIGNS.md`). A commit
  message says what the code does. How an existing feature is built MAY be recorded freely. The one exception, the user's:
  the ideas files in `.claude/features/` are tracked and say only what each wanted idea is, never its status or order, and
  `.claude/planning/QUEUE.md` is tracked and holds only the order, naming ideas (`.claude/rules/COMMUNICATION.md`, "The ideas
  files and the queue").
- Claude MUST NOT make a new file in `.claude/` without the user's agreement; it MAY suggest one.

## Every turn

The rules broken most, each held in full where it points.

1. A question from the user, or a request for a discussion or an explanation, stops the work this turn
   (`.claude/rules/COMMUNICATION.md`, "What a reply does, in order").
2. Names people see are the user's: a plain description stands in until the user gives one (COMMUNICATION.md,
   "Building and committing").
3. A question about something the user has not seen explained comes after its explanation (COMMUNICATION.md,
   "Explained before asked").
4. A reply that asks starts with its header, read from `date`, numbers every question, and ends with the list of what
   is open (COMMUNICATION.md, "Every reply that asks something").
5. Commit only after `internal_tools/check_before_commit.sh` exits 0, in a step of its own, through
   `internal_tools/commit.sh`, naming each file (`.claude/rules/TESTING.md`, "Running").
6. `sh build.sh` after every change that reaches the program, and nothing read from an older build (COMMUNICATION.md,
   "Building and committing").
7. Push only when asked, only through `internal_tools/push_all.sh` (`.claude/rules/DOCS.md`).
8. No status or plan of work in a tracked file (the mandates above).
9. Every shown text is a template constant and every value with a meaning is named (`.claude/rules/STYLE.md`).
10. An example set is rewritten only with the user's yes, and a demo that does not open, play or export is fixed first
    (COMMUNICATION.md, "Discussing a feature"; TESTING.md).

## Project

llamatron is a text UI for composing electronic music in MIDI, for Ableton Live and later other DAWs, inspired by Ableton's
Session View, the Elektron Monomachine, the Sequentix Cirklon and software trackers. `docs/WHY_LLAMATRON.md` defines what it is
for, and features are judged against it. It is written in Rust: one Cargo workspace in `src/`, a crate a layer (names, math,
strings, model, engine, exporters, importers, backend, tracker), built with `sh build.sh` into `src/target/release/llamatron`. Its types
are internal, not an API, and change freely to suit the tracker. The Python program it replaced is retired in `py_legacy/`, kept
read-only beside its frozen answers (`py_legacy/frozen_test_data/`) until the tree is deleted, and nothing in it is changed.
`python/` holds the little Python the development tools still use, with `.venv` made by `sh setup.sh`.

## Where everything is

Imported, loaded every session: `.claude/COMPLIANCE.md` (licenses, credits and names). The rules of `.claude/rules/`
load as "The rules", below, says.

`.claude/` holds `rules/` (the rules, imported above, and `DOCS.md`), `reference/` (what tools generate or index),
`planning/` (the queue and the git-ignored designs), `notes/` (Claude's research), `features/` (standalone features) and `format/` (how
the examples are made). Read when the work needs them:

- `.claude/features/SYNTH_IDEAS.md`, `GENERATOR_IDEAS.md`, `WIZARD_IDEAS.md`, `DEMO_IDEAS.md`, `UX_IDEAS.md` and
  `OTHER_IDEAS.md`: every wanted idea, by topic, tracked in git. `.claude/planning/QUEUE.md`: the order of them, tracked, never the authority on what is wanted.
  `.claude/planning/DESIGNS.md` and `.claude/planning/WIZARD_DESIGNS.md`: agreed designs not yet built, git-ignored.
- `.claude/reference/COMMANDS.md`: every script and tool.
- `.claude/reference/KEYMAP.md`: every key on every page, written by `internal_tools/key_map.sh` from a walk of llamatron. Look
  a key up here before reading a page's code; rerun the script after changing a key.
- `.claude/rules/DOCS.md`: how the documents and the website are written and kept current.
- `.claude/features/`: one file per standalone feature: `SONG_WIZARD.md` (before working on the song wizard or its port),
  `GENRES.md` (before working on a demo or a generator; nothing of the genre library goes on the website until the user says
  so), `MASHUPS.md`, `EXPERTS.md` (before consulting an expert agent).
- `.claude/notes/music_theory/`: Claude's notes on structure, hooks, melody, harmony, drums and genres, principles only (its
  `README.md` has the rules). Read the subject's file before building in its area; add to it as the work teaches.
- `.claude/notes/synthesis/`: the professor's research for the built-in synths, tracked in git: written like a textbook,
  the principles, algorithms and open implementations, specific to llamatron's kind of real-time code but never a plan of
  changes to it, and holding no commercial reference of any kind (`.claude/COMPLIANCE.md`); its `README.md` lists the notes.
- `src/strings/src/texts/`: every piece of text the program shows or raises.
- `README.md`, `docs/GUIDE.md`, `docs/INSTALLING.md`, `docs/`: for people; the user edits them too (`.claude/rules/DOCS.md`).

`python/tests/test_doc_paths.py` checks that every path these documents name from a top folder of the repository exists.

## Compliance

@.claude/COMPLIANCE.md

## Commands

`.claude/reference/COMMANDS.md` lists every script; a new or changed script MUST update it and `docs/USER_SCRIPTS.md` in the same change.
Scripts live in `user_scripts/` for users and `internal_tools/` (the "support folder") for development.
The top folder holds only `llamatron.sh`, `setup.sh` (the dependencies, then the build) and `build.sh` (llamatron). Every script
runs from the top folder wherever started.

```
sh setup.sh                                                     # once: the tools' environment, then the build
sh build.sh                                                     # build llamatron; run it before asking the user to test
./llamatron.sh examples/learning/08_tie.yml                     # the tracker, on a set
internal_tools/check_before_commit.sh                           # before committing code; check its real exit code
internal_tools/commit.sh FILE... <<'MESSAGE'                   # the only way to commit: the files named, the check passed on code
.venv/bin/python internal_tools/compare_llamatron.py STEP       # llamatron held to the retired Python's frozen answers
internal_tools/key_map.sh                                       # rewrite .claude/reference/KEYMAP.md after changing a key
internal_tools/screenshots.sh                                   # the documents' screenshots, retaken only before a push
internal_tools/push_all.sh                                      # the only way to push, only when asked
```

## Version

`src/tracker/src/version.rs` holds `PROGRAM_VERSION` (1.1 and a build number, such as `1.1.1`), shown by About and
written into every set file. Versions are compared number by number, never as decimals. The build number is raised once per
push by `internal_tools/push_all.sh` (via `internal_tools/bump_version.py --before-push`) when Rust under `src/` changed; by hand
only with `internal_tools/bump.sh`, never a hand edit. The first two numbers are the user's. `BUILD_DATE` and `BUILD_TIME` are
written with each bump. While no older file needs opening, a layout change needs no migration:
every shipped set and test set is moved to the new layout in the same change, and `src/model/src/file/migrations.rs`
keeps its mechanism with its first migration only, for the day a release needs one. Examples keep the `version` they
were saved with.

## The rules

Every file of `.claude/rules/` is loaded by Claude Code itself, each always or, where its header names `paths:`, while
Claude works on those paths: `COMMUNICATION.md` (working with the user), `STYLE.md` (code rules), `TESTING.md` (tests),
`PRINCIPLES.md` (what decides a close call), `UX.md` (how the text UI behaves) and `RUST.md` (the Rust code) always;
`UX_DRAWING.md` (the exact layouts and colors) for the tracker, `SYNTHS.md` (how the built-in synths sound) for the
backend and the synthesis notes, and `DOCS.md` (the documents and the website) for the documents.

## The references, read when needed

A note about a component goes in its file; a standalone feature gets its own file in `.claude/features/`.

| The work | Read |
| --- | --- |
| An example or a demo | `.claude/format/EXAMPLES.md`, and `.claude/features/MASHUPS.md` for a mashup |
| Any page's keys | `.claude/reference/KEYMAP.md` |
| A script or tool | `.claude/reference/COMMANDS.md` |
| The documents, the website, screenshots | `.claude/rules/DOCS.md` |
| How the checks work and where a test goes | `developer_docs/TESTING.md` |
| The song wizard | `.claude/features/SONG_WIZARD.md` |
| The genre library | `.claude/features/GENRES.md` |
| What the song wizard or a template should make music do | the subject's file in `.claude/notes/music_theory/` |
