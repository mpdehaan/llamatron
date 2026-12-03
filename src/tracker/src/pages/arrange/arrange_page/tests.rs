// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests Arrange.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::Track;
use llamatron_names::file_format::ClipSlotSetting;
use llamatron_names::{label_keys, scenario, test_names, units};

use super::*;
use crate::keybindings::{ChoiceDialog, Page};
use crate::keys::shown::step_key;
use crate::keys::stepping::Step;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::{go_down_until_available, go_to, go_to_cell, press, Screen};

const PLUS: &str = "+";

fn arranged() -> Tracker {
    Scenario::TWO_BY_TWO.on_arrange()
}

fn drums_first() -> Tracker {
    Scenario::DRUMS_FIRST.on_arrange()
}

fn drums_only() -> Tracker {
    Scenario::DRUMS_ONLY.on_arrange()
}

fn at(tracker: &mut Tracker, line_of: &str, column_of: &str) {
    go_to_cell(tracker, line_of, column_of);
}

fn boxed(tracker: &Tracker) -> String {
    Screen::of(tracker).boxed_text()
}

fn status(tracker: &Tracker) -> String {
    Screen::of(tracker).status()
}

fn mark(tracker: &Tracker, track: &str) -> String {
    Screen::of(tracker).mark_after(track)
}

fn file_order(tracker: &Tracker) -> Vec<String> {
    tracker
        .app
        .document
        .song()
        .tracks()
        .iter()
        .map(|(name, _)| name.clone())
        .collect()
}

fn columns(tracker: &Tracker, texts: &[&str]) -> Vec<usize> {
    let screen = Screen::of(tracker);
    texts
        .iter()
        .map(|text| screen.place_of(text).expect("the text is drawn").1)
        .collect()
}

fn left_to_right(columns: &[usize]) -> bool {
    columns.windows(units::PAIR).all(|pair| pair[0] < pair[1])
}

#[test]
fn main_tracks_show_first_and_drums_after_the_double_line() {
    let tracker = drums_first();
    let melodic_then_drums = [
        label_keys::LEAD,
        file_format::Row::BASS,
        file_format::DrumMachine::KICK,
    ];
    assert!(left_to_right(&columns(&tracker, &melodic_then_drums)));
    assert!(!Screen::of(&tracker).shows(PLUS));
    assert_eq!(
        file_order(&tracker),
        [
            file_format::DrumMachine::KICK,
            label_keys::LEAD,
            file_format::Row::BASS
        ]
    );
    let tracker = arranged();
    let drums_plus_last = [label_keys::LEAD, file_format::Row::BASS, PLUS];
    assert!(left_to_right(&columns(&tracker, &drums_plus_last)));
    let tracker = drums_only();
    let melodic_plus_first = [PLUS, file_format::DrumMachine::KICK, test_names::HAT];
    assert!(left_to_right(&columns(&tracker, &melodic_plus_first)));
}

#[test]
fn a_track_is_inserted_after_the_cursor_and_on_a_plus_as_its_groups_first() {
    let mut tracker = arranged();
    at(&mut tracker, label_keys::LEAD, label_keys::LEAD);
    press(&mut tracker, &Keys::INSERT_TRACK);
    let inserted = boxed(&tracker);
    let tracks_shown = 3;
    assert_eq!(
        ArrangePage::tracks(&tracker.app)[..tracks_shown],
        [
            label_keys::LEAD.to_string(),
            inserted.clone(),
            file_format::Row::BASS.to_string()
        ]
    );
    assert!(!ArrangePage::is_drum_track(&tracker.app, &inserted));
    at(&mut tracker, PLUS, PLUS);
    press(&mut tracker, &Keys::INSERT_TRACK);
    let screen = Screen::of(&tracker);
    assert!(screen.shows(labels::MSG_DRUM_KIND) && screen.shows(labels::MSG_KIT_KIND));
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let drums = boxed(&tracker);
    assert!(ArrangePage::is_drum_track(&tracker.app, &drums));
    assert!(!Screen::of(&tracker).shows(PLUS));
    let verse = file_format::SectionKind::VERSE;
    at(&mut tracker, verse, verse);
    press(&mut tracker, &Keys::INSERT_SCENE);
    let scenes_after = 3;
    let song = tracker.app.document.song();
    assert_eq!(song.scenes().len(), scenes_after);
    let (made, moved) = (1, 2);
    let made_name = song.scenes()[made].name().expect("the new scene's name");
    assert_eq!(
        song.scenes()[moved].name().as_deref(),
        Some(file_format::SectionKind::CHORUS)
    );
    assert!(Screen::of(&tracker).boxes_line_of(&made_name));
}

fn instrument_of(tracker: &Tracker, track: &str) -> Data {
    let song = tracker.app.document.song();
    let held = song.track(track).map(Track::own_instrument);
    held.expect("an instrument of its own").to_data()
}

#[test]
fn a_new_track_holds_an_instrument_of_its_own() {
    use llamatron_names::file_format::InstrumentSetting;
    let mut tracker = arranged();
    let bass = file_format::Row::BASS;
    at(&mut tracker, bass, bass);
    press(&mut tracker, &Keys::INSERT_TRACK);
    let melodic = boxed(&tracker);
    let instrument = instrument_of(&tracker, &melodic);
    assert_eq!(
        instrument.get(InstrumentSetting::ROLE),
        Some(&Data::text(file_format::InstrumentRole::NORMAL))
    );
    assert_eq!(
        instrument
            .get(InstrumentSetting::SOUND)
            .and_then(|sound| sound.get(file_format::SoundSetting::ENGINE)),
        Some(&Data::text(file_format::OscillatorType::BASIC))
    );
    assert!(ArrangePage::real_time_on(&tracker.app));
    at(&mut tracker, PLUS, PLUS);
    press(&mut tracker, &Keys::INSERT_TRACK);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let drum = boxed(&tracker);
    let instrument = instrument_of(&tracker, &drum);
    assert_eq!(
        instrument.get(InstrumentSetting::ROLE),
        Some(&Data::text(file_format::InstrumentRole::PERCUSSION))
    );
}

#[test]
fn a_clip_cut_from_one_kind_of_track_is_not_pasted_on_another() {
    let (verse, kick) = (
        file_format::SectionKind::VERSE,
        file_format::DrumMachine::KICK,
    );
    let mut tracker = drums_first();
    at(&mut tracker, kick, kick);
    press(&mut tracker, &Keys::INSERT_TRACK);
    go_to(&mut tracker, &[labels::MSG_KIT_KIND]);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let kit = boxed(&tracker);
    at(&mut tracker, verse, kick);
    press(&mut tracker, &Keys::CUT_CLIP);
    for other_kind in [file_format::Row::BASS, &kit] {
        at(&mut tracker, file_format::SectionKind::CHORUS, other_kind);
        press(&mut tracker, &Keys::PASTE);
        assert_eq!(status(&tracker), messages::MSG_PASTE_CLIP_AMONG_ITS_KIND);
    }
}

#[test]
fn a_copied_track_plays_a_copy_of_its_instrument() {
    let mut tracker = arranged();
    let bass = file_format::Row::BASS;
    at(&mut tracker, bass, bass);
    press(&mut tracker, &Keys::INSERT_TRACK);
    let original = boxed(&tracker);
    let document = &mut tracker.app.document;
    let copy = document
        .copy_named(file_format::Section::TRACKS, &original)
        .expect("the copy");
    let held = instrument_of(&tracker, &original);
    assert_eq!(instrument_of(&tracker, &copy), held);
}

#[test]
fn a_group_emptied_keeps_its_plus() {
    let mut tracker = drums_first();
    for name in [label_keys::LEAD, file_format::Row::BASS] {
        tracker
            .app
            .document
            .delete_named(file_format::Section::TRACKS, name)
            .expect("the track deletes");
    }
    let plus_then_drums = [PLUS, file_format::DrumMachine::KICK];
    assert!(left_to_right(&columns(&tracker, &plus_then_drums)));
    at(&mut tracker, PLUS, PLUS);
    press(&mut tracker, &Keys::INSERT_TRACK);
    assert_eq!(tracker.app.document.song().melodic_count(), 1);
}

#[test]
fn a_track_pastes_only_among_its_kind_after_the_cursor() {
    let (kick, hat) = (file_format::DrumMachine::KICK, test_names::HAT);
    let mut tracker = drums_only();
    at(&mut tracker, kick, kick);
    press(&mut tracker, &Keys::CUT_TRACK);
    at(&mut tracker, hat, hat);
    press(&mut tracker, &Keys::PASTE);
    assert_eq!(file_order(&tracker), [hat, kick]);
    let mut tracker = drums_first();
    at(&mut tracker, kick, kick);
    press(&mut tracker, &Keys::CUT_TRACK);
    at(&mut tracker, label_keys::LEAD, label_keys::LEAD);
    press(&mut tracker, &Keys::PASTE);
    assert_eq!(status(&tracker), messages::MSG_PASTE_TRACK_AMONG_ITS_KIND);
    assert!(
        Screen::of(&tracker).has_key(&Keys::PASTE),
        "the track stays cut"
    );
    assert_eq!(
        file_order(&tracker),
        [kick, label_keys::LEAD, file_format::Row::BASS]
    );
}

#[test]
fn left_and_right_pass_over_a_plus_under_the_header() {
    let (verse, kick, hat) = (
        file_format::SectionKind::VERSE,
        file_format::DrumMachine::KICK,
        test_names::HAT,
    );
    let mut tracker = drums_only();
    at(&mut tracker, verse, kick);
    tracker.press(llamatron_names::keys::LEFT);
    let screen = Screen::of(&tracker);
    assert!(screen.boxes_line_of(verse) && screen.boxes_column_of(verse));
    at(&mut tracker, verse, hat);
    tracker.press(llamatron_names::keys::RIGHT);
    let screen = Screen::of(&tracker);
    assert!(screen.boxes_line_of(verse) && screen.boxes_column_of(hat));
}

#[test]
fn a_clip_pastes_only_onto_its_patterns_kind() {
    let (verse, chorus) = (
        file_format::SectionKind::VERSE,
        file_format::SectionKind::CHORUS,
    );
    let (kick, bass) = (file_format::DrumMachine::KICK, file_format::Row::BASS);
    let mut tracker = drums_first();
    at(&mut tracker, verse, kick);
    press(&mut tracker, &Keys::COPY_CLIP);
    at(&mut tracker, chorus, bass);
    press(&mut tracker, &Keys::PASTE);
    assert_eq!(status(&tracker), messages::MSG_PASTE_CLIP_AMONG_ITS_KIND);
    let in_chorus = 1;
    assert!(ArrangePage::clip(&tracker.app, in_chorus, bass).is_none());
    at(&mut tracker, chorus, kick);
    press(&mut tracker, &Keys::PASTE);
    assert!(ArrangePage::clip(&tracker.app, in_chorus, kick).is_some());
}

#[test]
fn muting_anywhere_in_a_column_mutes_its_track() {
    let bass = file_format::Row::BASS;
    let mut tracker = arranged();
    at(&mut tracker, file_format::SectionKind::CHORUS, bass);
    press(&mut tracker, &Keys::MUTE_TRACK);
    assert_eq!(mark(&tracker, bass), marks::MSG_MUTED_MARK);
    assert!(
        ArrangePage::is_silenced(&tracker.app, bass)
            && !ArrangePage::is_silenced(&tracker.app, label_keys::LEAD)
    );
    press(&mut tracker, &Keys::UNMUTE_TRACK);
    assert_eq!(mark(&tracker, bass), "");
}

#[test]
fn one_track_is_soloed_at_a_time() {
    let (verse, lead, bass) = (
        file_format::SectionKind::VERSE,
        label_keys::LEAD,
        file_format::Row::BASS,
    );
    let mut tracker = arranged();
    at(&mut tracker, verse, lead);
    press(&mut tracker, &Keys::SOLO_TRACK);
    assert_eq!(mark(&tracker, lead), marks::MSG_SOLOED_MARK);
    assert!(
        ArrangePage::is_silenced(&tracker.app, bass)
            && !ArrangePage::is_silenced(&tracker.app, lead)
    );
    at(&mut tracker, verse, bass);
    press(&mut tracker, &Keys::SOLO_TRACK);
    assert_eq!(mark(&tracker, bass), marks::MSG_SOLOED_MARK);
    assert_eq!(mark(&tracker, lead), "");
    press(&mut tracker, &Keys::UNSOLO_TRACK);
    assert!(
        !ArrangePage::is_silenced(&tracker.app, lead)
            && !ArrangePage::is_silenced(&tracker.app, bass)
    );
}

fn scene_names(tracker: &Tracker) -> Vec<String> {
    tracker
        .app
        .document
        .song()
        .scenes()
        .iter()
        .filter_map(Scene::name)
        .collect()
}

#[test]
fn scenes_and_clips_are_cut_and_pasted() {
    let (verse, chorus) = (
        file_format::SectionKind::VERSE,
        file_format::SectionKind::CHORUS,
    );
    let (lead, bass) = (label_keys::LEAD, file_format::Row::BASS);
    let mut tracker = arranged();
    at(&mut tracker, verse, verse);
    press(&mut tracker, &Keys::CUT_SCENE);
    at(&mut tracker, chorus, chorus);
    press(&mut tracker, &Keys::PASTE);
    assert_eq!(scene_names(&tracker), [chorus, verse]);
    press(&mut tracker, &Page::UNDO);
    assert_eq!(scene_names(&tracker), [verse, chorus]);
    at(&mut tracker, verse, lead);
    press(&mut tracker, &Keys::CUT_CLIP);
    at(&mut tracker, chorus, bass);
    press(&mut tracker, &Keys::PASTE);
    let (in_verse, in_chorus) = (0, 1);
    assert!(ArrangePage::clip(&tracker.app, in_chorus, bass).is_some());
    assert!(ArrangePage::clip(&tracker.app, in_verse, lead).is_none());
    at(&mut tracker, chorus, bass);
    press(&mut tracker, &Keys::CUT_CLIP);
    press(&mut tracker, &Keys::BACK);
    assert_eq!(status(&tracker), messages::MSG_CUT_LET_GO);
    assert!(!Screen::of(&tracker).has_key(&Keys::PASTE));
    assert!(ArrangePage::clip(&tracker.app, in_chorus, bass).is_some());
}

#[test]
fn add_chain_in_the_details_view_adds_a_generator_to_the_clip() {
    use crate::pages::arrange::arrange_tabs::chain_names;
    let mut tracker = Scenario::CLIP_AND_A_GENERATOR.on_arrange();
    // Arrange opens on the scene's name; the clip is the cell to its right.
    tracker.press(llamatron_names::keys::RIGHT);
    press(&mut tracker, &Keys::SHOW_DETAILS);
    press(&mut tracker, &Keys::INTO_DETAILS);
    go_down_until_available(&mut tracker, &Keys::ADD_CHAIN);
    press(&mut tracker, &Keys::ADD_CHAIN);
    let screen = Screen::of(&tracker);
    assert!(
        screen.shows(label_keys::LIFT),
        "the picker lists the set's generator: {:#?}",
        screen.lines()
    );
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let clip = tracker.app.document.song().scenes()[0]
        .clip_slot(label_keys::LEAD)
        .expect("the clip")
        .clone();
    let chains = chain_names(clip.stored_value(ClipSlotSetting::CHAINS));
    assert_eq!(chains, [label_keys::LIFT]);
}

#[test]
fn scene_views_sidebar_stops_at_its_last_line() {
    let mut tracker = Scenario::FOUR_CLIP_SCENE.on_arrange();
    // A screen short enough that the four tracks' details do not all show.
    let width = 80;
    let height = 21;
    tracker.resize(width, height);
    tracker.process_requests();
    press(&mut tracker, &Keys::SCENE_VIEW);
    let first_track_at_first = Screen::of(&tracker).lines_showing(label_keys::LEAD);
    let down = step_key(&Keys::INSET_SCROLL, Step::Forward);
    let up = step_key(&Keys::INSET_SCROLL, Step::Back);
    tracker.press(down);
    let first_track_scrolled = Screen::of(&tracker).lines_showing(label_keys::LEAD);
    assert_eq!(
        first_track_scrolled + 1,
        first_track_at_first,
        "one scroll down takes the first track's heading off the sidebar: {:#?}",
        Screen::of(&tracker).lines()
    );
    let scrolls_past_the_end = 3;
    for _ in 0..scrolls_past_the_end {
        tracker.press(down);
    }
    let second_track_at_the_end = Screen::of(&tracker).lines_showing(scenario::BASS);
    tracker.press(up);
    let second_track_after = Screen::of(&tracker).lines_showing(scenario::BASS);
    assert_eq!(
        second_track_after,
        second_track_at_the_end + 1,
        "one scroll up from the end shows the second track's heading again: {:#?}",
        Screen::of(&tracker).lines()
    );
}
