// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests Arrange.

use llamatron_core::data::Data;
use llamatron_math::constants::units;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::{clip, scene};
use llamatron_screen_reader::reader::{
    go_down_until_available, go_to, go_to_cell, go_to_line_end, go_until_available, press, Screen,
};
use llamatron_session::document::Document;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::sound::SynthSound;

use super::*;
use crate::keybindings::{ChoiceDialog, ConfirmDialog, Page};
use crate::keys::stepping::StepWay;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::{step_key, test_names};

const PLUS: &str = "+";

/// A screen wide enough for every track of these sets.
fn widened(mut tracker: Tracker) -> Tracker {
    let width = 160;
    let height = 50;
    tracker.resize(width, height);
    tracker.process_requests();
    tracker
}

/// The + after the drum tracks, which is the last column.
fn at_drum_plus(tracker: &mut Tracker) {
    go_to_line_end(tracker, PLUS);
}

fn pluses_shown(tracker: &Tracker) -> usize {
    let screen = Screen::of(tracker);
    let heading = screen.row_with(PLUS).unwrap_or_default();
    heading.matches(PLUS).count()
}

fn arranged() -> Tracker {
    Scenario::TWO_BY_TWO.on_arrange()
}

#[test]
fn enter_on_the_corner_opens_the_song_page_where_its_tempo_is() {
    // The corner plays the song, so it is there only for a song that plays in real time, as the kits' does.
    let mut tracker = Scenario::KITS.on_arrange();
    go_until_available(&mut tracker, crate::keys::constants::keys::UP, &Keys::SONG_SETTINGS);
    let pages = tracker.depth();
    press(&mut tracker, &Keys::SONG_SETTINGS);
    tracker.process_requests();
    assert_eq!(tracker.depth(), pages + 1);
    assert!(Screen::of(&tracker).shows(labels::MSG_TEMPO_LABEL));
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
    tracker.app.session.document.song().tracks().iter().map(|(name, _)| name.clone()).collect()
}

fn columns(tracker: &Tracker, texts: &[&str]) -> Vec<usize> {
    let screen = Screen::of(tracker);
    texts.iter().map(|text| screen.place_of(text).expect("the text is drawn").1).collect()
}

fn left_to_right(columns: &[usize]) -> bool {
    columns.windows(units::PAIR).all(|pair| pair[0] < pair[1])
}

#[test]
fn main_tracks_show_first_and_drums_after_the_double_line() {
    let tracker = widened(drums_first());
    let melodic_then_drums =
        [test_names::LEAD, file_format::PatternRowWords::BASS, PLUS, test_names::KICK];
    assert!(left_to_right(&columns(&tracker, &melodic_then_drums)));
    let one_for_each_group = 2;
    assert_eq!(pluses_shown(&tracker), one_for_each_group);
    assert_eq!(
        file_order(&tracker),
        [test_names::KICK, test_names::LEAD, file_format::PatternRowWords::BASS]
    );
    let tracker = arranged();
    let pluses_last = [test_names::LEAD, file_format::PatternRowWords::BASS, PLUS];
    assert!(left_to_right(&columns(&tracker, &pluses_last)));
    assert_eq!(pluses_shown(&tracker), one_for_each_group);
    let tracker = drums_only();
    let melodic_plus_first = [PLUS, test_names::KICK, test_names::HAT];
    assert!(left_to_right(&columns(&tracker, &melodic_plus_first)));
}

#[test]
fn a_track_is_inserted_after_the_cursor_and_on_a_plus_as_its_groups_last() {
    let mut tracker = widened(arranged());
    at(&mut tracker, test_names::LEAD, test_names::LEAD);
    press(&mut tracker, &Keys::INSERT_TRACK);
    let inserted = boxed(&tracker);
    let tracks_shown = 3;
    assert_eq!(
        ArrangePage::tracks(&tracker.app)[..tracks_shown],
        [
            test_names::LEAD.to_string(),
            inserted.clone(),
            file_format::PatternRowWords::BASS.to_string()
        ]
    );
    assert!(!ArrangePage::is_drum_track(&tracker.app, &inserted));
    at(&mut tracker, PLUS, PLUS);
    press(&mut tracker, &Keys::ADD_TRACK);
    let added = boxed(&tracker);
    assert!(!ArrangePage::is_drum_track(&tracker.app, &added));
    assert_eq!(ArrangePage::tracks(&tracker.app).last(), Some(&added));
    at_drum_plus(&mut tracker);
    press(&mut tracker, &Keys::ADD_TRACK);
    let screen = Screen::of(&tracker);
    assert!(screen.shows(labels::MSG_DRUM_KIND) && screen.shows(labels::MSG_KIT_KIND));
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let drums = boxed(&tracker);
    assert!(ArrangePage::is_drum_track(&tracker.app, &drums));
    let verse = file_format::SectionKindWords::VERSE;
    at(&mut tracker, verse, verse);
    press(&mut tracker, &Keys::INSERT_SCENE);
    let scenes_after = 3;
    let song = tracker.app.session.document.song();
    assert_eq!(song.scenes().len(), scenes_after);
    let (made, moved) = (1, 2);
    let made_name = song.scenes()[made].own(&scene::NAME).expect("the new scene's name");
    assert_eq!(
        song.scenes()[moved].own(&scene::NAME).as_deref(),
        Some(file_format::SectionKindWords::CHORUS)
    );
    assert!(Screen::of(&tracker).boxes_line_of(&made_name));
}

fn instrument_of(tracker: &Tracker, track: &str) -> Data {
    let song = tracker.app.session.document.song();
    let held = song.track(track).map(Track::own_instrument);
    held.expect("an instrument of its own").to_data()
}

#[test]
fn a_new_tracks_instrument_starts_with_an_empty_mod_matrix() {
    let mut tracker = arranged();
    let bass = file_format::PatternRowWords::BASS;
    at(&mut tracker, bass, bass);
    press(&mut tracker, &Keys::INSERT_TRACK);
    let melodic = boxed(&tracker);
    let song = tracker.app.session.document.song();
    let instrument = song.track(&melodic).map(Track::own_instrument);
    let sound = Sound::of(instrument.expect("an instrument of its own"));
    let routes = sound.synth().items(spec::MATRIX);
    assert!(routes.is_empty(), "{routes:?}");
}

#[test]
fn a_new_track_holds_an_instrument_of_its_own() {
    use file_format::InstrumentWords;
    let mut tracker = arranged();
    let bass = file_format::PatternRowWords::BASS;
    at(&mut tracker, bass, bass);
    press(&mut tracker, &Keys::INSERT_TRACK);
    let melodic = boxed(&tracker);
    let instrument = instrument_of(&tracker, &melodic);
    let synth = Some(Data::text(file_format::SoundEngineWords::BUILT_IN));
    assert_eq!(instrument.get(InstrumentWords::SOUND_ENGINE), synth.as_ref());
    let oscillators = |instrument: &Data| {
        let sound =
            SynthSound::from_data(instrument.get(InstrumentWords::SOUND).unwrap_or(&Data::Null));
        sound.part_type(spec::OSCILLATORS)
    };
    assert_eq!(oscillators(&instrument), spec::BASIC);
    assert!(ArrangePage::real_time_on(&tracker.app));
    at_drum_plus(&mut tracker);
    press(&mut tracker, &Keys::ADD_TRACK);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let drum = boxed(&tracker);
    let instrument = instrument_of(&tracker, &drum);
    assert_eq!(instrument.get(InstrumentWords::SOUND_ENGINE), synth.as_ref());
    assert_eq!(oscillators(&instrument), spec::DRUM);
}

#[test]
fn a_clip_cut_from_one_kind_of_track_is_not_pasted_on_another() {
    let (verse, kick) = (file_format::SectionKindWords::VERSE, test_names::KICK);
    let mut tracker = drums_first();
    at(&mut tracker, kick, kick);
    press(&mut tracker, &Keys::INSERT_TRACK);
    go_to(&mut tracker, &[labels::MSG_KIT_KIND]);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let kit = boxed(&tracker);
    at(&mut tracker, verse, kick);
    press(&mut tracker, &Keys::CUT_CLIP);
    for other_kind in [file_format::PatternRowWords::BASS, &kit] {
        at(&mut tracker, file_format::SectionKindWords::CHORUS, other_kind);
        press(&mut tracker, &Keys::PASTE);
        assert_eq!(status(&tracker), messages::MSG_PASTE_CLIP_AMONG_ITS_KIND);
    }
}

#[test]
fn a_copied_track_plays_a_copy_of_its_instrument() {
    let mut tracker = arranged();
    let bass = file_format::PatternRowWords::BASS;
    at(&mut tracker, bass, bass);
    press(&mut tracker, &Keys::INSERT_TRACK);
    let original = boxed(&tracker);
    let document = &mut tracker.app.session.document;
    let copy =
        document.copy_named(file_format::SetSectionWords::TRACKS, &original).expect("the copy");
    let held = instrument_of(&tracker, &original);
    assert_eq!(instrument_of(&tracker, &copy), held);
}

#[test]
fn every_track_can_be_deleted_and_each_group_added_to_again() {
    let mut tracker = widened(drums_first());
    for name in file_order(&tracker) {
        at(&mut tracker, &name, &name);
        press(&mut tracker, &Keys::DELETE_TRACK);
        press(&mut tracker, &ConfirmDialog::ANSWER);
        assert!(!file_order(&tracker).contains(&name), "{name}");
    }
    assert!(file_order(&tracker).is_empty());
    at(&mut tracker, PLUS, PLUS);
    press(&mut tracker, &Keys::ADD_TRACK);
    assert_eq!(tracker.app.session.document.song().melodic_count(), 1);
    at_drum_plus(&mut tracker);
    press(&mut tracker, &Keys::ADD_TRACK);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let both = 2;
    assert_eq!(file_order(&tracker).len(), both);
}

#[test]
fn a_new_set_and_a_new_song_have_one_main_track_and_no_drums() {
    let mut tracker = Tracker::new(Document::new_set().expect("a new set"));
    let second = "second";
    let one_main_track = |tracker: &Tracker| {
        let song = tracker.app.session.document.song();
        song.melodic_count() == 1 && song.tracks().len() == 1
    };
    assert!(one_main_track(&tracker));
    tracker.app.session.document.add_song(second).expect("the song");
    assert!(one_main_track(&tracker));
}

#[test]
fn a_track_pastes_only_among_its_kind_after_the_cursor() {
    let (kick, hat) = (test_names::KICK, test_names::HAT);
    let mut tracker = drums_only();
    at(&mut tracker, kick, kick);
    press(&mut tracker, &Keys::CUT_TRACK);
    at(&mut tracker, hat, hat);
    press(&mut tracker, &Keys::PASTE);
    assert_eq!(file_order(&tracker), [hat, kick]);
    let mut tracker = drums_first();
    at(&mut tracker, kick, kick);
    press(&mut tracker, &Keys::CUT_TRACK);
    at(&mut tracker, test_names::LEAD, test_names::LEAD);
    press(&mut tracker, &Keys::PASTE);
    assert_eq!(status(&tracker), messages::MSG_PASTE_TRACK_AMONG_ITS_KIND);
    assert!(Screen::of(&tracker).has_key(&Keys::PASTE), "the track stays cut");
    assert_eq!(file_order(&tracker), [kick, test_names::LEAD, file_format::PatternRowWords::BASS]);
}

#[test]
fn left_and_right_cross_the_plus_cells_and_enter_there_adds_a_track() {
    let (verse, kick, bass) = (
        file_format::SectionKindWords::VERSE,
        test_names::KICK,
        file_format::PatternRowWords::BASS,
    );
    let mut tracker = widened(drums_first());
    at(&mut tracker, verse, bass);
    tracker.press(crate::keys::constants::keys::RIGHT);
    let screen = Screen::of(&tracker);
    assert!(screen.boxes_line_of(verse) && screen.boxes_column_of(PLUS));
    assert!(!screen.has_key(&Keys::ADD_CLIP));
    tracker.press(crate::keys::constants::keys::RIGHT);
    assert!(Screen::of(&tracker).boxes_column_of(kick));
    tracker.press(crate::keys::constants::keys::LEFT);
    press(&mut tracker, &Keys::ADD_TRACK);
    let added = boxed(&tracker);
    assert!(!ArrangePage::is_drum_track(&tracker.app, &added));
    go_to_line_end(&mut tracker, verse);
    press(&mut tracker, &Keys::ADD_TRACK);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let added = boxed(&tracker);
    assert!(ArrangePage::is_drum_track(&tracker.app, &added));
}

#[test]
fn a_clip_pastes_only_onto_its_patterns_kind() {
    let (verse, chorus) =
        (file_format::SectionKindWords::VERSE, file_format::SectionKindWords::CHORUS);
    let (kick, bass) = (test_names::KICK, file_format::PatternRowWords::BASS);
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
fn jumping_to_a_clips_pattern_asks_which_if_it_has_several() {
    let hook = "hook";
    let mut tracker = Scenario::CLIP_OF_TWO_PATTERNS.on_arrange();
    at(&mut tracker, test_names::ONE, test_names::LEAD);
    assert!(Screen::of(&tracker).has_key(&Keys::OPEN_PATTERN));
    press(&mut tracker, &Keys::OPEN_PATTERN);
    let title = Screen::of(&tracker).dialog_title();
    assert_eq!(title.as_deref(), Some(messages::MSG_JUMP_TO_PATTERN_TITLE));
    go_to(&mut tracker, &[hook]);
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    tracker.process_requests();
    let header = Screen::of(&tracker).header();
    assert!(header.contains(hook), "{header}");
    let mut tracker = arranged();
    at(&mut tracker, file_format::SectionKindWords::VERSE, test_names::LEAD);
    press(&mut tracker, &Keys::OPEN_PATTERN);
    tracker.process_requests();
    let screen = Screen::of(&tracker);
    assert_eq!(screen.dialog_title(), None);
    assert!(screen.header().contains(test_names::TUNE));
}

#[test]
fn only_patterns_of_the_tracks_kind_are_offered_for_an_empty_cell() {
    let (tune, beat) = (test_names::TUNE, test_names::BEAT);
    let offered =
        [(file_format::PatternRowWords::BASS, tune, beat), (test_names::KICK, beat, tune)];
    for (track, of_its_kind, of_another) in offered {
        let mut tracker = widened(drums_first());
        at(&mut tracker, file_format::SectionKindWords::CHORUS, track);
        press(&mut tracker, &Keys::ADD_PATTERN);
        let picker = Screen::of(&tracker);
        assert!(picker.dialog_shows(of_its_kind), "{track}");
        assert!(!picker.dialog_shows(of_another), "{track}");
    }
}

#[test]
fn adding_a_pattern_to_an_empty_cell_stays_on_arrange() {
    let (chorus, bass) =
        (file_format::SectionKindWords::CHORUS, file_format::PatternRowWords::BASS);
    let in_chorus = 1;
    for choice in [test_names::TUNE, messages::MSG_NEW_PATTERN_CHOICE] {
        let mut tracker = arranged();
        let depth = tracker.depth();
        at(&mut tracker, chorus, bass);
        press(&mut tracker, &Keys::ADD_PATTERN);
        go_to(&mut tracker, &[choice]);
        press(&mut tracker, &ChoiceDialog::CHOOSE);
        tracker.process_requests();
        assert_eq!(tracker.depth(), depth, "{choice}");
        assert!(ArrangePage::clip(&tracker.app, in_chorus, bass).is_some());
        assert!(Screen::of(&tracker).has_key(&Keys::EDIT_CLIP));
    }
}

#[test]
fn muting_anywhere_in_a_column_mutes_its_track() {
    let bass = file_format::PatternRowWords::BASS;
    let mut tracker = arranged();
    at(&mut tracker, file_format::SectionKindWords::CHORUS, bass);
    press(&mut tracker, &Keys::MUTE_TRACK);
    assert_eq!(mark(&tracker, bass), marks::MSG_MUTED_MARK);
    assert!(
        ArrangePage::is_silenced(&tracker.app, bass)
            && !ArrangePage::is_silenced(&tracker.app, test_names::LEAD)
    );
    press(&mut tracker, &Keys::UNMUTE_TRACK);
    assert_eq!(mark(&tracker, bass), "");
}

#[test]
fn one_track_is_soloed_at_a_time() {
    let (verse, lead, bass) = (
        file_format::SectionKindWords::VERSE,
        test_names::LEAD,
        file_format::PatternRowWords::BASS,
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
        .session
        .document
        .song()
        .scenes()
        .iter()
        .filter_map(|scene| scene.own(&scene::NAME))
        .collect()
}

#[test]
fn scenes_and_clips_are_cut_and_pasted() {
    let (verse, chorus) =
        (file_format::SectionKindWords::VERSE, file_format::SectionKindWords::CHORUS);
    let (lead, bass) = (test_names::LEAD, file_format::PatternRowWords::BASS);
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
    let mut tracker = Scenario::CLIP_AND_A_GENERATOR.on_arrange();
    // Arrange opens on the scene's name; the clip is the cell to its right.
    tracker.press(crate::keys::constants::keys::RIGHT);
    press(&mut tracker, &Keys::SHOW_DETAILS);
    press(&mut tracker, &Keys::INTO_DETAILS);
    go_down_until_available(&mut tracker, &Keys::ADD_CHAIN);
    press(&mut tracker, &Keys::ADD_CHAIN);
    let screen = Screen::of(&tracker);
    assert!(
        screen.shows(test_names::LIFT),
        "the picker lists the set's generator: {:#?}",
        screen.lines()
    );
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let clip = tracker.app.session.document.song().scenes()[0]
        .clip_slot(test_names::LEAD)
        .expect("the clip")
        .clone();
    let chains = clip.get(&clip::CHAINS);
    assert_eq!(chains, [test_names::LIFT]);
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
    let first_track_at_first = Screen::of(&tracker).lines_showing(test_names::LEAD);
    let down = step_key(&Keys::INSET_SCROLL, StepWay::Forward);
    let up = step_key(&Keys::INSET_SCROLL, StepWay::Back);
    tracker.press(down);
    let first_track_scrolled = Screen::of(&tracker).lines_showing(test_names::LEAD);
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
    let second_track_at_the_end = Screen::of(&tracker).lines_showing(test_names::BASS);
    tracker.press(up);
    let second_track_after = Screen::of(&tracker).lines_showing(test_names::BASS);
    assert_eq!(
        second_track_after,
        second_track_at_the_end + 1,
        "one scroll up from the end shows the second track's heading again: {:#?}",
        Screen::of(&tracker).lines()
    );
}
