// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the command line, then opens the tracker or exports songs.

use std::process::ExitCode;

use llamatron_backend::audio::player::output_names;
use llamatron_strings::text::fill;
use llamatron_strings::{cli, errors, messages, named};
use llamatron_tracker::document::settings::mode_name;
use llamatron_tracker::document::Document;
use llamatron_tracker::main::command_line::{read_command_line, CommandLine, Listing};
use llamatron_tracker::main::startup;
use llamatron_tracker::main::take_routes::route_lines;
use llamatron_tracker::playback::exporting::{export_song, has_earlier_export, EXPORT_KINDS};
use llamatron_tracker::playback::realtime::backend::device_port_names;
use llamatron_tracker::visualizers::ported_modes;

fn main() -> ExitCode {
    let command_line = match read_command_line(std::env::args().skip(1).collect()) {
        Ok(command_line) => command_line,
        Err(problem) => {
            eprintln!("{}", named(cli::MSG_CLI_PROBLEM, &[(fill::PROBLEM, problem.into())]));
            eprintln!("{}", cli::MSG_CLI_USAGE);
            return ExitCode::FAILURE;
        }
    };
    let done = match (command_line.listing, &command_line.kind) {
        (Some(listing), _) => print_listing(listing, &command_line),
        (None, Some(kind)) => export(&command_line, kind),
        (None, None) => startup::run(command_line.set.as_deref(), &command_line.launch),
    };
    let Err(error) = done else {
        return ExitCode::SUCCESS;
    };
    eprintln!("{}", named(cli::MSG_CLI_PROBLEM, &[(fill::PROBLEM, error.into())]));
    ExitCode::FAILURE
}

/// Print a listing, a line each: the MIDI output ports, the sound outputs, the visualizers by mode and name, or a
/// take's routes.
fn print_listing(listing: Listing, command_line: &CommandLine) -> Result<(), String> {
    let lines = match listing {
        Listing::MidiPorts => device_port_names(),
        Listing::AudioOutputs => output_names(),
        Listing::Visualizers => ported_modes().into_iter().map(visualizer_line).collect(),
        Listing::Routes => {
            let set = command_line.set.as_deref().ok_or(cli::ERR_CLI_LAUNCH_NEEDS_SET)?;
            route_lines(set, &command_line.launch)?
        }
    };
    for line in lines {
        println!("{line}");
    }
    Ok(())
}

/// A visualizer's line of the listing: its mode, then its shown name.
fn visualizer_line(mode: &str) -> String {
    let words = [(fill::MODE, mode.into()), (fill::NAME, mode_name(mode).into())];
    named(cli::MSG_CLI_VISUALIZER_LINE, &words)
}

fn open_for_export(path: &std::path::Path, force: bool) -> Result<Document, String> {
    let opened = Document::open_corrected(path)?;
    let (document, corrections) = (opened.document, opened.corrections);
    let line = if force { cli::MSG_CLI_CHANGED } else { cli::MSG_CLI_WOULD_CHANGE };
    for correction in &corrections {
        eprintln!("{}", named(line, &[(fill::CHANGE, correction.described().as_str().into())]));
    }
    if !force && !corrections.is_empty() {
        let shown = path.display().to_string();
        return Err(named(errors::ERR_NEEDS_FORCE, &[(fill::PATH, shown.as_str().into())]));
    }
    Ok(document)
}

fn export(command_line: &CommandLine, kind: &str) -> Result<(), String> {
    let kinds = EXPORT_KINDS;
    if !kinds.contains(&kind) {
        return Err(named(
            cli::ERR_CLI_UNKNOWN_KIND,
            &[
                (fill::KIND, kind.into()),
                (fill::KINDS, kinds.join(messages::MSG_LIST_JOIN).as_str().into()),
            ],
        ));
    }
    let path = command_line.set.as_ref().ok_or_else(|| cli::ERR_CLI_NEEDS_A_SET.to_string())?;
    let mut document = open_for_export(path, command_line.force)?;
    let template = match &command_line.template {
        Some(template) => Some(
            std::fs::read(template)
                .map_err(|problem| format!("{}: {problem}", template.display()))?,
        ),
        None => None,
    };
    let songs: Vec<String> =
        document.setlist().song_names().into_iter().map(str::to_string).collect();
    let chosen: Vec<String> = match &command_line.song {
        Some(name) => match songs.iter().find(|song| song.to_lowercase() == name.to_lowercase()) {
            Some(song) => vec![song.clone()],
            None => {
                let shown = path.display().to_string();
                return Err(named(
                    cli::ERR_CLI_NO_SONG,
                    &[(fill::NAME, name.as_str().into()), (fill::PATH, shown.as_str().into())],
                ));
            }
        },
        None => songs,
    };
    let directory = match &command_line.out {
        Some(out) => out.clone(),
        None => document.export_directory().unwrap_or_default(),
    };
    std::fs::create_dir_all(&directory)
        .map_err(|problem| format!("{}: {problem}", directory.display()))?;
    for song in chosen {
        document.select_song(&song);
        if !command_line.replace && has_earlier_export(&document, kind, &directory) {
            let earlier = directory.join(document.export_name()).display().to_string();
            return Err(named(errors::ERR_FILE_EXISTS, &[(fill::PATH, earlier.as_str().into())]));
        }
        let written = export_song(&document, kind, &directory, template.as_deref())?;
        let shown = written.display().to_string();
        let words = [
            (fill::TARGET, kind.into()),
            (fill::SONG, song.as_str().into()),
            (fill::PATH, shown.as_str().into()),
        ];
        println!("{}", named(cli::MSG_CLI_WROTE, &words));
    }
    Ok(())
}
