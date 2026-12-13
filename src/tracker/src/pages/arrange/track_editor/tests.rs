// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the track page.

use llamatron_core::data::Data;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::SongWords;
use llamatron_model::objects::choices::sound_engine::{SoundEngine, SOUND_ENGINE_NAMES};
use llamatron_model::objects::generators::arp;
use llamatron_model::objects::generators::arp::OFFSETS;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::groove_choice::GrooveChoice;
use llamatron_model::objects::instrument::ACCENT;
use llamatron_model::objects::scene;
use llamatron_model::objects::track::{self, settings::CC_LANES};
use llamatron_model::values::note::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_screen_reader::reader::{
    go_down_to, go_right_to, go_to, press, press_until_visible, Screen,
};
use llamatron_session::document::settings::sorted_names;
use llamatron_session::document::Document;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, legends, synths};

use super::*;
use crate::fields::pickers::groove_names;
use crate::fields::setting_specs::track::fluidsynth_full;
use crate::fields::settings_target::SettingsTarget;
use crate::keybindings::{
    FieldPage as FieldKeys, InstrumentEditor as InstrumentKeys, OffsetsEditor,
    ValueField as ValueKeys,
};
use crate::keys::constants::keys;
use crate::main::tracker::Tracker;
use crate::pages::arrange::track_sides::track_page;
use crate::screen::drawing::{BoxCharacters, SPACE};
use crate::testing::scenarios::Scenario;
use crate::testing::sets::read_set;
use crate::testing::test_names::LEAD;
use crate::testing::type_name;
use crate::widgets::controls::from_above::InheritedLabel;

const USING_TRACK: &str = "echo track";
const OWN_SYNTH_TRACK: &str = "other track";

/// A track's page on its Track side, in a set whose echo track uses the lead's synth.
fn on_a_track_with_an_instrument(track: &str) -> Tracker {
    let set = read_set("playing/a_synth_used_by_two_tracks.yml");
    let mut tracker = Tracker::new(Document::new(set, None));
    let page = track_page(&tracker.app, track, TrackSide::Track, SideCursor::InSide);
    tracker.app.show_page(page);
    tracker.process_requests();
    tracker
}

/// The Engine field of a track's instrument.
fn on_its_engine(track: &str) -> Tracker {
    let mut tracker = on_a_track_with_an_instrument(track);
    press(&mut tracker, &Keys::INSTRUMENT_SIDE);
    press(&mut tracker, &InstrumentKeys::INTO_TAB);
    go_to(&mut tracker, &[synths::MSG_ENGINE_LABEL]);
    tracker
}

#[test]
fn i_swaps_the_sides_and_esc_goes_up_to_them_and_then_off_the_page() {
    let mut tracker = on_a_track_with_an_instrument(LEAD);
    let depth = tracker.depth();
    assert!(Screen::of(&tracker).shows(labels::MSG_TRANSPOSE_LABEL));
    press(&mut tracker, &Keys::INSTRUMENT_SIDE);
    assert!(Screen::of(&tracker).shows(synths::MSG_OSCILLATORS_TAB));
    press(&mut tracker, &InstrumentKeys::TRACK_SIDE);
    assert!(Screen::of(&tracker).shows(labels::MSG_TRANSPOSE_LABEL));
    press(&mut tracker, &FieldKeys::BACK);
    assert!(Screen::of(&tracker).cursor_row().is_some_and(|row| {
        row.contains(labels::MSG_TRACK_SIDE) && row.contains(labels::MSG_INSTRUMENT_SIDE)
    }));
    tracker.press(keys::RIGHT);
    assert!(Screen::of(&tracker).shows(synths::MSG_OSCILLATORS_TAB));
    assert_eq!(tracker.depth(), depth);
    press(&mut tracker, &FieldKeys::BACK);
    assert_eq!(tracker.depth(), depth - 1);
}

#[test]
fn enter_and_space_on_the_row_of_sides_leave_the_side_open_and_the_arrows_change_it() {
    let sides = [labels::MSG_TRACK_SIDE, labels::MSG_INSTRUMENT_SIDE];
    for key in [keys::ENTER, keys::SPACE] {
        let mut tracker = on_a_track_with_an_instrument(LEAD);
        go_to(&mut tracker, &sides);
        tracker.press(key);
        let screen = Screen::of(&tracker);
        assert!(screen.shows(labels::MSG_TRANSPOSE_LABEL), "the Track side stays");
        assert!(!screen.shows(synths::MSG_OSCILLATORS_TAB));
        tracker.press(keys::RIGHT);
        assert!(Screen::of(&tracker).shows(synths::MSG_OSCILLATORS_TAB));
    }
}

#[test]
fn the_cursor_on_the_row_of_sides_is_beside_the_open_side() {
    let mut tracker = on_a_track_with_an_instrument(LEAD);
    press(&mut tracker, &FieldKeys::BACK);
    let sides = [(keys::LEFT, labels::MSG_TRACK_SIDE), (keys::RIGHT, labels::MSG_INSTRUMENT_SIDE)];
    for (key, side) in sides {
        tracker.press(key);
        let marked = format!("{}{SPACE}{side}", BoxCharacters::DOUBLE_BAR);
        assert!(Screen::of(&tracker).cursor_on(&marked), "{marked}");
    }
}

/// The name the Engine field shows an engine by.
fn engine_name(engine: SoundEngine) -> &'static str {
    lookup(SOUND_ENGINE_NAMES, &engine.word()).copied().unwrap_or_default()
}

#[test]
fn an_engine_used_from_another_track_names_it_and_hides_the_other_tabs() {
    let mut tracker = on_its_engine(OWN_SYNTH_TRACK);
    let label = synths::MSG_ENGINE_LABEL;
    press(&mut tracker, &FieldKeys::MORE);
    let screen = Screen::of(&tracker);
    let shown = screen.value_at_cursor(label).unwrap_or_default();
    let engine = engine_name(SoundEngine::OtherTrack);
    assert!(shown.starts_with(engine), "{shown}");
    assert!(!screen.shows(synths::MSG_OSCILLATORS_TAB));
    let song = tracker.app.session.document.song();
    assert_eq!(song.instrument_owner(OWN_SYNTH_TRACK).as_deref(), Some(LEAD));
    press(&mut tracker, &FieldKeys::LESS);
    assert!(Screen::of(&tracker).shows(synths::MSG_OSCILLATORS_TAB));
}

#[test]
fn an_instrument_a_track_uses_cannot_be_used_from_another() {
    let mut tracker = on_its_engine(LEAD);
    press(&mut tracker, &FieldKeys::MORE);
    let refusal = named(errors::ERR_INSTRUMENT_USED_BY_TRACK, &[(fill::NAME, USING_TRACK.into())]);
    assert!(Screen::of(&tracker).status().contains(&refusal));
}

/// A track's page, in a set with as many unmuted melodic tracks through FluidSynth as it plays.
fn with_fluidsynth_full(track: &str, side: TrackSide) -> Tracker {
    let set = read_set("playing/as_many_melodic_tracks_as_fluidsynth_plays.yml");
    let mut tracker = Tracker::new(Document::new(set, None));
    let page = track_page(&tracker.app, track, side, SideCursor::InSide);
    tracker.app.show_page(page);
    tracker.process_requests();
    tracker
}

fn on_full_engine(track: &str) -> Tracker {
    let mut tracker = with_fluidsynth_full(track, TrackSide::Instrument);
    press(&mut tracker, &InstrumentKeys::INTO_TAB);
    tracker.press(keys::PAGEDOWN);
    go_to(&mut tracker, &[synths::MSG_ENGINE_LABEL]);
    tracker
}

#[test]
fn a_melodic_track_past_the_last_fluidsynth_channel_steps_over_fluidsynth() {
    let mut tracker = on_full_engine("silent melody");
    let fluidsynth = engine_name(SoundEngine::Fluidsynth);
    let midi = engine_name(SoundEngine::Midi);
    let engine = |tracker: &Tracker| {
        let shown = Screen::of(tracker).value_at_cursor(synths::MSG_ENGINE_LABEL);
        shown.unwrap_or_default()
    };
    press(&mut tracker, &FieldKeys::MORE);
    assert!(engine(&tracker).starts_with(midi), "{}", engine(&tracker));
    press(&mut tracker, &FieldKeys::MORE);
    assert!(!engine(&tracker).starts_with(fluidsynth));
    press(&mut tracker, &FieldKeys::ENTER);
    assert!(Screen::of(&tracker).shows(fluidsynth), "dim in the picker");
}

#[test]
fn a_cc_lane_typed_sends_that_number_and_bksp_leaves_it_sending_none() {
    let mut tracker = on_a_track_with_an_instrument(LEAD);
    tracker.press(keys::PAGEDOWN);
    let lane = 1;
    let second = named(labels::MSG_CC_LABEL, &[(fill::NUMBER, (lane + 1).into())]);
    go_to(&mut tracker, &[&second]);
    let number: i64 = 7;
    tracker.press(keys::ENTER);
    tracker.press(&number.to_string());
    tracker.press(keys::ENTER);
    let lanes = |tracker: &Tracker| {
        tracker.app.session.document.song().track(LEAD).map(|held| held.get(&track::CC))
    };
    let mut sent = vec![None; CC_LANES];
    sent[lane] = Some(number);
    assert_eq!(lanes(&tracker), Some(sent));
    tracker.press(keys::BACKSPACE);
    assert_eq!(lanes(&tracker), Some(vec![None; CC_LANES]));
    let screen = Screen::of(&tracker);
    let row = screen.row_with(&second).expect("the lane's row");
    assert!(row.contains(marks::MSG_NONE_SHOWN), "{row}");
}

#[test]
fn a_muted_track_past_the_last_fluidsynth_channel_stays_muted() {
    let muted_track = "muted melody";
    let mut tracker = with_fluidsynth_full(muted_track, TrackSide::Track);
    go_to(&mut tracker, &[labels::MSG_MUTE_LABEL]);
    tracker.press(keys::SPACE);
    let refusal = fluidsynth_full(errors::ERR_FLUIDSYNTH_TRACKS_FULL);
    assert!(Screen::of(&tracker).status().contains(&refusal));
    let muted = track_written(&tracker.app, muted_track, track::MUTE.id());
    assert_eq!(muted, Some(Data::Bool(true)));
}

#[test]
fn a_muted_track_is_unmuted_once_fluidsynth_has_a_channel() {
    let muted_track = "muted melody";
    let mut tracker = with_fluidsynth_full("melody 2", TrackSide::Track);
    go_to(&mut tracker, &[labels::MSG_MUTE_LABEL]);
    tracker.press(keys::SPACE);
    let page = track_page(&tracker.app, muted_track, TrackSide::Track, SideCursor::InSide);
    tracker.app.show_page(page);
    tracker.process_requests();
    go_to(&mut tracker, &[labels::MSG_MUTE_LABEL]);
    tracker.press(keys::SPACE);
    let muted = track_written(&tracker.app, muted_track, track::MUTE.id());
    assert_ne!(muted, Some(Data::Bool(true)));
}

fn on_the_bass_track() -> Tracker {
    Scenario::TWO_TRACKS.on_track(file_format::PatternRowWords::BASS)
}

/// A drum track, a kit or a single drum, offers no generator that works on chords, strumming or melodic phrasing,
/// and a kit no arpeggiator; a melodic track offers them all.
#[test]
fn a_drum_tracks_page_offers_no_chords_accompaniment_or_phrasing() {
    use llamatron_model::objects::generators::{accompaniment, chords, phrasing};
    use llamatron_model::objects::track_type::TrackType;

    use crate::pages::arrange::arrange_tabs::suits;
    let kit_track = "drums";
    let tracker = Scenario::KITS.on_track(kit_track);
    let shown = Screen::of(&tracker).lines().join("\n");
    for melodic in [chords::MSG_TAB_LABEL, accompaniment::MSG_TAB_LABEL, phrasing::MSG_TAB_LABEL] {
        assert!(!shown.contains(melodic), "a kit's page shows {melodic}");
    }
    let melodic = [generators::CHORDS, generators::ACCOMPANIMENT, generators::PHRASING];
    for generator in melodic {
        assert!(suits(generator, TrackType::Normal), "{generator}");
        assert!(!suits(generator, TrackType::Drum), "{generator}");
        assert!(!suits(generator, TrackType::Kit), "{generator}");
    }
    assert!(suits(generators::ARP, TrackType::Drum));
    assert!(!suits(generators::ARP, TrackType::Kit));
}

#[test]
fn groove_steps_through_from_above_off_and_the_grooves() {
    let mut tracker = on_the_bass_track();
    let label = labels::MSG_GROOVE_LABEL;
    let groove = |tracker: &Tracker| {
        track_written(&tracker.app, file_format::PatternRowWords::BASS, track::GROOVE.id())
    };
    let shows = |tracker: &Tracker, value: &str| {
        let shown = Screen::of(tracker).value_at_cursor(label);
        shown.is_some_and(|shown| shown.starts_with(value))
    };
    let first_groove = sorted_names(&groove_names(&tracker.app))[0].clone();
    go_to(&mut tracker, &[label]);
    press(&mut tracker, &FieldKeys::LESS);
    assert_eq!(groove(&tracker), None, "from above is the first choice");
    press(&mut tracker, &FieldKeys::MORE);
    assert_eq!(groove(&tracker), Some(Data::Bool(false)));
    assert!(shows(&tracker, marks::MSG_GROOVE_OFF_SHOWN));
    press(&mut tracker, &FieldKeys::MORE);
    assert_eq!(groove(&tracker), Some(Data::text(&first_groove)));
    assert!(shows(&tracker, &first_groove));
    press(&mut tracker, &FieldKeys::LESS);
    press(&mut tracker, &FieldKeys::LESS);
    assert_eq!(groove(&tracker), None);
}

/// A track that chooses no groove, in a song where some scene chooses one, shows that the scene's or the song's plays.
#[test]
fn a_tracks_groove_says_the_scenes_or_the_songs_plays_where_a_scene_chooses_one() {
    let mut tracker = on_the_bass_track();
    let first_groove = sorted_names(&groove_names(&tracker.app))[0].clone();
    let song = tracker.app.session.document.current_song_name().to_string();
    tracker.app.session.document.change_set(|setlist| {
        let scene = setlist.song_mut(&song).and_then(|song| song.scene_mut(0)).expect("a scene");
        scene.set(&scene::GROOVE, Some(GrooveChoice::Named(first_groove))).expect("a groove");
    });
    let label = labels::MSG_GROOVE_LABEL;
    go_to(&mut tracker, &[label]);
    let shown = Screen::of(&tracker).value_at_cursor(label).unwrap_or_default();
    assert!(shown.starts_with(marks::MSG_SCENE_OR_SONG_GROOVE_SHOWN), "{shown}");
}

fn bass_arp_offsets(tracker: &Tracker) -> Option<Vec<Option<i64>>> {
    let song = tracker.app.session.document.song();
    let track = song.track(file_format::PatternRowWords::BASS)?;
    track.built_in(generators::ARP)?.own(&OFFSETS)
}

#[test]
fn enter_on_a_built_in_arps_offsets_edits_the_tracks_own_arpeggiator() {
    let mut tracker = on_the_bass_track();
    let label = arp::MSG_OFFSETS_LABEL;
    go_to(&mut tracker, &[labels::MSG_KIND_LABEL]);
    let arp_tab = arp::MSG_OCTAVE_JUMP_LABEL;
    press_until_visible(&mut tracker, keys::PAGEDOWN, arp_tab);
    go_down_to(&mut tracker, label);
    press(&mut tracker, &FieldKeys::ENTER);
    let track = named(
        labels::MSG_TRACK_CAPTION_NAME,
        &[(fill::NAME, file_format::PatternRowWords::BASS.into())],
    );
    let title = named(
        labels::MSG_EDITING_BUILT_IN_CAPTION,
        &[
            (fill::KIND, file_format::FileLayout::TRACK.to_uppercase().into()),
            (fill::NAME, track.as_str().into()),
            (fill::WHAT, arp::MSG_CAPTION_WORD.to_uppercase().into()),
        ],
    );
    assert!(Screen::of(&tracker).shows(&title), "{title}");
    let unmoved = 0;
    let moved_up = 1;
    let first = |tracker: &Tracker| bass_arp_offsets(tracker)?.first().copied().flatten();
    assert_eq!(first(&tracker), Some(unmoved));
    press(&mut tracker, &OffsetsEditor::MORE);
    assert_eq!(first(&tracker), Some(moved_up));
}

#[test]
fn enter_on_lowest_octave_asks_for_it_and_bksp_gives_back_the_lowest() {
    let mut tracker = on_the_bass_track();
    let label = labels::MSG_LOWEST_OCTAVE_LABEL;
    go_to(&mut tracker, &[labels::MSG_MUTE_LABEL]);
    go_right_to(&mut tracker, label);
    let value = |tracker: &Tracker| Screen::of(tracker).value_at_cursor(label);
    let before = value(&tracker).expect("the cursor is on Lowest octave");
    press(&mut tracker, &FieldKeys::ENTER);
    assert_eq!(Screen::of(&tracker).dialog_title().as_deref(), Some(label));
    let typed = "1";
    type_name(&mut tracker, &before, typed);
    assert_eq!(value(&tracker).as_deref(), Some(typed));
    press(&mut tracker, &FieldKeys::CLEAR);
    assert_eq!(value(&tracker), Some(before));
}

#[test]
fn octave_ends_step_and_stop_at_the_octaves_and_each_other() {
    let mut tracker = on_the_bass_track();
    let end = |tracker: &Tracker, side: SettingId| {
        let written = track_written(&tracker.app, file_format::PatternRowWords::BASS, side);
        written.and_then(|value| value.as_i64())
    };
    go_to(&mut tracker, &[labels::MSG_MUTE_LABEL]);
    go_right_to(&mut tracker, labels::MSG_LOWEST_OCTAVE_LABEL);
    go_down_to(&mut tracker, labels::MSG_HIGHEST_OCTAVE_LABEL);
    press(&mut tracker, &FieldKeys::MORE);
    assert_eq!(end(&tracker, track::HIGHEST_OCTAVE.id()), None, "the top is its default");
    press(&mut tracker, &FieldKeys::LESS);
    let highest = MAX_OCTAVE - 1;
    assert_eq!(end(&tracker, track::HIGHEST_OCTAVE.id()), Some(highest));
    // Lowest octave stands just above Highest octave, in the same column.
    tracker.press(keys::UP);
    assert!(Screen::of(&tracker).cursor_on(labels::MSG_LOWEST_OCTAVE_LABEL));
    for _ in MIN_OCTAVE..=MAX_OCTAVE {
        press(&mut tracker, &FieldKeys::MORE);
    }
    assert_eq!(end(&tracker, track::LOWEST_OCTAVE.id()), Some(highest));
}

fn track_names(tracker: &Tracker) -> Vec<String> {
    tracker.app.session.document.song().tracks().iter().map(|(name, _)| name.clone()).collect()
}

#[test]
fn the_track_editor_renames_its_track() {
    let mut tracker = on_the_bass_track();
    press(&mut tracker, &FieldKeys::RENAME);
    type_name(&mut tracker, file_format::PatternRowWords::BASS, LEAD);
    assert_eq!(
        track_names(&tracker),
        vec![file_format::PatternRowWords::BASS, LEAD],
        "a taken name is refused"
    );
    let name = [labels::MSG_NAME_LABEL];
    go_to(&mut tracker, &name);
    press(&mut tracker, &FieldKeys::ENTER);
    let rename_title = named(
        messages::MSG_RENAME_TRACK_PROMPT,
        &[(fill::NAME, file_format::PatternRowWords::BASS.into())],
    );
    assert_eq!(Screen::of(&tracker).dialog_title(), Some(rename_title));
    type_name(&mut tracker, file_format::PatternRowWords::BASS, SongWords::GROOVE);
    assert_eq!(track_names(&tracker), vec![SongWords::GROOVE, LEAD]);
    let header = Screen::of(&tracker).header();
    assert!(header.contains(SongWords::GROOVE), "the page follows the rename: {header}");
}

/// A track's setting as the track page's library reads it, blank where it holds none. `Bksp` is offered only once the
/// track holds a velocity of its own, since before that there is nothing to give back.
#[test]
fn default_velocity_shows_the_instruments_until_the_track_sets_its_own() {
    let mut tracker = on_the_bass_track();
    let label = labels::MSG_DEFAULT_VELOCITY_LABEL;
    go_to(&mut tracker, &[labels::MSG_MUTE_LABEL]);
    go_right_to(&mut tracker, labels::MSG_LOWEST_OCTAVE_LABEL);
    go_down_to(&mut tracker, label);
    let bass = file_format::PatternRowWords::BASS;
    let song = tracker.app.session.document.song();
    let instruments =
        song.track(bass).map(|track| song.default_velocity_of(track)).unwrap_or_default();
    let from_instrument =
        InheritedLabel { value: &instruments.to_string(), above: InheritedFrom::Instrument }
            .shown();
    let shown = |tracker: &Tracker| Screen::of(tracker).value_at_cursor(label);
    let offers_reset = |tracker: &Tracker| {
        Screen::of(tracker).has_key_labeled(&ValueKeys::CLEAR, legends::LegendWord::RESET)
    };
    assert_eq!(shown(&tracker), Some(from_instrument.clone()));
    assert!(!Screen::of(&tracker).has_key(&ValueKeys::CLEAR));
    press(&mut tracker, &ValueKeys::LESS);
    let own = |tracker: &Tracker| track_written(&tracker.app, bass, track::DEFAULT_VELOCITY.id());
    assert_eq!(own(&tracker), Some(Data::whole(instruments - 1)));
    assert_eq!(shown(&tracker), Some((instruments - 1).to_string()));
    assert!(offers_reset(&tracker));
    press(&mut tracker, &ValueKeys::CLEAR);
    assert_eq!(own(&tracker), None);
    assert_eq!(shown(&tracker), Some(from_instrument));
    assert!(!offers_reset(&tracker));
}

#[test]
fn a_drum_tracks_transpose_shows_that_it_is_a_drum_track() {
    let kit_track = "drums";
    let tracker = Scenario::KITS.on_track(kit_track);
    let label = labels::MSG_TRANSPOSE_LABEL;
    let shown = Screen::of(&tracker).value_beside(label);
    assert_eq!(shown.as_deref(), Some(marks::MSG_DRUM_TRACK_SHOWN));
}

/// A track's accent and its instrument's add together, so the track's Accent field shows and steps the track's own
/// alone: an instrument's accent is not counted into it again.
#[test]
fn accent_shows_and_steps_the_tracks_own_accent_whatever_its_instrument_adds() {
    let kit_track = "drums";
    let mut tracker = Scenario::KITS.on_track(kit_track);
    let instruments_accent = 5;
    let song_name = tracker.app.session.document.current_song_name().to_string();
    tracker.app.session.document.change_set(|set| {
        let song = set.song_mut(&song_name).expect("the song");
        let accented = song.change_instrument(kit_track, |instrument| {
            instrument.set(&ACCENT, Some(instruments_accent))
        });
        assert!(accented.is_ok());
    });
    let label = labels::MSG_ACCENT_LABEL;
    go_to(&mut tracker, &[labels::MSG_MUTE_LABEL]);
    go_right_to(&mut tracker, labels::MSG_LOWEST_OCTAVE_LABEL);
    go_down_to(&mut tracker, label);
    let accent = |accent: i64| named(marks::MSG_ACCENT_SHOWN, &[(fill::ACCENT, accent.into())]);
    let shown = |tracker: &Tracker| Screen::of(tracker).value_at_cursor(label);
    let default = track::ACCENT.default_value();
    assert_eq!(shown(&tracker), Some(accent(default)));
    press(&mut tracker, &ValueKeys::MORE);
    let own = |tracker: &Tracker| track_written(&tracker.app, kit_track, track::ACCENT.id());
    assert_eq!(own(&tracker), Some(Data::whole(default + 1)));
    assert!(Screen::of(&tracker).has_key_labeled(&ValueKeys::CLEAR, legends::LegendWord::RESET));
    press(&mut tracker, &ValueKeys::CLEAR);
    assert_eq!(own(&tracker), None);
}

fn track_written(app: &App, track: &str, setting: SettingId) -> Option<Data> {
    TrackRef::named(track).stored_value(&app.session.document, setting)
}
