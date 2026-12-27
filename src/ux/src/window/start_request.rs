// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the program's command line asks for: the set the window opens, a new set where it names none, its sound sent
//! to the output `--sound-output` names, and its launch as the text UI's launch options took it; for the speed harness, the stress table over a new set; a listing of the
//! computer's sound outputs or MIDI output ports, printed without opening the window; or, with `--to`, the set exported
//! without opening the window, as the text UI's command line took it: `--to KIND` (the first kind where none is named),
//! `--out FOLDER` and `--replace`.

use std::iter::Peekable;
use std::path::PathBuf;
use std::slice::Iter;

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_exporters::set_export::SetExport;
use llamatron_math::Rational;
use llamatron_playback::realtime::backend::output_port_names;
use llamatron_playback::realtime::sound_devices::connected_outputs;
use llamatron_playback::realtime::sound_output::choose_sound_output;
use llamatron_session::launch::LaunchOptions;
use llamatron_strings::messages::MSG_LIST_JOIN;
use llamatron_strings::named;
use llamatron_strings::text::cli::{
    ERR_CLI_LAUNCH_NEEDS_SET, ERR_CLI_NEEDS_A_SET, ERR_CLI_NEEDS_SECONDS, ERR_CLI_NOT_WITH_TO,
    ERR_CLI_ONLY_WITH_TO, ERR_CLI_UNKNOWN_KIND, ERR_CLI_UNKNOWN_OPTION,
};
use llamatron_strings::text::fill;

use crate::error::UiError;
use crate::window::constants::{
    AUTOPLAY_OPTION, FOR_RECORDING_OPTION, INTERACTIVE_OPTION, LIST_AUDIO_OUTPUTS_OPTION,
    LIST_MIDI_PORTS_OPTION, MAX_SECONDS_OPTION, OPTION_START, OUT_OPTION,
    QUIT_WHEN_FINISHED_OPTION, REPLACE_OPTION, SOUND_OUTPUT_OPTION, STRESS_TABLE_OPTION, TO_OPTION,
};

/// The command line's words still to read.
type UiWords<'a> = Peekable<Iter<'a, String>>;

/// What the command line asks for: the window on the set named, else on a new set, its sound sent to the output named,
/// else the one the global settings choose, with the launch asked for; the stress table; a listing; or an export of the set.
#[derive(Clone, Debug, PartialEq)]
pub enum UiStartRequest {
    Set { set: Option<PathBuf>, sound_output: Option<String>, launch: LaunchOptions },
    StressTable,
    Listing(UiListing),
    Export(SetExport),
}

/// What a listing prints, a line each: the computer's sound outputs or its MIDI output ports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiListing {
    AudioOutputs,
    MidiPorts,
}

/// The command line's words as read: the set named, the stress table asked for, the sound output named, the launch
/// asked for, the listing asked for, the export's kind, folder and whether it writes over an earlier one, and the
/// export's options and the options `--to` refuses, each as given, in their order.
#[derive(Default)]
struct UiCommandLine {
    set: Option<PathBuf>,
    is_stress_table: bool,
    sound_output: Option<String>,
    launch: LaunchOptions,
    listing: Option<UiListing>,
    kind: Option<ExportKind>,
    folder: Option<PathBuf>,
    replace: bool,
    export_options: Vec<&'static str>,
    launch_options: Vec<&'static str>,
}

impl UiListing {
    /// The listing's lines, one name each, read with the run's sound sent to the computer's outputs, since nothing is
    /// listed while the sound is silent.
    pub fn lines(self) -> Vec<String> {
        choose_sound_output(None);
        match self {
            UiListing::AudioOutputs => {
                connected_outputs().into_iter().map(|output| output.name).collect()
            }
            UiListing::MidiPorts => output_port_names(),
        }
    }
}

impl UiStartRequest {
    /// What the command line's words, past the program's name, ask for: a word that is no option names the set;
    /// refused for an option the program does not know, a kind of export it does not know, an export's option without
    /// `--to`, `--sound-output` or a launch option with `--to`, a launch option with no set, `--max-seconds` with no
    /// number of seconds, and `--to` with no set.
    pub fn read(arguments: &[String]) -> Result<UiStartRequest, UiError> {
        let mut line = UiCommandLine::default();
        let mut words = arguments.iter().peekable();
        while let Some(word) = words.next() {
            line.take_word(word, &mut words)?;
        }
        line.request()
    }
}

impl UiCommandLine {
    /// Take one word of the command line: the set, or an option with its value from the words after it where it has
    /// one; refused for an option the program does not know.
    fn take_word(&mut self, word: &str, words: &mut UiWords<'_>) -> Result<(), UiError> {
        match word {
            set if !set.starts_with(OPTION_START) => self.set = Some(set.into()),
            STRESS_TABLE_OPTION => self.is_stress_table = true,
            TO_OPTION => self.kind = Some(kind_named(value_after(words).map(String::as_str))?),
            OUT_OPTION => {
                self.folder = value_after(words).map(PathBuf::from);
                self.export_options.push(OUT_OPTION);
            }
            REPLACE_OPTION => {
                self.replace = true;
                self.export_options.push(REPLACE_OPTION);
            }
            LIST_AUDIO_OUTPUTS_OPTION => self.listing = Some(UiListing::AudioOutputs),
            LIST_MIDI_PORTS_OPTION => self.listing = Some(UiListing::MidiPorts),
            option => return self.take_launch_option(option, words),
        }
        Ok(())
    }

    /// Take an option of the window's launch, which `--to` refuses, with its value where it has one; refused for an
    /// option the program does not know and for `--max-seconds` with no number of seconds.
    fn take_launch_option(&mut self, option: &str, words: &mut UiWords<'_>) -> Result<(), UiError> {
        let launch = &mut self.launch;
        let option = match option {
            SOUND_OUTPUT_OPTION => {
                self.sound_output = value_after(words).cloned();
                SOUND_OUTPUT_OPTION
            }
            AUTOPLAY_OPTION => {
                launch.autoplay = true;
                AUTOPLAY_OPTION
            }
            QUIT_WHEN_FINISHED_OPTION => {
                launch.quit_when_finished = true;
                QUIT_WHEN_FINISHED_OPTION
            }
            MAX_SECONDS_OPTION => {
                launch.max_seconds = Some(seconds_in(value_after(words))?);
                MAX_SECONDS_OPTION
            }
            FOR_RECORDING_OPTION => {
                launch.for_recording = true;
                FOR_RECORDING_OPTION
            }
            INTERACTIVE_OPTION => {
                launch.for_recording = true;
                launch.interactive = true;
                INTERACTIVE_OPTION
            }
            option => {
                let words = [(fill::OPTION, option.into())];
                return Err(UiError::new(named(ERR_CLI_UNKNOWN_OPTION, &words)));
            }
        };
        self.launch_options.push(option);
        Ok(())
    }

    /// What the words read ask for, a listing before an export and a set; refused where the options are mixed, or
    /// `--to` or a launch has no set.
    fn request(self) -> Result<UiStartRequest, UiError> {
        self.refuse_mixed_options()?;
        if let Some(listing) = self.listing {
            return Ok(UiStartRequest::Listing(listing));
        }
        let Some(kind) = self.kind else {
            if self.is_stress_table {
                return Ok(UiStartRequest::StressTable);
            }
            if self.launch.is_asked() && self.set.is_none() {
                return Err(UiError::new(ERR_CLI_LAUNCH_NEEDS_SET.to_string()));
            }
            let (set, sound_output, launch) = (self.set, self.sound_output, self.launch);
            return Ok(UiStartRequest::Set { set, sound_output, launch });
        };
        let set = self.set.ok_or_else(|| UiError::new(ERR_CLI_NEEDS_A_SET.to_string()))?;
        let export = SetExport { set, kind, folder: self.folder, replace: self.replace };
        Ok(UiStartRequest::Export(export))
    }

    /// Refuse the options `--to` does not take beside it, and an export's options without it, naming the options given.
    fn refuse_mixed_options(&self) -> Result<(), UiError> {
        let (refusal, options) = match self.kind {
            Some(_) => (ERR_CLI_NOT_WITH_TO, &self.launch_options),
            None => (ERR_CLI_ONLY_WITH_TO, &self.export_options),
        };
        if options.is_empty() {
            return Ok(());
        }
        let options = options.join(MSG_LIST_JOIN);
        Err(UiError::new(named(refusal, &[(fill::OPTIONS, options.as_str().into())])))
    }
}

/// The kind of export a word names, the first kind where none is named; refused for a word naming none, listing the
/// kinds.
fn kind_named(word: Option<&str>) -> Result<ExportKind, UiError> {
    let Some(word) = word else { return Ok(ExportKind::ALL[0]) };
    ExportKind::of_key(word).ok_or_else(|| {
        let kinds = ExportKind::ALL.map(ExportKind::key).join(MSG_LIST_JOIN);
        let words = [(fill::KIND, word.into()), (fill::KINDS, kinds.as_str().into())];
        UiError::new(named(ERR_CLI_UNKNOWN_KIND, &words))
    })
}

/// The value after an option, where the next word is one and not another option.
fn value_after<'a>(words: &mut UiWords<'a>) -> Option<&'a String> {
    words.next_if(|next| !next.starts_with(OPTION_START))
}

/// The seconds a value names, a number at or above zero; refused for anything else.
fn seconds_in(value: Option<&String>) -> Result<f64, UiError> {
    let value = value.map_or("", String::as_str);
    let seconds = Rational::parse(value).ok().filter(|seconds| *seconds >= Rational::ZERO);
    let seconds = seconds.map(|seconds| seconds.to_float());
    seconds
        .ok_or_else(|| UiError::new(named(ERR_CLI_NEEDS_SECONDS, &[(fill::VALUE, value.into())])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::constants::COMMAND_LINE_FOLDER as FOLDER;

    /// The set file the tests name.
    const SET: &str = "song.yml";

    fn words(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    /// The command line names a set, or nothing for a new one, or asks for the stress table; any other option is
    /// refused by its name.
    #[test]
    fn the_command_line_opens_a_set_a_new_set_or_the_stress_table_and_refuses_any_other_option() {
        let launch = LaunchOptions::default();
        let new = UiStartRequest::Set { set: None, sound_output: None, launch: launch.clone() };
        assert_eq!(UiStartRequest::read(&[]), Ok(new));
        let set = UiStartRequest::read(&words(&[SET]));
        let on_set = UiStartRequest::Set { set: Some(SET.into()), sound_output: None, launch };
        assert_eq!(set, Ok(on_set));
        let stress = UiStartRequest::read(&words(&[STRESS_TABLE_OPTION]));
        assert_eq!(stress, Ok(UiStartRequest::StressTable));
        let refused = UiStartRequest::read(&words(&["--capture"])).unwrap_err().to_string();
        assert!(refused.contains("--capture"), "{refused}");
    }

    /// `--to` names the kind of export, by the key the command line's words and the Export dialog share, the set
    /// before or after it; `--out` names the folder and `--replace` writes over an earlier export.
    #[test]
    fn to_out_and_replace_ask_for_an_export_of_the_set() {
        let kind = ExportKind::GeneralMidi;
        let asked = UiStartRequest::read(&words(&[
            SET,
            TO_OPTION,
            kind.key(),
            OUT_OPTION,
            FOLDER,
            REPLACE_OPTION,
        ]));
        let export =
            SetExport { set: SET.into(), kind, folder: Some(FOLDER.into()), replace: true };
        assert_eq!(asked, Ok(UiStartRequest::Export(export)));
        let after = UiStartRequest::read(&words(&[TO_OPTION, kind.key(), SET]));
        let export = SetExport { set: SET.into(), kind, folder: None, replace: false };
        assert_eq!(after, Ok(UiStartRequest::Export(export)));
    }

    /// `--to` naming no kind exports the first; naming one the program does not know is refused, listing the kinds.
    #[test]
    fn to_with_no_kind_exports_the_first_and_an_unknown_kind_is_refused() {
        let first = UiStartRequest::read(&words(&[SET, TO_OPTION]));
        let export =
            SetExport { set: SET.into(), kind: ExportKind::ALL[0], folder: None, replace: false };
        assert_eq!(first, Ok(UiStartRequest::Export(export)));
        let unknown = "mp3";
        let refused =
            UiStartRequest::read(&words(&[SET, TO_OPTION, unknown])).unwrap_err().to_string();
        assert!(refused.contains(unknown) && refused.contains(ExportKind::Wav.key()), "{refused}");
    }

    /// `--out` or `--replace` without `--to` is refused, and `--to` with no set.
    #[test]
    fn an_exports_options_need_to_and_to_needs_a_set() {
        for option in [OUT_OPTION, REPLACE_OPTION] {
            let refused = UiStartRequest::read(&words(&[SET, option])).unwrap_err().to_string();
            assert!(refused.contains(TO_OPTION), "{refused}");
        }
        let refused = UiStartRequest::read(&words(&[TO_OPTION, ExportKind::Wav.key()]));
        assert_eq!(refused, Err(UiError::new(ERR_CLI_NEEDS_A_SET.to_string())));
    }

    /// `--list-audio-outputs` and `--list-midi-ports` ask for their listing, which wins over a set and an export.
    #[test]
    fn a_listing_is_asked_for_and_wins_over_a_set_and_an_export() {
        let listings = [
            (LIST_AUDIO_OUTPUTS_OPTION, UiListing::AudioOutputs),
            (LIST_MIDI_PORTS_OPTION, UiListing::MidiPorts),
        ];
        for (option, listing) in listings {
            let alone = UiStartRequest::read(&words(&[option]));
            assert_eq!(alone, Ok(UiStartRequest::Listing(listing)));
            let beside = UiStartRequest::read(&words(&[SET, TO_OPTION, option]));
            assert_eq!(beside, Ok(UiStartRequest::Listing(listing)));
        }
    }

    /// `--sound-output` names the output the window on the set sends its sound to.
    #[test]
    fn sound_output_names_where_the_windows_sound_goes() {
        let output = "Studio Speakers";
        let asked = UiStartRequest::read(&words(&[SET, SOUND_OUTPUT_OPTION, output]));
        let set = UiStartRequest::Set {
            set: Some(SET.into()),
            sound_output: Some(output.into()),
            launch: LaunchOptions::default(),
        };
        assert_eq!(asked, Ok(set));
    }

    /// Each launch option asks for its launch of the set, a set named after an option that takes no value; `--interactive`
    /// is a recording's take the person plays.
    #[test]
    fn the_launch_options_ask_for_the_launch_of_the_set() {
        let seconds = 90.0;
        let asked = UiStartRequest::read(&words(&[
            AUTOPLAY_OPTION,
            SET,
            QUIT_WHEN_FINISHED_OPTION,
            MAX_SECONDS_OPTION,
            &seconds.to_string(),
            INTERACTIVE_OPTION,
        ]));
        let launch = LaunchOptions {
            autoplay: true,
            quit_when_finished: true,
            max_seconds: Some(seconds),
            for_recording: true,
            interactive: true,
        };
        let set = UiStartRequest::Set { set: Some(SET.into()), sound_output: None, launch };
        assert_eq!(asked, Ok(set));
        let recording = UiStartRequest::read(&words(&[SET, FOR_RECORDING_OPTION]));
        let launch = LaunchOptions { for_recording: true, ..LaunchOptions::default() };
        let set = UiStartRequest::Set { set: Some(SET.into()), sound_output: None, launch };
        assert_eq!(recording, Ok(set));
    }

    /// A launch option needs a set to play, and is refused with `--to`, naming the option.
    #[test]
    fn a_launch_needs_a_set_and_is_refused_with_to() {
        let refused = UiStartRequest::read(&words(&[AUTOPLAY_OPTION]));
        assert_eq!(refused, Err(UiError::new(ERR_CLI_LAUNCH_NEEDS_SET.to_string())));
        let refused = UiStartRequest::read(&words(&[SET, TO_OPTION, FOR_RECORDING_OPTION]));
        let expected = named(ERR_CLI_NOT_WITH_TO, &[(fill::OPTIONS, FOR_RECORDING_OPTION.into())]);
        assert_eq!(refused, Err(UiError::new(expected)));
    }

    /// `--max-seconds` takes a number of seconds at or above zero; anything else, or nothing, is refused with what
    /// was given.
    #[test]
    fn max_seconds_refuses_what_is_not_a_number_of_seconds() {
        let below_zero = -3;
        let below_zero = below_zero.to_string();
        let not_a_number = "soon";
        for given in [&[below_zero.as_str()][..], &[not_a_number], &[]] {
            let mut line = vec![SET, MAX_SECONDS_OPTION];
            line.extend(given);
            let refused = UiStartRequest::read(&words(&line));
            let value = given.first().copied().unwrap_or_default();
            let expected = named(ERR_CLI_NEEDS_SECONDS, &[(fill::VALUE, value.into())]);
            assert_eq!(refused, Err(UiError::new(expected)));
        }
    }

    /// `--sound-output` with `--to` is refused, naming the option, also where a listing is asked for.
    #[test]
    fn sound_output_is_refused_with_to_even_beside_a_listing() {
        let output = "Studio Speakers";
        for extra in [None, Some(LIST_MIDI_PORTS_OPTION)] {
            let mut given = vec![SET, TO_OPTION, SOUND_OUTPUT_OPTION, output];
            given.extend(extra);
            let refused = UiStartRequest::read(&words(&given)).unwrap_err();
            let expected =
                named(ERR_CLI_NOT_WITH_TO, &[(fill::OPTIONS, SOUND_OUTPUT_OPTION.into())]);
            assert_eq!(refused, UiError::new(expected));
        }
    }
}
