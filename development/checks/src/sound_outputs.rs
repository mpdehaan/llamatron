// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that nothing but the program's own start reaches the computer's sound and MIDI outputs, so that every
//! test and tool plays silently: a sound output device is chosen (`SoundOutput::Device` built) only in the start, and the
//! libraries that open the sound card and MIDI ports are named only in the backend's files that open them.
//!
//! Run with no arguments, it reads every Rust file of `src/` and `development/`; with files named, each of them. It
//! prints each place that reaches an output elsewhere, and fails where it prints any.

use std::process::ExitCode;

use syn::visit::Visit;
use syn::{ExprPath, Ident, Path, UseTree};

use crate::{every_rust_file, exit_code, read_trees, rust_names, BUILT, RUST_SUFFIX, SAMPLES};

/// The one file that chooses a device, and the files that list and open the sound card and MIDI ports by their libraries,
/// a sound input and a MIDI input among them.
const CHOOSES_A_DEVICE: &str = "src/playback/src/realtime/sound_output.rs";
const OPEN_OUTPUTS: [&str; 7] = [
    "src/backend/src/audio/devices.rs",
    "src/backend/src/audio/player.rs",
    "src/backend/src/daemon/sending.rs",
    "src/backend/src/input/stream.rs",
    "src/backend/src/midi_input.rs",
    "src/backend/src/sender/coremidi.rs",
    "src/backend/src/sender/outputs.rs",
];
/// The libraries that open an output; the type of where the sound goes, and its device's value.
const OUTPUT_LIBRARIES: [&str; 3] = [rust_names::CPAL, rust_names::COREMIDI, rust_names::MIDIR];
const SOUND_OUTPUT: &str = "SoundOutput";
const DEVICE: &str = "Device";
/// What a report says.
const CHOOSES_IT: &str =
    "chooses a sound output device: only the program's start does, so that tests play silently";
const OPENS_IT: &str = "names a library that opens the sound card or MIDI ports outside the backend's files that open them";

/// The places of a file that reach an output, by line and what each does.
#[derive(Default)]
struct OutputFinder {
    choices: Vec<usize>,
    libraries: Vec<usize>,
}

impl OutputFinder {
    /// Put a path's first name among the libraries' places where it names one of them.
    fn look_at(&mut self, first: &Ident) {
        if OUTPUT_LIBRARIES.iter().any(|library| first == library) {
            self.libraries.push(first.span().start().line);
        }
    }
}

impl<'tree> Visit<'tree> for OutputFinder {
    fn visit_expr_path(&mut self, expression: &'tree ExprPath) {
        let names: Vec<&Ident> = expression
            .path
            .segments
            .iter()
            .map(|segment| &segment.ident)
            .collect();
        if let [.., kind, value] = names.as_slice() {
            if *kind == SOUND_OUTPUT && *value == DEVICE {
                self.choices.push(value.span().start().line);
            }
        }
        syn::visit::visit_expr_path(self, expression);
    }

    fn visit_path(&mut self, path: &'tree Path) {
        if let Some(first) = path.segments.first() {
            self.look_at(&first.ident);
        }
        syn::visit::visit_path(self, path);
    }

    /// Only a use line's first name can name a library; the names after it are a crate's own.
    fn visit_use_tree(&mut self, tree: &'tree UseTree) {
        if let UseTree::Path(path) = tree {
            self.look_at(&path.ident);
        }
    }
}

/// Whether the check reads a file: a Rust file that is neither built nor a sample.
fn is_read(path: &str) -> bool {
    path.ends_with(RUST_SUFFIX) && !path.contains(BUILT) && !path.starts_with(SAMPLES)
}

/// Report every place a file reaches an output where it may not, and fail where there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let files: Vec<String> = if arguments.is_empty() {
        every_rust_file()
    } else {
        arguments.to_vec()
    };
    let read: Vec<String> = files.into_iter().filter(|path| is_read(path)).collect();
    let (trees, reading) = read_trees(&read);
    for (path, tree) in &trees {
        let mut finder = OutputFinder::default();
        finder.visit_file(tree);
        if !path.ends_with(CHOOSES_A_DEVICE) {
            report.extend(
                finder
                    .choices
                    .iter()
                    .map(|line| format!("{path}:{line}: {CHOOSES_IT}")),
            );
        }
        if !OPEN_OUTPUTS.iter().any(|opener| path.ends_with(opener)) {
            report.extend(
                finder
                    .libraries
                    .iter()
                    .map(|line| format!("{path}:{line}: {OPENS_IT}")),
            );
        }
    }
    exit_code(report, reading)
}
