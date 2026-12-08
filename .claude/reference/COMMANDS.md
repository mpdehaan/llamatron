# Commands

Reference notes for Claude: every script of `user_scripts/` and `development/scripts/` and every tool worth running again, with what
each is for. It isn't imported: read it when a script or a tool is needed, and update it in the same change when a script is
added, renamed or changed. `CLAUDE.md` keeps only the commands every session needs. `docs/USER_SCRIPTS.md` explains the user
scripts for people.

Scripts are plain `sh`, named with underscores, and run from the top folder wherever they are started. The top folder holds
only `setup.sh`, `build.sh`, `llamatron.sh` and the `Makefile`, whose targets wrap the everyday tasks, `make` listing
them; `user_scripts/` is for anyone using llamatron, and `development/scripts/` (the support
folder) for developing it. The Python they use is in `.venv`, made by `setup.sh` from `development/python/requirements.txt`; `development/py_legacy/`
holds the retired Python program and its frozen answers, read-only, and none of these scripts runs it.

## The Top Folder

```
sh setup.sh                    # once: make offered through Homebrew where missing, .venv for the tools from development/python/requirements.txt, then sh build.sh
make                           # the Makefile's targets, each a short wrapper of a script, with what it does
sh build.sh                    # llamatron, its backend within it, built into src/target/release/llamatron, the full optimized build,
                               #   with the development tools (llamatron-compare and the checks), which refuse to run when older than the code;
                               #   it checks what building needs first (Apple's command line tools, ALSA's headers, Rust), offering to install it
./llamatron.sh [SET]           # the tracker on a set, or a new set; never builds
```

`./llamatron.sh` passes everything on to `src/target/release/llamatron`:

```
./llamatron.sh SET --to ableton|midi|stems|cliptree|gm|wav [--song NAME] [--out DIRECTORY] [--replace]   # export, no tracker
./llamatron.sh SET --autoplay                    # open on Arrange and play the song from the top
./llamatron.sh SET --autoplay-quit-when-finished # the same, quitting two seconds after the song stops
./llamatron.sh SET --visualizer MODE             # play with that visualizer mode over the clips
./llamatron.sh SET --details                     # open on Arrange with the details view
./llamatron.sh SET --max-seconds N               # quit after N seconds whatever plays
./llamatron.sh SET --launch-for-recording        # a take: the title, Arrange, the song, the title again, no save mark
./llamatron.sh SET --interactive                 # a performed take: nothing plays until you start it
./llamatron.sh --list-midi-ports                 # this computer's MIDI output ports, a line each, for the recorder
./llamatron.sh --list-visualizers                # the visualizer modes built, name and shown name, for the recorder
```

`src/tracker/src/bin/llamatron.rs` reads them, `src/tracker/src/main/launch.rs` runs a launch, and `src/strings/src/texts/cli.rs`
holds their words.

## User Scripts

```
sh user_scripts/demos_to_midi.sh [SET ...]       # every example, or the sets named, as one General MIDI file each in output/previews/ (--to gm)
sh user_scripts/demos_to_wavs.sh [MIDI ...]      # those previews played through FluidSynth into WAV files beside them, made first where missing
sh user_scripts/demos_to_live_sets.sh            # every example as a Live set beside it (--to ableton --replace)
sh user_scripts/fetch_corpus.sh [COLLECTION ...] [--all]   # the public domain corpus into output/corpus/, through
                                                 #   development/python/src/llamatron_tools/fetch_corpus.py, asking before each collection
sh user_scripts/install_fluidsynth.sh            # FluidSynth and the GeneralUser GS SoundFont on a Mac, offering Homebrew first
sh user_scripts/install_blackhole.sh             # BlackHole 2ch, the loopback device the recorder records from, offering Homebrew first
sh user_scripts/launch_docs.sh [--port N] [--no-browser]   # the website served at http://localhost:4173/llamatron/ by
                                                 #   development/scripts/serve_docs.py, built first where missing or older than a document
sh user_scripts/record.sh SET [options]          # a video of llamatron playing a set, through development/python/record.py (docs/RECORDING.md):
                                                 #   --sound daw|own|fluidsynth, --use-driver TEXT, --audio-device TEXT, --sound-output NAME,
                                                 #   --track-assign 1,1,2, --visualizer MODE, --clips, --detail, --interactive, --go,
                                                 #   --max-seconds N, --window-id N
```


## Development Tools

```
development/scripts/check_before_commit.sh            # before committing code: first the steps that take seconds (the Python named values and tests, the documents' paths), then the import groups, how pages draw, names of the retired program, rustfmt, cargo-deny, cargo-machete, clippy, the tests and the commit-check build side by side (src/target/commit-check/, as optimized as the release but quick to rebuild), then the comparisons of the exports on it; prints each step's time, slowest first, and the whole check's; the screens' comparison, the crash sweep, the screenshots and the architecture diagram are the push's; build.sh and the push build the release
development/scripts/commit.sh FILE... < MESSAGE          # the only way to commit: the files named and no other, the message from its input; refuses code the commit check has not passed as it stands (the stamp it leaves)
development/scripts/tree_stamp.sh                         # the stamp of the files the commit check reads, as they stand, for commit.sh
development/scripts/install_check_tools.sh [--yes]    # offers to install the check's own tools, each on a yes: cargo-deny and cargo-machete; --yes installs them unasked
src/target/release/check-named-values [--everything | FILE ...]   # the Rust lines a change adds, or every line or file's, that type a number or a name in place, or pass a call a sentence or a format's name, or define a constant only renaming another without a comment giving its own meaning, from each file's syntax tree; the commit check runs it over every line
src/target/release/check-import-groups [FILE ...]             # each module's use lines in three blocks, std's, other crates' and this crate's, each module's names on one use line, and no name taken through a parent module that only imports it, from each file's syntax tree; the commit check runs it
src/target/release/check-page-drawing [--widgets] [FILE ...]  # the pages that count characters, align text with a format's width or write a box character, and the widgets that count characters, from each file's syntax tree; the commit check runs it
src/target/release/check-retired-names [FILE ...]             # names that hold the word python, and comments that speak of the retired program or name its files, outside the comparisons and the screen tour; the commit check runs it
src/target/release/check-lint-limits [OLDER NEWER]             # each crate's clippy.toml limits raised above the last commit's, or the second file's above the first's; the commit check runs it
src/target/release/check-touched-functions [FILE ...]          # each function the change touches, or every function of each file, with more than four parameters, a bare true or false passed, or more than three blocks deep; the commit check runs it
src/target/release/check-shared-keys [FILE]                    # each binding of the key table, or of the file, that repeats another class's keys, legend name and word; the commit check runs it
src/target/release/check-unused-items [FILE ...]               # each public constant, static, function, type or trait of the Rust, or of the files named, that no code names, macros and format strings counted; the commit check runs it
src/target/release/check-object-privacy [FILE ...]             # each public door of a model object that reads or writes a setting by its name, and each use of such a door outside the model, outside the objects and files it lists as not yet moved, from each file's syntax tree; the commit check runs it
make audit-chains                                              # every chain of iterator steps in the Rust, counted by the question it asks, by what it starts from and by its steps, with each let holding a half-finished chain; an audit that reports and refuses nothing
.venv/bin/python development/scripts/check_named_values.py [--everything]   # the same for the Python tools and tests, until they are replaced
.venv/bin/python development/scripts/check_shell_command.py   # B4 and B8 before every shell command Claude runs, from .claude/settings.json's hook (with --stop, B8 as Claude stops): refuses a test or clippy run while the built program is older than the code, and a build, check, format, fix or commit chained with another command, a write into the repository from the shell, and an inline script that writes files
                                                 #   the change can affect and the Python tests;
                                                 #   read its real exit code
.venv/bin/python development/scripts/compare_llamatron.py STEP [--only TEXT] [--differences N] [--baseline] [--record-approved-export-change] [--print FILE]  # LLAMATRON_COMPARER names the comparer to run, the release's unless set, as the commit check sets its own build's
                                                 # llamatron held to the retired Python's frozen answers: load, layout, migrate, save,
                                                 #   edits, pattern_edits, render, timeline, player, midi, live, import, screens; a set changed
                                                 #   or made since the freeze held to llamatron's own answers in development/comparisons/answers/, which the
                                                 #   flag records, only in the commit making a change the user asked for; wav, llamatron's
                                                 #   own step, holds the digest of the WAV of each song played on the built-in synths alone;
                                                 #   screens fails only on a stop outside those agreed to differ, kept in
                                                 #   development/comparisons/screens/ and committed, which --baseline retakes after a change the
                                                 #   user agreed and each run shrinks as stops come to match; the answers are one file of checksums,
                                                 #   a set's steps under its name, with each set's rendered notes whole beside it; --print FILE prints the step's answer for one file
make answer-change STEP=player SET=examples/learning/08_tie.yml   # development/scripts/show_answer_change.sh: how the working tree's answer for a step on a set differs from the last commit's, line by line,
                                                 #   for an answer stored as a checksum: builds the last commit's llamatron in /tmp/claude/llamatron/answer_change
make keymap                                      # .claude/reference/KEYMAP.md written again from llamatron's walk of itself, after make compare-tool
make chains SCORE=output/corpus/joplin/kern/entertainer.krn   # development/chains (llamatron-chains): the Markov chains of one or more
                                                 #   Humdrum **kern or MIDI scores, their counts added, printed as JSON, windows inline:
                                                 #   each melody note a figure (chord numeral, degree, length, step), seven families of
                                                 #   its aspects, widths 3 to 10; --figures prints the figures a bar a line instead, for
                                                 #   checking a reading (.claude/notes/music_theory/SONG_ANALYSIS.md)
make melodic-motion                              # development/chains, --motion: every listed collection of output/corpus/ read once
                                                 #   (the fugues left out), each movement's melody the top staff's highest note, bars
                                                 #   of block or broken chords left out; three tables of how the melodies move (moves
                                                 #   by size, what follows a step and a leap, phrase endings and resolutions), each
                                                 #   collection's opening themes apart from the rest, by composer, period and in all;
                                                 #   nothing of one score kept
make wizard-preview SEEDS="5 6 7"                # development/wizard_preview (llamatron-wizard-preview): a set of songs the song wizard
                                                 #   makes, one for each seed (1 to 4 where none is named), each subgenre's set written to
                                                 #   output/previews/song_wizard_design/, for listening before the wizard's page exists
make chorus-trial SUBGENRE=funk                  # development/wizard_preview: one song of a subgenre (sunshine where none is named) whose
                                                 #   scenes are each an eight-bar chorus over the same chords, by one of the competing
                                                 #   ways of writing it on one of three seeds or by the wizard's own writer, over the
                                                 #   drums, the bass and the guide's held chords, shuffled; written to
                                                 #   output/previews/song_wizard_design/chorus_trial.yml, its key to
                                                 #   /tmp/claude/llamatron/demos/chorus_trial_key.txt (WIZ-60.27)
make analyze SET=examples/by_genre/blues/intersection_pact.yml PARTS=1   # development/scripts/analyze_songs.sh, running
                                                 #   development/song_analyzer (llamatron-song-analyzer): each song measured as heard,
                                                 #   section by section (mud, crowding, chords, the hook, distances between sections,
                                                 #   who plays where), each table with its legend; every wizard subgenre's songs when no
                                                 #   set is named (WIZ-60.34)
make loc                                         # development/scripts/lines_of_code.sh: the lines of Rust in each crate and in all, counted by
                                                 #   tokei (code, comments, blanks); tokei offered for install where missing, only on a yes
make shots                                       # development/scripts/retake_screenshots.sh after make compare-tool: the screenshots retaken as SVG, each
                                                 #   changed one's lines printed before and after, the changed ones committed; the shots and their
                                                 #   keys are shots() in development/compare/src/main.rs, the synths' set development/comparisons/sets/synths.yml
development/scripts/build_docs.sh                     # make site: the website from docs/GUIDE.md and docs/ into output/web_docs/ with VitePress,
                                                 #   staged by development/scripts/stage_docs_site.py, Node.js offered and VitePress kept in .cache/docs_site/
make docs                                        # make shots, then make site
development/scripts/publish_docs.sh                   # make publish: output/web_docs/ pushed as the whole of the gh-pages branch; refuses while main is ahead
make push                                        # the one way to push: on main, the version raised where the Rust changed, the architecture
                                                 #   diagram committed where it changed, the release tests, every comparison (make compare-all),
                                                 #   the crash sweep (make sweep), make docs, main pushed, then make publish
make sweep                                       # the crash sweep: every key every page offers, at each kind of place, on the sets the key map walks
make diagram-commit                              # make diagrams, committing the diagram where the code changed it; the push runs it
.venv/bin/python development/scripts/make_diagrams.py [--check]   # make diagrams: the crates diagram in development/developer_docs/ARCHITECTURE.md from the code
development/scripts/clean.sh                          # the tools' caches in .cache/, the examples' exports and the stray Python package folders in src/ removed, never output/
cargo test --manifest-path src/Cargo.toml --workspace     # every crate's tests
```

`src/target/release/llamatron-compare` also offers:

```
llamatron-compare explore SET,SET                # every key of every page pressed at each kind of place; the crash sweep;
                                                 #   at 80x24 and 160x50 it reports each kind of layout problem (a line
                                                 #   past the screen, a box joint not met within its layer);
                                                 #   EXPLORE_SCREEN=KEYS prints that place's screen and layer
llamatron-compare keymap                         # what make keymap writes
llamatron-compare screenshots [FOLDER]           # what make shots writes
llamatron-compare headroom                       # the built-in synths timed against the audio thread's block, at 44.1 and 48 kHz:
                                                 #   every engine, filter, LFO shape, the Snail, the Mod Matrix and every effect alone,
                                                 #   then the worst combination, then every type of oscillators at its own Voices
                                                 #   with the costliest effect in every block; each one's share of a block a voice
                                                 #   and how many instruments fit, up to 256; about two minutes, in the release build
llamatron-compare headroom effects [RATE]        # each effect's own cost alone in one block of a one-voice Basic instrument with no
                                                 #   filter, less that instrument, costliest first, each also as a multiple of Reverb 1's;
                                                 #   the multiples hold from run to run far better than the times
llamatron-compare headroom oscillators [RATE]    # each type of oscillators' cost at one voice with no filter and no effect, costliest
                                                 #   first, each also as a multiple of Basic's; both words may be given together
llamatron-compare shot-changes BEFORE AFTER      # each screenshot in AFTER that differs from BEFORE, its lines a person sees printed before and after
llamatron-compare wav SET OUT.wav                # the current song exported to a WAV file, as Ctrl+X does
llamatron-compare play SET SECONDS               # the first scene played in real time into LLAMATRON_AUDIO_DEVICE, such as BlackHole
```

`LLAMATRON_AUDIO_DEVICE` names the audio output the built-in synths and FluidSynth play to, the computer's default otherwise;
the recorder sets it for a take of the set's own sound.

## The Version

`src/tracker/src/version.rs` holds `PROGRAM_VERSION` (1.1 and a build number, such as `1.1.1`), shown by About and
written into every set file. Versions are compared number by number, never as decimals. The build number is raised once per
push by `make push` (its `make bump`, `development/scripts/bump_version.py --before-push`) when Rust under `src/` changed; by hand
only with `make bump-now`, never a hand edit. The first two numbers are the user's. `BUILD_DATE` and `BUILD_TIME` are
written with each bump. While no older file needs opening, a layout change needs no migration:
every shipped set and test set is moved to the new layout in the same change, and `src/model/src/file/migrations.rs`
keeps its mechanism with its first migration only, for the day a release needs one. Examples keep the `version` they
were saved with.
