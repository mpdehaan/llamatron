#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: the check Claude runs before committing code: the native code's own checks, every example held to llamatron's own recorded answers, and the paths the documents name

# There is no git hook, so that a person editing documents commits at once; Claude
# stages its files and runs this before committing anything that changes code, tests, examples or
# tools, and commits only when it passes (CLAUDE.md).

set -e
cd "$(git rev-parse --show-toplevel)"
check_started=$(date +%s)
# The steps that take seconds run first, so that a mistake they find costs seconds and not a whole run (286 A): every
# path a document names must still exist, and no crate of the program may use a development tool's crate.
sh development/scripts/check_repository.sh
changed=$( { git diff --name-only HEAD; git ls-files --others --exclude-standard; } | grep -E '^(src/|development/|examples/)' || true)
if [ -n "$changed" ]; then
    # The window's page, which the window's program embeds when it compiles: its type check and its build, where the
    # change touches the window or the built page is missing.
    page=src/ux/tauri/web
    if printf '%s\n' "$changed" | grep -q '^src/ux/' || [ ! -f "$page/dist/index.html" ]; then
        if [ ! -d "$page/node_modules" ]; then
            echo "check before commit: the window's page needs its packages: run sh setup.sh" >&2
            exit 1
        fi
        npm --prefix "$page" run --silent check
        npm --prefix "$page" run --silent build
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
    # No page counts characters, aligns text with a format or writes a box character: the
    # widgets draw (CLAUDE.md, "Drawing"); and no page or dialog builds a setting's field itself.
    beside check_page_drawing "$helper" check-page-drawing
    # No name holds the word python and no comment speaks of the retired program (CLAUDE.md).
    beside check_retired_names "$helper" check-retired-names
    # The shape lints' limits in each crate's clippy.toml only go down (CLAUDE.md, RU5).
    beside check_lint_limits "$helper" check-lint-limits
    # Every function the change touches meets S4's and S8's numbers whole (CLAUDE.md, S2).
    beside check_touched_functions "$helper" check-touched-functions
    # Every key that does the same job on many pages is written once in the key table (CLAUDE.md, S19).
    beside check_shared_keys "$helper" check-shared-keys
    # No public constant, function or type that nothing names: the compiler warns only of private ones (S14).
    beside check_unused_items "$helper" check-unused-items
    # No object offers a getter or setter of its own for one setting, and nothing outside the settings library reaches a
    # setting by its word (CLAUDE.md, "Objects").
    beside check_object_privacy "$helper" check-object-privacy
    # The window's main paths are walked on every commit to the window, never ignored or filtered (below).
    beside check_main_paths "$helper" check-main-paths
    # Every declared setting is listed by an object of its crate, and no optional one names a default (CLAUDE.md,
    # "Objects").
    beside check_setting_keys "$helper" check-setting-keys
    # No two structs, enums or traits of the workspace share a name, test code included, and every type of the
    # window's crates under src/ux starts with Ui (CLAUDE.md, "Names").
    beside check_type_names "$helper" check-type-names
    # Nothing but the program's own start chooses a sound output device, and only the backend's files that open the
    # sound card and MIDI ports name their libraries, so that every test and tool plays silently.
    beside check_sound_outputs "$helper" check-sound-outputs
    # The tools the check runs besides Rust's own: cargo-deny for every dependency's license, cargo-machete for unused
    # dependencies, and cargo-nextest, which runs every test side by side (development/scripts/install_check_tools.sh).
    if ! command -v cargo-deny >/dev/null 2>&1 || ! command -v cargo-machete >/dev/null 2>&1 \
        || ! command -v cargo-nextest >/dev/null 2>&1; then
        echo 'check before commit: the check needs its tools: run sh development/scripts/install_check_tools.sh' >&2
        exit 1
    fi
    # The window's captured pages, made from the tracker's own screens into scratch/, beside every step below: only
    # the window's crates' tests read them, so those run once the pages are made, after the rest.
    window_crates='-p llamatron-ux -p llamatron-ux-tauri'
    pages_due=''
    if printf '%s\n' "$changed" | grep -q '^src/' || [ ! -f scratch/window_captures/sidebar.json ]; then
        pages_due=window_pages
        beside window_pages cargo run --quiet --manifest-path src/Cargo.toml -p llamatron-ux-captures \
            --profile commit-check -- scratch/window_captures
    fi
    # The tests and the build share the commit-check profile's folder, so each reuses what the other compiled (cargo
    # takes turns at the folder); clippy, which only checks, keeps to its own and runs beside them.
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
            src/*|development/helper/*) test_scope='--workspace' ;;
            examples/*) [ "$test_scope" = '--workspace' ] || test_scope="$test_scope -p llamatron-tests" ;;
            development/checks/*) [ "$test_scope" = '--workspace' ] || test_scope="$test_scope -p llamatron-checks" ;;
        esac
    done
    window_build=
    if [ -n "$test_scope" ]; then
        # While the pages are made, every crate's tests but the window's, which read them and run after.
        first_scope=$test_scope
        if [ -n "$pages_due" ] && [ "$test_scope" = '--workspace' ]; then
            first_scope='--workspace --exclude llamatron-ux --exclude llamatron-ux-tauri'
        fi
        # shellcheck disable=SC2086 # the scope is a list of cargo's own arguments
        beside tests cargo nextest run --manifest-path src/Cargo.toml $first_scope --cargo-profile commit-check --cargo-quiet --status-level fail --final-status-level fail
        # The window's tests are compiled meanwhile, so that once the pages are made they only run.
        if [ "$first_scope" != "$test_scope" ]; then
            window_build=window_tests_built
            # shellcheck disable=SC2086 # the window's crates, a list of cargo's own arguments
            beside window_tests_built cargo nextest run --manifest-path src/Cargo.toml $window_crates --cargo-profile commit-check --cargo-quiet --no-run
        fi
    else
        echo 0 > "$results/tests.code"
        : > "$results/tests"
    fi
    # The tests' own crate is left out of the build: it holds no part of the program but llamatron under another name.
    beside build cargo build --manifest-path src/Cargo.toml --workspace --exclude llamatron-tests --profile commit-check --quiet
    settle check_named_values check_import_groups check_page_drawing check_retired_names check_lint_limits check_touched_functions check_shared_keys check_unused_items check_object_privacy check_main_paths check_setting_keys check_type_names check_sound_outputs \
        rustfmt licenses unused_dependencies clippy tests build $pages_due $window_build
    if [ -n "$pages_due" ] && [ "$test_scope" = '--workspace' ]; then
        # shellcheck disable=SC2086 # the window's crates, a list of cargo's own arguments
        beside window_tests cargo nextest run --manifest-path src/Cargo.toml $window_crates --cargo-profile commit-check --cargo-quiet --status-level fail --final-status-level fail
        settle window_tests
    fi
    # The window's main paths, every way a person opens, moves between and leaves pages, walked headless and whole on
    # every change to the window, never filtered; the target fails where the walk did not run and pass, and the
    # helper's check-main-paths fails where this step or the walk's steps go.
    if printf '%s\n' "$changed" | grep -q '^src/ux/'; then
        make -f Makefile.dev test-main-paths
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
            src/tracker/*) add edits timeline player ;;
        esac
        # The built-in synths' sound, held by the WAV of each song played on them alone, besides any step above.
        case "$path" in
            src/backend/*|src/exporters/*|src/session/src/playback/wav.rs|src/session/src/playback/sound_spec.rs|src/session/src/playback/instrument_sound.rs) add wav ;;
        esac
    done
    # every example held to llamatron's own recorded answers, by the check's build, the steps
    # side by side; a difference shows what differs and stops the check. The screens' test, the screenshots and the
    # architecture diagram are the push's (285 A).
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
# Everything passed: the stamp of the files as they stand, which development/scripts/commit.sh asks for before committing code.
sh development/scripts/tree_stamp.sh > scratch/check_passed_stamp
