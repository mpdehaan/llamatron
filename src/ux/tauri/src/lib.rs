// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The program with the window, the only code that names Tauri: the session thread that owns the window, the three
//! calls the page makes, what only the engine does (the menu bar, the system's chooser, a file dropped, the system's
//! About), and, built with the feature `end-to-end`, the test door.

mod commands;
pub mod constants;
#[cfg(feature = "end-to-end")]
mod end_to_end;
mod engine;
mod file_chooser;
mod menu_bar;
mod platform;
pub mod session_thread;

use llamatron_ux::window::input::{DroppedFile, UserInput};
use tauri::{Builder, DragDropEvent, Manager, Runtime, WindowEvent};

use crate::commands::push;
use crate::constants::MAIN_WINDOW;
use crate::menu_bar::{choose_menu_item, install_menu_bar};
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

/// The window, shown once the program has started, with the menu bar, the system's chooser and the files dropped on
/// it, the first of which the window is told of; in a build with the test door, off the visible screen with the door
/// open.
pub fn with_window<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    builder
        .plugin(tauri_plugin_dialog::init())
        .on_menu_event(|app, event| choose_menu_item(app, &event))
        .on_window_event(|window, event| {
            if let WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) = event {
                if let Some(path) = paths.first() {
                    let path = path.display().to_string();
                    push(window.app_handle(), UserInput::Dropped(DroppedFile { path }));
                }
            }
        })
        .setup(|app| {
            install_menu_bar(app.handle())?;
            let window =
                app.get_webview_window(MAIN_WINDOW).ok_or(tauri::Error::WebviewNotFound)?;
            #[cfg(feature = "end-to-end")]
            end_to_end::open(app.handle(), &window)?;
            window.show()?;
            Ok(())
        })
}
