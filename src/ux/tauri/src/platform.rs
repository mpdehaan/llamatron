// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one layer of code that calls the operating system (answer 972): Ctrl+C in a terminal noted, in place of ending the
//! program at once; and, for the test door, a system's Edit item chosen. On macOS the item is asked of the application on
//! the main thread; elsewhere there is none yet.

use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(feature = "end-to-end")]
use tauri::Runtime;

/// Whether Ctrl+C was pressed since the program began to note it.
static INTERRUPTED: AtomicBool = AtomicBool::new(false);

/// Note Ctrl+C from now on, in place of ending the program, so that what is under way ends in order.
#[expect(
    unsafe_code,
    reason = "a signal is caught through the system's own call, the block saying why it is sound"
)]
pub fn note_interrupts() {
    extern "C" fn note(_: libc::c_int) {
        INTERRUPTED.store(true, Ordering::Relaxed);
    }
    let handler: extern "C" fn(libc::c_int) = note;
    // SAFETY: the handler is a function of the kind the call takes, there for as long as the program runs, and only
    // stores an atomic value, which a signal's handler may do.
    unsafe {
        libc::signal(libc::SIGINT, handler as libc::sighandler_t);
    }
}

/// Whether Ctrl+C was pressed since `note_interrupts`.
pub fn is_interrupted() -> bool {
    INTERRUPTED.load(Ordering::Relaxed)
}

/// For the test door: a system's Edit item chosen, its action sent to the web view as the item sends it to the view
/// with the caret.
#[cfg(all(target_os = "macos", feature = "end-to-end"))]
#[expect(
    unsafe_code,
    reason = "the system's editing action is sent through its own call, the block saying why it is sound"
)]
pub(crate) fn choose_system_item<R: Runtime>(
    window: &tauri::WebviewWindow<R>,
    item: llamatron_ux::description::menu_bar::SystemMenuItem,
) -> tauri::Result<()> {
    use llamatron_ux::description::menu_bar::SystemMenuItem;
    use objc2::runtime::AnyObject;
    use objc2::{sel, MainThreadMarker};
    use objc2_app_kit::NSApplication;

    let action = match item {
        SystemMenuItem::Cut => sel!(cut:),
        SystemMenuItem::Copy => sel!(copy:),
        SystemMenuItem::Paste => sel!(paste:),
        SystemMenuItem::Delete => sel!(delete:),
    };
    window.with_webview(move |webview| {
        let view = webview.inner().cast::<AnyObject>();
        if let Some(main_thread) = MainThreadMarker::new() {
            // SAFETY: the action is one of the responder's editing actions, which take a sender, and the target is
            // the window's own web view, alive while this runs on the main thread.
            unsafe {
                NSApplication::sharedApplication(main_thread).sendAction_to_from(
                    action,
                    view.as_ref(),
                    None,
                );
            }
        }
    })
}

/// No system's Edit items outside macOS yet.
#[cfg(all(not(target_os = "macos"), feature = "end-to-end"))]
pub(crate) fn choose_system_item<R: Runtime>(
    _: &tauri::WebviewWindow<R>,
    _: llamatron_ux::description::menu_bar::SystemMenuItem,
) -> tauri::Result<()> {
    Ok(())
}
