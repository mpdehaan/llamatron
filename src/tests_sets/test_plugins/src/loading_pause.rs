// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pause of a test plugin's loading: while a test's file is in its bundle's folder, the plugin does not finish
//! loading, as a plugin that loads slowly or never.

use std::fs;
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use crate::constants::LOADING_PAUSE;

/// How often a paused plugin looks whether it may load.
const PAUSE_STEP: Duration = Duration::from_millis(5);

/// Have the test plugins whose bundles are in a folder not finish loading while the pause's file is there.
pub fn pause_loading(folder: &Path) {
    fs::write(folder.join(LOADING_PAUSE), "").expect("a test folder can be written");
}

/// Let the test plugins of a folder whose loading was paused load.
pub fn resume_loading(folder: &Path) {
    fs::remove_file(folder.join(LOADING_PAUSE)).expect("the loading was paused");
}

/// Wait while a test has paused the loading of the plugins in a folder.
pub(crate) fn wait_while_paused(folder: &Path) {
    while folder.join(LOADING_PAUSE).exists() {
        sleep(PAUSE_STEP);
    }
}
