// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A test plugin loaded in a process of its own, for a test of what the engine plays through it.

use std::time::Duration;

use llamatron_plugin_host::commands::{PluginAnswer, PluginRole, PluginState, ProcessingMode};
use llamatron_test_plugins::{make_bundle, test_folder, ModuleInfo, TestPluginKind};

use crate::export_progress::ExportProgress;
use crate::plugin_process::{PluginLoad, PluginProcess};

/// The sample rate the test plugins load at.
pub(crate) const RATE: f64 = 48_000.0;
/// How long a test plugin may take to load.
const ANSWER_DEADLINE: Duration = Duration::from_secs(10);

/// A test plugin's process, loaded from a state in a mode, its bundle in a folder of its own by a name.
#[cfg(test)]
pub(crate) fn loaded_test_plugin(
    kind: TestPluginKind,
    state: PluginState,
    mode: ProcessingMode,
    name: &str,
) -> PluginProcess {
    let bundle = make_bundle(&test_folder().join(name), kind, ModuleInfo::Absent);
    let role = match kind {
        TestPluginKind::Synth => PluginRole::Synth,
        TestPluginKind::Effect => PluginRole::Effect,
    };
    let load = PluginLoad { bundle, class: None, role, rate: RATE, mode, state };
    let process = PluginProcess::start(&load).expect("the plugin's process starts");
    let answer = process.wait_for_answer(ANSWER_DEADLINE, &ExportProgress::default());
    assert!(matches!(answer, Some(PluginAnswer::Loaded { .. })), "{answer:?}");
    process
}
