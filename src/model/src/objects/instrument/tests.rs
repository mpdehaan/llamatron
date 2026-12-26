// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests what an instrument's settings come to: its pan's CC and its keyswitch map.

use llamatron_synthesis::instrument_spec::CENTER_PAN;
use llamatron_synthesis::synth::oscillators::guitar;

use super::*;
use crate::file::constants::file_format::{FileLayout, SoundEngineWords, KEYSWITCH_SLOT_COUNT};
use crate::objects::instrument::named_keyswitch::NAME;

/// A piano on an outside device, its Pan set or left alone, built as the file's data.
fn piano(pan: Option<i64>) -> Instrument {
    let (name, device) = ("piano", "FluidSynth");
    let mut pairs = vec![(FileLayout::NAME, Data::text(name)), (DEVICE.name(), Data::text(device))];
    pairs.extend(pan.map(|pan| (PAN.name(), Data::whole(pan))));
    Instrument::from_data(&Data::map_of(pairs)).expect("the scenario's instrument is valid")
}

/// Pan sends CC 10 only once set, its percent rounded to the nearest of the CC's values, the middle at 64; an
/// instrument that never set it stands at 50%.
#[test]
fn a_pan_sends_the_cc_value_nearest_its_percent() {
    let control = |pan: i64| piano(Some(pan)).pan_control();
    let (left, middle, right) = (0, 50, 100);
    assert_eq!(control(left), Some(0));
    let middle_value = 64;
    assert_eq!(control(middle), Some(middle_value));
    assert_eq!(control(right), Some(MAX_CC_VALUE));
    let unset = piano(None);
    assert_eq!(unset.pan_control(), None);
    assert_eq!(unset.get(&PAN), CENTER_PAN);
}

/// A keyswitch map comes back from its file slot by slot, an empty slot written as nothing, and gives each slot's note;
/// a map of another count of slots is left out as the file is read.
#[test]
fn a_keyswitch_map_comes_back_slot_by_slot_and_gives_each_slots_note() {
    let (note, name) = (24, "staccato");
    let mut slots = vec![Data::Null; KEYSWITCH_SLOT_COUNT as usize];
    slots[0] =
        Data::map_of(vec![(NAME.name(), Data::text(name)), (NOTE.name(), Data::whole(note))]);
    slots[1] = Data::map_of(vec![(NAME.name(), Data::text(name))]);
    let data = Data::map_of(vec![(KEYSWITCHES.name(), Data::List(slots.clone()))]);
    let instrument = Instrument::from_data(&data).expect("a keyswitched instrument");
    assert_eq!(instrument.to_data(), data);
    let mut notes = vec![None; KEYSWITCH_SLOT_COUNT as usize];
    notes[0] = Some(note);
    assert_eq!(instrument.keyswitch_notes(), notes);
    slots.pop();
    let short = Data::map_of(vec![(KEYSWITCHES.name(), Data::List(slots))]);
    let read = Instrument::from_data(&short).expect("an instrument whose map is left out");
    assert_eq!(read.own(&KEYSWITCHES), None);
}

/// The Guitar's oscillators type and a type that declares no techniques, and the names of the Guitar's first technique
/// and its last.
const GUITAR: &str = guitar::constants::NAME;
const BASIC: &str = spec::BASIC;
const FIRST_TECHNIQUE: &str = "Palm mute";
const LAST_TECHNIQUE: &str = "Bar dip";
/// A slot's own name, as a person types one in the Keyswitch Map.
const MSG_RENAMED: &str = "Chug";

/// A built-in synth whose oscillators are of a type, built as the file's data, as a set file writes it.
fn built_in(oscillators: &str) -> Instrument {
    let sound = Data::map_of(vec![(
        spec::OSCILLATORS,
        Data::map_of(vec![(spec::TYPE, Data::text(oscillators))]),
    )]);
    let pairs = vec![
        (InstrumentWords::SOUND_ENGINE, Data::text(SoundEngineWords::BUILT_IN)),
        (InstrumentWords::SOUND, sound),
    ];
    Instrument::from_data(&Data::map_of(pairs)).expect("a built-in synth")
}

#[test]
fn a_guitars_keyswitch_map_shows_its_ten_techniques_on_the_lowest_notes_and_saves_nothing() {
    let guitar = built_in(GUITAR);
    let map = guitar.keyswitch_map();
    assert_eq!(map.len(), KEYSWITCH_SLOT_COUNT as usize);
    let names: Vec<Option<String>> =
        map.iter().map(|slot| slot.as_ref().and_then(|keyswitch| keyswitch.own(&NAME))).collect();
    assert_eq!(names.first(), Some(&Some(FIRST_TECHNIQUE.to_string())));
    assert_eq!(names.last(), Some(&Some(LAST_TECHNIQUE.to_string())));
    let lowest: Vec<Option<i64>> = (0..KEYSWITCH_SLOT_COUNT).map(Some).collect();
    assert_eq!(guitar.keyswitch_notes(), lowest);
    assert_eq!(guitar.to_data().get(KEYSWITCHES.name()), None);
}

#[test]
fn a_guitars_keyswitch_map_answered_unchanged_saves_nothing_and_once_edited_is_saved() {
    let mut guitar = built_in(GUITAR);
    let mut slots: Vec<NamedKeyswitch> =
        guitar.keyswitch_map().into_iter().map(Option::unwrap_or_default).collect();
    guitar.set_keyswitch_map(slots.clone()).expect("the map as it was");
    assert_eq!(guitar.own(&KEYSWITCHES), None);
    slots[0].set(&NAME, Some(MSG_RENAMED.to_string())).expect("a name");
    guitar.set_keyswitch_map(slots).expect("an edited map");
    let saved = guitar.own(&KEYSWITCHES).expect("the edited map is saved");
    assert_eq!(
        saved[0].as_ref().and_then(|keyswitch| keyswitch.own(&NAME)).as_deref(),
        Some(MSG_RENAMED)
    );
}

#[test]
fn a_synth_whose_engine_declares_no_techniques_has_an_empty_keyswitch_map() {
    let basic = built_in(BASIC);
    assert!(basic.keyswitch_map().iter().all(Option::is_none));
    assert!(basic.keyswitch_notes().iter().all(Option::is_none));
}

/// An export includes the keyswitch notes of a track on an external MIDI instrument or a plugin, and of no track on
/// any other engine, a built-in synth's above all (4371).
#[test]
fn only_an_external_midi_instrument_or_a_plugin_has_its_keyswitches_exported() {
    for engine in SoundEngine::ALL {
        let mut instrument = Instrument::piano();
        instrument.set(&SOUND_ENGINE, Some(*engine)).expect("every engine is taken");
        let reads = matches!(engine, SoundEngine::Midi | SoundEngine::Plugin);
        assert_eq!(instrument.exports_keyswitches(), reads, "{engine:?}");
    }
}

/// The piano a MIDI input is tried on where FluidSynth is installed is FluidSynth's General MIDI piano (3640 A).
#[test]
fn the_piano_plays_fluidsynths_general_midi_piano() {
    let piano = Instrument::piano();
    assert!(piano.uses_fluidsynth());
    assert_eq!(piano.own(&GM_SOUND), Some(STARTING_GM_SOUND), "General MIDI's piano");
}
