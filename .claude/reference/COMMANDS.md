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

User scripts live in `user_scripts/`, development scripts in `development/scripts/`. The top folder holds only `llamatron.sh`, `setup.sh` (dependencies, then `make build`), `Makefile` and `Makefile.dev`. `Makefile` holds what a person who plays llamatron runs: setting up, building and opening it, recording a set, the documentation website. `Makefile.dev` holds development's commands, run by Claude and the development tools, and takes in `Makefile`. Each target is short; a task made of other tasks lists them as its prerequisites. A target's name is words joined by dashes and says what it does first: `build-` makes a file (`make build` itself builds the program), `test-` runs tests, `check-` checks, `compare-` compares, `install-` installs and `show-` prints. No script runs a target but `setup.sh`. Documents, rules and Claude's own work use the makefiles' targets, a development target as `make -f Makefile.dev TARGET`.

## The Top Folder

```
sh setup.sh                    # once, asking nothing: Apple's command line tools checked (development/scripts/check_apple_tools.sh), make and Node.js installed through Homebrew where missing (it stops where make cannot be, naming the system's own command), Rust and on a Mac with Apple Silicon its support for Intel Macs, the commit check's tools, then make build
make                           # the Makefile's targets, those of playing llamatron, each with what it does
make -f Makefile.dev           # every target, Makefile.dev's development targets with the Makefile's
make build                     # llamatron's window, its backend within it, built into src/target/release/llamatron, the full optimized build,
                               #   compiling only what changed: the page's type check and build where a file of it changed (into src/ux/tauri/web/dist_app/),
                               #   then in one cargo command llamatron, llamatron-plugin-host, which runs each plugin in a process of its own, and
                               #   llamatron-helper, the development tool, whose subcommands that run the program refuse to when it is older than the code,
                               #   then on a Mac with Apple Silicon llamatron-plugin-host built for Intel, and last the release's and the trials'
                               #   builds that a newer one replaced deleted; no build has debug information
development/scripts/check_build_tools.sh   # whether what building needs is installed (Apple's command line tools, ALSA's headers, Node.js, Rust, and on a Mac with
                               #   Apple Silicon Rust's support for Intel Macs), saying that sh setup.sh installs what is missing; make build and make build-app run it first
development/scripts/build_intel_plugin_host.sh PROFILE [PACKAGE...]  # on a Mac with Apple Silicon, llamatron-plugin-host built for Intel, which runs the plugins built for
                               #   Intel alone, as src/target/PROFILE/llamatron-plugin-host-intel, with the packages named built for Intel too; nothing on another computer;
                               #   make build runs it, and with the test plugins the check and build-screenshots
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
make -f Makefile.dev check-changes                       # the way to test while you work. It takes nothing: it finds out by itself which files changed since it last passed, names them, and runs the check_changes stage of development/test_plan.yml: the build, clippy, the format and the style of the code, and the tests and the tours of the window's page. A step or a test that has passed on the same files, in any lane, does not run again: the passes are in the main checkout's scratch/check_passes/ for 14 days. Which crate uses which, as cargo says it, decides which tests a changed file can affect. It says how many tests and tours run and how many do not, and where the tours' pictures are, which they take where a file of the page changed. A step that fails prevents only the steps that need it. Its last lines name every failure. Where everything has passed on these files, it says when, in a second. A second one in the same folder waits for the first. It fails where a file it reads changed while it ran
make -f Makefile.dev check                               # the whole check: check-changes, and once that has passed, check-repository, the program compiled without its tests, and the comparisons of the exports. It also says what the window shows that main's does not
make -f Makefile.dev check RECORD='STEP ...'             # new answers of the comparisons named, such as RECORD='wav midi', with compare-STEP --record-approved-export-change; only for a change of the exports that the user asked for
make -f Makefile.dev check-compiles                      # whether every crate compiles, tests included; runs nothing, and compiles into clippy's folder, src/target/clippy/, which has the libraries already
make -f Makefile.dev check-page-types                    # the type check of the window's page; check-page-lint its lint, check-page-layout which files format-page would change
make -f Makefile.dev format-page                         # every file of the window's page laid out as its check asks
make -f Makefile.dev build-page-types                    # writes src/ux/tauri/web/src/generated/, the page's types and measures, from the Rust that declares them; after a change of either
make -f Makefile.dev show-library-users LIBRARY=NAME     # which crates use a library, and through which others
make -f Makefile.dev commit FILES='FILE ...' <<'MESSAGE'   # check-repository, then commit.sh with the files and the message from the heredoc, which runs check-changes, or on main the whole check, and commits once it has passed
make -f Makefile.dev land                                # the only way code reaches main, one landing at a time (a second waits for the first): the branch rebased onto main, the test plan's difference from main's printed, the check of the result, without what has passed on the same files, the programs that main gets built (build-merged-program), main moved forward to the branch only if no other landing moved main since the rebase, the branch's record of the window made main's, and those programs put in the place of make build's in the main checkout (place-merged-program), the worktree's scratch/run/ and scratch/tests/ deleted, the trials left in it named and the size of the whole folder printed last; refuses where what was made in the main checkout and the worktree takes more than 70 GB, naming the ten largest folders of builds, each of which can be deleted alone, on main, with code not committed, at a rebase conflict (resolved by hand and landed again), and where main moved during the check (landed again)
make -f Makefile.dev build-merged-program                # a landing's step: llamatron, llamatron-plugin-host and llamatron-helper built as the check builds, without the tests' code, quick to build and a little slower than the full release, into the main checkout's src/target/merged/
make -f Makefile.dev place-merged-program                # a landing's step, run in the main checkout: those programs put in src/target/release/ in the place of make build's, which puts the full release there again; where files of src/ or development/ have changes that are not committed, check-stale-build still says that the build is older than the code
development/scripts/commit.sh FILE... <<'MESSAGE'        # the last part of make -f Makefile.dev commit, never called by itself, which the hook refuses: the files named and no other, the message from the heredoc, committed in the copy of the repository the script is in, once llamatron-helper check-commit has passed
make -f Makefile.dev commit-designs FILES='FILE ...' <<'MESSAGE'   # llamatron-helper commit-designs: the files named of the designs folder, a git repository of its own beside the main checkout, committed with the message from the heredoc, new files and removed ones too, and no other file, whatever else is changed or staged; each file by its path from the designs folder (notes/synthesis/README.md) or its full path; refuses a call that names no file, a folder, a pattern or a file outside, and one with no message; runs no check
make -f Makefile.dev push-designs                         # llamatron-helper push-designs: the branch checked out in the designs folder pushed to the one it follows, never by force; where the remote has commits that are not here, it says so and changes nothing
make -f Makefile.dev pull-designs                         # llamatron-helper pull-designs: the commits of the branch that the designs folder's follows, merged into it, never by a rebase; where changes not committed are in the way or both sides changed the same part, it names the files and leaves the folder as it was. The three run the main checkout's helper, build nothing, ask nothing on the terminal and work on no other repository
development/scripts/check_repository.sh                   # make -f Makefile.dev check-repository, the check's first step: every file's license header, the scripts' first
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
src/target/release/llamatron-helper check-import-groups [FILE ...]             # each module's use lines in three blocks, std's, other crates' and this crate's, each module's names on one use line, and no name taken through a parent module that only imports it, from each file's syntax tree; the commit check runs it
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
src/target/release/llamatron-helper check-window-tests [FILE ...]               # each place of the tests of src/ux/src and of the walks of the real page that reads a field, the lights or the page's address of the window, writes a Focus, a FieldId or a UiTargetId by hand, names an arrow key outside window/tests/page_walk/arrows.rs but in the first argument of the reader's arrow_to or arrow_at_edge, gives the window or the reader an input that the test built, or defines a helper that presses keys or clicks on a window without the reader; then the number of tests, of assertions and of such places in each file, and in all; run by hand, it fails nothing
src/target/release/llamatron-helper check-shell-command   # before every shell command Claude runs, from .claude/settings.json's hook, the command, or the file that an editing tool is to write, handed as JSON on standard input. It finds every program that the command starts: on any line, in a loop, a function or $(...), after env, time, timeout, nohup, xargs or find -exec, in a line handed to eval or sh -c, and in every script that it runs, a shell's or Python's, with the scripts that this one starts. Each of them must be in the table ALLOWED_PROGRAMS (development/helper/src/constants/allowed_programs.rs), used as its line there allows; the refusal of any other names what to run in its place, and the script and line where it is in one. A program or a script that the hook cannot read, such as one in a variable that the script works out, is refused: write it out. The table's lines and the hook's other rules, in short:
                                                 #   - a build, a test, the check, the lint, the format and the page's tools run through make alone, and a
                                                 #     built program is started by a target; llamatron-helper runs by itself where its subcommand only
                                                 #     reads: a check- of the code, count-code-lines, explain, show-lane, show-times;
                                                 #   - a script is bash, sh or zsh on a .sh, or python3 on a .py, saved in the scratch/scripts/ of the main
                                                 #     checkout or of a worktree, never by its path alone, inline or from standard input;
                                                 #   - nothing is joined after a build, check, check-changes or a push but with &&, and neither check goes
                                                 #     into a pipe;
                                                 #   - a commit is make -f Makefile.dev commit FILES='FILE ...', or git commit -F - -- for CLAUDE.md and
                                                 #     the rule files of .claude/ alone, each path typed out, the message in a heredoc and nothing joined
                                                 #     to it; git add, rm, reset, stash, restore, push and checkout of a file are refused (git add passes
                                                 #     in a stopped rebase), and so are merge, pull, cherry-pick, revert, am, commit-tree and update-ref,
                                                 #     fetch into a branch, rebase -x and -i, and an alias of git's: they make or move commits that no
                                                 #     check passed;
                                                 #   - no variable of the shell is set for make: NAME=VALUE make, export and env;
                                                 #   - a path that is typed for mkdir, cp, mv, rm, touch or a redirect starts with text, not a variable;
                                                 #   - only the check changes what it records of its runs: scratch/check_passes, scratch/test_times,
                                                 #     scratch/check_runs and scratch/run/check_steps.*; any command may read them;
                                                 #   - echo, printf and a heredoc write into no file, and nothing typed writes into or edits in place a
                                                 #     file of the repository; mkdir, cp, mv, rm and touch work in the repository, the designs folder and
                                                 #     the folders of /private/tmp that start with claude; a new thing directly in scratch/ must be in
                                                 #     development/made_paths.tsv;
                                                 #   - the state of the lanes is asked and changed by show-lane, open-lane and close-lane: git worktree
                                                 #     passes only for a throwaway worktree in the scratch/throwaway/ of the lane's, git branch only lists,
                                                 #     and no command reads or writes scratch/open_lane;
                                                 #   - only the open lane's worktree builds, tests, checks, compares and lands, and cd leaves it for no
                                                 #     other folder.
                                                 #   Runs on any build; where the hook's own code fails, the command passes
make -f Makefile.dev show-lane                            # the state of the open lane and of the main checkout, judged by the code of the landing: its worktree and branch, how many commits main has that the branch has not, each commit that main has not, oldest first, with its short id, time, first line and lines added and removed, the files not committed of both, whether the whole check has passed on these files, whether the program in the main checkout is older than its code, how much of the size limit of a merge is used, whether a check or a landing runs, and how often check-changes, the whole check and the tests have run since the last merge, with each test that failed and then passed on the same files; its last line says what may be done now, "ready to merge" or the first thing that prevents it. It changes nothing and builds nothing: the main checkout's own helper runs it
make -f Makefile.dev open-lane ARGUMENTS=lane             # opens the one work lane for the next work on code, making its worktree at scratch/worktrees/lane where it has none (on the branch lane where it is there already, else on a new branch lane from main), so that no worktree is made by hand; a branch with no commit of its own is moved forward to main. It refuses every name but lane, also where a worktree of that name is there, and refuses, with how many of each, while the open lane has files not committed or commits that main has not; the open lane's name is saved in the main checkout's scratch/open_lane, which show-lane reads
make -f Makefile.dev close-lane ARGUMENTS=LANE       # closes the work lane, whose builds, tests, checks, comparisons and landings the hook then refuses, and leaves its worktree and branch as they are
src/target/release/llamatron-helper check-stale-build     # as Claude's turn would end, from .claude/settings.json's Stop hook: keeps the turn going, once, while a file of code changed after the last whole build (src/target/release/built_at); runs on any build
make -f Makefile.dev unused-code-scan            # the long scan for unused code, run only when the user asks for it, never by the check, a landing or the
                                                 #   push: development/scripts/dead_code.sh once the check's helper is built:
                                                 #   rust-analyzer's code index of the whole workspace, the crates of development/ with it,
                                                 #   made once into scratch/run/dead_code/ in a build folder of its own (src/target/code_index),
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
make -f Makefile.dev build-screenshots           # docs/screenshots/, the user guide's pictures: new pictures of the walks (record-window-for), from which
                                                 #   development/scripts/make_screenshots.sh copies those that
                                                 #   development/scripts/docs_site/screenshots.txt names, and which are then deleted
make record SET=examples/learning/08_tie.yml     # user_scripts/record.sh: a video of llamatron playing a set, OPTIONS= as docs/RECORDING.md says
development/scripts/publish_docs.sh                   # make -f Makefile.dev publish: output/web_docs/ pushed as the whole of the gh-pages branch; refuses while main is ahead
                                                 #   and, through check_site_commit.sh, a website built from another commit
sh development/scripts/check_site_commit.sh      # fails unless output/web_docs/ was built from the commit checked out; reads only
make -f Makefile.dev push                        # the one way to push: on main, the version raised where the Rust changed, then make build, the architecture
                                                 #   diagram committed where it changed, make build-site, main pushed, then make -f Makefile.dev
                                                 #   publish: the push stage of development/test_plan.yml; it runs no check and no test, and
                                                 #   stops where the program or the documents do not build
development/scripts/clean.sh                     # make clean: what development/made_paths.tsv lists as made by a build or a tool, or as temporary,
                                                 #   deleted in the main checkout and in the worktree lane, each thing printed with its size, then
                                                 #   what is left and the size of the whole folder; no worktree, code, folder that lasts or file of
                                                 #   output/ is deleted; refused while a merge, a check or a build runs; needs nothing built; never
                                                 #   run by Claude
llamatron-helper prune-builds [PROFILE]          # make -f Makefile.dev prune-builds: the builds of llamatron's own crates that a newer build of the
                                                 #   same thing replaced, deleted from src/target/ and scratch/cargo/, with what cargo saved of them: of
                                                 #   each crate the newest is left for each name, set of features, profile and target, the trials' own
                                                 #   crates too; a folder that cargo compiles into now is left as it is; the check and make build do it
                                                 #   for the profile they build and for every one of the trials', and the push runs it last for all
make -f Makefile.dev run-trial TRIAL=scratch/trials/NAME ARGUMENTS='run --release'   # cargo on a crate of scratch/trials/ or scratch/throwaway/, compiled into the
                                                 #   main checkout's scratch/cargo/, the one build folder of every trial; a copy of llamatron's own
                                                 #   workspace (TRIAL=scratch/throwaway/NAME/src) has a folder of its own in it; llamatron-helper
                                                 #   check-trial reads the trial first, and refuses one whose own files start another program, by
                                                 #   the line: a job for another program is a target of make, and the window's browser is started
                                                 #   by the shared code of src/ux/tauri/tests/
make -f Makefile.dev commit-diagrams             # make -f Makefile.dev build-diagrams, committing the diagram where the code changed it; the push runs it
sh development/scripts/make_diagrams.sh [--check]               # make -f Makefile.dev build-diagrams: the crates diagram in development/developer_docs/ARCHITECTURE.md from the code
```

`src/target/release/llamatron-helper` is the development tool, built by `make -f Makefile.dev build-helper`, `make build` and a landing;
`build-helper` compiles nothing where the last landing built it from the code as it is now. The check builds it too, as
`src/target/commit-check/llamatron-helper`, in a few seconds where the check has run, and the targets of the subcommands run that one, but for
`show-headroom` and `show-picture-times`, which time the full build, and `open-lane`, `close-lane` and `prune-builds`. The tool works on the copy of the repository whose build folder it is in.
Run with no arguments, it lists every subcommand with its arguments and what it does; each subcommand answers `--help`.
`llamatron-helper -C FOLDER SUBCOMMAND ...` runs any subcommand in FOLDER as if started there, as `git -C` and `make -C`
do, every relative path given too; the shell's folder where none is named. A `-C` repeated names each folder from the one before, and a folder that
cannot be entered, or a `-C` with none after it, is refused. The scripts of `development/scripts/` that are run, not read by another, each run from the top
folder of the copy of the repository they lie in, found from their own path, so that a worktree's own script, called
by its full path from any folder, works on that worktree.
A subcommand is named for its kind: `check-` checks or tests, `compare-` compares an output with its answers, or
things of one kind with each other, `count-` counts what the code contains, `draw-` draws a
picture of a drawing named, `generate-` writes a file, `record-` records a time or takes pictures,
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
llamatron-helper check-dead-code INDEX.scip ...  # what make -f Makefile.dev unused-code-scan reads: by crate, the program's items nothing
                                                 #   uses and those only tests reach, from rust-analyzer's code indexes; those whose use
                                                 #   the index may miss listed apart (a trait's own item, an entry point, a Tauri command,
                                                 #   a serde name, a name written elsewhere); a trait implementation's items not listed;
                                                 #   fails where an item nothing uses is not listed apart and
                                                 #   development/checks/src/unused_exceptions.txt does not list it, or where a line of the
                                                 #   exceptions names no such item
llamatron-helper run STAGE|STEP                  # runs a stage of development/test_plan.yml, the file that says what each check runs and in
                                                 #   what order: check_changes, check, land or push; or a step run
                                                 #   by hand, by its name: walks, new_answers (the variable RECORD), test_boot_frames,
                                                 #   test_window, measure_window. Each step's output goes into a folder of the run,
                                                 #   scratch/run/check_steps.*, which is deleted once the run has passed, or by the next check; the
                                                 #   helper is the one the check builds, src/target/commit-check/llamatron-helper
llamatron-helper explain STAGE                   # make -f Makefile.dev show-test-plan: each step of a stage with the command it runs for the files as they are now, or why it
                                                 #   is left out; starts none
llamatron-helper check-commit FILE ...           # commit.sh's question: check-changes on the files as they are now, or on main the whole check; refuses the
                                                 #   commit where that fails, naming what failed, and where another file that the check reads (checked_files in
                                                 #   development/test_plan.yml) has changed and is not among the FILEs
llamatron-helper check-test-names                # the check's own step: each test marked #[ignore], and no other, is listed in the plan as run by hand; it
                                                 #   also says how many tests and tours the check runs and how many it does not, and fails where a time limit
                                                 #   of test_time_limits went up or a test was added to its over_limit
llamatron-helper record-window-for PROGRAM [ARGUMENT ...]
                                                 # the pictures of the walks for one program: the walks run, then the program with the folder that contains
                                                 #   pictures/ after its arguments, then the folder deleted; make -f Makefile.dev build-screenshots
                                                 #   runs it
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
                                                 #   -named-values --everything, -notices, -object-privacy, -retired-names,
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
                                                 #   page of a track shows them, and the points of its pictures
llamatron-helper show-pictures SET TRACK         # the same of a track of a set's first song, by the track's name
llamatron-helper show-picture-times [SET]        # how many milliseconds each picture of a track's page takes, the slowest first,
                                                 #   of every preset and of the set's tracks; a formula may take 5, a measured one 15,
                                                 #   and one over 30 lags; in the release build
llamatron-helper show-step STEP SET              # what one comparison step makes of a set, as the comparisons read it
llamatron-helper show-times [DAYS]               # the times of the last DAYS days recorded, or of the last one: each step over one second by
                                                 #   the clock (a build, a comparison, a step of the check), then each
                                                 #   test over one second of the processor, with its least, middle and greatest seconds, and each
                                                 #   run of the check with the sum of its tests' seconds
llamatron-helper record-step-time STEP FILE      # how long a step took, from the FILE that /usr/bin/time -p -o FILE wrote, recorded beside the
                                                 #   tests' times; Makefile.dev runs it after each build
llamatron-helper count-code-lines BEFORE AFTER   # make -f Makefile.dev show-code-line-changes: the lines of code of each crate at two commits and how far they moved, program and tests
                                                 #   apart, and of all crates together: Rust, TypeScript and style sheets, without blank
                                                 #   lines, comments and generated files; the tests' lines are those of the files and the
                                                 #   items that only tests build
llamatron-helper sort-rust-imports FILE ...      # puts the files' imports in the order check-import-groups asks for, the names of one module
                                                 #   in one line, and writes each file as rustfmt does; prints each file it changes, and
                                                 #   refuses one with a comment among its imports, which stays as it is
llamatron-helper time-test PROGRAM [ARGUMENT ...]   # what the check starts each test with: a test program run, its output and exit code its own, and its times recorded in the main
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
