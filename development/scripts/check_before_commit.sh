#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: the check Claude runs before committing code: the native code's own checks, every example held to llamatron's own recorded answers, and the paths the documents name
#
#     development/scripts/check_before_commit.sh [--everything]
#
# On a branch other than main it runs the functional tests: those of what changed since the branch left main
# (development/scripts/test_scope.sh). With --everything, which development/scripts/land.sh gives, and always on main,
# it runs the integration tests: every test, the window's page walk and every tour, every comparison.

# There is no git hook, so that a person editing documents commits at once; Claude
# stages its files and runs this before committing anything that changes code, tests, examples or
# tools, and commits only when it passes (CLAUDE.md).

set -e
cd "$(git rev-parse --show-toplevel)"
check_started=$(date +%s)
# The steps that take seconds run first, so that a mistake they find costs seconds and not a whole run (286 A): every
# path a document names must still exist, and no crate of the program may use a development tool's crate.
sh development/scripts/check_repository.sh
# The integration tests take every file as changed, so that each step below runs whole; the functional tests take
# what changed since the branch left main, committed or not.
code_folders='src development examples'
if [ "$1" = --everything ] || [ "$(git rev-parse --abbrev-ref HEAD)" = main ]; then
    level=integration
    changed=$(git ls-files -- $code_folders)
else
    level=functional
    changed=$( {
        git diff --name-only "$(git merge-base HEAD main)" -- $code_folders
        git ls-files --others --exclude-standard -- $code_folders
    } | sort -u)
fi
if [ -n "$changed" ]; then
    # The window's page, which the window's program embeds when it compiles: its type check, its lint and its layout
    # (as clippy and rustfmt hold the Rust, 1753 A) and its tests' build, which the main paths read, where the change
    # touches the window or the built page is missing. Its packages are installed from its lock file first where npm
    # finds one missing or at another version than the lock file pins, as after a package is added.
    page=src/ux/tauri/web
    if printf '%s\n' "$changed" | grep -q '^src/ux/' || [ ! -f "$page/dist/index.html" ]; then
        if ! npm --prefix "$page" ls --silent >/dev/null 2>&1; then
            npm --prefix "$page" ci --no-audit --no-fund --loglevel=error
        fi
        npm --prefix "$page" run --silent check
        npm --prefix "$page" run --silent lint
        npm --prefix "$page" run --silent format-check
        make -f Makefile.dev page-for-tests
    fi
fi
if [ -n "$changed" ]; then
    # The Rust's own checks: its layout, clippy with every warning an error, its tests, and the
    # commit check's own build, which the comparisons run (CLAUDE.md). The steps that take time run side by
    # side, each into a file of its own, which is shown whole where its step fails.
    echo 'check before commit: checking the Rust with cargo'
    PATH="$HOME/.cargo/bin:$PATH"
    # The commit check's build, as optimized as the release but quick to rebuild; build.sh and the push build the
    # release itself (src/Cargo.toml, the commit-check profile).
    built=src/target/commit-check
    # Each step's output, kept for reading after a failure, in a folder of this run's own, so that two checks running
    # at once (one in a worktree) never read each other's results.
    mkdir -p scratch
    results=$(mktemp -d scratch/check_steps.XXXXXX)
    # Run a step beside the others, its output, its exit code and its seconds kept under its name.
    beside() {
        name=$1
        shift
        (
            started=$(date +%s)
            "$@" > "$results/$name" 2>&1 && code=0 || code=$?
            echo "$code" > "$results/$name.code"
            echo $(( $(date +%s) - started )) > "$results/$name.seconds"
        ) &
    }
    # Wait for the steps running beside each other, and stop the check where any failed, showing each failure's output.
    settle() {
        wait
        failed=0
        for name in "$@"; do
            if [ "$(cat "$results/$name.code")" != 0 ]; then
                echo "check before commit: $name failed"
                cat "$results/$name"
                failed=1
            fi
        done
        [ "$failed" = 0 ] || exit 1
    }
    # The code readers are subcommands of llamatron-helper, which the comparisons run too, built first.
    helper="$built/llamatron-helper"
    cargo build --manifest-path src/Cargo.toml --profile commit-check --quiet -p llamatron-helper
    # Every value with a meaning is named: no line of the program types a number or a name in place, read from each
    # file's syntax tree (CLAUDE.md).
    beside check_named_values "$helper" check-named-values --everything
    # Each module's use lines in three blocks, std's, other crates' and this crate's (CLAUDE.md).
    beside check_import_groups "$helper" check-import-groups
    # No name holds the word python and no comment speaks of the retired program (CLAUDE.md).
    beside check_retired_names "$helper" check-retired-names
    # The shape lints' limits in each crate's clippy.toml only go down (.claude/core/CODE.md, "The code").
    beside check_lint_limits "$helper" check-lint-limits
    # Every function the change touches meets the shape lints' numbers whole (.claude/core/CODE.md, "The code").
    beside check_touched_functions "$helper" check-touched-functions
    # No public constant, function or type that nothing names: the compiler warns only of private ones
    # (.claude/core/CODE.md, "The code").
    beside check_unused_items "$helper" check-unused-items
    # No object offers a getter or setter of its own for one setting, and nothing outside the settings library reaches a
    # setting by its word (.claude/core/CODE.md, "Structure and objects").
    beside check_object_privacy "$helper" check-object-privacy
    # The window's main paths are walked on every commit to the window, never ignored or filtered (below).
    beside check_main_paths "$helper" check-main-paths
    # Every declared setting is listed by an object of its crate, and no optional one names a default
    # (.claude/core/CODE.md, "Structure and objects").
    beside check_setting_keys "$helper" check-setting-keys
    # No two structs, enums or traits of the workspace share a name, test code included, and every type of the
    # window's crates under src/ux starts with Ui (.claude/core/CODE.md, "Names").
    beside check_type_names "$helper" check-type-names
    # Nothing but the program's own start chooses a sound output device, and only the backend's files that open the
    # sound card and MIDI ports name their libraries, so that every test and tool plays silently.
    beside check_sound_outputs "$helper" check-sound-outputs
    # No macro of the code's own, no getter named get_, and unsafe only in the four files that call the operating
    # system or the sampler (.claude/core/CODE.md, "Names" and "Files, speed, Rust").
    beside check_code_forms "$helper" check-code-forms
    # Each crate uses only the crates its line in .claude/core/CODE.md names, and the checks' table of crates and
    # those lines agree (.claude/core/CODE.md, "Crates").
    beside check_crate_lines "$helper" check-crate-lines
    # A function of the program that can fail returns its crate's error type, never a text, and no conversion of an
    # error is written the same in three or more places (.claude/core/CODE.md, "Names").
    beside check_error_types "$helper" check-error-types
    # The tools the check runs besides Rust's own: cargo-deny for every dependency's license, cargo-machete for unused
    # dependencies, and cargo-nextest, which runs every test side by side (development/scripts/install_check_tools.sh).
    if ! command -v cargo-deny >/dev/null 2>&1 || ! command -v cargo-machete >/dev/null 2>&1 \
        || ! command -v cargo-nextest >/dev/null 2>&1; then
        echo 'check before commit: the check needs its tools: run sh development/scripts/install_check_tools.sh' >&2
        exit 1
    fi
    # The tests and the build share the commit-check profile's folder, so each reuses what the other compiled (cargo
    # takes turns at the folder); clippy, which only checks, keeps to its own and runs beside them.
    beside rustfmt cargo fmt --manifest-path src/Cargo.toml --all --check
    beside licenses cargo deny --manifest-path src/Cargo.toml --log-level error check licenses bans sources
    beside unused_dependencies cargo machete src development
    # The lints read the check's own build, so that they and the tests share one compile (1500 A); the page's tests
    # through its test door are linted too, with the feature that builds them.
    beside clippy cargo clippy --manifest-path src/Cargo.toml --workspace --profile commit-check --all-targets \
        --features llamatron-ux-tauri/end-to-end --quiet -- -D warnings
    # The tests: every one for the integration tests; for the functional tests, those of the crates the change reaches
    # and the tests crate's folders that use them, and none for scripts and documents.
    test_scope='all()'
    if [ "$level" = functional ]; then
        test_scope=$(printf '%s\n' "$changed" | sh development/scripts/test_scope.sh)
    fi
    if [ -n "$test_scope" ]; then
        beside tests cargo nextest run --manifest-path src/Cargo.toml --workspace -E "$test_scope" --cargo-profile commit-check --cargo-quiet --status-level fail --final-status-level fail --no-tests pass
    else
        echo 0 > "$results/tests.code"
        : > "$results/tests"
    fi
    # The tests' own crate is left out of the build: it holds no part of the program but llamatron under another name.
    beside build cargo build --manifest-path src/Cargo.toml --workspace --exclude llamatron-tests --profile commit-check --quiet
    # The window's main paths, every way a person opens, moves between and leaves pages, walked headless and whole on
    # every change to the window, never filtered, run beside the steps above, with the tours of every page beside them
    # in the integration tests; the target fails where any did not pass or the walk did not run, and the helper's
    # check-main-paths fails where this step or the walk's steps go.
    main_paths=''
    if printf '%s\n' "$changed" | grep -q '^src/ux/'; then
        tours=''
        if [ "$level" = integration ]; then
            tours='WINDOW_FILTER='
        fi
        beside main_paths make -f Makefile.dev test-main-paths $tours
        main_paths=main_paths
    fi
    settle check_named_values check_import_groups check_retired_names check_lint_limits check_touched_functions check_unused_items check_object_privacy check_main_paths check_setting_keys check_type_names check_sound_outputs check_code_forms check_crate_lines \
        rustfmt licenses unused_dependencies clippy tests build $main_paths
    # No item nothing uses, read from rust-analyzer's code index of the workspace, which takes minutes to make, so that
    # only the integration tests run it; the list also names what only tests reach (.claude/core/CODE.md, "The code").
    if [ "$level" = integration ]; then
        beside dead_code sh development/scripts/dead_code.sh "$helper"
        settle dead_code
    fi
    # The boot's frames, timed against a budget of the page's own time between frames, alone once every step above
    # has ended, since each test beside it would lengthen every frame of the computer as a load does.
    if [ -n "$main_paths" ] && [ "$level" = integration ]; then
        beside boot_frames make -f Makefile.dev test-boot-frames
        settle boot_frames
    fi
    # The comparisons a change can affect, by the crates it changed: everything for the set's own layers, the examples,
    # the recorded answers or the comparison itself; the push runs every step whatever changed.
    steps=''
    add() { for step in "$@"; do case " $steps " in *" $step "*) ;; *) steps="$steps $step" ;; esac; done; }
    for path in $changed; do
        case "$path" in
            src/model/*|src/math/*|src/core/*|src/strings/*|src/midi/*|src/music_theory/*|src/synthesis/*|development/helper/*|development/comparisons/*|src/Cargo.*|examples/*|development/scripts/*)
                add load layout migrate save edits pattern_edits render timeline player midi live import wav ;;
            src/engine/*) add render timeline player midi live import wav ;;
            src/exporters/*) add midi live ;;
            src/importers/*) add import ;;
            src/playback/*) add timeline player ;;
        esac
        # The built-in synths' sound, held by the WAV of each song played on them alone, besides any step above.
        case "$path" in
            src/backend/*|src/exporters/*|src/playback/*) add wav ;;
        esac
    done
    # every example held to llamatron's own recorded answers, by the check's build, the steps
    # side by side; a difference shows what differs and stops the check. The architecture diagram is the push's
    # (285 A).
    for step in $steps; do
        beside "$step" "$helper" "compare-$(echo "$step" | tr _ -)"
    done
    settle $steps
    for step in $steps; do
        echo "$step: $(grep 'sets differ\|stops differ' "$results/$step" | tr '\n' ' ')"
    done
fi
# Each step's time, slowest first, and the whole check's (287 A).
if [ -n "$changed" ]; then
    times=$(for timed in "$results"/*.seconds; do echo "$(cat "$timed") $(basename "$timed" .seconds)"; done | sort -rn | awk '{ printf "%s%s %s s", (NR > 1 ? " · " : ""), $2, $1 }')
    echo "check times: $times"
fi
echo "check took $(( $(date +%s) - check_started )) s"
# Everything passed: the level and the stamp of the files as they stand, which development/scripts/commit.sh asks for
# before committing code.
echo "$level $(sh development/scripts/tree_stamp.sh)" > scratch/check_passed_stamp
