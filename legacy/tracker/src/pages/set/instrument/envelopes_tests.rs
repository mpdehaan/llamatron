// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Envelopes tab.
use llamatron_core::data::Data;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::file::constants::file_format::TrackWords;
use llamatron_model::objects::track_type::TrackType;
use llamatron_screen_reader::reader::Screen;
use llamatron_session::document::sound_addresses::part_label;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::utils::pairs::lookup;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::text::MSG_DECAY;
use llamatron_synthesis::synth::{envelopes, oscillators};

use super::tests::{
    built_in_fish, edit_labeled, engine_app, field_labeled, fish_key, map, sound_of, track_app,
};
use super::*;
use crate::fields::field::Edit;
use crate::fields::field_page::FieldPage;
use crate::main::tracker::Tracker;
use crate::prelude::*;
use crate::testing::{LARGE_HEIGHT, LARGE_WIDTH};

/// Whether the page shows a number of milliseconds.
fn shows_milliseconds(tracker: &Tracker, milliseconds: i64) -> bool {
    Screen::of(tracker)
        .shows(&named(synths::MSG_MILLISECONDS_SHOWN, &[(fill::NUMBER, milliseconds.into())]))
}

#[test]
fn a_decay_set_to_its_envelopes_own_default_over_a_part_config_that_starts_it_elsewhere_shows_and_plays_as_set(
) {
    let (part_configs_decay, envelopes_own) = (250, 300);
    let mut tracker = Tracker::new(engine_app(built_in_fish(map(&[]))).session.document);
    tracker.resize(LARGE_WIDTH, LARGE_HEIGHT);
    let page = FieldPage::new(InstrumentEditor { name: fish_key() });
    let page_name = HasKeyClass::name(&page).to_string();
    tracker.app.view.chosen_tabs.insert(page_name, synths::MSG_ENVELOPES_TAB.to_string());
    tracker.app.show_page(Box::new(page));
    tracker.process_requests();
    assert!(
        shows_milliseconds(&tracker, part_configs_decay),
        "Basic starts Env 2's Decay at 250 ms"
    );
    let decay = part_label(spec::ENV2, MSG_DECAY);
    edit_labeled(&mut tracker.app, &decay, Edit::Number(envelopes_own));
    tracker.process_requests();
    assert!(
        !shows_milliseconds(&tracker, part_configs_decay),
        "set to the envelope's own default, it shows as set"
    );
    let instrument =
        tracker.app.session.document.setlist().instrument(&fish_key()).expect("the fish");
    let played = Sound::of(instrument).synth().played();
    let envelopes = played.get(spec::ENVELOPES).and_then(Data::as_list).expect("the envelopes");
    let decay = envelopes[1].get(spec::DECAY);
    assert_eq!(decay, Some(&Data::Whole(envelopes_own.into())), "and plays as set (Env 2 second)");
}

/// Env 1 may be Off behind a drum's oscillators, whose hits sound their own envelope, and a drum that starts with none
/// shows Off; behind any other it ends the notes, and is never offered Off. Each type stands on a track that takes it.
#[test]
fn env_1_offers_off_behind_a_drum_alone() {
    let off = lookup(&envelopes::offered(), &envelopes::OFF).copied().expect("Off's name");
    let env_1_type = part_label(spec::ENV1, synths::MSG_PART_TYPE_LABEL);
    for entry in oscillators::REGISTRY {
        let taking = |track: &&TrackType| oscillators::is_taken(entry.name, track.takes());
        let track = TrackType::ALL.iter().find(taking).expect("a track takes every type");
        let track_type = [(TrackWords::TRACK_TYPE, Data::text(track.word()))];
        let app = track_app(built_in_fish(sound_of(entry.name, &[])), &track_type);
        // A kit's page shows no envelopes.
        let Some(field) = field_labeled(&app, &env_1_type) else {
            continue;
        };
        let is_drum = entry.range.is_drum();
        assert_eq!(field.choice_labels().contains(&off.to_string()), is_drum, "{}", entry.name);
        assert_eq!(
            field.value() == off,
            is_drum,
            "{} shows Off where it starts with none",
            entry.name
        );
    }
}
