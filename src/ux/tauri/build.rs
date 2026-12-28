// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tauri's own build step: reads `tauri.conf.json` and the capabilities, and readies the built page for embedding: the
//! program's page, or with the tests' door the page built with that door.

/// What cargo sets where the program is built with the tests' door.
const TESTS_DOOR: &str = "CARGO_FEATURE_END_TO_END";
/// What Tauri reads settings from that replace those of `tauri.conf.json`, and the one that names the tests' page.
const SETTINGS: &str = "TAURI_CONFIG";
const TESTS_PAGE: &str = r#"{"build":{"frontendDist":"web/dist"}}"#;
/// What tells cargo to set a variable for the compiler.
const SET_FOR_COMPILER: &str = "cargo:rustc-env=";

fn main() {
    if std::env::var_os(TESTS_DOOR).is_some() {
        std::env::set_var(SETTINGS, TESTS_PAGE);
        // The page is embedded as the program is compiled, which reads the same settings.
        println!("{SET_FOR_COMPILER}{SETTINGS}={TESTS_PAGE}");
    }
    tauri_build::build();
}
