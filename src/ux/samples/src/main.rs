// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's sample pages written into a folder, and how many and how long it took said.
//!
//!     llamatron-window-samples FOLDER

use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::{
    ERR_WINDOW_SAMPLES, MSG_WINDOW_SAMPLES_USAGE, MSG_WINDOW_SAMPLES_WRITTEN,
};
use llamatron_ux_samples::write_samples;

fn main() -> ExitCode {
    let started = Instant::now();
    let Some(folder) = std::env::args().nth(1) else {
        eprintln!("{MSG_WINDOW_SAMPLES_USAGE}");
        return ExitCode::FAILURE;
    };
    match write_samples(Path::new(&folder)) {
        Ok(written) => {
            let seconds = format!("{:.1}", started.elapsed().as_secs_f64());
            let words = [(fill::COUNT, written.into()), (fill::TEXT, seconds.as_str().into())];
            println!("{}", named(MSG_WINDOW_SAMPLES_WRITTEN, &words));
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{}", named(ERR_WINDOW_SAMPLES, &[(fill::TEXT, problem.as_str().into())]));
            ExitCode::FAILURE
        }
    }
}
