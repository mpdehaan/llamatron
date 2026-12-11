// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The program with the window, the only code that names Tauri: the session thread that owns the window, the three
//! calls the page makes, and, built with the feature `end-to-end`, the test door.

mod commands;
pub mod constants;
#[cfg(feature = "end-to-end")]
mod end_to_end;
pub mod session_thread;

use tauri::{Builder, Manager, Runtime};

use crate::constants::MAIN_WINDOW;
use crate::session_thread::SessionThread;

/// The calls the page makes and the thread they reach: what the program and its tests share, with no window.
pub fn with_commands<R: Runtime>(builder: Builder<R>, session: SessionThread) -> Builder<R> {
    builder.manage(session).invoke_handler(tauri::generate_handler![
        commands::describe,
        commands::perform,
        commands::lights,
        #[cfg(feature = "end-to-end")]
        end_to_end::door_answer,
    ])
}

/// The window, shown once the program has started; in a build with the test door, off the visible screen with the
/// door open.
pub fn with_window<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    builder.setup(|app| {
        let window = app.get_webview_window(MAIN_WINDOW).ok_or(tauri::Error::WebviewNotFound)?;
        #[cfg(feature = "end-to-end")]
        end_to_end::open(app.handle(), &window)?;
        window.show()?;
        Ok(())
    })
}
