// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Snail, played as the tracker writes its sound: every source moves its weighting, and it moves its
//! destinations as its settings move it.

use llamatron_backend::instrument::patch::voice::Voice;
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentRole, InstrumentSetting, ScaleSetting, TrackSetting,
};
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::SoundSetting;
use llamatron_synthesis::constants::spec::LFOS;
use llamatron_synthesis::constants::{file_format, spec};
use llamatron_tests::sounds::{settings, DRUMS_FROM};
use llamatron_tests::test_names;
use llamatron_tracker::playback::instrument_sound::Sound;

use crate::synths::testing::{differs, first_note, played, route, RATE};

/// An instrument of the basic engine whose first Modulators slot holds a Snail weighted as given, and whose Mod Matrix
/// routes as the slots given say.
fn snail_instrument(weighting: i64, routes: &[Data]) -> Instrument {
    let default_seconds = 30;
    snail_at_speed(weighting, default_seconds, routes)
}

/// The same instrument, its Snail's Slow lane's trips lasting about some seconds.
fn snail_at_speed(weighting: i64, seconds: i64, routes: &[Data]) -> Instrument {
    let (engine, snail) = ("basic", "snail");
    let snail_slot = settings(&[
        (ScaleSetting::TYPE, Data::text(snail)),
        (spec::SLOW, Data::Whole(weighting.into())),
        (spec::SLOW_SPEED, Data::Whole(seconds.into())),
    ]);
    let sound = settings(&[
        (SoundSetting::ENGINE, Data::text(engine)),
        (LFOS, Data::List(vec![snail_slot])),
        (spec::MATRIX, Data::List(routes.to_vec())),
    ]);
    let instrument = settings(&[
        (FileLayout::NAME, Data::text(test_names::TRIED)),
        (FileLayout::KIND, Data::text(TrackSetting::BUILT_IN)),
        (InstrumentSetting::ROLE, Data::text(InstrumentRole::NORMAL)),
        (InstrumentSetting::SOUND, sound),
    ]);
    Instrument::from_data(&instrument).expect("the scenario's instrument is valid")
}

/// Slow's Y over a minute, as the instrument the tracker sends plays it: a weighting leans so slow a circuit over many
/// seconds, longer than a note the other tests play.
fn slow_path(instrument: &Instrument) -> Vec<f64> {
    let heard_seconds = 60.0;
    let (frames, slow_y) = (llamatron_synthesis::dsp::MOST_FRAMES, 1);
    let spec =
        llamatron_tracker::playback::sound_spec::synth_spec(&Sound::of(instrument), DRUMS_FROM);
    let mut patch = Patch::compiled(&spec, RATE);
    let mut path = Vec::new();
    for _ in 0..(heard_seconds * RATE / frames as f64) as usize {
        patch.ready(frames);
        path.push(patch.lfos.snail_now[0][0][slow_y]);
    }
    path
}

/// Slow's Y over a few seconds while one note is held throughout, with a MIDI CC at its highest, so that the routes of
/// a note's sources and of a CC move it.
fn slow_path_under_a_note(instrument: &Instrument, control: usize) -> Vec<f64> {
    let heard_seconds = 5.0;
    let (frames, slow_y, highest) = (llamatron_synthesis::dsp::MOST_FRAMES, 1, 127.0);
    let spec =
        llamatron_tracker::playback::sound_spec::synth_spec(&Sound::of(instrument), DRUMS_FROM);
    let mut patch = Patch::compiled(&spec, RATE);
    patch.set_control(control, highest);
    let mut voice = Voice::new(first_note());
    patch.begin(&mut voice);
    let mut path = Vec::new();
    for chunk in 0..(heard_seconds * RATE / frames as f64) as usize {
        patch.ready(frames);
        patch.buffer[..frames].fill(0.0);
        patch.play(&mut voice, (chunk * frames) as i64, frames);
        patch.finish(frames);
        path.push(patch.lfos.snail_now[0][0][slow_y]);
    }
    path
}

/// Slow and Slower take every Mod Matrix source: a note's, such as its Velocity, through the newest note, and the
/// instrument's own, such as a MIDI CC, at once.
#[test]
fn every_source_moves_a_snails_weighting() {
    let (control, full) = (74, 100);
    let heard = route(spec::LFO1_SLOW_Y, file_format::PartSetting::CUTOFF, full);
    let unmoved =
        slow_path_under_a_note(&snail_instrument(0, std::slice::from_ref(&heard)), control);
    for source in [
        TrackSetting::VELOCITY.to_string(),
        file_format::SoundPart::ENV1.to_string(),
        format!("cc{control}"),
    ] {
        let routes = [heard.clone(), route(&source, spec::LFO1_SLOW, full)];
        let moved = slow_path_under_a_note(&snail_instrument(0, &routes), control);
        assert_ne!(unmoved, moved, "{source} moves Slow");
    }
}

/// A Snail in a Modulators slot is heard as a person plays it: each of its outputs moves the cutoff through the Mod
/// Matrix, and its A gauge and its Slow speed change the path Slow takes.
#[test]
fn a_snail_moves_its_destinations_and_its_settings_move_it() {
    let (cutoff, full, center, leaning) = ("cutoff", 100, 0, 100);
    let silent = played(&snail_instrument(center, &[route(spec::LFO1_SLOW_X, cutoff, 0)]));
    for circuit in [spec::SLOW, spec::SLOWER, test_names::SLOWEST] {
        for axis in [test_names::X, test_names::Y, test_names::Z] {
            let output = format!("lfo1_{circuit}_{axis}");
            let heard = played(&snail_instrument(center, &[route(&output, cutoff, full)]));
            assert!(differs(&silent, &heard), "{output} moves the cutoff");
        }
    }
    let quickest_seconds = 5;
    let routed = [route(spec::LFO1_SLOW_Y, cutoff, full)];
    assert_ne!(
        slow_path(&snail_instrument(center, &routed)),
        slow_path(&snail_instrument(leaning, &routed)),
        "the A gauge moves Slow"
    );
    assert_ne!(
        slow_path(&snail_instrument(center, &routed)),
        slow_path(&snail_at_speed(center, quickest_seconds, &routed)),
        "the Slow speed moves Slow"
    );
}
