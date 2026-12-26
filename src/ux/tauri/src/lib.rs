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
mod error;
mod file_chooser;
mod menu_bar;
pub mod platform;
pub mod session_thread;

use llamatron_ux::description::menu_bar::MENU_BAR;
use llamatron_ux::window::input::{UiDroppedFile, UiUserInput};
use tauri::{
    Builder, DragDropEvent, Manager, PhysicalPosition, PhysicalSize, Runtime, WebviewWindow,
    WindowEvent,
};

use crate::commands::{play_key, push};
use crate::constants::{MAIN_WINDOW, SCREEN_SHARE};
use crate::engine::carry_out;
use crate::menu_bar::{choose_menu_item, install_menu_bar};
use crate::session_thread::UiSessionThread;

/// The calls the page makes and the thread they reach: what the program and its tests share, with no window.
pub fn with_commands<R: Runtime>(builder: Builder<R>, session: UiSessionThread) -> Builder<R> {
    builder.manage(session).invoke_handler(tauri::generate_handler![
        commands::describe,
        commands::perform,
        commands::lights,
        #[cfg(feature = "end-to-end")]
        end_to_end::door_answer,
    ])
}

/// The window, shown once the program has started under the program's name, with the menu bar, the system's chooser and the files dropped on
/// it, the first of which the window is told of, its close button asking the window first, and what the session
/// thread's ticks ask of the engine carried out; in a build with the test door, off the visible screen with the door
/// open.
pub fn with_window<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    builder
        .plugin(tauri_plugin_dialog::init())
        .on_menu_event(|app, event| choose_menu_item(app, &event))
        .on_window_event(|window, event| match event {
            WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                if let Some(path) = paths.first() {
                    let path = path.display().to_string();
                    push(window.app_handle(), UiUserInput::Dropped(UiDroppedFile { path }));
                }
            }
            // The window asks first where the set has unsaved changes, and quits itself.
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                push(window.app_handle(), UiUserInput::Closing);
            }
            _ => {}
        })
        .setup(|app| {
            install_menu_bar(app.handle())?;
            let engine = app.handle().clone();
            let session = app.state::<UiSessionThread>();
            session.carry_out_ticks_with(move |requests| carry_out(&engine, requests));
            let keys = app.handle().clone();
            session.send_keyboard_keys(move |key| play_key(&keys, key));
            let window =
                app.get_webview_window(MAIN_WINDOW).ok_or(tauri::Error::WebviewNotFound)?;
            // The window bears the program's name, the title of the bar's first menu, which the system makes the
            // program's own.
            if let Some(program_menu) = MENU_BAR.first() {
                window.set_title(program_menu.title)?;
            }
            fit_to_screen(&window)?;
            #[cfg(feature = "end-to-end")]
            end_to_end::open(app.handle(), &window)?;
            window.show()?;
            Ok(())
        })
}

/// The window as it opens: nine tenths of the screen's room (the screen less the menu bar and the Dock) each way, in
/// its middle, never smaller than the least size `tauri.conf.json` gives it; left as it is where no screen is found.
fn fit_to_screen<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    let Some(screen) = window.current_monitor()? else {
        return Ok(());
    };
    let room = screen.work_area();
    let least = window.inner_size()?;
    let share = |length: u32| length / SCREEN_SHARE.1 * SCREEN_SHARE.0;
    let size = PhysicalSize::new(
        share(room.size.width).max(least.width),
        share(room.size.height).max(least.height),
    );
    let margin =
        |room: u32, length: u32| i32::try_from(room.saturating_sub(length) / 2).unwrap_or(0);
    let position = PhysicalPosition::new(
        room.position.x + margin(room.size.width, size.width),
        room.position.y + margin(room.size.height, size.height),
    );
    window.set_size(size)?;
    window.set_position(position)
}
