// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's own behavior beyond one setting: the last song is never deleted; a clip whose track or pattern is missing is
//! refused.

use super::*;
use crate::objects::clip::clip_pattern::ClipPattern;
use crate::objects::clip::{self, ClipSlot};
use crate::objects::ids::TrackId;
use crate::objects::instrument::Instrument;
use crate::objects::song::NewTrack;

/// The made-up sets' items, and a name nothing has.
mod test_names {
    pub(super) const RIFF: &str = "riff";
    pub(super) const BEAT: &str = "beat";
    pub(super) const TUNE: &str = "tune";
    pub(super) const LEAD: &str = "lead";
    pub(super) const VERSE: &str = "verse";
    pub(super) const GONE: &str = "gone";
}
use test_names::{BEAT, GONE, LEAD, RIFF, TUNE, VERSE};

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

/// A set of a melodic pattern and a drum's, and a song of one track whose one clip, changed as given, plays the melodic
/// one; the clip on the track, or on one of an id given.
fn set_of_clip(on: Option<TrackId>, change: impl Fn(&mut ClipSlot)) -> Setlist {
    const TEMPO: i64 = 120;
    const STEPS: i64 = 16;
    let mut set = Setlist::empty().expect("an empty set");
    for (name, kind) in [(RIFF, TrackType::Normal), (BEAT, TrackType::Drum)] {
        let blank = Pattern::blank_of_kind(STEPS, None, kind).expect("blank steps");
        set.add_pattern(name, blank).expect("a blank pattern");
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
            let entry = |name: &&str| ClipPattern::new(name).expect("a pattern's name");
            let entries = names.iter().map(entry).collect();
            clip.set_patterns(Some(entries)).expect("a list of patterns");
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
fn a_clips_missing_scale_grab_or_morph_is_never_refused_and_reading_leaves_it_out() {
    let set = set_of_clip(None, |clip| {
        clip.set(&clip::SCALE, Some(GONE.to_string())).expect("a scale's name");
        clip.set(&clip::GRAB_TRACK, Some(TrackId::new(i64::MAX))).expect("a track's id");
        clip.set(&clip::MORPH_TO, Some(GONE.to_string())).expect("a pattern's name");
    });
    assert_eq!(set.check_references(), Ok(()));
    let read = Setlist::from_data(&set.to_data()).expect("the set reads");
    let scene = read.song(TUNE).and_then(|song| song.scene(0)).expect("the song's scene");
    let (_, clip) = scene.clip_slots().first().expect("the scene's clip");
    assert_eq!(clip.own(&clip::SCALE), None);
    assert_eq!(clip.own(&clip::GRAB_TRACK), None);
    assert_eq!(clip.own(&clip::MORPH_TO), None);
}

#[test]
fn a_used_pattern_is_taken_out_of_its_uses_and_anything_else_used_is_refused() {
    for section in SETLIST_SECTIONS {
        let expected = if section == SetSectionWords::PATTERNS {
            UsedItemDeletion::TakenOut
        } else {
            UsedItemDeletion::Refused
        };
        assert_eq!(Setlist::deletion_of_used(section), expected, "{section}");
    }
}
