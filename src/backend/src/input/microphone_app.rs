// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person is told where llamatron may not use the audio inputs, naming the app that they are to allow: macOS
//! counts a program started from a terminal to the terminal's app, and lists that app alone in System Settings.

#[cfg(any(target_os = "macos", test))]
use std::collections::BTreeMap;
#[cfg(any(target_os = "macos", test))]
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::process::Command;

use llamatron_strings::text::fill;
use llamatron_strings::{midi_devices, named};

/// The system's program that lists the processes, and what makes it list each one's number, its parent's and the file of
/// its program, with no heading.
#[cfg(target_os = "macos")]
const PROCESS_LISTER: &str = "/bin/ps";
#[cfg(target_os = "macos")]
const LIST_WITH_PARENTS: [&str; 2] = ["-axo", "pid=,ppid=,comm="];

/// The ending of the name of the folder that an app is.
#[cfg(any(target_os = "macos", test))]
const APP_ENDING: &str = ".app";

/// What a person is told where the system refuses llamatron its inputs.
pub(crate) fn inputs_not_allowed() -> String {
    not_allowed_text(starting_app().as_deref())
}

/// What a person is told where a device's input brings complete silence.
pub(crate) fn input_is_silent(device: &str) -> String {
    silent_text(device, starting_app().as_deref())
}

fn not_allowed_text(app: Option<&str>) -> String {
    match app {
        Some(app) => named(midi_devices::ERR_INPUTS_NOT_ALLOWED_TO_APP, &[(fill::APP, app.into())]),
        None => midi_devices::ERR_INPUTS_NOT_ALLOWED.to_string(),
    }
}

fn silent_text(device: &str, app: Option<&str>) -> String {
    let device = (fill::DEVICE, device.into());
    match app {
        Some(app) => {
            let fills = [device, (fill::APP, app.into())];
            named(midi_devices::MSG_INPUT_IS_SILENT_THROUGH_APP, &fills)
        }
        None => named(midi_devices::MSG_INPUT_IS_SILENT, &[device]),
    }
}

/// The app that llamatron was started from; none where the system started it as an app of its own.
#[cfg(target_os = "macos")]
fn starting_app() -> Option<String> {
    let listed = Command::new(PROCESS_LISTER).args(LIST_WITH_PARENTS).output().ok()?;
    let processes = listed_processes(&String::from_utf8_lossy(&listed.stdout));
    app_over(std::process::id(), &processes)
}

/// Elsewhere no app is asked for.
#[cfg(not(target_os = "macos"))]
fn starting_app() -> Option<String> {
    None
}

/// A process: its parent's number, and the file of its program.
#[cfg(any(target_os = "macos", test))]
struct Process {
    parent: u32,
    program: PathBuf,
}

/// The processes of a list, by their numbers: a line each, its number, its parent's and its program.
#[cfg(any(target_os = "macos", test))]
fn listed_processes(list: &str) -> BTreeMap<u32, Process> {
    let read = |line: &str| {
        let (number, rest) = line.trim_start().split_once(char::is_whitespace)?;
        let (parent, program) = rest.trim_start().split_once(char::is_whitespace)?;
        let process =
            Process { parent: parent.parse().ok()?, program: program.trim_start().into() };
        Some((number.parse().ok()?, process))
    };
    list.lines().filter_map(read).collect()
}

/// The app of the nearest process over one, its parent, that one's parent and so on, whose program is in an app.
#[cfg(any(target_os = "macos", test))]
fn app_over(process: u32, processes: &BTreeMap<u32, Process>) -> Option<String> {
    let parent = |process: &&Process| processes.get(&process.parent);
    let line = std::iter::successors(processes.get(&process), parent).skip(1);
    // No line is longer than the list: a longer one goes round in a circle.
    line.take(processes.len()).find_map(|process| app_of(&process.program))
}

/// The app that a program's file is in, by the name of its folder; the outermost, where an app contains others.
#[cfg(any(target_os = "macos", test))]
fn app_of(program: &Path) -> Option<String> {
    let mut folders = program.iter().filter_map(|folder| folder.to_str());
    folders.find_map(|folder| folder.strip_suffix(APP_ENDING)).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app to allow, by the line of processes that llamatron, the first, was started through.
    #[test]
    fn the_app_named_is_the_nearest_that_llamatron_was_started_from() {
        let own = 40;
        let terminal = "/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal";
        let editor = "/Applications/Text Editor.app/Contents";
        let helper = "Frameworks/Text Editor Helper.app/Contents/MacOS/Text Editor Helper";
        let cases = [
            (format!("40 30 llamatron\n 30 20 -bash\n 20 1 {terminal}"), Some("Terminal")),
            (
                format!(
                    "40 30 llamatron\n30 20 /bin/zsh\n20 10 {editor}/{helper}\n10 1 {terminal}"
                ),
                Some("Text Editor"),
            ),
            (format!("40 1 /Applications/llamatron.app/llamatron\n20 1 {terminal}"), None),
            ("40 30 llamatron\n30 1 /usr/sbin/sshd\n1 0 /sbin/launchd".to_string(), None),
            ("40 30 llamatron\n30 40 a circle".to_string(), None),
            (String::new(), None),
        ];
        for (list, app) in cases {
            assert_eq!(app_over(own, &listed_processes(&list)).as_deref(), app, "{list}");
        }
    }

    /// Both messages name the app that started llamatron, else llamatron.
    #[test]
    fn a_person_is_told_which_app_to_allow() {
        let place = "(System Settings, Privacy & Security)";
        let refused = "Audio inputs require Microphone access for";
        let silent = "Complete silence from audio input (Interface): Microphone access for";
        let (own, started) = ("llamatron", "Terminal, which started llamatron");
        let cases =
            [(Some("Terminal"), started, format!("{started},")), (None, own, own.to_string())];
        for (app, refused_app, silent_app) in cases {
            assert_eq!(not_allowed_text(app), format!("{refused} {refused_app} {place}"));
            let expected = format!("{silent} {silent_app} may be off {place}");
            assert_eq!(silent_text("Interface", app), expected);
        }
    }
}
