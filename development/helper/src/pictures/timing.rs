// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How long each picture takes to work out: every picture of every part of every preset, and of a set's tracks where
//! one is named, each by its slowest sound, against how long a picture may take.

use std::collections::HashMap;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use llamatron_checks::command_line::MISUSED;
use llamatron_document::Document;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_synthesis::pictures::{DrawnAt, PointsSource};
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::sound::drawn_part::DrawnPart;
use llamatron_synthesis::synth::sound::SynthSound;

use super::{drawn_at, RATE};
use crate::text::{
    ERR_SHOW_PICTURE_TIMES_ARGUMENTS, MSG_PICTURE_LAGS, MSG_PICTURE_SLOW,
    MSG_SHOW_PICTURE_TIMES_ARGUMENTS,
};

/// How many milliseconds a picture may take, worked out from a formula or measured, and from how many a person notices
/// that it lags.
const FORMULA_MILLISECONDS: f64 = 5.0;
const MEASURED_MILLISECONDS: f64 = 15.0;
const LAG_MILLISECONDS: f64 = 30.0;
/// How many times each picture is worked out, the fastest counted, and the tempo of a preset's pictures.
const RUNS: usize = 3;
const PRESET_TEMPO: f64 = 120.0;
const MILLISECONDS_A_SECOND: f64 = 1_000.0;

/// A picture, by the component it is of and its heading.
#[derive(PartialEq, Eq, Hash)]
struct TimedPicture {
    component: &'static str,
    heading: &'static str,
}

/// How long a picture took of the sound that it took longest of.
struct SlowestTime {
    source: PointsSource,
    milliseconds: f64,
    sound: String,
}

/// Each picture's slowest time over the sounds read.
#[derive(Default)]
struct PictureTimes {
    slowest: HashMap<TimedPicture, SlowestTime>,
}

impl PictureTimes {
    /// Times every picture of a sound.
    fn add_sound(&mut self, name: &str, sound: &SynthSound, at: DrawnAt) {
        for part in sound.drawn_parts() {
            self.add_part(name, &part, at);
        }
    }

    fn add_part(&mut self, name: &str, part: &DrawnPart, at: DrawnAt) {
        let inputs = part.inputs(at);
        for entry in part.plan().entries() {
            let time = |_| {
                let started = Instant::now();
                std::hint::black_box(entry.pictures(&inputs));
                started.elapsed().as_secs_f64() * MILLISECONDS_A_SECOND
            };
            let milliseconds = (0..RUNS).map(time).fold(f64::MAX, f64::min);
            let picture = TimedPicture {
                component: part.component(),
                heading: entry.heading,
            };
            let is_slower = |known: &SlowestTime| milliseconds > known.milliseconds;
            if self.slowest.get(&picture).is_none_or(is_slower) {
                let slowest = SlowestTime {
                    source: entry.source,
                    milliseconds,
                    sound: name.to_string(),
                };
                self.slowest.insert(picture, slowest);
            }
        }
    }

    /// A line for each picture, the slowest first.
    fn lines(&self) -> Vec<String> {
        let mut times: Vec<_> = self.slowest.iter().collect();
        times.sort_by(|one, other| other.1.milliseconds.total_cmp(&one.1.milliseconds));
        let line = |(picture, slowest): (&TimedPicture, &SlowestTime)| {
            let SlowestTime {
                source,
                milliseconds,
                sound,
            } = slowest;
            let TimedPicture { component, heading } = picture;
            let mark = slowest.mark();
            format!(
                "{milliseconds:7.2} ms  {:<9} {component:<14} {heading:<22} {sound}{mark}",
                source.word()
            )
        };
        times.into_iter().map(line).collect()
    }
}

impl SlowestTime {
    /// What a line says of a time that is over what a picture of its source may take.
    fn mark(&self) -> &'static str {
        let most = match self.source {
            PointsSource::Formula => FORMULA_MILLISECONDS,
            PointsSource::Measured => MEASURED_MILLISECONDS,
        };
        if self.milliseconds > LAG_MILLISECONDS {
            MSG_PICTURE_LAGS
        } else if self.milliseconds > most {
            MSG_PICTURE_SLOW
        } else {
            ""
        }
    }
}

/// Prints how long each picture takes, the slowest first: those of every preset, and those of a set's first song where
/// a set is named.
pub(crate) fn show_picture_times(arguments: &[String]) -> ExitCode {
    let mut times = PictureTimes::default();
    match arguments {
        [] => {}
        [file] => match Document::open(Path::new(file)) {
            Ok(document) => add_tracks(&mut times, &document),
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        },
        _ => {
            let taken = [(fill::ARGUMENTS, MSG_SHOW_PICTURE_TIMES_ARGUMENTS.into())];
            eprintln!("{}", named(ERR_SHOW_PICTURE_TIMES_ARGUMENTS, &taken));
            return ExitCode::from(MISUSED);
        }
    }
    for entry in oscillators::REGISTRY {
        for preset in oscillators::presets(entry.name) {
            let name = format!("{}: {}", entry.name, preset.name());
            let at = DrawnAt {
                rate: RATE,
                tempo: PRESET_TEMPO,
            };
            times.add_sound(&name, &preset.sound(), at);
        }
    }
    for line in times.lines() {
        println!("{line}");
    }
    ExitCode::SUCCESS
}

/// Times the pictures of each track of a set's first song that the built-in synth plays.
fn add_tracks(times: &mut PictureTimes, document: &Document) {
    let at = drawn_at(document);
    for (name, instrument) in super::track_instruments(document) {
        if instrument.is_built_in() {
            times.add_sound(&name, Sound::of(&instrument).synth(), at);
        }
    }
}
