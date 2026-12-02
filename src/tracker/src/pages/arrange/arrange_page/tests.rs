// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `arrange_page`.

use llamatron_model::file::data::Data;
use llamatron_model::objects::naming::{copy_name, new_track_name};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::file_format::{ClipSlotSetting, TrackSetting};
use llamatron_names::{label_keys, scenario, test_names, units};

use super::*;
use crate::document::Document;
use crate::keybindings::{Binding, ChoiceDialog, MainPage as MainKeys, Page};
use crate::keys::shown::{first_key, step_key};
use crate::keys::stepping::Step;
use crate::testing::screen_reader::{move_box_to, move_down_until_offered, Screen};
use crate::ui::app::Tracker;

/// A song of two tracks, lead and bass, and two scenes, verse and chorus, with tune on lead in the verse alone.
const TWO_BY_TWO_SET: &str =
    include_str!("../../../../../../src/tracker/tests/data/two_by_two_set.yml");
/// A song whose file holds a drum track, kick, before its melodic ones, lead and bass, with a drum pattern beat on kick
/// and a melodic pattern tune on lead in the verse.
const DRUMS_FIRST_SET: &str =
    include_str!("../../../../../../src/tracker/tests/data/drums_first_set.yml");
/// A song of drum tracks alone, kick and hat, and one scene, verse.
const DRUMS_ONLY_SET: &str =
    include_str!("../../../../../../src/tracker/tests/data/drums_only_set.yml");
/// A song of four tracks, lead first, each with a clip of tune in its one scene, verse: more details than Scene
/// View's sidebar shows on a short screen.
const FOUR_CLIP_SCENE_SET: &str =
    include_str!("../../../../../../src/tracker/tests/data/four_clip_scene.yml");
/// What a group's + shows under the header.
const PLUS: &str = "+";

/// Arrange open on a scenario's set, as a person opens it from the main screen.
fn arrange_on(set: &str) -> Tracker {
    let setlist = Setlist::read_text(set).expect("the scenario's set is valid");
    let mut tracker = Tracker::new(Document::new(setlist, None));
    tracker.press(first_key(&MainKeys::ARRANGE));
    tracker
}

fn arranged() -> Tracker {
    arrange_on(TWO_BY_TWO_SET)
}

fn drums_first() -> Tracker {
    arrange_on(DRUMS_FIRST_SET)
}

fn drums_only() -> Tracker {
    arrange_on(DRUMS_ONLY_SET)
}

/// Move the cursor by the arrows until its box is on the line of one text drawn and in the column of another: a
/// scene's cell under a track's heading, a track's heading (its name twice), or a scene's name (its name twice).
fn at(tracker: &mut Tracker, line_of: &str, column_of: &str) {
    assert!(
        move_box_to(tracker, line_of, column_of),
        "no box on {line_of} under {column_of}: {:#?}",
        Screen::of(tracker).lines()
    );
}

/// Press a binding's first key through the tracker.
fn press(tracker: &mut Tracker, binding: &'static Binding) {
    tracker.press(first_key(binding));
}

/// What the cursor's box holds, such as a track's name on its heading.
fn boxed(tracker: &Tracker) -> String {
    Screen::of(tracker).boxed_text()
}

/// The status line's text.
fn status(tracker: &Tracker) -> String {
    Screen::of(tracker).status()
}

fn flag(tracker: &Tracker, track: &str, setting: &str) -> bool {
    ArrangePage::track_flag(&tracker.app, track, setting)
}

/// The names of the tracks in the file's order.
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

/// The columns some texts first stand in on the screen, in their order.
fn columns(tracker: &Tracker, texts: &[&str]) -> Vec<usize> {
    let screen = Screen::of(tracker);
    texts
        .iter()
        .map(|text| screen.place_of(text).expect("the text is drawn").1)
        .collect()
}

/// Whether some columns stand left to right in their order.
fn left_to_right(columns: &[usize]) -> bool {
    columns.windows(units::PAIR).all(|pair| pair[0] < pair[1])
}

/// Arrange shows the melodic tracks first and the drum tracks after them, each in the file's order, which stays as it
/// is, with no + after either group; a group with no tracks shows a + alone.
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

/// I inserts after the cursor: on a melodic track a melodic track after it, on a scene a scene after it, and on the
/// drum group's + the song's first drum track, the + then gone.
#[test]
fn i_inserts_after_the_cursor_and_on_a_plus_makes_its_groups_first_track() {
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
    let made_name = song.scenes()[made]
        .get_name()
        .expect("the new scene's name");
    assert_eq!(
        song.scenes()[moved].get_name().as_deref(),
        Some(file_format::SectionKind::CHORUS)
    );
    assert!(Screen::of(&tracker).boxes_line_of(&made_name));
}

/// The instrument a track plays, as data, by its track's name.
fn instrument_of(tracker: &Tracker, track: &str) -> (String, Data) {
    let app = &tracker.app;
    let name = app
        .document
        .song()
        .get_track(track)
        .and_then(|held| held.get_instrument_name())
        .expect("an instrument");
    let instrument = match app.document.get_setlist().get_instrument(&name) {
        Some(held) => held.to_data(),
        _ => panic!("the instrument {name}"),
    };
    (name, instrument)
}

/// I makes each new track an instrument of its own, named after it, by Track Inst. Default: with the built-in synths,
/// a melodic track plays Basic and a drum track MechaDrum; a name taken by an instrument counts up; and the set's first
/// instrument turns real-time playback on.
#[test]
fn a_new_track_gets_an_instrument_of_its_own_named_after_it() {
    use llamatron_model::schema::tables::file_format::InstrumentSetting;
    let mut tracker = arranged();
    let bass = file_format::Row::BASS;
    at(&mut tracker, bass, bass);
    press(&mut tracker, &Keys::INSERT_TRACK);
    let melodic = boxed(&tracker);
    let (name, instrument) = instrument_of(&tracker, &melodic);
    assert_eq!(name, melodic);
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
    let drum = boxed(&tracker);
    let (_, instrument) = instrument_of(&tracker, &drum);
    assert_eq!(
        instrument.get(InstrumentSetting::ROLE),
        Some(&Data::text(file_format::InstrumentRole::PERCUSSION))
    );
    // When the next track's name is an instrument's already, its instrument counts up from the name.
    let taken = ArrangePage::tracks(&tracker.app);
    let next = new_track_name(names::MSG_NEW_MAIN_TRACK_WORD, &taken);
    let instruments = file_format::Section::INSTRUMENTS;
    let (held, _) = instrument_of(&tracker, &drum);
    tracker
        .app
        .document
        .rename_named(instruments, &held, &next)
        .expect("the rename");
    at(&mut tracker, bass, bass);
    press(&mut tracker, &Keys::INSERT_TRACK);
    let third = boxed(&tracker);
    assert_eq!(third, next);
    let (counted, _) = instrument_of(&tracker, &third);
    assert_eq!(counted, copy_name(&next, std::slice::from_ref(&next)));
}

/// A copied track plays a copy of its instrument, named after the copy, so that the two can be changed apart.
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
    document
        .give_track_own_instrument(&copy)
        .expect("its own instrument");
    let (copied_name, copied) = instrument_of(&tracker, &copy);
    let (original_name, held) = instrument_of(&tracker, &original);
    assert_ne!(copied_name, original_name);
    assert_eq!(copied_name, copy);
    assert_eq!(copied, held);
}

/// Deleting every melodic track leaves the melodic +, where I makes a melodic track again.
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

/// A cut drum track pastes only among the drum tracks: on a melodic track it is refused and stays cut; after a drum
/// track it lands after it.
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
        Screen::of(&tracker).offers(&Keys::PASTE),
        "the track stays cut"
    );
    assert_eq!(
        file_order(&tracker),
        [kick, label_keys::LEAD, file_format::Row::BASS]
    );
}

/// Under the header Left passes over a group's + onto the scene's name, and Right from the last track stays put.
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

/// A copied drum clip pastes onto an empty drum cell, but not onto a melodic track.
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

/// M anywhere in a track's column mutes the track and unmutes it again; a muted track is silent.
#[test]
fn m_mutes_the_track_of_the_cursors_column() {
    let bass = file_format::Row::BASS;
    let mut tracker = arranged();
    at(&mut tracker, file_format::SectionKind::CHORUS, bass);
    press(&mut tracker, &Keys::MUTE_TRACK);
    assert!(flag(&tracker, bass, TrackSetting::MUTE));
    assert!(
        ArrangePage::is_silenced(&tracker.app, bass)
            && !ArrangePage::is_silenced(&tracker.app, label_keys::LEAD)
    );
    press(&mut tracker, &Keys::UNMUTE_TRACK);
    assert!(!flag(&tracker, bass, TrackSetting::MUTE));
}

/// S solos one track at a time, every other track silent; soloing another moves the solo, and S again lifts it.
#[test]
fn s_solos_one_track_at_a_time() {
    let (verse, lead, bass) = (
        file_format::SectionKind::VERSE,
        label_keys::LEAD,
        file_format::Row::BASS,
    );
    let mut tracker = arranged();
    at(&mut tracker, verse, lead);
    press(&mut tracker, &Keys::SOLO_TRACK);
    assert!(flag(&tracker, lead, TrackSetting::SOLO));
    assert!(
        ArrangePage::is_silenced(&tracker.app, bass)
            && !ArrangePage::is_silenced(&tracker.app, lead)
    );
    at(&mut tracker, verse, bass);
    press(&mut tracker, &Keys::SOLO_TRACK);
    assert!(flag(&tracker, bass, TrackSetting::SOLO) && !flag(&tracker, lead, TrackSetting::SOLO));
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
        .filter_map(Scene::get_name)
        .collect()
}

/// T cuts and P pastes: a scene goes after the scene under the cursor, a clip into the empty cell under it, each as
/// one step to undo, and ESC lets go of a cut with nothing moved.
#[test]
fn t_cuts_and_p_pastes_scenes_and_clips() {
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
    assert!(!Screen::of(&tracker).offers(&Keys::PASTE));
    assert!(ArrangePage::clip(&tracker.app, in_chorus, bass).is_some());
}

/// In the details view, ENTER on a clip's "+ add chain" line asks for one of the set's generators and adds it to the
/// clip alone.
#[test]
fn add_chain_in_the_details_view_adds_a_generator_to_the_clip() {
    use crate::pages::arrange::arrange_tabs::chain_names;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/clip_and_a_generator.yml");
    let text = std::fs::read_to_string(path).expect("the scenario's set is there");
    let mut tracker = arrange_on(&text);
    // Arrange opens on the scene's name; the clip is the cell to its right.
    tracker.press(llamatron_names::keys::RIGHT);
    press(&mut tracker, &Keys::SHOW_DETAILS);
    press(&mut tracker, &Keys::INTO_DETAILS);
    assert!(move_down_until_offered(&mut tracker, &Keys::ADD_CHAIN));
    press(&mut tracker, &Keys::ADD_CHAIN);
    let screen = Screen::of(&tracker);
    assert!(
        screen.shows(label_keys::LIFT),
        "the picker lists the set's generator: {:#?}",
        screen.lines()
    );
    press(&mut tracker, &ChoiceDialog::CHOOSE);
    let clip = tracker.app.document.song().scenes()[0]
        .get_clip_slot(label_keys::LEAD)
        .expect("the clip")
        .clone();
    let chains = chain_names(clip.get_written(ClipSlotSetting::CHAINS));
    assert_eq!(chains, [label_keys::LIFT]);
}

/// In Scene View, the sidebar of the tracks' details stops at its last line: scrolled down again and again, one scroll
/// up brings an earlier track back, where a sidebar scrolled past its end would take as many scrolls up as it had down.
#[test]
fn scene_views_sidebar_stops_at_its_last_line() {
    let mut tracker = arrange_on(FOUR_CLIP_SCENE_SET);
    // A screen short enough that the four tracks' details do not all show.
    let width = 80;
    let height = 21;
    tracker.resize(width, height);
    tracker.settle();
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
