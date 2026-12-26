// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's window: the page drawn by the system's web engine, every state held by the window's library. Its command
//! line names the set it opens, a new set where it names none, the sound output it plays to and its launch (the song
//! played as it opens, quitting on its own); for the speed harness,
//! opens the stress table; prints a listing of the computer's sound outputs or MIDI output ports; or, with `--to`,
//! exports the set without opening the window, a line for each song saying where it went.

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use llamatron_ux::terminal_export::UiTerminal;
use llamatron_ux::window::start_request::UiStartRequest;
use llamatron_ux::window::UiWindow;
use llamatron_ux_tauri::platform::{is_interrupted, note_interrupts};
use llamatron_ux_tauri::session_thread::UiSessionThread;
use llamatron_ux_tauri::{with_commands, with_window};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let started = UiStartRequest::read(&arguments).and_then(|request| match request {
        UiStartRequest::Set { set, sound_output, launch } => {
            UiWindow::at_start(set.as_deref(), sound_output, launch).map(open)
        }
        UiStartRequest::StressTable => UiWindow::on_stress_table().map(open),
        UiStartRequest::Listing(listing) => {
            for line in listing.lines() {
                println!("{line}");
            }
            Ok(())
        }
        UiStartRequest::Export(export) => {
            if export.kind.is_played() {
                note_interrupts();
            }
            // How far it has got goes to the terminal, never into a file the errors are sent to.
            let mut errors = std::io::stderr();
            let progress: Option<&mut dyn Write> =
                if errors.is_terminal() { Some(&mut errors) } else { None };
            let lines = &mut std::io::stdout();
            UiTerminal::at_start(lines, progress, &is_interrupted).export(&export)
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

/// The window opened, until it is closed; a recording waiting for its cue is cued by a line of standard input.
fn open(window: UiWindow) {
    let is_waiting_for_cue = window.is_launch_waiting_for_cue();
    let session = UiSessionThread::start(window);
    if is_waiting_for_cue {
        // The reading thread ends by itself once it has cued the launch.
        let _reading = session.cue_launch_on(std::io::BufReader::new(std::io::stdin()));
    }
    let builder = with_window(with_commands(tauri::Builder::default(), session));
    if let Err(error) = builder.run(tauri::generate_context!()) {
        eprintln!("{error}");
    }
}
