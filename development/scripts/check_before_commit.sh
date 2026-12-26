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
# Run from the top folder, the one above this script's folder's, wherever it is started from, so that a call by the
# full path of a worktree's own script checks that worktree.
cd "$(dirname "$0")/../.."
. development/scripts/checked_files.sh
check_started=$(date +%s)
check_started_at=$(date '+%Y-%m-%d %H:%M:%S')
# The lock file brought up to date with every Cargo.toml first: cargo rewrites src/Cargo.lock on its first build after
# a change of a library's features, which would otherwise change a checked file while the check ran (3953 A).
PATH="$HOME/.cargo/bin:$PATH" cargo metadata --manifest-path src/Cargo.toml --format-version 1 >/dev/null
# The files as they stand when the check starts, which must stand so when it ends.
stamp=$(sh development/scripts/tree_stamp.sh)
# Each step's output, kept for reading after a failure, in a folder of this run's own, so that two checks running at
# once (one in a worktree) never read each other's results.
mkdir -p scratch
results=$(mktemp -d scratch/check_steps.XXXXXX)
# Run a step, its output, its exit code and its seconds kept under its name; its exit code given back.
timed() {
    name=$1
    shift
    started=$(date +%s)
    "$@" > "$results/$name" 2>&1 && code=0 || code=$?
    echo "$code" > "$results/$name.code"
    echo $(( $(date +%s) - started )) > "$results/$name.seconds"
    return "$code"
}
# Run a step beside the others.
beside() {
    ( timed "$@" ) &
}
# Show a failed step's output and stop the check, once the steps running beside it have ended.
stop_at() {
    wait
    echo "check before commit: $1 failed"
    cat "$results/$1"
    exit 1
}
# Run a step that the steps after it need, stopping the check where it fails.
first() {
    timed "$@" || stop_at "$1"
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
# The steps that take seconds run first, so that a mistake they find costs seconds and not a whole run (286 A): every
# path a document names must still exist, and no crate of the program may use a development tool's crate.
first repository sh development/scripts/check_repository.sh
# The integration tests take every file as changed, so that each step below runs whole; the functional tests take
# what changed since the branch left main, committed or not.
if [ "$1" = --everything ] || [ "$(git rev-parse --abbrev-ref HEAD)" = main ]; then
    level=integration
    changed=$(git ls-files -- $checked_files)
else
    level=functional
    changed=$( {
        git diff --name-only "$(git merge-base HEAD main)" -- $checked_files
        git ls-files --others --exclude-standard -- $checked_files
    } | sort -u)
fi
# The window's page, which the window's program embeds when it compiles, where the change touches the window or the
# built page is missing: its packages installed from its lock file first where npm finds one missing or at another
# version than the lock file pins, as after a package is added, and its tests' build, which the main paths read, made
# before the program's build; its type check, its lint and its layout (as clippy and rustfmt hold the Rust, 1753 A) run
# with the short steps below.
page=src/ux/tauri/web
page_steps=''
if [ -n "$changed" ] && { printf '%s\n' "$changed" | grep -q '^src/ux/' || [ ! -f "$page/dist/index.html" ]; }; then
    if ! npm --prefix "$page" ls --silent >/dev/null 2>&1; then
        first page_packages npm --prefix "$page" ci --no-audit --no-fund --loglevel=error
    fi
    first page_build make -f Makefile.dev page-for-tests
    page_steps='page_types page_lint page_layout'
fi
if [ -n "$changed" ]; then
    # The Rust's own checks: its layout, clippy with every warning an error, its tests, the window's main paths and
    # tours, the code index, the style checks and the comparisons. One build of every crate and every test program,
    # with the tests' features and the window's test door, serves the tests, the tours, the helper's checks and the
    # comparisons, so that nothing is compiled twice; clippy and the code index build into folders of their own beside
    # it. The short steps run one after another on one core beside the long ones. Each step's output goes into a file
    # of its own, which is shown whole where its step fails.
    echo 'check before commit: checking the Rust with cargo'
    PATH="$HOME/.cargo/bin:$PATH"
    # The tools the check runs besides Rust's own: cargo-deny for every dependency's license, cargo-machete for unused
    # dependencies, and cargo-nextest, which runs every test side by side (development/scripts/install_check_tools.sh).
    if ! command -v cargo-deny >/dev/null 2>&1 || ! command -v cargo-machete >/dev/null 2>&1 \
        || ! command -v cargo-nextest >/dev/null 2>&1; then
        echo 'check before commit: the check needs its tools: run sh development/scripts/install_check_tools.sh' >&2
        exit 1
    fi
    # The commit check's build, as optimized as the release but quick to rebuild; build.sh and the push build the
    # release itself (src/Cargo.toml, the commit-check profile). The window's test door is built in, which the tours
    # walk.
    built=src/target/commit-check
    door='--features llamatron-ux-tauri/end-to-end'
    helper="$built/llamatron-helper"
    # The lints, which only check, into a folder of their own, so that they never wait on the build; the page's tests
    # through its test door are linted too, with the feature that builds them.
    beside clippy cargo clippy --manifest-path src/Cargo.toml --workspace --profile commit-check --all-targets $door \
        --target-dir src/target/clippy --quiet -- -D warnings
    # The short steps that need only the source, in turn: the page's type check, lint and layout; the Rust's layout;
    # every dependency's license and source; and no dependency unused.
    source_steps() {
        if [ -n "$page_steps" ]; then
            timed page_types npm --prefix "$page" run --silent check || true
            timed page_lint npm --prefix "$page" run --silent lint || true
            timed page_layout npm --prefix "$page" run --silent format-check || true
        fi
        timed rustfmt cargo fmt --manifest-path src/Cargo.toml --all --check || true
        timed licenses cargo deny --manifest-path src/Cargo.toml --log-level error check licenses bans sources || true
        timed unused_dependencies cargo machete src development || true
    }
    source_steps &
    # Every crate and every test program, which every step below reads.
    timed build cargo build --manifest-path src/Cargo.toml --workspace --all-targets --profile commit-check $door \
        --quiet || stop_at build
    # The tests: every one for the integration tests; for the functional tests, those of the crates the change reaches
    # and the tests crate's folders that use them, and none for scripts and documents. The window's tests through its
    # test door are the main paths' and the tours' (below), never run twice. Each test runs through the helper's
    # time-test, which records how long it took in the main checkout's scratch/test_times/: cargo's name for the
    # program that runs a target's programs is made of this computer's own target.
    test_runner="CARGO_TARGET_$(rustc -vV | sed -n 's/^host: //p' | tr 'a-z.-' 'A-Z__')_RUNNER"
    test_cores=${NEXTEST_TEST_THREADS:-$(getconf _NPROCESSORS_ONLN)}
    test_scope='all()'
    if [ "$level" = functional ]; then
        test_scope=$(printf '%s\n' "$changed" | sh development/scripts/test_scope.sh)
    fi
    tests=''
    if [ -n "$test_scope" ]; then
        beside tests env "$test_runner=$(pwd)/$helper time-test" "LLAMATRON_CHECK_STARTED=$check_started_at" \
            "LLAMATRON_CHECK_CORES=$test_cores" \
            cargo nextest run --manifest-path src/Cargo.toml --config-file development/scripts/nextest.toml \
            --workspace $door \
            -E "($test_scope) - binary_id(llamatron-ux-tauri::end_to_end)" --cargo-profile commit-check --cargo-quiet \
            --status-level fail --final-status-level fail --no-tests pass
        tests=tests
    fi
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
    # No item nothing uses, read from rust-analyzer's code index of the workspace, which takes minutes to make, so that
    # only the integration tests run it, beside the tests; the list also names what only tests reach
    # (.claude/core/CODE.md, "The code").
    dead_code=''
    if [ "$level" = integration ]; then
        beside dead_code sh development/scripts/dead_code.sh "$helper"
        dead_code=dead_code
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
    # The style checks, read from each file's syntax tree by llamatron-helper, then every example held to llamatron's
    # own recorded answers, in turn on one core beside the tests; a difference shows what differs and stops the check.
    # The architecture diagram is the push's (285 A).
    style_checks='check_named_values check_import_groups check_retired_names check_lint_limits check_touched_functions check_unused_items check_object_privacy check_main_paths check_setting_keys check_type_names check_sound_outputs check_code_forms check_crate_lines check_error_types'
    helper_steps() {
        # Every value with a meaning is named: no line of the program types a number or a name in place (CLAUDE.md).
        timed check_named_values "$helper" check-named-values --everything || true
        # Each module's use lines in three blocks, std's, other crates' and this crate's (CLAUDE.md).
        timed check_import_groups "$helper" check-import-groups || true
        # No name holds the word python and no comment speaks of the retired program (CLAUDE.md).
        timed check_retired_names "$helper" check-retired-names || true
        # The shape lints' limits in each crate's clippy.toml only go down (.claude/core/CODE.md, "The code").
        timed check_lint_limits "$helper" check-lint-limits || true
        # Every function the change touches meets the shape lints' numbers whole (.claude/core/CODE.md, "The code").
        timed check_touched_functions "$helper" check-touched-functions || true
        # No public constant, function or type that nothing names: the compiler warns only of private ones
        # (.claude/core/CODE.md, "The code").
        timed check_unused_items "$helper" check-unused-items || true
        # No object offers a getter or setter of its own for one setting, and nothing outside the settings library
        # reaches a setting by its word (.claude/core/CODE.md, "Objects and settings").
        timed check_object_privacy "$helper" check-object-privacy || true
        # The window's main paths are walked on every commit to the window, never ignored or filtered (above).
        timed check_main_paths "$helper" check-main-paths || true
        # Every declared setting is listed by an object of its crate, and no optional one names a default
        # (.claude/core/CODE.md, "Objects and settings").
        timed check_setting_keys "$helper" check-setting-keys || true
        # No two structs, enums or traits of the workspace share a name, test code included, and every type of the
        # window's crates under src/ux starts with Ui (.claude/core/CODE.md, "The code").
        timed check_type_names "$helper" check-type-names || true
        # Nothing but the program's own start chooses a sound output device, and only the backend's files that open
        # the sound card and MIDI ports name their libraries, so that every test and tool plays silently.
        timed check_sound_outputs "$helper" check-sound-outputs || true
        # No macro of the code's own, no getter named get_, unsafe only in the files that call the operating
        # system, the sampler or a hosted plugin, and no number written as text but what a person types and the files
        # that read or write numbers as text (.claude/core/CODE.md, "The code", "Shape and names").
        timed check_code_forms "$helper" check-code-forms || true
        # Each crate uses only the crates its line in .claude/core/CODE.md names, and the checks' table of crates and
        # those lines agree (.claude/core/CODE.md, "Crates").
        timed check_crate_lines "$helper" check-crate-lines || true
        # A function of the program that can fail returns its crate's error type, never a text, and no conversion of
        # an error is written the same in three or more places (.claude/core/CODE.md, "The code").
        timed check_error_types "$helper" check-error-types || true
        for step in $steps; do
            timed "$step" "$helper" "compare-$(echo "$step" | tr _ -)" || true
        done
    }
    helper_steps &
    settle $page_steps rustfmt licenses unused_dependencies clippy $style_checks $steps $tests $main_paths $dead_code
    for step in $steps; do
        echo "$step: $(grep 'sets differ\|stops differ' "$results/$step" | tr '\n' ' ')"
    done
fi
# Each step's time, slowest first, and the whole check's (287 A).
times=$(for timed in "$results"/*.seconds; do echo "$(cat "$timed") $(basename "$timed" .seconds)"; done | sort -rn | awk '{ printf "%s%s %s s", (NR > 1 ? " · " : ""), $2, $1 }')
echo "check times: $times"
echo "check took $(( $(date +%s) - check_started )) s"
# A file written while the check ran was read by some of its steps as it was and by others as it is, so that nothing
# was checked whole.
if [ "$(sh development/scripts/tree_stamp.sh)" != "$stamp" ]; then
    echo 'check before commit: a checked file changed while the check ran: run it again' >&2
    exit 1
fi
# Everything passed: the level and the stamp of the files checked, which development/scripts/commit.sh asks for
# before committing code.
echo "$level $stamp" > scratch/check_passed_stamp
