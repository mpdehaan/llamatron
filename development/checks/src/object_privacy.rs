// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that an object's settings stay inside it (.claude/rules/RUST.md, OB8): no object of the model offers a
//! public door that reads or writes a setting by its name, and no file outside the model goes through such a door. The
//! objects not yet moved onto typed getters and setters, and the files that still use their doors, are listed here, and
//! the lists only shrink.
//!
//! Run with no arguments, it reads every Rust file of `src/` and `development/`; with files named, each of them. It
//! prints each door it finds, and fails where it prints any.

use std::process::ExitCode;

use llamatron_checks::{
    every_rust_file, rust_names, FAILED, REPORTED, RUST_SUFFIX, SAMPLES, UNPARSED, UNREADABLE,
};
use syn::visit::Visit;
use syn::{ExprMethodCall, ImplItem, ItemImpl, Type, Visibility};

/// The model's crate, whose objects' own files hold their doors: from the top folder, or deeper, as a test's sample of
/// the model stands.
const MODEL: &str = "src/model/";
const MODEL_INSIDE: &str = "/src/model/";
/// The objects whose settings are still read and written by name: a generator's settings.
const NOT_YET_MOVED_TYPES: [&str; 1] = ["GeneratorSettings"];
/// The files outside the model that still use a generator's by-name doors.
const NOT_YET_MOVED_FILES: [&str; 27] = [
    "development/song_analyzer/src/roles.rs",
    "src/tests/playing/accompaniment_guitar.rs",
    "src/tests/playing/musician_over_accompaniment.rs",
    "src/tests/support/accompaniments.rs",
    "src/tracker/src/pages/generators/chords_editor/mod.rs",
    "src/tracker/src/pages/generators/generator_editor/generator_fields.rs",
    "src/tracker/src/pages/generators/generator_editor/tables.rs",
    "src/tracker/src/pages/generators/generator_editor/view_fields.rs",
    "src/tracker/src/pages/generators/generator_editor/views/choice.rs",
    "src/tracker/src/pages/generators/generator_editor/views/gauge.rs",
    "src/tracker/src/pages/generators/generator_editor/views/guitar_bar.rs",
    "src/tracker/src/pages/generators/generator_editor/views/inherited_choice.rs",
    "src/tracker/src/pages/generators/generator_editor/views/number.rs",
    "src/tracker/src/pages/generators/generator_editor/views/octave.rs",
    "src/tracker/src/pages/generators/generator_editor/views/offsets.rs",
    "src/tracker/src/pages/generators/generator_editor/views/progression.rs",
    "src/tracker/src/pages/generators/generator_editor/views/restart.rs",
    "src/tracker/src/pages/generators/generator_editor/views/section.rs",
    "src/tracker/src/pages/generators/generator_editor/views/sections.rs",
    "src/tracker/src/pages/generators/generator_editor/views/toggle.rs",
    "src/tracker/src/pages/generators/generator_editor/views/track.rs",
    "src/tracker/src/pages/generators/generator_ref.rs",
    "src/wizard/src/writing/guitarist.rs",
    "src/wizard/src/writing/keys_band.rs",
    "src/wizard/src/writing/mod.rs",
    "src/wizard/src/writing/phrasing.rs",
    "src/wizard/src/writing/timing.rs",
];
/// The arguments of each door: a read takes the setting's name, a write its name and its data. A method of the same
/// name that takes other arguments, such as the settings library's read of a page's target, is not a door.
const READ_ARGUMENTS: usize = 1;
const WRITE_ARGUMENTS: usize = 2;
/// What a report says.
const OFFERS_A_DOOR: &str =
    "an object offers a public door to its settings by name: give it typed getters and setters";
const USES_A_DOOR: &str =
    "a setting is read or written by its name: use the object's typed getter or setter";

/// The doors a file offers or goes through, by line.
struct Doors {
    in_model: bool,
    found: Vec<(usize, &'static str)>,
}

/// Whether a method is a door, by its name and its count of arguments.
fn is_door(name: &str, arguments: usize) -> bool {
    (name == rust_names::STORED_VALUE && arguments == READ_ARGUMENTS)
        || (name == rust_names::SET_WRITTEN && arguments == WRITE_ARGUMENTS)
}

/// The name of the type an impl block is for, where it is a plain path.
fn type_name(implemented: &ItemImpl) -> Option<String> {
    let Type::Path(path) = implemented.self_ty.as_ref() else {
        return None;
    };
    path.path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}

/// The line of each public door an impl block offers, for a type already moved.
fn offered_doors(implemented: &ItemImpl) -> Vec<usize> {
    let moved =
        type_name(implemented).is_none_or(|name| !NOT_YET_MOVED_TYPES.contains(&name.as_str()));
    if !moved {
        return Vec::new();
    }
    let mut lines = Vec::new();
    for item in &implemented.items {
        let ImplItem::Fn(function) = item else {
            continue;
        };
        let name = function.sig.ident.to_string();
        let is_public = !matches!(function.vis, Visibility::Inherited);
        let takes = function.sig.inputs.len().saturating_sub(1);
        if is_public && is_door(&name, takes) {
            lines.push(function.sig.ident.span().start().line);
        }
    }
    lines
}

impl<'tree> Visit<'tree> for Doors {
    fn visit_item_impl(&mut self, implemented: &'tree ItemImpl) {
        if self.in_model {
            let offered = offered_doors(implemented);
            self.found
                .extend(offered.into_iter().map(|line| (line, OFFERS_A_DOOR)));
        }
        syn::visit::visit_item_impl(self, implemented);
    }

    fn visit_expr_method_call(&mut self, call: &'tree ExprMethodCall) {
        let name = call.method.to_string();
        if !self.in_model && is_door(&name, call.args.len()) {
            self.found
                .push((call.method.span().start().line, USES_A_DOOR));
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}

/// Each door a file offers or goes through, by line, or why the file cannot be read.
fn doors_of(path: &str) -> Result<Vec<(usize, &'static str)>, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    let tree =
        syn::parse_file(&text).map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?;
    let mut doors = Doors {
        in_model: path.starts_with(MODEL) || path.contains(MODEL_INSIDE),
        found: Vec::new(),
    };
    doors.visit_file(&tree);
    doors.found.sort_unstable();
    Ok(doors.found)
}

/// Whether the check reads a file: a Rust file that is neither a sample nor listed as not yet moved.
fn is_read(path: &str) -> bool {
    let listed = NOT_YET_MOVED_FILES.contains(&path);
    path.ends_with(RUST_SUFFIX) && !path.starts_with(SAMPLES) && !listed
}

/// Report every door outside its object, and fail where there is one or a file cannot be read.
fn main() -> ExitCode {
    let named: Vec<String> = std::env::args().skip(1).collect();
    let files = if named.is_empty() {
        every_rust_file()
    } else {
        named
    };
    let (mut reported, mut unreadable) = (false, false);
    for path in files.iter().filter(|path| is_read(path)) {
        match doors_of(path) {
            Ok(found) => {
                for (line, why) in found {
                    println!("{path}:{line}: {why}");
                    reported = true;
                }
            }
            Err(problem) => {
                eprintln!("{problem}");
                unreadable = true;
            }
        }
    }
    if unreadable {
        ExitCode::from(FAILED)
    } else if reported {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
