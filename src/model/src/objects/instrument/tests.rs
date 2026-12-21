// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests what an instrument's settings come to: its pan's CC and its keyswitch map.

use llamatron_synthesis::instrument_spec::CENTER_PAN;

use super::*;
use crate::file::constants::file_format::{FileLayout, KEYSWITCH_SLOT_COUNT};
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

/// The piano a MIDI input is tried on where FluidSynth is installed is FluidSynth's General MIDI piano (3640 A).
#[test]
fn the_piano_plays_fluidsynths_general_midi_piano() {
    let piano = Instrument::piano();
    assert!(piano.uses_fluidsynth());
    assert_eq!(piano.own(&GM_SOUND), Some(STARTING_GM_SOUND), "General MIDI's piano");
}
