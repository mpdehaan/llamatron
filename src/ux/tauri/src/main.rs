// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's window: the page drawn by the system's web engine, every state held by the window's library. Its command
//! line names the set it opens, a new set where it names none; for the speed harness, opens the stress table; or, with
//! `--to`, exports the set without opening the window, a line for each song saying where it went.

use std::process::ExitCode;

use llamatron_ux::window::start_request::UiStartRequest;
use llamatron_ux::window::UiWindow;
use llamatron_ux_tauri::session_thread::UiSessionThread;
use llamatron_ux_tauri::{with_commands, with_window};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let started = UiStartRequest::read(&arguments).and_then(|request| match request {
        UiStartRequest::Set(path) => UiWindow::at_start(path.as_deref()).map(open),
        UiStartRequest::StressTable => UiWindow::on_stress_table().map(open),
        UiStartRequest::Export(export) => {
            export.write().map(|lines| lines.iter().for_each(|line| println!("{line}")))
        }
    });
    match started {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

/// The window opened, until it is closed.
fn open(window: UiWindow) {
    let session = UiSessionThread::start(window);
    let builder = with_window(with_commands(tauri::Builder::default(), session));
    if let Err(error) = builder.run(tauri::generate_context!()) {
        eprintln!("{error}");
    }
}
