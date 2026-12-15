// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests putting the part of a sound under the cursor back as it starts.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::SOUND;
use llamatron_screen_reader::reader::{go_to, press, press_until_visible, Screen};
use llamatron_session::document::settings::named_in;
use llamatron_session::document::Document;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::legends::LegendWord;
use llamatron_strings::synths;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS, OSCILLATORS};
use llamatron_synthesis::effects::{self, EFFECT_BLOCKS};
use llamatron_synthesis::synth::oscillators::Suitability;
use llamatron_synthesis::synth::sound::settings::VOLUME;
use llamatron_synthesis::synth::sound::{block, editor, offered_types, SynthSound};
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;

use super::tests::with_part_type;
use crate::keybindings::{ConfirmDialog, FieldPage, InstrumentEditor as Keys, Page, ValueField};
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::page_core::app::TrackSide;
use crate::pages::arrange::track_sides::{track_page, SideCursor};
use crate::testing::sets::read_set;
use crate::testing::test_names::LEAD;

const VOLUME_LABEL: &str = synths::MSG_VOLUME_LABEL;
/// How many tabs of parts with a type a walk from the first visits.
const TYPED_TABS_WALKED: usize = 2;

/// The Instrument side of a track that plays a built-in synth.
pub(super) fn on_a_synth() -> Tracker {
    let set = read_set("playing/a_synth_used_by_two_tracks.yml");
    let mut tracker = Tracker::new(Document::new(set, None));
    let side = TrackSide::Instrument;
    let page = track_page(&tracker.app, LEAD, side, SideCursor::InSide);
    tracker.app.show_page(page);
    tracker.process_requests();
    press(&mut tracker, &Keys::INTO_TAB);
    tracker
}

/// The sound of the track's instrument.
pub(super) fn sound(tracker: &Tracker) -> Sound {
    let song = tracker.app.session.document.song();
    let track = song.track(LEAD).expect("the track");
    Sound::of(track.own_instrument())
}

/// The track's instrument with another sound.
fn changed(tracker: &Tracker, sound: &Data) -> Sound {
    let song = tracker.app.session.document.song();
    let track = song.track(LEAD).expect("the track");
    let mut instrument = track.own_instrument().clone();
    instrument.set(&SOUND, Some(SynthSound::from_data(sound))).expect("a sound");
    Sound::of(&instrument)
}

/// The Amp tab with the cursor on its Volume, moved from where it was.
fn on_a_changed_volume() -> Tracker {
    let mut tracker = on_a_synth();
    press_until_visible(&mut tracker, keys::PAGEDOWN, VOLUME_LABEL);
    go_to(&mut tracker, &[VOLUME_LABEL]);
    press(&mut tracker, &FieldPage::LESS);
    tracker
}

#[test]
fn reset_asks_and_puts_the_amp_back_in_one_undo_step() {
    let mut tracker = on_a_changed_volume();
    let changed = sound(&tracker).synth().get(&VOLUME);
    press(&mut tracker, &Keys::RESET);
    let amp = named_in(MSG_PART_HEADINGS, spec::AMP);
    let title = Screen::of(&tracker).dialog_title();
    assert!(title.is_some_and(|title| title.contains(&amp)));
    press(&mut tracker, &ConfirmDialog::NO);
    assert_eq!(sound(&tracker).synth().get(&VOLUME), changed);
    press(&mut tracker, &Keys::RESET);
    press(&mut tracker, &ConfirmDialog::ANSWER);
    assert_eq!(sound(&tracker).synth().get(&VOLUME), VOLUME.default_value());
    press(&mut tracker, &Page::UNDO);
    assert_eq!(sound(&tracker).synth().get(&VOLUME), changed);
}

#[test]
fn reset_is_offered_on_the_parts_of_a_synth_alone() {
    let mut tracker = on_a_synth();
    assert!(!Screen::of(&tracker).has_key(&Keys::RESET), "Settings");
    let tabs = [
        synths::MSG_OSCILLATORS_TAB,
        synths::MSG_ENVELOPES_TAB,
        synths::MSG_FILTER_TAB,
        synths::MSG_AMP_TAB,
        synths::MSG_FX_TAB,
        synths::MSG_LFOS_TAB,
        synths::MSG_MATRIX_TAB,
    ];
    for tab in tabs {
        tracker.press(keys::PAGEDOWN);
        let screen = Screen::of(&tracker);
        assert_eq!(screen.chosen_tab().as_deref(), Some(tab));
        assert!(screen.has_key(&Keys::RESET), "{tab}");
    }
}

#[test]
fn a_part_reset_keeps_its_type_and_leaves_the_other_parts() {
    let cutoff = 333;
    let tracker = on_a_synth();
    for (kind, _) in offered_types(SoundWords::FILTER, Suitability::Any) {
        let names = editor(SoundWords::FILTER, kind).map(|editor| (editor.names)());
        if !names.unwrap_or_default().contains(&spec::CUTOFF) {
            continue;
        }
        let chosen = with_part_type(&sound(&tracker), SoundWords::FILTER, kind);
        let chosen = changed(&tracker, &chosen);
        let moved = chosen.with_part_value(SoundWords::FILTER, spec::CUTOFF, Data::Whole(cutoff));
        let moved = changed(&tracker, &moved);
        let reset = changed(&tracker, &moved.with_part_reset(SoundWords::FILTER));
        assert_ne!(moved.part(SoundWords::FILTER), chosen.part(SoundWords::FILTER));
        assert_eq!(reset.part(SoundWords::FILTER), chosen.part(SoundWords::FILTER));
        let oscillators = moved.part(OSCILLATORS);
        assert_eq!(reset.part(OSCILLATORS), oscillators);
    }
}

#[test]
fn an_effect_reset_keeps_its_effect_and_leaves_the_others() {
    let tracker = on_a_synth();
    let mut offered = effects::offered();
    offered.retain(|(name, _)| *name != spec::NONE);
    let (effect, _) = offered[0];
    let quiet = Data::Whole(1);
    let values = [(EFFECT, Data::text(effect)), (spec::MIX, quiet.clone())];
    let mut made = sound(&tracker);
    for number in 1..=EFFECT_BLOCKS as usize {
        let with_effect = made.with_item(EFFECTS, number, Data::map_of(values.to_vec()));
        made = changed(&tracker, &with_effect);
    }
    let (first, second) = (1, 2);
    let reset = made.with_item_reset(EFFECTS, second, EFFECT);
    let reset = changed(&tracker, &reset);
    let mix = |number: usize| reset.item(EFFECTS, number).get(spec::MIX).cloned();
    assert_eq!(reset.synth().list_item::<block::EffectBlock>(second).get(&block::EFFECT), effect);
    assert_ne!(mix(second), Some(quiet.clone()));
    assert_eq!(mix(first), Some(quiet));
}

#[test]
fn a_parts_type_offers_bksp_only_while_it_plays_other_than_it_starts() {
    let mut tracker = on_a_synth();
    let offers_reset = |tracker: &Tracker| {
        Screen::of(tracker).has_key_labeled(&ValueField::CLEAR, LegendWord::RESET)
    };
    // The Oscillators tab and the Envelopes tab after it.
    for _ in 0..TYPED_TABS_WALKED {
        tracker.press(keys::PAGEDOWN);
        go_to(&mut tracker, &[synths::MSG_PART_TYPE_LABEL]);
        assert!(!offers_reset(&tracker), "a part as it starts has nothing to reset");
        press(&mut tracker, &FieldPage::MORE);
        assert!(offers_reset(&tracker), "a part of another type starts again with Bksp");
        press(&mut tracker, &ValueField::CLEAR);
        assert!(!offers_reset(&tracker), "a part started again has nothing to reset");
    }
}
