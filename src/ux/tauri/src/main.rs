// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's window: the page drawn by the system's web engine, every state held by the window's library. Its command
//! line opens it on a named sample, or lists the samples (fixture only: these options go in stage 1 with the samples).

use std::process::ExitCode;

use llamatron_ux::sample_pages::sample_start::{SampleRequest, SampleStart};
use llamatron_ux::window::UxWindow;
use llamatron_ux_tauri::session_thread::SessionThread;
use llamatron_ux_tauri::{with_commands, with_window};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match SampleRequest::read(&arguments) {
        Ok(SampleRequest::List) => println!("{}", SampleStart::listing()),
        Ok(SampleRequest::Open(sample)) => open(UxWindow::on_sample(sample)),
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

/// The window opened, until it is closed.
fn open(window: UxWindow) {
    let session = SessionThread::start(window);
    let builder = with_window(with_commands(tauri::Builder::default(), session));
    if let Err(error) = builder.run(tauri::generate_context!()) {
        eprintln!("{error}");
    }
}
