// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The checks of the code's style run side by side on the computer's cores, in one command.

use std::process::ExitCode;

use llamatron_synthesis::dsp::threads::map_on_threads;

/// A code reader's run: the arguments given, and the report it adds a line to for each finding.
pub(crate) type Reader = fn(&[String], &mut Vec<String>) -> ExitCode;

/// A code reader that the commit check runs over the whole program, and the arguments it runs it with.
#[derive(Clone, Copy)]
pub(crate) struct StyleCheck {
    pub(crate) reader: Reader,
    arguments: &'static [&'static str],
}

impl StyleCheck {
    pub(crate) const fn new(reader: Reader) -> StyleCheck {
        StyleCheck::with_arguments(reader, &[])
    }

    pub(crate) const fn with_arguments(
        reader: Reader,
        arguments: &'static [&'static str],
    ) -> StyleCheck {
        StyleCheck { reader, arguments }
    }

    /// The lines of its report over the whole program, and its exit code.
    fn read_program(&self) -> (Vec<String>, ExitCode) {
        let arguments: Vec<String> = self.arguments.iter().map(ToString::to_string).collect();
        let mut report = Vec::new();
        let code = (self.reader)(&arguments, &mut report);
        (report, code)
    }
}

/// Runs each check, by its subcommand's name, on a thread of its own, and prints the reports in the checks' order, the
/// name of one that failed above its findings; fails where any did.
pub(crate) fn run_side_by_side(checks: &[(&'static str, StyleCheck)]) -> ExitCode {
    let readings = map_on_threads(checks, |(_, check)| check.read_program());
    let mut has_failed = false;
    for ((name, _), (report, code)) in checks.iter().zip(&readings) {
        if *code != ExitCode::SUCCESS {
            println!("{name}");
            has_failed = true;
        }
        for line in report {
            println!("{line}");
        }
    }
    if has_failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
