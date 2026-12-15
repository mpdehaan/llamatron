// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of the window's tests: while `RECORD_VARIABLE` names a folder, every description the window gives, its
//! lights and each list of what the engine was asked for are written there in order, one line an entry, one file a
//! test, for `llamatron-helper compare-records` to hold two records of the code to each other.

use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::Path;

use crate::description::window::UiWindowDescription;
use crate::lights::UiLightReport;
use crate::testing::constants::{DESCRIPTION_ENTRY, RECORD_EXTENSION, REQUESTS_ENTRY, UNNAMED};
use crate::window::constants::{LIGHTS_ENTRY, RECORD_VARIABLE};
use crate::window::engine_request::UiEngineRequest;

/// A description and the lights beside it written to the record.
pub(crate) fn record_description(description: &UiWindowDescription, lights: &UiLightReport) {
    let described = serde_json::to_string(description).expect("a description is written as JSON");
    record_line(DESCRIPTION_ENTRY, &described);
    record_line(
        LIGHTS_ENTRY,
        &serde_json::to_string(lights).expect("the lights are written as JSON"),
    );
}

/// What the engine was asked for, written to the record.
pub(crate) fn record_requests(requests: &[UiEngineRequest]) {
    record_line(REQUESTS_ENTRY, &format!("{requests:?}"));
}

/// One entry appended to the test's file of the record, where a record is being made.
fn record_line(entry: &str, text: &str) {
    let Ok(folder) = std::env::var(RECORD_VARIABLE) else {
        return;
    };
    let thread = std::thread::current();
    let test = thread.name().unwrap_or(UNNAMED).replace("::", ".");
    let path = Path::new(&folder).join(format!("{test}.{RECORD_EXTENSION}"));
    let mut file =
        OpenOptions::new().create(true).append(true).open(path).expect("the record's file opens");
    writeln!(file, "{entry} {text}").expect("the record's file is written");
}
