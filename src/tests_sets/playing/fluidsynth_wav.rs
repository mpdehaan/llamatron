// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The WAV export plays a FluidSynth track as playing the song does: through the submixer its instrument chose and the
//! effects on its own FX tab, so that a darkening effect in either makes the exported file darker. Each drum track plays
//! the drum kit at its own Pan and through its own submixer.

use llamatron_backend::constants::audio::STEREO;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{PatternRowWords, SetSectionWords};
use llamatron_model::objects::instrument::{Instrument, MIXER, PAN};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::NewTrack;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec::SONG;
use llamatron_playback::offline::fluidsynth_installed;
use llamatron_synthesis::mixers::{MixerPlace, FIRST_SUBMIXER, VOLUME};
use llamatron_synthesis::FULL_PERCENT;
use llamatron_tests_sets::exported_sound::exported_set;
use llamatron_tests_sets::read_set;
use llamatron_tests_sets::scenarios::{played_once, song_of_pattern};

/// The scenario's sets: a FluidSynth flute playing a tune into a plain submixer, the same into a submixer that darkens
/// it, and the same with a darkening effect on its own FX tab.
const PLAIN: &str = "playing/fluidsynth_wav_plain.yml";
const DARK_MIXER: &str = "playing/fluidsynth_wav_dark_mixer.yml";
const OWN_EFFECT: &str = "playing/fluidsynth_wav_own_effect.yml";
/// How much less bright a tilt of 6 dB down at least leaves the flute, as a share of the plain flute's brightness.
const DARKER_BY: f64 = 0.9;

/// A set's song played offline as the WAV export plays it: its rate, and its samples from -1 to 1, two to a frame.
fn exported(set: &str) -> (u32, Vec<f64>) {
    exported_set(&read_set(set))
}

/// Whether a drum track's one step strikes the kick or rests.
#[derive(Clone, Copy)]
enum DrumStep {
    Kick,
    Rest,
}

impl DrumStep {
    fn pattern(self) -> Pattern {
        let kick_letter = "C";
        let struck = match self {
            DrumStep::Kick => Some(Data::text(kick_letter)),
            DrumStep::Rest => None,
        };
        let mut pattern =
            Pattern::blank(1, None, TrackType::Drum, Rational::new(1, 1)).expect("a pattern");
        pattern.set_value(PatternRowWords::DEGREE, 0, struck).expect("the drum's letter");
        pattern
    }

    /// The instrument of its track: the kick's at the far left through the first submixer, the resting drum's at the
    /// far right through the second.
    fn instrument(self) -> Instrument {
        let (pan, submixer) = match self {
            DrumStep::Kick => (0, FIRST_SUBMIXER),
            DrumStep::Rest => (FULL_PERCENT, FIRST_SUBMIXER + 1),
        };
        let mut instrument = Instrument::general_midi(None).expect("an instrument");
        instrument.set(&PAN, Some(pan)).expect("a pan");
        instrument.set(&MIXER, Some(submixer)).expect("a submixer");
        instrument
    }
}

/// A song of two drum tracks, each with an instrument of its own, whose second submixer is silent.
fn two_drums([first, second]: [DrumStep; PAIR]) -> Setlist {
    let second_name = "second drum";
    let mut set = song_of_pattern(first.pattern(), TrackType::Drum, first.instrument());
    set.add_item(SetSectionWords::PATTERNS, second_name, Item::Pattern(second.pattern()))
        .expect("the pattern");
    let song = set.song_mut(SONG).expect("the song");
    let track = NewTrack { name: second_name, place: None, kind: TrackType::Drum };
    let track = song.add_track(&track, second.instrument());
    song.replace_or_add_clip(0, track, played_once(second_name));
    let second_submixer = MixerPlace::Submixer(1);
    let mut silent = song.mixer(second_submixer);
    silent.set(&VOLUME, Some(0)).expect("a volume");
    song.set_mixer(second_submixer, &silent);
    set
}

#[test]
fn each_fluidsynth_drum_track_plays_the_kit_at_its_own_pan_and_through_its_own_submixer() {
    if !fluidsynth_installed() {
        eprintln!("FluidSynth is not installed here, so its WAV export cannot be heard");
        return;
    }
    let (_, on_first) = exported_set(&two_drums([DrumStep::Kick, DrumStep::Rest]));
    let (_, on_second) = exported_set(&two_drums([DrumStep::Rest, DrumStep::Kick]));
    let (frames, _) = on_first.as_chunks::<STEREO>();
    assert!(frames.iter().any(|[left, _]| *left != 0.0), "the kick is heard on the left");
    assert!(frames.iter().all(|[_, right]| *right == 0.0), "and nothing is on the right");
    assert!(on_first == on_second, "the kick sounds the same on the second drum track");
}

/// How bright a sound is: the power of its changes from one sample to the next, as a share of its own power.
fn brightness(samples: &[f64]) -> f64 {
    let neighbors = 2;
    let power: f64 = samples.iter().map(|sample| sample * sample).sum();
    let changes: f64 =
        samples.windows(neighbors).map(|pair| (pair[1] - pair[0]) * (pair[1] - pair[0])).sum();
    changes / power
}

#[test]
fn a_fluidsynth_track_plays_through_its_submixer_and_its_own_effects_in_the_wav_export() {
    if !fluidsynth_installed() {
        eprintln!("FluidSynth is not installed here, so its WAV export cannot be heard");
        return;
    }
    let (_, plain) = exported(PLAIN);
    assert!(plain.iter().any(|sample| *sample != 0.0), "the flute is heard");
    let plain_brightness = brightness(&plain);
    for (set, through) in [(DARK_MIXER, "its submixer"), (OWN_EFFECT, "its own effect")] {
        let darkened = brightness(&exported(set).1);
        assert!(
            darkened < plain_brightness * DARKER_BY,
            "darkened by {through}: {darkened} against {plain_brightness}"
        );
    }
}
