// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's window: the page drawn by the system's web engine, every state held by the window's library.

use llamatron_ux::window::UxWindow;
use llamatron_ux_tauri::session_thread::SessionThread;
use llamatron_ux_tauri::{with_commands, with_window};

fn main() {
    let session = SessionThread::start(UxWindow::default());
    let builder = with_window(with_commands(tauri::Builder::default(), session));
    if let Err(error) = builder.run(tauri::generate_context!()) {
        eprintln!("{error}");
    }
}
