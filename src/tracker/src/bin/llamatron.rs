// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the command line, then opens the tracker or exports songs.

use std::path::PathBuf;
use std::process::ExitCode;

use llamatron_names::fill;
use llamatron_strings::{cli, errors, messages, named};
use llamatron_tracker::document::settings::mode_name;
use llamatron_tracker::document::Document;
use llamatron_tracker::main::launch::Launch;
use llamatron_tracker::main::startup;
use llamatron_tracker::playback::exporting::{export_song, has_earlier_export, EXPORT_KINDS};
use llamatron_tracker::playback::realtime::backend::device_port_names;
use llamatron_tracker::visualizers::ported_modes;

struct CommandLine {
    set: Option<PathBuf>,
    kind: Option<String>,
    song: Option<String>,
    out: Option<PathBuf>,
    replace: bool,
    force: bool,
    template: Option<PathBuf>,
    launch: Launch,
    lists_ports: bool,
    lists_visualizers: bool,
}

const LAUNCH_OPTIONS: [&str; 7] = [
    "--autoplay",
    "--autoplay-quit-when-finished",
    "--visualizer",
    "--details",
    "--max-seconds",
    "--launch-for-recording",
    "--interactive",
];
const EXPORT_OPTIONS: [&str; 5] = ["--song", "--out", "--replace", "--force", "--template"];
const OPTION_SEPARATOR: &str = ", ";

fn main() -> ExitCode {
    let command_line = match parse_arguments(std::env::args().skip(1).collect()) {
        Ok(command_line) => command_line,
        Err(problem) => {
            eprintln!(
                "{}",
                named(cli::MSG_CLI_PROBLEM, &[(fill::PROBLEM, (problem).into())])
            );
            eprintln!("{}", cli::MSG_CLI_USAGE);
            return ExitCode::FAILURE;
        }
    };
    if command_line.lists_ports {
        for port in device_port_names() {
            println!("{port}");
        }
        return ExitCode::SUCCESS;
    }
    if command_line.lists_visualizers {
        for mode in ported_modes() {
            println!("{mode}\t{}", mode_name(mode));
        }
        return ExitCode::SUCCESS;
    }
    let done = match &command_line.kind {
        Some(kind) => export(&command_line, kind),
        None => startup::run(command_line.set.as_deref(), &command_line.launch),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "{}",
                named(cli::MSG_CLI_PROBLEM, &[(fill::PROBLEM, (error).into())])
            );
            ExitCode::FAILURE
        }
    }
}

fn parse_arguments(arguments: Vec<String>) -> Result<CommandLine, String> {
    let default_kind = EXPORT_KINDS[0];
    let mut command_line = CommandLine {
        set: None,
        kind: None,
        song: None,
        out: None,
        replace: false,
        force: false,
        template: None,
        launch: Launch::default(),
        lists_ports: false,
        lists_visualizers: false,
    };
    let mut given: Vec<String> = Vec::new();
    let mut words = arguments.into_iter().peekable();
    while let Some(word) = words.next() {
        let value_after = |words: &mut std::iter::Peekable<std::vec::IntoIter<String>>| {
            words.next_if(|next| !next.starts_with("--"))
        };
        match word.as_str() {
            "--to" => {
                command_line.kind =
                    Some(value_after(&mut words).unwrap_or_else(|| default_kind.to_string()));
            }
            "--song" => command_line.song = value_after(&mut words),
            "--out" => command_line.out = value_after(&mut words).map(PathBuf::from),
            "--replace" => command_line.replace = true,
            "--force" => command_line.force = true,
            "--template" => command_line.template = value_after(&mut words).map(PathBuf::from),
            "--autoplay" => command_line.launch.autoplay = true,
            "--autoplay-quit-when-finished" => command_line.launch.quit_when_finished = true,
            "--details" => command_line.launch.details = true,
            "--launch-for-recording" => command_line.launch.for_recording = true,
            "--list-midi-ports" => command_line.lists_ports = true,
            "--list-visualizers" => command_line.lists_visualizers = true,
            "--interactive" => {
                command_line.launch.for_recording = true;
                command_line.launch.interactive = true;
            }
            "--visualizer" => {
                command_line.launch.visualizer = Some(parse_visualizer(value_after(&mut words))?);
            }
            "--max-seconds" => {
                command_line.launch.max_seconds = Some(parse_seconds(value_after(&mut words))?);
            }
            option if option.starts_with("--") => {
                return Err(named(
                    cli::ERR_CLI_UNKNOWN_OPTION,
                    &[(fill::OPTION, option.into())],
                ));
            }
            _ => {
                command_line.set = Some(PathBuf::from(word));
                continue;
            }
        }
        given.push(word);
    }
    refuse_mixed_options(&command_line, &given)?;
    Ok(command_line)
}

fn refuse_mixed_options(command_line: &CommandLine, given: &[String]) -> Result<(), String> {
    let list_given = |options: &[&str]| -> String {
        let found: Vec<&str> = options
            .iter()
            .copied()
            .filter(|option| given.iter().any(|each| each == option))
            .collect();
        found.join(OPTION_SEPARATOR)
    };
    let launching = list_given(&LAUNCH_OPTIONS);
    let exporting = list_given(&EXPORT_OPTIONS);
    if command_line.kind.is_some() && !launching.is_empty() {
        return Err(named(
            cli::ERR_CLI_NOT_WITH_TO,
            &[(fill::OPTIONS, launching.as_str().into())],
        ));
    }
    if command_line.kind.is_none() && !exporting.is_empty() {
        return Err(named(
            cli::ERR_CLI_ONLY_WITH_TO,
            &[(fill::OPTIONS, exporting.as_str().into())],
        ));
    }
    if command_line.launch.opens_arrange() && command_line.set.is_none() {
        return Err(cli::ERR_CLI_LAUNCH_NEEDS_SET.to_string());
    }
    Ok(())
}

fn parse_visualizer(value: Option<String>) -> Result<String, String> {
    let modes = ported_modes();
    let value = value.unwrap_or_default();
    if modes.contains(&value.as_str()) {
        return Ok(value);
    }
    let words = [
        (fill::MODE, value.as_str().into()),
        (fill::MODES, modes.join(OPTION_SEPARATOR).as_str().into()),
    ];
    Err(named(cli::ERR_CLI_UNKNOWN_VISUALIZER, &words))
}

fn parse_seconds(value: Option<String>) -> Result<f64, String> {
    let value = value.unwrap_or_default();
    value
        .parse::<f64>()
        .ok()
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
        .ok_or_else(|| {
            named(
                cli::ERR_CLI_NEEDS_SECONDS,
                &[(fill::VALUE, value.as_str().into())],
            )
        })
}

fn open_for_export(path: &std::path::Path, force: bool) -> Result<Document, String> {
    let opened = Document::open_corrected(path)?;
    let (document, corrections) = (opened.document, opened.corrections);
    let line = if force {
        cli::MSG_CLI_CHANGED
    } else {
        cli::MSG_CLI_WOULD_CHANGE
    };
    for correction in &corrections {
        eprintln!(
            "{}",
            named(
                line,
                &[(fill::CHANGE, correction.described().as_str().into())]
            )
        );
    }
    if !force && !corrections.is_empty() {
        let shown = path.display().to_string();
        return Err(named(
            errors::ERR_NEEDS_FORCE,
            &[(fill::PATH, shown.as_str().into())],
        ));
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
                (
                    fill::KINDS,
                    kinds.join(messages::MSG_LIST_JOIN).as_str().into(),
                ),
            ],
        ));
    }
    let path = command_line
        .set
        .as_ref()
        .ok_or_else(|| cli::ERR_CLI_NEEDS_A_SET.to_string())?;
    let mut document = open_for_export(path, command_line.force)?;
    let template = match &command_line.template {
        Some(template) => Some(
            std::fs::read(template)
                .map_err(|problem| format!("{}: {problem}", template.display()))?,
        ),
        None => None,
    };
    let songs: Vec<String> = document
        .setlist()
        .song_names()
        .into_iter()
        .map(str::to_string)
        .collect();
    let chosen: Vec<String> = match &command_line.song {
        Some(name) => match songs
            .iter()
            .find(|song| song.to_lowercase() == name.to_lowercase())
        {
            Some(song) => vec![song.clone()],
            None => {
                let shown = path.display().to_string();
                return Err(named(
                    cli::ERR_CLI_NO_SONG,
                    &[
                        (fill::NAME, name.as_str().into()),
                        (fill::PATH, shown.as_str().into()),
                    ],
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
            return Err(named(
                errors::ERR_FILE_EXISTS,
                &[(fill::PATH, earlier.as_str().into())],
            ));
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
