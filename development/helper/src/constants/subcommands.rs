// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The helper's name, the command that builds it again, and its subcommands' names, as a person types them.

pub(crate) const PROGRAM: &str = "llamatron-helper";
pub(crate) const BUILT_BY: &str = "make build";

pub(crate) const CHECK_BOOL_PARAMETERS: &str = "check-bool-parameters";
pub(crate) const CHECK_CODE_FORMS: &str = "check-code-forms";
pub(crate) const CHECK_CRATE_LINES: &str = "check-crate-lines";
pub(crate) const CHECK_DEAD_CODE: &str = "check-dead-code";
pub(crate) const CHECK_DUPLICATE_FUNCTIONS: &str = "check-duplicate-functions";
pub(crate) const CHECK_ERROR_TYPES: &str = "check-error-types";
pub(crate) const CHECK_IMPORT_GROUPS: &str = "check-import-groups";
pub(crate) const CHECK_LINT_LIMITS: &str = "check-lint-limits";
pub(crate) const CHECK_MAIN_PATHS: &str = "check-main-paths";
pub(crate) const CHECK_NAMED_VALUES: &str = "check-named-values";
pub(crate) const CHECK_NOTICES: &str = "check-notices";
pub(crate) const CHECK_OBJECT_PRIVACY: &str = "check-object-privacy";
pub(crate) const CHECK_REPEATED_CHAINS: &str = "check-repeated-chains";
pub(crate) const CHECK_REPEATED_CLOSURES: &str = "check-repeated-closures";
pub(crate) const CHECK_REPEATED_MATCHES: &str = "check-repeated-matches";
pub(crate) const CHECK_RETIRED_NAMES: &str = "check-retired-names";
pub(crate) const CHECK_SETTING_KEYS: &str = "check-setting-keys";
pub(crate) const CHECK_SHELL_COMMAND: &str = "check-shell-command";
pub(crate) const CHECK_SOUND_OUTPUTS: &str = "check-sound-outputs";
pub(crate) const CHECK_STALE_BUILD: &str = "check-stale-build";
pub(crate) const CHECK_STYLE: &str = "check-style";
pub(crate) const CHECK_TEST_NAMES: &str = "check-test-names";
pub(crate) const CHECK_TOUCHED_FUNCTIONS: &str = "check-touched-functions";
pub(crate) const CHECK_TYPE_NAMES: &str = "check-type-names";
pub(crate) const CHECK_UNUSED_ITEMS: &str = "check-unused-items";
pub(crate) const CLOSE_LANE: &str = "close-lane";
pub(crate) const COMMIT_DESIGNS: &str = "commit-designs";
pub(crate) const COMPARE_ALL: &str = "compare-all";
pub(crate) const COMPARE_EDITS: &str = "compare-edits";
pub(crate) const COMPARE_IMPORT: &str = "compare-import";
pub(crate) const COMPARE_LAYOUT: &str = "compare-layout";
pub(crate) const COMPARE_LOAD: &str = "compare-load";
pub(crate) const COMPARE_MIDI: &str = "compare-midi";
pub(crate) const COMPARE_MIGRATE: &str = "compare-migrate";
pub(crate) const COMPARE_PATTERN_EDITS: &str = "compare-pattern-edits";
pub(crate) const COMPARE_PLAYER: &str = "compare-player";
pub(crate) const COMPARE_RENDER: &str = "compare-render";
pub(crate) const COMPARE_SAVE: &str = "compare-save";
pub(crate) const COMPARE_TEST_TIMES: &str = "compare-test-times";
pub(crate) const COMPARE_TIMELINE: &str = "compare-timeline";
pub(crate) const COMPARE_WAV: &str = "compare-wav";
pub(crate) const COMPARE_WINDOW_RECORDS: &str = "compare-window-records";
pub(crate) const COUNT_CODE_LINES: &str = "count-code-lines";
pub(crate) const DRAW_MOCKUP_PICTURE: &str = "draw-mockup-picture";
pub(crate) const EXPLAIN: &str = "explain";
pub(crate) const GENERATE_BOOT_ART: &str = "generate-boot-art";
pub(crate) const GENERATE_NOTICES: &str = "generate-notices";
pub(crate) const OPEN_LANE: &str = "open-lane";
pub(crate) const PASSED: &str = "passed";
pub(crate) const PULL_DESIGNS: &str = "pull-designs";
pub(crate) const PUSH_DESIGNS: &str = "push-designs";
pub(crate) const RECORD_MAIN: &str = "record-main";
pub(crate) const RECORD_STEP_TIME: &str = "record-step-time";
pub(crate) const RECORD_WINDOW: &str = "record-window";
pub(crate) const RECORD_WINDOW_FOR: &str = "record-window-for";
pub(crate) const RUN: &str = "run";
pub(crate) const SHOW_HEADROOM: &str = "show-headroom";
pub(crate) const SHOW_PICTURES: &str = "show-pictures";
pub(crate) const SHOW_PICTURE_TIMES: &str = "show-picture-times";
pub(crate) const SHOW_STEP: &str = "show-step";
pub(crate) const SHOW_TIMES: &str = "show-times";
pub(crate) const SORT_RUST_IMPORTS: &str = "sort-rust-imports";
pub(crate) const TIME_TEST: &str = "time-test";

/// The words that ask show-headroom for every effect's own cost, or every type of oscillators' cost.
pub(crate) const EFFECTS_TABLE: &str = "effects";
pub(crate) const OSCILLATORS_TABLE: &str = "oscillators";
