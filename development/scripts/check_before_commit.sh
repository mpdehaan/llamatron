#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: the check Claude runs before committing code: the native code's own checks, llamatron held to the Python's frozen answers, and the paths the documents name

# There is no git hook, so that a person editing documents commits at once; Claude
# stages its files and runs this before committing anything that changes code, tests, examples or
# tools, and commits only when it passes (.claude/rules/TESTING.md).

set -e
cd "$(git rev-parse --show-toplevel)"
changed=$( { git diff --name-only HEAD; git ls-files --others --exclude-standard; } | grep -E '^(src/|development/|examples/)' || true)
if [ -n "$changed" ]; then
    # The Rust's own checks: its layout, clippy with every warning an error, its tests in the quick dev build, and the
    # commit check's own build, which the comparisons run (.claude/rules/RUST.md). The steps that take time run side by
    # side, each into a file of its own, which is shown whole where its step fails.
    echo 'check before commit: checking the Rust with cargo'
    PATH="$HOME/.cargo/bin:$PATH"
    # The commit check's build, as optimized as the release but quick to rebuild; build.sh and the push build the
    # release itself (src/Cargo.toml, the commit-check profile).
    built=src/target/commit-check
    # Each step's output, kept for reading after a failure, in a folder of this run's own, so that two checks running
    # at once (one in a worktree) never read each other's results.
    mkdir -p /tmp/claude/llamatron
    results=$(mktemp -d /tmp/claude/llamatron/check_steps.XXXXXX)
    # Run a step beside the others, its output and its exit code kept under its name.
    beside() {
        name=$1
        shift
        ( "$@" > "$results/$name" 2>&1 && code=0 || code=$?; echo "$code" > "$results/$name.code" ) &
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
    # Every value with a meaning is named: no line of the program types a number or a name in place, read from each
    # file's syntax tree (.claude/rules/STYLE.md).
    cargo build --manifest-path src/Cargo.toml --profile commit-check --quiet -p llamatron-checks
    "$built/check-named-values" --everything
    # Each module's use lines in three blocks, std's, other crates' and this crate's (.claude/rules/RUST.md).
    "$built/check-import-groups"
    # No page counts characters, aligns text with a format or writes a box character: the
    # widgets draw (.claude/rules/UX_DRAWING.md, "Drawing").
    "$built/check-page-drawing"
    # No name holds the word python and no comment speaks of the retired program (.claude/rules/RUST.md).
    "$built/check-retired-names"
    # The shape lints' limits in each crate's clippy.toml only go down (.claude/rules/RUST.md, RU5).
    "$built/check-lint-limits"
    # Every function the change touches meets S4's and S8's numbers whole (.claude/rules/STYLE.md, S2).
    "$built/check-touched-functions"
    # Every key that does the same job on many pages is written once in the key table (.claude/rules/STYLE.md, S19).
    "$built/check-shared-keys"
    # No public constant, function or type that nothing names: the compiler warns only of private ones (S14).
    "$built/check-unused-items"
    # The tools the check runs besides Rust's own: cargo-deny for every dependency's license, and cargo-machete for
    # unused dependencies (development/scripts/install_check_tools.sh).
    if ! command -v cargo-deny >/dev/null 2>&1 || ! command -v cargo-machete >/dev/null 2>&1; then
        echo 'check before commit: the check needs its tools: run sh development/scripts/install_check_tools.sh' >&2
        exit 1
    fi
    # clippy, the tests and the build each keep to a folder of their own under src/target, so they run side by side.
    beside rustfmt cargo fmt --manifest-path src/Cargo.toml --all --check
    beside licenses cargo deny --manifest-path src/Cargo.toml --log-level error check licenses bans sources
    beside unused_dependencies cargo machete src development
    beside clippy cargo clippy --manifest-path src/Cargo.toml --workspace --release --all-targets --quiet -- -D warnings
    # The tests a change can affect, by the folders it changed: every crate's for a change under src/, whose crates
    # the tests' own crate uses all together; the tests' crate for the examples, which it plays; a development tool's
    # own alone; none for scripts and documents. The push runs every test whatever changed.
    test_scope=''
    for path in $changed; do
        case "$path" in
            src/*|development/compare/*) test_scope='--workspace' ;;
            examples/*) [ "$test_scope" = '--workspace' ] || test_scope="$test_scope -p llamatron-tests" ;;
            development/song_analyzer/*) [ "$test_scope" = '--workspace' ] || test_scope="$test_scope -p llamatron-song-analyzer" ;;
            development/wizard_preview/*) [ "$test_scope" = '--workspace' ] || test_scope="$test_scope -p llamatron-wizard-preview" ;;
            development/chains/*) [ "$test_scope" = '--workspace' ] || test_scope="$test_scope -p llamatron-chains" ;;
            development/checks/*) [ "$test_scope" = '--workspace' ] || test_scope="$test_scope -p llamatron-checks" ;;
        esac
    done
    if [ -n "$test_scope" ]; then
        # shellcheck disable=SC2086 # the scope is a list of cargo's own arguments
        beside tests cargo test --manifest-path src/Cargo.toml $test_scope --quiet
    else
        echo 0 > "$results/tests.code"
        : > "$results/tests"
    fi
    # The tests' own crate is left out of the build: it holds no part of the program but llamatron under another name.
    beside build cargo build --manifest-path src/Cargo.toml --workspace --exclude llamatron-tests --profile commit-check --quiet
    settle rustfmt licenses unused_dependencies clippy tests build
    # The comparisons a change can affect, by the crates it changed: everything for the set's own layers, the examples,
    # the frozen answers or the comparison itself; the push runs every step whatever changed.
    steps=''
    add() { for step in "$@"; do case " $steps " in *" $step "*) ;; *) steps="$steps $step" ;; esac; done; }
    for path in $changed; do
        case "$path" in
            src/model/*|src/math/*|src/strings/*|development/compare/*|development/comparisons/*|src/Cargo.*|examples/*|development/py_legacy/*|development/scripts/*)
                add load layout migrate save edits pattern_edits render timeline player midi live import wav screens ;;
            src/engine/*) add render timeline player midi live import wav screens ;;
            src/exporters/*) add midi live ;;
            src/importers/*) add import ;;
            src/tracker/*) add edits timeline player screens ;;
        esac
        # The built-in synths' sound, held by the WAV of each song played on them alone, besides any step above.
        case "$path" in
            src/backend/*|src/exporters/*|src/tracker/src/playback/wav.rs|src/tracker/src/playback/sound_spec.rs|src/tracker/src/playback/instrument_sound.rs) add wav ;;
        esac
    done
    # llamatron held to the Python program's frozen answers and its own committed ones, by the check's build, the steps
    # side by side; a difference shows what differs and stops the check.
    LLAMATRON_COMPARER="$built/llamatron-compare"
    export LLAMATRON_COMPARER
    for step in $steps; do
        beside "$step" .venv/bin/python development/scripts/compare_llamatron.py "$step"
    done
    # The crash sweep, beside the comparisons: every key every page offers, at each kind of place, on sets that between
    # them hold every kind of page, where the tracker changed; a key that panics fails the check, with the keys that
    # reach it, and so does a layout problem at 80x24 or 160x50, with where it is.
    sweep=/tmp/claude/llamatron/crash_sweep.txt
    crash_sweep() {
        swept=examples/learning/15_complex_gifts_chain.yml,examples/learning/06_chord_progression_generator.yml,examples/learning/21_guitarify.yml,examples/by_genre/electronic/minimal_techno.yml,src/tests/data/pages/kits.yml
        "$built/llamatron-compare" explore "$swept" > "$sweep" || { grep '^panic\|^layout' "$sweep"; return 1; }
        echo "crash sweep: $(head -1 "$sweep")"
    }
    # The screenshots, beside the sweep: each taken into a scratch folder, never into the documents', so that a
    # screenshot whose keys no longer reach its page fails the check and not the next push.
    shots=/tmp/claude/llamatron/check_screenshots
    take_screenshots() {
        mkdir -p "$shots"
        "$built/llamatron-compare" screenshots "$shots" > "$shots/taken.txt" 2>&1 || { grep -v '^wrote ' "$shots/taken.txt"; return 1; }
        echo "screenshots: $(grep -c '^wrote ' "$shots/taken.txt") taken"
    }
    swept_steps=''
    case " $steps " in
        *" screens "*)
            beside crash_sweep crash_sweep
            beside take_screenshots take_screenshots
            swept_steps='crash_sweep take_screenshots' ;;
    esac
    settle $steps $swept_steps
    for step in $steps; do
        echo "$step: $(grep 'sets differ\|stops differ' "$results/$step" | tr '\n' ' ')"
    done
    for swept in $swept_steps; do
        cat "$results/$swept"
    done
fi
# The Python tools and tests name their values too, until they are replaced.
.venv/bin/python development/scripts/check_named_values.py
# The architecture diagram is made from the code, and fails the check where it is out of date.
.venv/bin/python development/scripts/make_diagrams.py --check || { echo 'the architecture diagram is out of date: run development/scripts/make_diagrams.py'; exit 1; }
# Every path a document names must still exist, and no crate of the program may use a development tool's crate.
.venv/bin/python -m unittest -q development.python.tests.test_doc_paths development.python.tests.test_record development.python.tests.test_check_named_values development.python.tests.test_bump_version development.python.tests.test_compare_answers development.python.tests.test_file_headers development.python.tests.test_tools_stay_out_of_the_program
# Everything passed: the stamp of the files as they stand, which development/scripts/commit.sh asks for before committing code.
sh development/scripts/tree_stamp.sh > /tmp/claude/llamatron/check_passed_stamp
