// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's edits by keys on the wizard's song, each read back from the set and undone as one step.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::tab_name::TabName;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::testing::fixtures;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_model::objects::song::clipboard::CopiedPatterns;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::objects::{clip, track};
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_strings::text::errors::{ERR_CANT_DELETE_TITLE, ERR_FLUIDSYNTH_LIMIT_TITLE};
use llamatron_strings::text::messages::{MSG_NEW_PATTERN_CHOICE, MSG_PASTE_TRACK_AMONG_ITS_KIND};
use llamatron_strings::text::names::MSG_DISPLAY_NAME;
use llamatron_strings::{fill, named};

use super::*;
use crate::testing::constants::{
    MELODIC_ON_DRUM_VOICE_REFUSED, RENAMED_SCENE, RENAMED_TRACK, WIZARD_SEED,
};
use crate::testing::press_keys;
use crate::window::tests::fluidsynth_full::UiFluidsynthFull;
use crate::window::tests::type_and_answer;

/// The keys this file presses, each by what it does here.
const ADD_PATTERN_KEY: Key = Key::Character('p');
const BLANK_PATTERN_KEY: Key = Key::Character('b');
const COPY_KEY: Key = Key::Character('c');
const CUT_KEY: Key = Key::Character('x');
const INSERT_KEY: Key = Key::Character('i');
const MUTE_KEY: Key = Key::Character('m');
const PASTE_KEY: Key = Key::Character('v');
const RENAME_KEY: Key = Key::Character('n');
const SOLO_KEY: Key = Key::Character('s');

/// The scene a cut scene is pasted after.
const PASTED_AFTER: usize = 2;

/// The window on the wizard's song, at Arrange.
fn wizard_window() -> UiWindow {
    UiWindow::new(SetSession::new(fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED)))
}

fn song(window: &UiWindow) -> &Song {
    window.session.document.song()
}

fn set(window: &UiWindow) -> Setlist {
    window.session.document.setlist().clone()
}

/// The cursor put on a place of Arrange.
fn put(window: &mut UiWindow, place: Focus) {
    window.session.navigation.trail_mut().top_mut().cursor = Some(place);
}

fn scene_header(window: &UiWindow, index: usize) -> Focus {
    Focus::SceneHeader(song(window).scenes()[index].id())
}

fn cell(window: &UiWindow, scene: usize, track: TrackId) -> Focus {
    Focus::Clip { track, scene: song(window).scenes()[scene].id() }
}

fn has_clip(window: &UiWindow, scene: usize, track: TrackId) -> bool {
    song(window).scenes()[scene].clip_slot(track).is_some()
}

/// A melodic track holding a clip on a scene and none on another: the track, the clip's scene and the empty one.
fn clip_and_empty_cell(window: &UiWindow) -> (TrackId, usize, usize) {
    let scenes = song(window).scenes().len();
    let tracks = shown_tracks(window);
    let melodic = tracks.into_iter().filter(|track| !song(window).track_type(*track).is_drum());
    for track in melodic {
        let with_clip = (0..scenes).find(|scene| has_clip(window, *scene, track));
        let empty = (0..scenes).find(|scene| !has_clip(window, *scene, track));
        if let (Some(with_clip), Some(empty)) = (with_clip, empty) {
            return (track, with_clip, empty);
        }
    }
    panic!("the wizard's song has a melodic track with a clip and an empty cell");
}

/// The tracks Arrange shows, in its order.
fn shown_tracks(window: &UiWindow) -> Vec<TrackId> {
    song(window).shown_tracks().into_iter().map(Track::id).collect()
}

/// The melodic tracks Arrange shows, in its order.
fn melodic_tracks(window: &UiWindow) -> Vec<TrackId> {
    let is_melodic = |track: &TrackId| !song(window).track_type(*track).is_drum();
    shown_tracks(window).into_iter().filter(is_melodic).collect()
}

/// The first drum track Arrange shows.
fn drum_track(window: &UiWindow) -> TrackId {
    let is_drum = |track: &TrackId| song(window).track_type(*track).is_drum();
    shown_tracks(window).into_iter().find(is_drum).expect("the song has a drum track")
}

/// The first melodic track Arrange shows.
fn melodic_track(window: &UiWindow) -> TrackId {
    melodic_tracks(window)[0]
}

/// A track's place in the file's order.
fn place_of(window: &UiWindow, track: TrackId) -> Option<usize> {
    song(window).track_ids().iter().position(|each| *each == track)
}

/// Undo the last step, the set then as it was before it.
fn undo_to(window: &mut UiWindow, before: &Setlist) {
    assert!(window.session.document.undo().is_some(), "the edit is an undo step");
    assert_eq!(&set(window), before, "one undo puts the set back");
}

fn picker_rows(window: &UiWindow) -> Vec<String> {
    if window.session.picker().is_none() {
        return Vec::new();
    }
    match window.subwindow() {
        UiSubwindowDescription::Open { look, .. } => match *look {
            UiPageDescription::List(list) => {
                list.rows.iter().map(|row| row.name().to_string()).collect()
            }
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

fn subwindow_title(window: &UiWindow) -> Option<String> {
    match &window.subwindow() {
        UiSubwindowDescription::Open { title, .. } => Some(title.clone()),
        _ => None,
    }
}

#[test]
fn i_on_a_scene_inserts_a_scene_after_it_and_the_rows_plus_adds_one_last() {
    let mut window = wizard_window();
    let before = set(&window);
    let count = song(&window).scenes().len();
    let place = scene_header(&window, 0);
    put(&mut window, place);
    press_keys(&mut window, &[INSERT_KEY]);
    assert_eq!(song(&window).scenes().len(), count + 1);
    let inserted = scene_header(&window, 1);
    assert_eq!(window.arrange_place(), Some(inserted), "the cursor on the new one");
    undo_to(&mut window, &before);
    put(&mut window, Focus::AddScene);
    press_keys(&mut window, &[Key::Enter]);
    assert_eq!(window.arrange_place(), Some(scene_header(&window, count)));
    undo_to(&mut window, &before);
}

#[test]
fn c_copies_a_scene_and_v_pastes_it_asking_whether_its_clips_play_the_same_patterns_or_copies() {
    let mut window = wizard_window();
    let before = set(&window);
    let patterns = |window: &UiWindow, scene: usize| -> Vec<Vec<String>> {
        let clips = song(window).scenes()[scene].clip_slots();
        clips.iter().map(|(_, clip)| clip.get(&clip::PATTERNS)).collect()
    };
    let labels: Vec<String> = CopiedPatterns::ALL.map(|copies| copies.label().to_string()).to_vec();
    let count = song(&window).scenes().len();
    let place = scene_header(&window, 0);
    put(&mut window, place);
    press_keys(&mut window, &[COPY_KEY]);
    assert_eq!(set(&window), before, "C changes nothing");
    assert!(window.session.picker().is_none(), "C asks nothing");
    let place = scene_header(&window, PASTED_AFTER);
    put(&mut window, place);
    press_keys(&mut window, &[PASTE_KEY]);
    assert_eq!(picker_rows(&window), labels, "V asks how the patterns copy");
    press_keys(&mut window, &[Key::Enter]);
    let pasted = PASTED_AFTER + 1;
    assert_eq!(song(&window).scenes().len(), count + 1);
    assert_eq!(patterns(&window, pasted), patterns(&window, 0), "the same patterns");
    assert_eq!(window.arrange_place(), Some(scene_header(&window, pasted)));
    undo_to(&mut window, &before);
    let place = scene_header(&window, PASTED_AFTER);
    put(&mut window, place);
    press_keys(&mut window, &[PASTE_KEY, Key::Down, Key::Enter]);
    let (copied, first) = (patterns(&window, pasted), patterns(&window, 0));
    assert_eq!(copied.len(), first.len());
    assert!(copied.iter().zip(&first).all(|(copy, own)| copy != own), "patterns of its own");
    undo_to(&mut window, &before);
}

#[test]
fn x_cuts_a_scene_at_once_and_v_pastes_it_after_the_one_under_the_cursor_each_an_undo_step() {
    let mut window = wizard_window();
    let before = set(&window);
    let count = song(&window).scenes().len();
    let first = song(&window).scenes()[0].id();
    let place = scene_header(&window, 0);
    put(&mut window, place);
    press_keys(&mut window, &[CUT_KEY]);
    assert_eq!(song(&window).scenes().len(), count - 1, "X takes the scene out at once");
    let cut = set(&window);
    let place = scene_header(&window, PASTED_AFTER);
    put(&mut window, place);
    press_keys(&mut window, &[PASTE_KEY]);
    assert_eq!(
        song(&window).scene_index(first),
        Some(PASTED_AFTER + 1),
        "after the scene under the cursor"
    );
    assert_eq!(window.arrange_place(), Some(Focus::SceneHeader(first)));
    undo_to(&mut window, &cut);
    undo_to(&mut window, &before);
}

/// ESC on Delete's question closes it and refuses it: nothing waits on it, and the scene stays.
#[test]
fn escape_on_deletes_question_leaves_nothing_waiting() {
    let mut window = wizard_window();
    let before = set(&window);
    let place = scene_header(&window, 0);
    put(&mut window, place);
    press_keys(&mut window, &[Key::Backspace]);
    assert!(window.has_answer(), "Delete asks first");
    press_keys(&mut window, &[Key::Escape]);
    assert!(!window.has_subwindow(), "ESC closes the question");
    assert!(window.session.prompt().is_none(), "nothing waits on it");
    assert_eq!(set(&window), before, "nothing is deleted");
}

#[test]
fn bksp_on_a_scene_asks_then_deletes_it_and_the_last_scene_is_refused_in_a_dialog() {
    let mut window = wizard_window();
    let before = set(&window);
    let count = song(&window).scenes().len();
    let place = scene_header(&window, 0);
    put(&mut window, place);
    press_keys(&mut window, &[Key::Backspace]);
    assert!(window.has_answer());
    press_keys(&mut window, &[Key::Enter]);
    assert_eq!(song(&window).scenes().len(), count - 1);
    undo_to(&mut window, &before);
    let mut alone = UiWindow::new(SetSession::new(fixtures::empty_set()));
    let before_alone = set(&alone);
    let place = scene_header(&alone, 0);
    put(&mut alone, place);
    press_keys(&mut alone, &[Key::Backspace]);
    assert_eq!(subwindow_title(&alone).as_deref(), Some(ERR_CANT_DELETE_TITLE));
    assert!(!alone.has_answer());
    press_keys(&mut alone, &[Key::Enter, Key::Escape]);
    assert_eq!(set(&alone), before_alone, "nothing is deleted");
}

#[test]
fn enter_on_a_plus_adds_a_track_the_drums_plus_asking_drum_or_kit_and_i_inserts_one() {
    let mut window = wizard_window();
    let before = set(&window);
    let count = song(&window).tracks().len();
    put(&mut window, Focus::AddTrack { is_drums: false, scene: None });
    press_keys(&mut window, &[Key::Enter]);
    let Some(Focus::TrackHeader { track: added, half: TrackHalf::Track }) = window.arrange_place()
    else {
        panic!("the cursor goes to the new track's header");
    };
    assert_eq!(song(&window).track_type(added), TrackType::Normal);
    undo_to(&mut window, &before);
    put(&mut window, Focus::AddTrack { is_drums: true, scene: None });
    press_keys(&mut window, &[Key::Enter]);
    let kinds: Vec<String> =
        TrackType::DRUM_KINDS.iter().map(|kind| kind.label().to_string()).collect();
    assert_eq!(picker_rows(&window), kinds);
    press_keys(&mut window, &[Key::Down, Key::Enter]);
    let Some(Focus::TrackHeader { track: kit, half: TrackHalf::Track }) = window.arrange_place()
    else {
        panic!("the cursor goes to the new kit's header");
    };
    assert_eq!(song(&window).track_type(kit), TrackType::Kit);
    undo_to(&mut window, &before);
    let first = melodic_track(&window);
    put(&mut window, Focus::TrackHeader { track: first, half: TrackHalf::Track });
    press_keys(&mut window, &[INSERT_KEY]);
    let ids = song(&window).track_ids();
    let at = place_of(&window, first).expect("the track stays");
    assert_eq!(song(&window).tracks().len(), count + 1);
    assert_eq!(
        window.arrange_place(),
        Some(Focus::TrackHeader { track: ids[at + 1], half: TrackHalf::Track })
    );
    undo_to(&mut window, &before);
}

#[test]
fn c_copies_a_track_v_pastes_it_after_a_track_of_its_kind_and_bksp_deletes_it_after_asking() {
    let mut window = wizard_window();
    let before = set(&window);
    let track = melodic_track(&window);
    put(&mut window, Focus::TrackHeader { track, half: TrackHalf::Track });
    press_keys(&mut window, &[COPY_KEY]);
    assert_eq!(set(&window), before, "C changes nothing");
    let melodic = melodic_tracks(&window);
    let last = melodic[melodic.len() - 1];
    put(&mut window, Focus::TrackHeader { track: last, half: TrackHalf::Track });
    press_keys(&mut window, &[PASTE_KEY, Key::Enter]);
    let Some(Focus::TrackHeader { track: copy, half: TrackHalf::Track }) = window.arrange_place()
    else {
        panic!("the cursor goes to the copy");
    };
    assert_ne!(copy, track);
    assert_eq!(song(&window).track_type(copy), song(&window).track_type(track));
    let after_last = place_of(&window, last).map(|at| at + 1);
    assert_eq!(place_of(&window, copy), after_last, "after the track under the cursor");
    undo_to(&mut window, &before);
    put(&mut window, Focus::TrackHeader { track, half: TrackHalf::Track });
    press_keys(&mut window, &[Key::Backspace]);
    assert!(window.has_answer(), "Bksp on a track's header asks first");
    assert!(song(&window).track(track).is_some(), "nothing is deleted before the answer");
    press_keys(&mut window, &[Key::Enter]);
    assert!(song(&window).track(track).is_none());
    undo_to(&mut window, &before);
}

#[test]
fn x_cuts_a_track_and_v_pastes_it_among_its_kind_refusing_the_other_kind() {
    let mut window = wizard_window();
    let before = set(&window);
    let melodic = melodic_tracks(&window);
    let (first, last) = (melodic[0], melodic[melodic.len() - 1]);
    put(&mut window, Focus::TrackHeader { track: first, half: TrackHalf::Track });
    press_keys(&mut window, &[CUT_KEY]);
    assert!(song(&window).track(first).is_none(), "X takes the track out at once");
    let cut = set(&window);
    let place = Focus::TrackHeader { track: drum_track(&window), half: TrackHalf::Track };
    put(&mut window, place);
    press_keys(&mut window, &[PASTE_KEY]);
    assert!(window.session.status().is_refusal);
    assert_eq!(window.session.status().text, MSG_PASTE_TRACK_AMONG_ITS_KIND);
    assert_eq!(set(&window), cut, "nothing is pasted");
    put(&mut window, Focus::TrackHeader { track: last, half: TrackHalf::Track });
    press_keys(&mut window, &[PASTE_KEY]);
    let after_last = place_of(&window, last).map(|at| at + 1);
    assert_eq!(place_of(&window, first), after_last, "after the track under the cursor");
    undo_to(&mut window, &cut);
    undo_to(&mut window, &before);
}

#[test]
fn a_clip_copied_pastes_on_its_kind_of_track_and_one_cut_pastes_into_another_cell() {
    let mut window = wizard_window();
    let before = set(&window);
    let (track, with_clip, empty) = clip_and_empty_cell(&window);
    let clip = song(&window).scenes()[with_clip].clip_slot(track).cloned();
    let place = cell(&window, with_clip, track);
    put(&mut window, place);
    press_keys(&mut window, &[COPY_KEY]);
    let place = cell(&window, empty, track);
    put(&mut window, place);
    press_keys(&mut window, &[PASTE_KEY]);
    assert_eq!(song(&window).scenes()[empty].clip_slot(track).cloned(), clip);
    undo_to(&mut window, &before);
    let drums = drum_track(&window);
    let place = cell(&window, empty, drums);
    put(&mut window, place);
    press_keys(&mut window, &[PASTE_KEY]);
    assert!(window.session.status().is_refusal);
    assert_eq!(window.session.status().text, MELODIC_ON_DRUM_VOICE_REFUSED);
    assert_eq!(set(&window), before);
    let place = cell(&window, with_clip, track);
    put(&mut window, place);
    press_keys(&mut window, &[CUT_KEY]);
    assert!(!has_clip(&window, with_clip, track), "X takes the clip out at once");
    let cut = set(&window);
    let place = cell(&window, empty, track);
    put(&mut window, place);
    press_keys(&mut window, &[PASTE_KEY]);
    assert!(has_clip(&window, empty, track));
    undo_to(&mut window, &cut);
    undo_to(&mut window, &before);
    let place = cell(&window, with_clip, track);
    put(&mut window, place);
    press_keys(&mut window, &[Key::Backspace, Key::Enter]);
    assert!(!has_clip(&window, with_clip, track));
    undo_to(&mut window, &before);
}

#[test]
fn enter_or_p_on_an_empty_cell_asks_its_pattern_and_b_makes_a_blank_one_and_opens_it() {
    let mut window = wizard_window();
    let before = set(&window);
    let (track, _, empty) = clip_and_empty_cell(&window);
    let patterns = patterns_for_track(window.session.document.scope(), track);
    let place = cell(&window, empty, track);
    put(&mut window, place);
    press_keys(&mut window, &[Key::Enter]);
    let rows = [vec![MSG_NEW_PATTERN_CHOICE.to_string()], patterns.clone()].concat();
    assert_eq!(picker_rows(&window), rows);
    press_keys(&mut window, &[Key::Down, Key::Enter]);
    let clip = song(&window).scenes()[empty].clip_slot(track).cloned();
    assert_eq!(clip.map(|clip| clip.get(&clip::PATTERNS)), Some(vec![patterns[0].clone()]));
    undo_to(&mut window, &before);
    let place = cell(&window, empty, track);
    put(&mut window, place);
    press_keys(&mut window, &[ADD_PATTERN_KEY, Key::Enter]);
    assert!(has_clip(&window, empty, track));
    assert_eq!(*window.page_address(), PageAddress::Arrange, "P stays on Arrange");
    undo_to(&mut window, &before);
    for keys in [&[Key::Enter, Key::Enter][..], &[BLANK_PATTERN_KEY]] {
        let place = cell(&window, empty, track);
        put(&mut window, place);
        press_keys(&mut window, keys);
        assert!(has_clip(&window, empty, track));
        assert!(window.page_address().is_pattern(), "{keys:?} opens the new pattern");
        window.show_arrange();
        undo_to(&mut window, &before);
    }
}

/// The names of the tabs of the page shown, in order, and the one chosen; none on a page of no tabs.
fn shown_tabs(window: &mut UiWindow) -> (Vec<Option<TabName>>, Option<TabName>) {
    let Some(UiPageDescription::Details(page)) = window.description().page else {
        return (Vec::new(), None);
    };
    let chosen = page.chosen_tab().and_then(|tab| tab.name);
    (page.tabs.labels.into_iter().map(|label| label.name).collect(), chosen)
}

/// B on an empty cell of a track of every kind, on a new set given a drum voice track by the drums' `+` and an empty
/// scene by the scenes' `+`, opens the new pattern's page on its kind's first tab, whichever tab the last pattern's
/// page showed: a kit's on its Kit, never on the Fades the drum voice's page was left on.
#[test]
fn b_on_an_empty_cell_of_every_kind_of_track_opens_the_new_pattern_on_its_first_tab() {
    let mut window = UiWindow::new(SetSession::new(fixtures::empty_set()));
    put(&mut window, Focus::AddTrack { is_drums: true, scene: None });
    press_keys(&mut window, &[Key::Enter, Key::Enter]);
    put(&mut window, Focus::AddScene);
    press_keys(&mut window, &[Key::Enter]);
    let new_scene = song(&window).scenes().len() - 1;
    for kind in TrackType::ALL {
        let is_kind = |track: &TrackId| song(&window).track_type(*track) == *kind;
        let track = shown_tracks(&window).into_iter().find(is_kind);
        let track = track.unwrap_or_else(|| panic!("the set has a {} track", kind.label()));
        assert!(!has_clip(&window, new_scene, track), "the {} track's cell is empty", kind.label());
        let place = cell(&window, new_scene, track);
        put(&mut window, place);
        press_keys(&mut window, &[BLANK_PATTERN_KEY]);
        assert!(window.page_address().is_pattern(), "B opens the new {} pattern", kind.label());
        let (names, chosen) = shown_tabs(&mut window);
        assert_eq!(chosen, names[0], "the new {} pattern opens on its first tab", kind.label());
        let to_last = vec![Key::Tab; names.len() - 1];
        press_keys(&mut window, &to_last);
        assert_eq!(shown_tabs(&mut window).1, names[names.len() - 1], "Tab shows its last tab");
        window.show_arrange();
    }
}

/// M unmuting a melodic FluidSynth track while FluidSynth plays as many melodic tracks as it has channels opens the
/// limit's dialog, and the track stays muted; once FluidSynth has a channel free, M unmutes it.
#[test]
fn m_unmuting_one_more_fluidsynth_track_opens_the_limits_dialog() {
    let mut full = UiFluidsynthFull::new().expect("a song full of FluidSynth tracks");
    let (first, more) = (full.first, full.more);
    let is_muted = |window: &UiWindow, id: TrackId| {
        song(window).track(id).is_some_and(|found| found.get(&track::MUTE))
    };
    put(&mut full.window, Focus::TrackHeader { track: first, half: TrackHalf::Track });
    press_keys(&mut full.window, &[MUTE_KEY]);
    assert!(is_muted(&full.window, first), "M mutes a track, freeing its channel");
    full.give_engine(more, SoundEngine::Fluidsynth).expect("the free channel is taken");
    press_keys(&mut full.window, &[MUTE_KEY]);
    assert_eq!(subwindow_title(&full.window).as_deref(), Some(ERR_FLUIDSYNTH_LIMIT_TITLE));
    assert!(is_muted(&full.window, first), "the track stays muted");
}

/// V pasting a copy of a melodic FluidSynth track while FluidSynth plays as many melodic tracks as it has channels opens
/// the limit's dialog before asking anything, and no track is added.
#[test]
fn v_pasting_a_copy_of_a_fluidsynth_track_past_the_limit_opens_the_limits_dialog() {
    let mut full = UiFluidsynthFull::new().expect("a song full of FluidSynth tracks");
    let window = &mut full.window;
    let tracks_before = song(window).track_ids().len();
    put(window, Focus::TrackHeader { track: full.first, half: TrackHalf::Track });
    press_keys(window, &[COPY_KEY, PASTE_KEY]);
    assert_eq!(subwindow_title(window).as_deref(), Some(ERR_FLUIDSYNTH_LIMIT_TITLE));
    assert_eq!(song(window).track_ids().len(), tracks_before, "no track is added");
}

#[test]
fn m_mutes_and_s_solos_one_track_at_a_time_each_an_undo_step() {
    let mut window = wizard_window();
    let before = set(&window);
    let tracks = shown_tracks(&window);
    put(&mut window, Focus::TrackHeader { track: tracks[0], half: TrackHalf::Track });
    let is_muted = |window: &UiWindow| {
        let song = window.session.document.song();
        song.track(tracks[0]).is_some_and(|found| found.get(&track::MUTE))
    };
    let was_muted = is_muted(&window);
    press_keys(&mut window, &[MUTE_KEY]);
    assert_ne!(is_muted(&window), was_muted, "M mutes or unmutes");
    undo_to(&mut window, &before);
    press_keys(&mut window, &[SOLO_KEY]);
    let place = cell(&window, 0, tracks[1]);
    put(&mut window, place);
    press_keys(&mut window, &[SOLO_KEY]);
    let is_soloed = |window: &UiWindow, id: TrackId| {
        let song = window.session.document.song();
        song.track(id).is_some_and(|found| found.get(&track::SOLO))
    };
    let soloed: Vec<TrackId> =
        tracks.iter().copied().filter(|track| is_soloed(&window, *track)).collect();
    assert_eq!(soloed, [tracks[1]]);
    press_keys(&mut window, &[SOLO_KEY]);
    assert!(tracks.iter().all(|track| !is_soloed(&window, *track)));
}

#[test]
fn n_renames_a_track_or_a_scene_and_tracks_sharing_a_name_show_apart() {
    let mut window = wizard_window();
    let before = set(&window);
    let tracks = shown_tracks(&window);
    put(&mut window, Focus::TrackHeader { track: tracks[0], half: TrackHalf::Track });
    press_keys(&mut window, &[RENAME_KEY]);
    type_and_answer(&mut window, RENAMED_TRACK);
    assert_eq!(song(&window).track_name(tracks[0]), RENAMED_TRACK);
    assert_eq!(
        window.arrange_place(),
        Some(Focus::TrackHeader { track: tracks[0], half: TrackHalf::Track })
    );
    undo_to(&mut window, &before);
    let other = song(&window).track_own_name(tracks[1]);
    put(&mut window, Focus::TrackHeader { track: tracks[0], half: TrackHalf::Track });
    press_keys(&mut window, &[RENAME_KEY]);
    type_and_answer(&mut window, &other);
    assert!(!window.session.status().is_refusal, "a name another track has is taken");
    let shown = |track| song(&window).track_name(track);
    let sharing = |place: usize| {
        named(
            MSG_DISPLAY_NAME,
            &[(fill::NAME, other.as_str().into()), (fill::NUMBER, place.into())],
        )
    };
    let (earlier, later) = (1, 2);
    let is_first = place_of(&window, tracks[0]) < place_of(&window, tracks[1]);
    let places = if is_first { (earlier, later) } else { (later, earlier) };
    assert_eq!((shown(tracks[0]), shown(tracks[1])), (sharing(places.0), sharing(places.1)));
    undo_to(&mut window, &before);
    let place = scene_header(&window, 0);
    put(&mut window, place);
    press_keys(&mut window, &[RENAME_KEY]);
    type_and_answer(&mut window, RENAMED_SCENE);
    assert_eq!(song(&window).scene_name(0), RENAMED_SCENE);
    undo_to(&mut window, &before);
}
