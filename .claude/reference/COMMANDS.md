# Commands

Reference notes for Claude: every script of `user_scripts/` and `development/scripts/` and every tool worth running again, with what
each is for. It isn't imported: read it when a script or a tool is needed, and update it in the same change when a script is
added, renamed or changed. `CLAUDE.md` keeps only the commands every session needs. `docs/USER_SCRIPTS.md` explains the user
scripts for people.

Scripts are plain `sh`, named with underscores, and run from the top folder wherever they are started. The top folder holds
only `setup.sh`, `llamatron.sh` and the makefiles, whose targets run the everyday tasks, `make` listing
them; `user_scripts/` is for anyone using llamatron, and `development/scripts/` (the support
folder) for developing it. No tool needs Python; the retired Python program is in git history before the commit that
removed it (`git log --grep "The retired Python program's code is removed"`).

User scripts live in `user_scripts/`, development scripts in `development/scripts/`. The top folder holds only `llamatron.sh`, `setup.sh` (dependencies, then `make build`), `Makefile` and `Makefile.dev`. `Makefile` holds what a person who plays llamatron runs: setting up, building and opening it, recording a set, the documentation website. `Makefile.dev` holds development's commands, run by Claude and the development tools, and takes in `Makefile`; where sccache is installed, it sends every compile of its targets and of the scripts they run through it, into one cache of at most 10 GB in the main folder's `scratch/sccache`, which every worktree shares (a build run outside `Makefile.dev`, such as `make build`, compiles uncached). Each target is short; a task made of other tasks lists them as its prerequisites. A target's name is words joined by dashes and says what it does first: `build-` makes a file (`make build` itself builds the program), `test-` runs tests, `check-` checks, `compare-` compares, `install-` installs, `record-` records and `show-` prints. No script runs a target but `setup.sh`. Documents, rules and Claude's own work use the makefiles' targets, a development target as `make -f Makefile.dev TARGET`.

## Testing an Area

While working on an area, run only its tests, and the check once before committing. Before the check, run `cargo fmt` and `cargo clippy` on the workspace and the area's tests, each as its own call, so that the check passes on its first run.

| Area | Its tests |
| --- | --- |
| a generator | its crate's tests, `cargo test -p llamatron-tests playing::` |
| a page | `cargo nextest run -p llamatron-ux` with the page's name |
| a built-in synth | `cargo test -p llamatron-tests synths::` |
| the model or a file | `cargo test -p llamatron-model`, `cargo test -p llamatron-tests reading::` |
| a development tool | its own crate's tests |

## The Top Folder

```
sh setup.sh                    # once, asking nothing: Apple's command line tools checked (development/scripts/check_apple_tools.sh), make, jq and Node.js installed through Homebrew where missing (it stops where make cannot be, naming the system's own command), Rust and on a Mac with Apple Silicon its support for Intel Macs, the commit check's tools, then make build
make                           # the Makefile's targets, those of playing llamatron, each with what it does
make -f Makefile.dev           # every target, Makefile.dev's development targets with the Makefile's
make build                     # llamatron's window, its backend within it, built into src/target/release/llamatron, the full optimized build,
                               #   compiling only what changed: the page's type check and build where a file of it changed (into src/ux/tauri/web/dist_app/),
                               #   then in one cargo command llamatron, llamatron-plugin-host, which runs each plugin in a process of its own, and
                               #   llamatron-helper, the development tool, whose subcommands that run the program refuse to when it is older than the code,
                               #   then on a Mac with Apple Silicon llamatron-plugin-host built for Intel; its debug information is in
                               #   src/target/release/llamatron.dSYM beside the program, which is stripped of it
development/scripts/check_build_tools.sh   # whether what building needs is installed (Apple's command line tools, ALSA's headers, Node.js, Rust, and on a Mac with
                               #   Apple Silicon Rust's support for Intel Macs), saying that sh setup.sh installs what is missing; make build and make build-app run it first
development/scripts/build_intel_plugin_host.sh PROFILE [PACKAGE...]  # on a Mac with Apple Silicon, llamatron-plugin-host built for Intel, which runs the plugins built for
                               #   Intel alone, as src/target/PROFILE/llamatron-plugin-host-intel, with the packages named built for Intel too; nothing on another computer;
                               #   make build runs it, and with the test plugins the check, make -f Makefile.dev test and record-window
./llamatron.sh [SET]           # llamatron's window on a set, or a new set, playing to the output the global settings choose; never builds
./llamatron.sh --stress-table  # the window on the speed harness's table of 1,300 cells, every one of which changes on any key
make build-app                 # development/scripts/build_app.sh, after the page and the programs that run plugins: the window packaged as a Mac app by Tauri's command-line tool,
                               #   llamatron-plugin-host, and on a Mac with Apple Silicon its build for Intel, beside the program in its Contents/MacOS folder,
                               #   copied to scratch/llamatron.app (never committed), apart from make build's program, compiled in src/target/app/
make -f Makefile.dev build-download  # development/scripts/build_download.sh: the Mac app to download, for Apple Silicon, into output/download/
                               #   (never committed): llamatron.dmg (the app, the Applications link, examples and CREDITS.md); opens no window:
                               #   the arrangement of the disk image's window is saved in src/ux/tauri/disk_image/; needs cmake; GitHub's Release
                               #   workflow (.github/workflows/release.yml) runs the same target and makes a draft of a release, published by hand
development/scripts/make_app_parts.sh    # the app's FluidSynth library, built from its source, and its SoundFont, each a download at a fixed version and
                               #   checksum, into scratch/app_parts/; make -f Makefile.dev build-download runs it where they are not made or the script changed
development/scripts/check_download.sh    # the disk image checked with no window and no sound: its contents, window's arrangement, licenses, version, signature and libraries, and
                               #   a demo exported as WAV by the app with its own FluidSynth; build_download.sh runs it last
make run-app [OPTIONS=...]     # opens scratch/llamatron.app, passing OPTIONS (a set, --stress-table) and printing its words in the terminal
make -f Makefile.dev test-page       # the page's tests, the built page run headless in Playwright's WebKit (fetched once into
                                     #   scratch/playwright-browsers), opening no window
make -f Makefile.dev test-boot-frames  # the boot left alone, each frame within its budget, timed alone; run by hand, never part of the check, the landing or the push
make -f Makefile.dev test-window     # the tests that need the real window, each opening it; run only by a person, never part of the check
make -f Makefile.dev measure-window  # the window's speed: 200 presses, llamatron's own work and key to frame painted; run only when asked
```

The window's command line takes a set; an export with `--to KIND`, `--out FOLDER` and `--replace` (a WAV export shows
its percentage in a terminal, and Ctrl+C cancels it); `--sound-output
NAME`; the listings `--list-audio-outputs` and `--list-midi-ports`; and the launch options `--autoplay`,
`--autoplay-quit-when-finished`, `--max-seconds N`, `--launch-for-recording` and `--interactive`, as the text UI took
them; `--launch-for-recording` opens without the boot and waits for a line on its standard input (or its end) before
its one-second lead-in, which `record.sh` sends once screencapture runs. The take's routes (`--midi-port`,
`--track-assign`, `--list-routes`) and `--details` are not back yet, so `make record` with `--sound daw` fails until
the port rebuilds them.

## User Scripts

Each runs from `Makefile`, as the documents show it, its arguments in `OPTIONS=` and a set in `SET=`: `make
demos-midi`, `make demos-wav`, `make install-fluidsynth`, `make
install-blackhole`, `make serve-docs` and `make record`.

```
sh user_scripts/demos_to_midi.sh [SET ...]       # every example, or the sets named, as one General MIDI file each in output/previews/ (--to gm)
sh user_scripts/demos_to_wavs.sh [MIDI ...]      # those previews played through FluidSynth into WAV files beside them, made first where missing,
                                                 #   saying how many are done; Ctrl+C cancels it, leaving no part of a file
sh user_scripts/install_fluidsynth.sh            # FluidSynth and the GeneralUser GS SoundFont on a Mac, offering Homebrew first
sh user_scripts/install_blackhole.sh             # BlackHole 2ch, the loopback device the recorder records from, offering Homebrew first
sh user_scripts/launch_docs.sh [--port N] [--no-browser]   # the website served at http://localhost:4173/llamatron/ by
                                                 #   VitePress's own preview; make serve-docs builds it first where it is missing or older
                                                 #   than a document
sh user_scripts/record.sh SET [options]          # a video of llamatron playing a set, in sh, llamatron rerouting the take itself and
                                                 #   user_scripts/audio_inputs.swift finding the audio input's id, user_scripts/screen_recording.exp
                                                 #   running screencapture in a terminal of its own and stopping it (docs/RECORDING.md):
                                                 #   --sound own|daw (needed), --use-driver TEXT, --audio-device TEXT, --sound-output NAME,
                                                 #   --track-assign 1,1,2, --clips, --detail, --interactive, --go,
                                                 #   --max-seconds N, --window-id N
```


## Development Tools

```
make -f Makefile.dev check [TESTS='WORD ...' | TESTS=all]   # the check, before committing code: builds the helper as the check builds it, which runs the commit stage of development/test_plan.yml: first the steps that take seconds, then clippy, the build, and side by side the tests, the window's main paths, the helper's style checks and the comparisons of the exports; prints each step's time, slowest first, and the whole check's. On a branch other than main, the comparisons of what changed since the branch left main and the tests that it needs: for each changed file, those that the nearest line of tests_for_code in development/test_plan.yml names, or every test but the walks reserved for a landing where no line covers the file; TESTS='gauge undo' adds each test whose name contains one of the words. With TESTS=all, and on main, a landing's steps: every test, the window's page walk and every tour, every comparison. A step or a test that has passed on the same files, in any lane, does not run again: the passes are in the main checkout's scratch/check_passes/ for 14 days. It records that it passed, with the files it checked, and fails where one of them changed while it ran; the architecture diagram is the push's; make build and the push build the release
make -f Makefile.dev land                                # the only way code reaches main, one landing at a time (it takes the landing lock scratch/landing_lock, is refused while another landing holds it, takes over the lock of one that was killed, and removes only its own lock): the branch rebased onto main, the test plan's difference from main's printed, the land stage of development/test_plan.yml run on the result, without what has passed on the same files, main moved forward to it only if no other landing moved main since the rebase, and the programs that the lane built beside the tests (build-merged-program) put in the place of make build's in the main checkout (place-merged-program); refuses on main, with code not committed, at a rebase conflict (resolved by hand and landed again), and where main moved during the check (landed again)
make -f Makefile.dev build-merged-program                # a landing's step: llamatron, llamatron-plugin-host and llamatron-helper built as the check builds, without the tests' code, quick to build and a little slower than the full release, into the main checkout's src/target/merged/
make -f Makefile.dev place-merged-program                # a landing's step, run in the main checkout: those programs put in src/target/release/ in the place of make build's, which puts the full release there again; where files of src/ or development/ have changes that are not committed, check-stale-build still says that the build is older than the code
development/scripts/commit.sh FILE... <<'MESSAGE'        # the way to commit all but rule files, which go by git commit -F - -- FILE... <<'MESSAGE': the files named and no other, the message from the heredoc, committed in the copy of the repository the script lies in, whatever the shell's folder; the hook refuses any other form of the call; it refuses a file the commit check reads (checked_files in development/test_plan.yml) where no check passed on the files as they are now (llamatron-helper passed): on main, only a landing's steps count
make -f Makefile.dev commit-designs FILES='FILE ...' <<'MESSAGE'   # llamatron-helper commit-designs: the files named of the designs folder, a git repository of its own beside the main checkout, committed with the message from the heredoc, new files and removed ones too, and no other file, whatever else is changed or staged; each file by its path from the designs folder (notes/synthesis/README.md) or its full path; refuses a call that names no file, a folder, a pattern or a file outside, and one with no message; runs no check
make -f Makefile.dev push-designs                         # llamatron-helper push-designs: the branch checked out in the designs folder pushed to the one it follows, never by force; where the remote has commits that are not here, it says so and changes nothing
make -f Makefile.dev pull-designs                         # llamatron-helper pull-designs: the commits of the branch that the designs folder's follows, merged into it, never by a rebase; where changes not committed are in the way or both sides changed the same part, it names the files and leaves the folder as it was. The three run the main checkout's helper, build nothing, ask nothing on the terminal and work on no other repository
development/scripts/check_repository.sh                   # the commit check's first step: every file's license header, the scripts' first
                                                 #   line and names, no dot folder but .claude/ and .github/, no program crate naming a tool's,
                                                 #   no command that builds, tests or lints outside the makefiles and development/test_plan.yml,
                                                 #   every script of development/scripts/ run by a target or another script, no script but
                                                 #   setup.sh running a target, no code of the tests in the release's packages,
                                                 #   every path the documents name, every chapter in the guide, every user script described,
                                                 #   the credits naming and linking the version of FluidSynth that the app contains
development/scripts/asked_yes.sh                          # read with a dot by the scripts that install something: asks a yes or no question, or takes the yes from their --yes
development/scripts/check_apple_tools.sh [--yes]      # whether a Mac's Apple command line tools have the frameworks llamatron links, offering to start Apple's installer where they are missing; setup.sh and make build run it first
development/scripts/install_check_tools.sh [--yes]    # make -f Makefile.dev install-check-tools, and setup.sh with --yes: offers to install the tools the checks and the scan for unused code run, each on a yes: cargo-deny, cargo-machete and cargo-nextest with cargo, clippy, rustfmt and rust-analyzer with rustup; --yes installs them unasked
src/target/release/llamatron-helper check-named-values [--everything | FILE ...]   # the Rust lines a change adds, or every line or file's, that type a number or a name in place, or pass a call a sentence or a format's name, or define a constant only renaming another without a comment giving its own meaning, from each file's syntax tree; the commit check runs it over every line
src/target/release/llamatron-helper check-import-groups [FILE ...]             # each module's use lines in three blocks, std's, other crates' and this crate's, each module's names on one use line, and no name taken through a parent module that only imports it; a crate's prelude holding only names more than a quarter of its files use, none imported by its own path; from each file's syntax tree; the commit check runs it
src/target/release/llamatron-helper check-retired-names [FILE ...]             # names that hold the word python, and comments that speak of the retired program or name its files, outside the comparisons and the screen tour; the commit check runs it
src/target/release/llamatron-helper check-lint-limits [OLDER NEWER]             # each crate's clippy.toml limits raised above the last commit's, or the second file's above the first's; the commit check runs it
src/target/release/llamatron-helper check-type-names [FILE ...]                 # each declaration of a struct, enum or trait whose name another of src/ or development/, or of the files named, declares too, test code included, from each file's syntax tree; the commit check runs it
src/target/release/llamatron-helper check-touched-functions [FILE ...]          # each function the change touches, or every function of each file, with more than four parameters, a bare true or false passed, or more than three blocks deep; the commit check runs it
src/target/release/llamatron-helper check-unused-items [FILE ...]               # each public constant, static, function, type or trait of the Rust, or of the files named, that no item in use names, item by item from the items not public (a name read as its file's own item, its module's or its type's where a path or an import says which; an item only an unused item names is unused too), macros and format strings counted; only the program's own code and the development tools keep a program's item in use, a test's names counting only for the tests' own helpers; the commit check runs it
src/target/release/llamatron-helper check-object-privacy [FILE ...]             # each getter or setter of its own on an object with settings that only reads or stores one setting, and each setting reached by its word outside the settings library, in src/ outside the tests and the files it lists as not yet moved, from each file's syntax tree; the commit check runs it
src/target/release/llamatron-helper check-setting-keys [FILE ...]               # each declared setting of src/ that no object of its crate lists (a name read as its file's own declaration, else as that of the module the file imports it from), and each optional setting that names a default, outside those it lists, from each file's syntax tree; the commit check runs it
src/target/release/llamatron-helper check-sound-outputs [FILE ...]              # each sound output device chosen outside the program's start, and each library that opens the sound card or MIDI ports named outside the backend's files that open them, in src/ and development/, from each file's syntax tree; the commit check runs it
src/target/release/llamatron-helper check-code-forms [FILE ...]                 # each macro the code defines, each function named get_, and each unsafe outside the four files that call the operating system or the sampler, in src/ and development/, test code included, from each file's syntax tree; the commit check runs it
src/target/release/llamatron-helper check-error-types [FILE ...]                # each function, method or alias of src/ outside the tests that fails with a String or a &str, a Tauri command's left out, and each map_err whose argument is written the same in three or more places, from each file's syntax tree; the commit check runs it
src/target/release/llamatron-helper check-crate-lines [WORKSPACE RULES]        # each crate of src/ whose manifest uses a crate its line in .claude/core/CODE.md ("Crates") does not name, and each difference between those lines and the checks' table of crates (development/checks/src/crate_lines.rs), development dependencies left out; the commit check runs it
src/target/release/llamatron-helper check-duplicate-functions [FILE ...]        # each function of src/ outside the tests, of 40 tokens or more, that another repeats once its names are renamed one for one and its literals changed; the implementations of a trait apart; a function that is a table, one match giving a plain value for each case, left out. This and the four below print each place, numbered among those of the same finding, and how many findings there are; a finding accepted as right stands in development/checks/src/accepted_findings.txt with its reason, and a line there that accepts nothing is reported. With files named, they print what has a place in one of them, with its places in the rest of the program. They only report: run by hand, failing nothing, and no part of the commit check
src/target/release/llamatron-helper check-repeated-matches [FILE ...]           # each match, matches! and let of a pattern that may fail that groups an enum's cases as others do in three or more places outside the enum's own file and impl blocks, where it names two or more and joins some or takes some with _, inside an Option or a Result too; one that a guard decides, or what stands inside a case, left out
src/target/release/llamatron-helper check-repeated-chains [FILE ...]            # each run of two or more calls in a chain: of the program's own methods, by their names, in three or more places, and of any others, by their text, in five or more; a declaration's calls, and a run of standard methods with a closure or a step of a walk over a data structure, left out
src/target/release/llamatron-helper check-repeated-closures [FILE ...]          # each closure of eight tokens or more written the same in three or more places
src/target/release/llamatron-helper check-bool-parameters [FILE ...]            # each parameter of type bool of a function, but for a method that stores the value it is given and the implementation of a trait the program does not define
src/target/release/llamatron-helper check-shell-command   # before every shell command Claude runs, from .claude/settings.json's hook, the command handed as JSON on standard input: refuses a build, check, format or fix followed by ;, && or ||, the check piped, a commit in any form but a call that starts with development/scripts/commit.sh or with the full path of a worktree's own in the repository's scratch/worktrees/ (scratch/worktrees/{lane}/development/scripts/commit.sh from its top folder), or with git commit -F - -- for rule files alone, each file's path typed out and nothing joined to it, git add, git rm, git reset, git push (a push is make -f Makefile.dev push, or push-designs for the designs folder, each only when the user asks), python3 -c and pgrep anywhere on any line of the command, by the program's name or its path, after its options and their values, after a word that starts another command (env, time, timeout 60, do), in a line handed to eval or to a shell with sh -c, and in a command substitution ($(...) or backquotes), inside double quotes too, but never inside single quotes, a heredoc's body read as text (one table of forbidden commands; git add passes while a rebase is stopped in the repository it works in), echo, printf or a heredoc writing into any file, the scratch folder's included, a write into the repository from the shell, an edit in place of its files, an inline script that writes files, an interpreter (python, python3, .venv/bin/python, perl) running a script from standard input (a heredoc, a pipe, -, /dev/stdin) or from anywhere but a scratch/scripts/ of the main checkout or of a worktree in scratch/worktrees/ (--version and -V pass), a build, a test, a check, a comparison or a landing started from the worktree of a lane that is not open, while a lane is open, a cd to a folder outside its worktree, and a git worktree add or git worktree move whose new folder is outside the main checkout's scratch/worktrees/ (from the folder the command runs in, after any cd or -C); runs on any build
src/target/release/llamatron-helper open-lane LANE        # opens the work lane, named as its folder in scratch/worktrees/, for work on code, making its worktree at scratch/worktrees/LANE where it has none (on the branch LANE where it is there already, else on a new branch LANE from main), so that no worktree is made by hand: one lane is open at a time, a second is refused with the name of the open one before its worktree is made, a name that is not one folder's is refused, and one that is open already stays open; its name is saved in the main checkout's scratch/open_lane; runs on any build
src/target/release/llamatron-helper close-lane LANE       # closes the work lane, whose builds, tests, checks, comparisons and landings the hook then refuses, and leaves its worktree and branch as they are
src/target/release/llamatron-helper check-stale-build     # as Claude's turn would end, from .claude/settings.json's Stop hook: keeps the turn going, once, while a file of code changed after the last whole build (src/target/release/built_at); runs on any build
make -f Makefile.dev unused-code-scan            # the long scan for unused code, run only when the user asks for it, never by the check, a landing or the
                                                 #   push: development/scripts/dead_code.sh after make -f Makefile.dev build-helper:
                                                 #   rust-analyzer's code index of the whole workspace, the crates of development/ with it,
                                                 #   made once into scratch/dead_code/ in a build folder of its own (src/target/code_index),
                                                 #   then read by llamatron-helper check-dead-code, whose exit code it ends with
make -f Makefile.dev loc                         # development/scripts/lines_of_code.sh rust: the lines of Rust in each crate and in all, counted by
                                                 #   tokei (code, comments, blanks); tokei offered for install where missing, only on a yes
make -f Makefile.dev loc_ts                      # development/scripts/lines_of_code.sh typescript: the same counts of the TypeScript of the window's
                                                 #   page (src/ux/tauri/web/src), .ts and .tsx together: each folder, the generated files a folder
                                                 #   of their own, the files beside the folders, and all
development/scripts/build_docs.sh                     # make build-site: the website from docs/GUIDE.md and docs/ into output/web_docs/ with VitePress,
                                                 #   the sidebar built from the guide's tables by its VitePress config, Node.js offered and VitePress kept in .cache/docs_site/;
                                                 #   make build-site makes the screenshots first (make -f Makefile.dev build-screenshots),
                                                 #   and the build writes the commit it was made from into output/web_docs/built_from_commit
make -f Makefile.dev build-screenshots           # docs/screenshots/, the user guide's pictures: a new record of the window (record-window-for), from which
                                                 #   development/scripts/make_screenshots.sh copies the pictures that
                                                 #   development/scripts/docs_site/screenshots.txt names, and which is then deleted
make -f Makefile.dev record-window               # the record of this copy's window, in place of the branch's last one, with everything it needs
                                                 #   built first as the check builds it: the page, its browser, every crate and test, the test
                                                 #   plugins for Intel
make record SET=examples/learning/08_tie.yml     # user_scripts/record.sh: a video of llamatron playing a set, OPTIONS= as docs/RECORDING.md says
development/scripts/publish_docs.sh                   # make -f Makefile.dev publish: output/web_docs/ pushed as the whole of the gh-pages branch; refuses while main is ahead
                                                 #   and, through check_site_commit.sh, a website built from another commit
sh development/scripts/check_site_commit.sh      # fails unless output/web_docs/ was built from the commit checked out; reads only
make -f Makefile.dev push                        # the one way to push: on main, the version raised where the Rust changed, then make build, the architecture
                                                 #   diagram committed where it changed, make build-site, main pushed, then make -f Makefile.dev
                                                 #   publish: the push stage of development/test_plan.yml; it runs no check and no test, and
                                                 #   stops where the program or the documents do not build
development/scripts/clean.sh                     # make clean, which runs make -f Makefile.dev clean-files: the build folder, the tools'
                                                 #   caches and scratch folders, the examples' exports, the compiled files, .DS_Store and all of
                                                 #   scratch/ removed, its worktrees through git (3924 A); output/ kept; refused while a landing
                                                 #   holds the lock; never run by Claude
sh development/scripts/prune_builds.sh [--dry-run]               # make -f Makefile.dev prune-builds, with jq: the builds a newer
                                                 #   build of the same thing, built from the same builds of its dependencies, replaced
                                                 #   removed, and every build built from a removed or missing one, the newest of each kept
                                                 #   however old; commit.sh runs it after each commit that holds code, and the push runs it last
make -f Makefile.dev record-main                 # the record of the window of main's newest commit, made once a commit into
                                                 #   scratch/records/main_<commit>; where main is now the commit that the branch's record was
                                                 #   made of, that record becomes main's and nothing is recorded; else record-window runs in the
                                                 #   main checkout, refused where code, a set or a makefile there has changes that are not
                                                 #   committed; a lane records itself with make -f Makefile.dev record-window
make -f Makefile.dev commit-diagrams             # make -f Makefile.dev build-diagrams, committing the diagram where the code changed it; the push runs it
sh development/scripts/make_diagrams.sh [--check]               # make -f Makefile.dev build-diagrams: the crates diagram in development/developer_docs/ARCHITECTURE.md from the code
make -f Makefile.dev test                        # every crate's tests, in the quick build, run by cargo-nextest, each test in a process
                                                 #   of its own
```

`src/target/release/llamatron-helper` is the development tool, built by `make -f Makefile.dev build-helper`, `make build` and a landing;
`build-helper` compiles nothing where the last landing built it from the code as it is now. It works on the copy of the repository whose build folder it is in.
Run with no arguments, it lists every subcommand with its arguments and what it does; each subcommand answers `--help`.
`llamatron-helper -C FOLDER SUBCOMMAND ...` runs any subcommand in FOLDER as if started there, as `git -C` and `make -C`
do: the code record-window records, and every relative path given; the shell's folder where none is named. A `-C` repeated names each folder from the one before, and a folder that
cannot be entered, or a `-C` with none after it, is refused. The scripts of `development/scripts/` that are run, not read by another, each run from the top
folder of the copy of the repository they lie in, found from their own path, so that a worktree's own script, called
by its full path from any folder, works on that worktree.
A subcommand is named for its kind: `check-` checks or tests, `compare-` compares an output with its answers, or two
states of the code, or things of one kind with each other, `count-` counts what the code contains, `draw-` draws a
picture of a drawing named, `generate-` writes a file, `record-` records what the code does for a later comparison,
`show-` measures or reports, `sort-` puts the lines of a file in order. Each subcommand that a person or Claude starts by
itself has a target, its arguments in `ARGUMENTS=`, which builds the tool first: `make -f Makefile.dev
show-headroom ARGUMENTS=effects`. The target has the subcommand's name, or the one its line below gives.

```
llamatron-helper compare-STEP [--only TEXT] [--record-approved-export-change] [--print FILE]
                                                 # every example held to llamatron's own recorded answers, one subcommand a step:
                                                 #   compare-load, -layout, -migrate, -save, -edits, -pattern-edits, -render, -timeline,
                                                 #   -player, -midi, -live, -import, -wav (llamatron's own step: the digest of the WAV of each
                                                 #   song played on the built-in synths alone); a set changed or made since the freeze held to
                                                 #   llamatron's own answers in development/comparisons/answers/, which the flag records, only in
                                                 #   the commit making a change the user asked for; the answers are one file of checksums, a
                                                 #   set's steps under its name, with each set's rendered notes whole beside it; --only TEXT
                                                 #   holds only the sets whose path holds TEXT; --print FILE prints the step's answer for one file
llamatron-helper check-main-paths                # the window's main paths walked on every commit to the window: their tests never
                                                 #   ignored or filtered, every step of the walks present, and the commit check running them
llamatron-helper check-dead-code INDEX.scip ...  # what make -f Makefile.dev unused-code-scan reads: by crate, the program's items nothing
                                                 #   uses and those only tests reach, from rust-analyzer's code indexes; those whose use
                                                 #   the index may miss listed apart (a trait's own item, an entry point, a Tauri command,
                                                 #   a serde name, a name written elsewhere); a trait implementation's items not listed;
                                                 #   fails where an item nothing uses is not listed apart and
                                                 #   development/checks/src/unused_exceptions.txt does not list it, or where a line of the
                                                 #   exceptions names no such item
llamatron-helper run STAGE|STEP                  # runs a stage of development/test_plan.yml, the file that says what each check runs and in
                                                 #   what order: commit, land (--without-landing: its steps alone, with no rebase and main left
                                                 #   as it is) or push; or a step run by hand, by its name: test, test_page, test_boot_frames,
                                                 #   test_window, measure_window. Each step's output, exit code and seconds go into
                                                 #   scratch/check_steps.*; the helper is the one the check builds,
                                                 #   src/target/commit-check/llamatron-helper
llamatron-helper explain STAGE                   # make -f Makefile.dev show-test-plan: each step of a stage with the command it runs for the files changed now, or why it is
                                                 #   left out; starts none
llamatron-helper passed                          # by its exit code, whether a check passed on the files as they are now, for commit.sh
llamatron-helper check-test-names                # the check's own step: each test the plan names is there, and each ignored test is listed
llamatron-helper compare-all [--only TEXT]       # every compare- step in turn, stopping at the first that fails
llamatron-helper record-window                   # the record of the window that shows that a step changed nothing a person sees, made of
                                                 #   the code of the folder it runs in (the shell's, or the one -C names): each window
                                                 #   test's descriptions, lights and engine requests (descriptions/), and the picture
                                                 #   of each look the tours stop at, once a tour (pictures/), built as the check builds; never
                                                 #   committed. It names its folder in the main checkout's scratch/records/ itself:
                                                 #   main_COMMIT, branch_COMMIT, or branch_COMMIT_changed where files have changes that are not
                                                 #   committed; once whole, it replaces the last record of main or of the branch, and deletes
                                                 #   that one, each record of another name and what a failed or stopped record left
llamatron-helper record-main                     # make -f Makefile.dev record-main
llamatron-helper record-window-for PROGRAM [ARGUMENT ...]
                                                 # a record of the window for one program: the program run with the record's folder after its
                                                 #   arguments, then the record deleted; make -f Makefile.dev build-screenshots runs it
llamatron-helper compare-window-records          # what differs between the records of main and of the branch: the tests whose descriptions or requests
                                                 #   differ, or whose lights alone do; how many tests are left out because they differ only in
                                                 #   when a picture of a sound's part arrived; each value that differs, by its path, with how
                                                 #   many tests differ there; and the pictures, by their colors but for the web engine's own
                                                 #   rounding of them, with where on each (the few of something playing differ between two
                                                 #   records of one commit); fails only where descriptions or requests differ or one of the
                                                 #   two records is missing
llamatron-helper draw-mockup-picture FILE.svg    # make -f Makefile.dev build-mockup-picture: a mockup as a picture beside it, FILE.png, two pixels to a point, in the fonts of the
                                                 #   window's page, drawn by the check's own web engine with no window
llamatron-helper generate-boot-art [FOLDER]      # make -f Makefile.dev build-boot-art: the window's boot art, from a fixed seed: the circuit board (board.jpg), its lights,
                                                 #   display and words over it (board_live.svg), into src/ux/tauri/web/art or the folder
                                                 #   named
llamatron-helper generate-notices                # make -f Makefile.dev build-notices: the copyright lines and licenses of every library, font and
                                                 #   icon in the Mac app, into docs/CREDITS.md
llamatron-helper check-notices                   # fails where those of docs/CREDITS.md are out of date, as after a dependency changes, and writes nothing
llamatron-helper check-style                     # the check's own step: every check of the code's style over the whole program, side by side on the
                                                 #   computer's cores: check-code-forms, -crate-lines, -error-types, -import-groups, -lint-limits,
                                                 #   -main-paths, -named-values --everything, -notices, -object-privacy, -retired-names,
                                                 #   -setting-keys, -sound-outputs, -touched-functions, -type-names and -unused-items; each that
                                                 #   fails is named above its findings, and runs alone, on files named, by its own name
llamatron-helper show-headroom                   # the built-in synths timed against the audio thread's block, at 44.1 and 48 kHz:
                                                 #   every engine, filter, LFO shape, the Snail, the Mod Matrix and every effect alone,
                                                 #   then the worst combination, then every type of oscillators at its own Voices
                                                 #   with the costliest effect in every block; each one's share of a block a voice
                                                 #   and how many instruments fit, up to 256; about two minutes, in the full release, which its target builds first
llamatron-helper show-headroom effects [RATE]    # each effect's own cost alone in one block of a one-voice Basic instrument with no
                                                 #   filter, less that instrument, costliest first, each also as a multiple of Reverb 1's;
                                                 #   the multiples hold from run to run far better than the times
llamatron-helper show-headroom oscillators [RATE]   # each type of oscillators' cost at one voice with no filter and no effect, costliest
                                                 #   first, at its defaults and at each of its presets after the first, each
                                                 #   also as a multiple of Basic's; both words may be given together
llamatron-helper show-pictures TYPE PRESET       # a preset of a type of the built-in synth as JSON: each part with its rows as the
                                                 #   Instrument page shows them, and the points of its pictures
llamatron-helper show-pictures SET TRACK         # the same of a track of a set's first song, by the track's name
llamatron-helper show-picture-times [SET]        # how many milliseconds each picture of the Instrument page takes, the slowest first,
                                                 #   of every preset and of the set's tracks; a formula may take 5, a measured one 15,
                                                 #   and one over 30 lags; in the release build
llamatron-helper show-step STEP SET              # what one comparison step makes of a set, as the comparisons read it
llamatron-helper show-times [DAYS]               # the times of the last DAYS days recorded, or of the last one: each step over one second by
                                                 #   the clock (a build, a record of the window, a comparison, a step of the check), then each
                                                 #   test over one second of the processor, with its least, middle and greatest seconds, and each
                                                 #   run of the check with the sum of its tests' seconds
llamatron-helper record-step-time STEP FILE      # how long a step took, from the FILE that /usr/bin/time -p -o FILE wrote, recorded beside the
                                                 #   tests' times; Makefile.dev runs it after each build, record of the window and comparison
                                                 #   of two records
llamatron-helper compare-test-times TEST ...     # the processor seconds of each test whose name contains a TEST, before the change in the
                                                 #   folder it runs in and since: the middle of the last five times that the check recorded
                                                 #   before main came to the commit the change starts from, the middle of the last five since,
                                                 #   and how many times the first the second is; make -f Makefile.dev check TESTS='TEST'
                                                 #   records a run
llamatron-helper count-code-lines BEFORE AFTER   # make -f Makefile.dev show-code-line-changes: the lines of code of each crate at two commits and how far they moved, program and tests
                                                 #   apart, and of all crates together: Rust, TypeScript and style sheets, without blank
                                                 #   lines, comments and generated files; the tests' lines are those of the files and the
                                                 #   items that only tests build
llamatron-helper sort-rust-imports FILE ...      # puts the files' imports in the order check-import-groups asks for, the names of one module
                                                 #   in one line, and writes each file as rustfmt does; prints each file it changes, and
                                                 #   refuses one with a comment among its imports, which stays as it is
llamatron-helper time-test PROGRAM [ARGUMENT ...]   # make -f Makefile.dev test-time: a test program run, its output and exit code its own, and its times recorded in the main
                                                 #   checkout's scratch/test_times/ (development/developer_docs/TESTING.md), as the check
                                                 #   does for each test; given --list, nothing is recorded
```

`src/target/release/llamatron-analysis` measures songs and sounds, in the same form: run with no arguments, it lists its
subcommands, each answers `--help`, and `-C FOLDER` names the folder it works in. Only its own targets build it (`make -f
Makefile.dev build-analysis`), since it uses the tests' code, which the release never contains.

```
llamatron-analysis show-set-levels SET ...       # make -f Makefile.dev show-set-levels SETS=...: how far each drum of a set is over the band, and
                                                 #   how much bass each player has
llamatron-analysis compare-synth-presets SYNTH   # each preset of a type of the built-in synth, by the word a set file writes (organ): how
                                                 #   loud it is, and the other preset it sounds most like, with how different that one is of
                                                 #   color and of shape, both in decibels; each is played offline as a set exports it, all
                                                 #   the same tune and chord, or for a kit the same groove
```

`LLAMATRON_AUDIO_DEVICE` names the audio output the built-in synths and FluidSynth play to, the computer's default otherwise;
the recorder sets it for a take of the set's own sound.

## The Version

`development/scripts/program_version.sh` prints it (`make -f Makefile.dev show-version`), for the scripts that raise it or name a release by it.
`src/model/src/file/version.rs` holds `PROGRAM_VERSION` (1.1 and a build number, such as `1.1.1`), shown by About and
written into every set file. Versions are compared number by number, never as decimals. The build number is raised once per
push by `make -f Makefile.dev push` (its `make -f Makefile.dev bump`, `development/scripts/bump_version.sh --before-push`) when Rust under `src/` changed; by hand
only with `make -f Makefile.dev bump-now`, never a hand edit. The first two numbers are the user's. `BUILD_DATE` and `BUILD_TIME` are
written with each bump. While no older file needs opening, a layout change needs no migration:
every shipped set and test set is moved to the new layout in the same change, and `src/model/src/file/migrations.rs`
keeps its mechanism with its first migration only, for the day a release needs one. Examples keep the `version` they
were saved with.
