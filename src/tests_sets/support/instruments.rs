// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The model's own instruments of built-in sounds, made for a test's set, and one of them as the tests of a sound play
//! it.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentWords, SoundEngineWords,
};
use llamatron_model::objects::instrument::named_keyswitch::{
    NamedKeyswitch, NAME as KEYSWITCH_NAME,
};
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::oscillators::speech::SpeechCue;
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::sounds::settings;

use crate::test_names::TRIED;

/// A built-in instrument, made up for a test, playing a sound.
pub fn built_in(sound: Data) -> Instrument {
    let instrument = settings(&[
        (FileLayout::NAME, Data::text(TRIED)),
        (InstrumentWords::SOUND_ENGINE, Data::text(SoundEngineWords::BUILT_IN)),
        (InstrumentWords::SOUND, sound),
    ]);
    Instrument::from_data(&instrument).expect("the scenario's instrument is valid")
}

/// A built-in instrument playing Speech, its Words cued by each pass, or by each note, which its Note trigger says.
pub fn speech(cue: SpeechCue) -> Instrument {
    let oscillators = settings(&[
        (spec::TYPE, Data::text(spec::SPEECH)),
        (spec::NOTE_TRIGGER, Data::Bool(cue == SpeechCue::EachNote)),
    ]);
    built_in(settings(&[(spec::OSCILLATORS, oscillators)]))
}

/// An instrument as the tests of a sound play it.
pub fn to_played(instrument: &Instrument) -> PlayedInstrument {
    PlayedInstrument::from_instrument(Sound::of(instrument).synth().clone(), instrument)
}

/// The slot of a technique an instrument's Keyswitch Map names.
pub fn slot_named(played: &PlayedInstrument, name: &str) -> usize {
    let is_named = |slot: &Option<NamedKeyswitch>| {
        slot.as_ref().and_then(|keyswitch| keyswitch.own(&KEYSWITCH_NAME)).as_deref() == Some(name)
    };
    let map = built_in(played.sound().to_data()).keyswitch_map();
    map.iter().position(is_named).unwrap_or_else(|| panic!("{name} has a slot"))
}
