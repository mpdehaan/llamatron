// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's window: the page drawn by the system's web engine, every state held by the window's library. Its command
//! line names the set it opens, a new set where it names none; or opens it on a named capture, or lists the captures
//! (fixture only: these options go in stage 1 with the captures).

use std::process::ExitCode;

use llamatron_ux::captured_pages::capture_start::{UiCaptureStart, UiStartRequest};
use llamatron_ux::window::UiWindow;
use llamatron_ux_tauri::session_thread::UiSessionThread;
use llamatron_ux_tauri::{with_commands, with_window};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let window = match UiStartRequest::read(&arguments) {
        Ok(UiStartRequest::Set(path)) => UiWindow::at_start(path.as_deref()),
        Ok(UiStartRequest::Capture(capture)) => Ok(UiWindow::on_capture(Some(capture))),
        Ok(UiStartRequest::List) => {
            println!("{}", UiCaptureStart::listing());
            return ExitCode::SUCCESS;
        }
        Err(problem) => Err(problem),
    };
    match window {
        Ok(window) => open(window),
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

/// The window opened, until it is closed.
fn open(window: UiWindow) {
    let session = UiSessionThread::start(window);
    let builder = with_window(with_commands(tauri::Builder::default(), session));
    if let Err(error) = builder.run(tauri::generate_context!()) {
        eprintln!("{error}");
    }
}
