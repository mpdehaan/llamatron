// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's window: the page drawn by the system's web engine, every state held by the window's library. Its command
//! line opens it on a named capture, or lists the captures (fixture only: these options go in stage 1 with the captures).

use std::process::ExitCode;

use llamatron_ux::captured_pages::capture_start::{UiCaptureRequest, UiCaptureStart};
use llamatron_ux::window::UiWindow;
use llamatron_ux_tauri::session_thread::UiSessionThread;
use llamatron_ux_tauri::{with_commands, with_window};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match UiCaptureRequest::read(&arguments) {
        Ok(UiCaptureRequest::List) => println!("{}", UiCaptureStart::listing()),
        Ok(UiCaptureRequest::Open(capture)) => open(UiWindow::on_capture(capture)),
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
