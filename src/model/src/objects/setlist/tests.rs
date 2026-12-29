// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's own behavior beyond one setting: its Generators page's order keeps only the steps it can name; the last
//! song is never deleted; a clip whose track or pattern is missing is refused.

use super::pattern_groups::BlankPattern;
use super::*;
use crate::objects::clip::{self, ClipSlot};
use crate::objects::generators::constants::generators;
use crate::objects::ids::TrackId;
use crate::objects::instrument::Instrument;
use crate::objects::song::NewTrack;

/// The made-up sets' items, a name nothing has, and a kind nothing has.
mod test_names {
    pub(super) const UP: &str = "up";
    pub(super) const RIFF: &str = "riff";
    pub(super) const BEAT: &str = "beat";
    pub(super) const TUNE: &str = "tune";
    pub(super) const LEAD: &str = "lead";
    pub(super) const VERSE: &str = "verse";
    pub(super) const GONE: &str = "gone";
    pub(super) const UNKNOWN_KIND: &str = "nothing";
}
use test_names::{BEAT, GONE, LEAD, RIFF, TUNE, UNKNOWN_KIND, UP, VERSE};

#[test]
fn the_last_song_is_never_deleted_and_any_other_is() {
    use llamatron_core::editing::listing::{ListActionKind, ListActionRequest};
    const TEMPO: i64 = 120;
    let (first, second) = ("first", "second");
    let mut set = Setlist::empty().expect("an empty set");
    assert!(set.add_song(first, TEMPO).is_ok());
    let delete = |name| ListActionRequest::Delete { name };
    let songs = SetSectionWords::SONGS;
    assert!(set.refusal(songs, ListActionKind::Delete, Some(first)).is_some());
    assert!(set.perform(songs, delete(first)).is_err(), "the last song is refused");
    assert_eq!(set.song_names(), [first]);
    assert!(set.add_song(second, TEMPO).is_ok());
    assert_eq!(set.perform(songs, delete(first)), Ok(true));
    assert_eq!(set.song_names(), [second]);
}

#[test]
fn a_files_generator_order_keeps_only_the_steps_of_generators() {
    let step = |kind: &str| Data::Map(vec![(Data::text(kind), Data::text(UP))]);
    let order = Data::List(vec![step(UNKNOWN_KIND), Data::text(UP), step(generators::ARP)]);
    let data = Data::map_of(vec![(GENERATOR_ORDER.name(), order)]);
    let set = Setlist::from_data(&data).expect("a set of a generator order reads");
    assert_eq!(set.own(&GENERATOR_ORDER), Some(Data::List(vec![step(generators::ARP)])));
}

#[test]
fn the_generators_order_lists_its_steps_then_the_rest_and_a_move_or_a_sort_writes_it_whole() {
    use llamatron_core::editing::listing::ListActionRequest;
    let (first, second, third) = ("first", "second", "third");
    let none = || Data::Map(Vec::new());
    let arps = Data::map_of(vec![(first, none()), (second, none())]);
    let timings = Data::map_of(vec![(third, none())]);
    let order = Data::List(vec![order_step(generators::TIMING, third)]);
    let data = Data::map_of(vec![
        (GENERATOR_ORDER.name(), order),
        (generators::ARPS, arps),
        (generators::TIMINGS, timings),
    ]);
    let mut set = Setlist::from_data(&data).expect("a set of generators reads");
    let names = |set: &Setlist| -> Vec<String> {
        set.generators_in_order().into_iter().map(|(name, _)| name).collect()
    };
    assert_eq!(names(&set), [third, first, second], "the order's step, then the rest");
    let last = names(&set).len() - 1;
    let to_the_top = ListActionRequest::Move { place: last, offset: -(last as i64) };
    assert_eq!(set.perform(generators::ARPS, to_the_top), Ok(true));
    assert_eq!(names(&set), [second, third, first], "a move passes a generator of another kind");
    let steps = set.own(&GENERATOR_ORDER).and_then(|order| order.as_list().map(<[Data]>::len));
    assert_eq!(steps, Some(names(&set).len()), "the order names every generator once moved");
    assert_eq!(set.items(generators::ARPS)[0].0, first, "the section itself stays as written");
    assert_eq!(set.perform(generators::TIMINGS, ListActionRequest::Sort), Ok(true));
    assert_eq!(names(&set), [first, second, third]);
}

#[test]
fn a_deleted_generator_leaves_the_generators_order() {
    use llamatron_core::editing::listing::ListActionRequest;
    let (first, second) = ("first", "second");
    let none = || Data::Map(Vec::new());
    let order =
        Data::List(vec![order_step(generators::ARP, second), order_step(generators::ARP, first)]);
    let arps = Data::map_of(vec![(first, none()), (second, none())]);
    let data = Data::map_of(vec![(GENERATOR_ORDER.name(), order), (generators::ARPS, arps)]);
    let mut set = Setlist::from_data(&data).expect("a set of generators reads");
    let delete = ListActionRequest::Delete { name: second };
    assert_eq!(set.perform(generators::ARPS, delete), Ok(true));
    assert_eq!(
        set.own(&GENERATOR_ORDER),
        Some(Data::List(vec![order_step(generators::ARP, first)]))
    );
}

/// A set of a melodic pattern and a drum's, and a song of one track whose one clip, changed as given, plays the melodic
/// one; the clip on the track, or on one of an id given.
fn set_of_clip(on: Option<TrackId>, change: impl Fn(&mut ClipSlot)) -> Setlist {
    const TEMPO: i64 = 120;
    const STEPS: i64 = 16;
    let mut set = Setlist::empty().expect("an empty set");
    for (name, kind) in [(RIFF, TrackType::Normal), (BEAT, TrackType::Drum)] {
        let blank = BlankPattern { name, steps: STEPS, group: None, kind };
        set.add_blank_pattern(&blank).expect("a blank pattern");
    }
    set.add_song(TUNE, TEMPO).expect("a song");
    let song = set.song_mut(TUNE).expect("the song just added");
    let lead = NewTrack { name: LEAD, place: None, kind: TrackType::Normal };
    let track = song.add_track(&lead, Instrument::starting(TrackType::Normal));
    song.add_scene(0, VERSE);
    let mut clip = ClipSlot::playing(RIFF).expect("a clip plays a pattern");
    change(&mut clip);
    song.replace_or_add_clip(0, on.unwrap_or(track), clip);
    set
}

#[test]
fn a_clip_whose_track_or_pattern_is_missing_is_refused_as_reading_the_set_refuses_it() {
    const MISSING_TRACK: i64 = 9;
    let playing = |names: &'static [&'static str]| {
        set_of_clip(None, |clip| {
            let names = names.iter().map(|name| name.to_string()).collect();
            clip.set_patterns(Some(names)).expect("a list of names");
        })
    };
    let missing = TrackId::new(MISSING_TRACK);
    let no_track = named(errors::ERR_NO_SUCH_TRACK, &[(fill::TRACK, MISSING_TRACK.into())]);
    let needs_pattern = errors::ERR_NEEDS_PATTERN.to_string();
    for (told, set, problem) in [
        ("its track and patterns there", playing(&[RIFF, RIFF]), None),
        ("its track missing", set_of_clip(Some(missing), |_| {}), Some(no_track)),
        ("its one pattern missing", playing(&[GONE]), Some(needs_pattern.clone())),
        ("one of its patterns missing", playing(&[RIFF, GONE]), Some(needs_pattern.clone())),
        ("patterns of two kinds", playing(&[RIFF, BEAT]), Some(needs_pattern)),
    ] {
        let song = item_place(SetSectionWords::SONGS, TUNE);
        let refusal =
            problem.map(|problem| SongFileError::at(&song, NearestValueError::new(problem)));
        let read = Setlist::from_data(&set.to_data()).map(|_| ());
        assert_eq!(set.check_references().err(), refusal, "{told}");
        assert_eq!(read.err(), refusal, "{told}, read from its data");
    }
}

#[test]
fn a_clips_missing_scale_generator_grab_or_morph_is_never_refused_and_reading_leaves_it_out() {
    let set = set_of_clip(None, |clip| {
        clip.set(&clip::SCALE, Some(GONE.to_string())).expect("a scale's name");
        clip.set(&clip::GENERATORS, Some(vec![GONE.to_string()])).expect("a generator's name");
        clip.set(&clip::GRAB_TRACK, Some(TrackId::new(i64::MAX))).expect("a track's id");
        clip.set(&clip::MORPH_TO, Some(GONE.to_string())).expect("a pattern's name");
    });
    assert_eq!(set.check_references(), Ok(()));
    let read = Setlist::from_data(&set.to_data()).expect("the set reads");
    let scene = read.song(TUNE).and_then(|song| song.scene(0)).expect("the song's scene");
    let (_, clip) = scene.clip_slots().first().expect("the scene's clip");
    assert_eq!(clip.own(&clip::SCALE), None);
    assert_eq!(clip.own(&clip::GENERATORS), None);
    assert_eq!(clip.own(&clip::GRAB_TRACK), None);
    assert_eq!(clip.own(&clip::MORPH_TO), None);
}

#[test]
fn a_used_pattern_or_generator_is_taken_out_of_its_uses_and_anything_else_used_is_refused() {
    for section in setlist_sections() {
        let is_generators = generator_sections().any(|each| each == section);
        let is_taken_out = section == SetSectionWords::PATTERNS || is_generators;
        let expected =
            if is_taken_out { UsedItemDeletion::TakenOut } else { UsedItemDeletion::Refused };
        assert_eq!(Setlist::deletion_of_used(section), expected, "{section}");
    }
}
