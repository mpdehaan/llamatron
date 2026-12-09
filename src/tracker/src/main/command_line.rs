// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line llamatron is run with, read word by word: the set, then an export and its options, the launch
//! options that play the set on its own, or a listing; a mix of export and launch options is refused.

use std::iter::Peekable;
use std::path::PathBuf;
use std::vec::IntoIter;

use llamatron_strings::cli;

use crate::main::launch::Launch;
use crate::playback::exporting::EXPORT_KINDS;
use crate::prelude::*;
use crate::visualizers::ported_modes;

/// What every option starts with, which a value never does.
const OPTION_START: &str = "--";
/// The export and its options.
const TO: &str = "--to";
const SONG: &str = "--song";
const OUT: &str = "--out";
const REPLACE: &str = "--replace";
const FORCE: &str = "--force";
const TEMPLATE: &str = "--template";
/// The launch options.
const AUTOPLAY: &str = "--autoplay";
const QUIT_WHEN_FINISHED: &str = "--autoplay-quit-when-finished";
const VISUALIZER: &str = "--visualizer";
const DETAILS: &str = "--details";
const MAX_SECONDS: &str = "--max-seconds";
const FOR_RECORDING: &str = "--launch-for-recording";
const INTERACTIVE: &str = "--interactive";
const MIDI_PORT: &str = "--midi-port";
const TRACK_ASSIGN: &str = "--track-assign";
const SOUND_OUTPUT: &str = "--sound-output";
const LIST_ROUTES: &str = "--list-routes";
/// The listings that print and quit.
const LIST_MIDI_PORTS: &str = "--list-midi-ports";
const LIST_VISUALIZERS: &str = "--list-visualizers";
const LIST_AUDIO_OUTPUTS: &str = "--list-audio-outputs";

const LAUNCH_OPTIONS: [&str; 11] = [
    AUTOPLAY,
    QUIT_WHEN_FINISHED,
    VISUALIZER,
    DETAILS,
    MAX_SECONDS,
    FOR_RECORDING,
    INTERACTIVE,
    MIDI_PORT,
    TRACK_ASSIGN,
    SOUND_OUTPUT,
    LIST_ROUTES,
];
const EXPORT_OPTIONS: [&str; 5] = [SONG, OUT, REPLACE, FORCE, TEMPLATE];
const OPTION_SEPARATOR: &str = ", ";

/// What llamatron prints and quits on instead of opening: the MIDI output ports, the visualizers, the routes of a
/// recording's take, or the sound outputs it can play to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Listing {
    MidiPorts,
    Visualizers,
    Routes,
    AudioOutputs,
}

/// The command line as read: the set, the export's kind and options, the launch, and a listing.
#[derive(Debug, Default)]
pub struct CommandLine {
    pub set: Option<PathBuf>,
    pub kind: Option<String>,
    pub song: Option<String>,
    pub out: Option<PathBuf>,
    pub replace: bool,
    pub force: bool,
    pub template: Option<PathBuf>,
    pub launch: Launch,
    pub listing: Option<Listing>,
}

/// The words of the command line still to read.
type Words = Peekable<IntoIter<String>>;

/// Read the command line's words, after the program's name; refused for an unknown option, a bad value, or a mix of
/// export and launch options.
pub fn read_command_line(arguments: Vec<String>) -> Result<CommandLine, String> {
    let mut command_line = CommandLine::default();
    let mut given = Vec::new();
    let mut words = arguments.into_iter().peekable();
    while let Some(word) = words.next() {
        if !word.starts_with(OPTION_START) {
            command_line.set = Some(PathBuf::from(word));
            continue;
        }
        command_line.take_option(&word, &mut words)?;
        given.push(word);
    }
    command_line.refuse_mixed_options(&given)?;
    Ok(command_line)
}

impl CommandLine {
    /// Take one option, and its value from the words after it where it has one.
    fn take_option(&mut self, option: &str, words: &mut Words) -> Result<(), String> {
        match option {
            TO => self.kind = Some(value_after(words).unwrap_or_else(default_export_kind)),
            SONG => self.song = value_after(words),
            OUT => self.out = value_after(words).map(PathBuf::from),
            REPLACE => self.replace = true,
            FORCE => self.force = true,
            TEMPLATE => self.template = value_after(words).map(PathBuf::from),
            AUTOPLAY => self.launch.autoplay = true,
            QUIT_WHEN_FINISHED => self.launch.quit_when_finished = true,
            DETAILS => self.launch.details = true,
            FOR_RECORDING => self.launch.for_recording = true,
            INTERACTIVE => {
                self.launch.for_recording = true;
                self.launch.interactive = true;
            }
            VISUALIZER => self.launch.visualizer = Some(read_visualizer(value_after(words))?),
            MAX_SECONDS => self.launch.max_seconds = Some(read_seconds(value_after(words))?),
            MIDI_PORT => self.launch.midi_port = value_after(words),
            TRACK_ASSIGN => self.launch.track_assign = value_after(words),
            SOUND_OUTPUT => self.launch.sound_output = value_after(words),
            LIST_ROUTES => self.listing = Some(Listing::Routes),
            LIST_MIDI_PORTS => self.listing = Some(Listing::MidiPorts),
            LIST_VISUALIZERS => self.listing = Some(Listing::Visualizers),
            LIST_AUDIO_OUTPUTS => self.listing = Some(Listing::AudioOutputs),
            _ => return Err(named(cli::ERR_CLI_UNKNOWN_OPTION, &[(fill::OPTION, option.into())])),
        }
        Ok(())
    }

    /// Refuse launch options beside an export, an export's options without one, and a launch or a take's routes with
    /// no set to play.
    fn refuse_mixed_options(&self, given: &[String]) -> Result<(), String> {
        let launching = given_among(&LAUNCH_OPTIONS, given);
        let exporting = given_among(&EXPORT_OPTIONS, given);
        if self.kind.is_some() && !launching.is_empty() {
            return Err(named(
                cli::ERR_CLI_NOT_WITH_TO,
                &[(fill::OPTIONS, launching.as_str().into())],
            ));
        }
        if self.kind.is_none() && !exporting.is_empty() {
            return Err(named(
                cli::ERR_CLI_ONLY_WITH_TO,
                &[(fill::OPTIONS, exporting.as_str().into())],
            ));
        }
        let needs_set = self.launch.opens_arrange() || self.listing == Some(Listing::Routes);
        if needs_set && self.set.is_none() {
            return Err(cli::ERR_CLI_LAUNCH_NEEDS_SET.to_string());
        }
        Ok(())
    }
}

/// The value after an option, where the next word is one and not another option.
fn value_after(words: &mut Words) -> Option<String> {
    words.next_if(|next| !next.starts_with(OPTION_START))
}

/// The export `--to` makes when it names none: the first kind.
fn default_export_kind() -> String {
    EXPORT_KINDS[0].to_string()
}

/// Which of some options were given, in the options' order, joined for a refusal.
fn given_among(options: &[&str], given: &[String]) -> String {
    let found: Vec<&str> =
        options.iter().copied().filter(|option| given.iter().any(|word| word == option)).collect();
    found.join(OPTION_SEPARATOR)
}

/// The visualizer mode a value names; refused, listing the modes, for one the program has no mode for.
fn read_visualizer(value: Option<String>) -> Result<String, String> {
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

/// The seconds a value names, a number at or above zero; refused for anything else.
fn read_seconds(value: Option<String>) -> Result<f64, String> {
    let value = value.unwrap_or_default();
    let seconds =
        value.parse::<f64>().ok().filter(|seconds| seconds.is_finite() && *seconds >= 0.0);
    seconds
        .ok_or_else(|| named(cli::ERR_CLI_NEEDS_SECONDS, &[(fill::VALUE, value.as_str().into())]))
}
