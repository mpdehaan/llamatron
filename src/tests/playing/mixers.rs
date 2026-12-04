// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's mixers, as its set file holds them, reach the engine: each submixer's Volume, Character and effects, the
//! master's Volume, and every mixer the song leaves out a plain one.

use llamatron_backend::mixers::SUBMIXERS;
use llamatron_model::file::data::Data;
use llamatron_names::spec;
use llamatron_tests::read_set;
use llamatron_tracker::playback::sound_spec::mixers_spec;

/// The scenario's set: one instrument in the second submixer, which has a Character and a reverb, under a quieter
/// master.
const MIXERS_SET: &str = "playing/mixers_set.yml";

fn number(value: Option<&Data>) -> f64 {
    value.and_then(Data::as_f64).unwrap_or(f64::NAN)
}

#[test]
fn a_songs_mixers_reach_the_engine_as_its_file_holds_them() {
    let setlist = read_set(MIXERS_SET);
    let song = setlist.song(spec::SONG).expect("the song");
    let mixers = mixers_spec(song);
    let submixers = mixers
        .get(spec::MIXERS)
        .and_then(Data::as_list)
        .expect("the submixers");
    assert_eq!(submixers.len(), SUBMIXERS);
    let (whole, second_volume, master_volume) = (1.0, 0.6, 0.8);
    assert_eq!(number(submixers[0].get(spec::VOLUME)), whole);
    let second = &submixers[1];
    assert_eq!(number(second.get(spec::VOLUME)), second_volume);
    let character = second.get(spec::CHARACTER).expect("a Character");
    assert_eq!(
        character.get(spec::TYPE).and_then(Data::as_str),
        Some(spec::TRANSISTOR)
    );
    let effects = second
        .get(spec::EFFECTS)
        .and_then(Data::as_list)
        .expect("its effects");
    assert_eq!(effects.len(), 1);
    let last = &submixers[SUBMIXERS - 1];
    assert_eq!(
        number(last.get(spec::VOLUME)),
        whole,
        "a mixer left out is plain"
    );
    let master = mixers.get(spec::MASTER).expect("the master");
    assert_eq!(number(master.get(spec::VOLUME)), master_volume);
}
