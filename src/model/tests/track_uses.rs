// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a song uses a track for, once the track is cut and pasted: the clips that grab from it, the tracks that play
//! through its instrument, and the preview instrument.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::commands::operation::Target;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::clip::{GRAB_TRACK, NAME};
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::instrument::{Instrument, SOUND_ENGINE, TRACK};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clipboard::{ArrangeItem, ArrangePlace, Taking, CUT, PASTE};
use llamatron_model::objects::song::{Song, PREVIEW_INSTRUMENT};
use llamatron_model::objects::track_type::TrackType;

use crate::list_operations::{add_pattern, add_track, drop_on, first_cell};
use crate::operations::{apply, one_song_set, RIFF, SONG};

/// A song whose second track is used: its first and third tracks play through the second's instrument, the third's clip
/// grabs from it, and it is the preview instrument.
struct UsedTrack {
    set: Setlist,
    scene: SceneId,
    first: TrackId,
    used: TrackId,
    third: TrackId,
}

impl UsedTrack {
    fn new() -> Option<UsedTrack> {
        let mut set = one_song_set()?;
        let (scene, first) = first_cell(&set)?;
        let used = add_track(&mut set, TrackType::Normal)?;
        let third = add_track(&mut set, TrackType::Normal)?;
        add_pattern(&mut set, RIFF)?;
        for track in [used, third] {
            drop_on(&mut set, scene, track, RIFF).then_some(())?;
        }
        let song = set.song_mut(SONG)?;
        for sharing in [first, third] {
            song.change_instrument(sharing, |instrument| {
                instrument.set(&SOUND_ENGINE, Some(SoundEngine::OtherTrack))?;
                instrument.set(&TRACK, Some(used))
            })
            .ok()?;
        }
        let place = song.scene_index(scene)?;
        let clip = song.scene_mut(place)?.clip_slot_mut(third)?;
        clip.set(&GRAB_TRACK, Some(used)).ok()?;
        song.set(&PREVIEW_INSTRUMENT, Some(used)).ok()?;
        Some(UsedTrack { set, scene, first, used, third })
    }

    fn song(&self) -> Option<&Song> {
        self.set.song(SONG)
    }

    /// Cuts the used track, and returns what the clipboard then has; none where the cut is refused.
    fn cut(&mut self) -> Option<ArrangeItem> {
        let place = ArrangePlace::Track(self.used);
        let item = ArrangeItem::of(self.song()?, place)?;
        let target = Target::Arranged { place, is_playing: false };
        apply(&mut self.set, &CUT, target, Vec::new()).ok()?;
        Some(item)
    }

    /// Pastes a track cut after the first track; none where the paste is refused.
    fn paste(&mut self, item: ArrangeItem) -> Option<()> {
        let after = ArrangePlace::Track(self.first);
        let target = Target::Paste { item, taking: Taking::Cut, after };
        apply(&mut self.set, &PASTE, target, Vec::new()).ok().map(drop)
    }

    /// The track that the third track's clip grabs from.
    fn grabbed(&self) -> Option<TrackId> {
        let song = self.song()?;
        song.scene(song.scene_index(self.scene)?)?.clip_slot(self.third)?.own(&GRAB_TRACK)
    }
}

#[test]
fn a_track_cut_and_pasted_is_used_by_its_song_as_before() {
    let mut used = UsedTrack::new().expect("a song that uses its second track");
    let before = used.song().cloned();
    let item = used.cut().expect("the track cut");
    assert_ne!(used.song(), before.as_ref());
    used.paste(item).expect("the track pasted");
    assert_eq!(used.song(), before.as_ref());
}

#[test]
fn a_clip_and_an_instrument_changed_after_the_cut_stay_as_they_are() {
    let mut used = UsedTrack::new().expect("a song that uses its second track");
    let item = used.cut().expect("the track cut");
    let song = used.set.song_mut(SONG).expect("the song");
    let place = song.scene_index(used.scene).expect("the scene");
    let clip = song.scene_mut(place).and_then(|scene| scene.clip_slot_mut(used.third));
    clip.expect("the clip").set(&NAME, Some(RIFF.to_string())).expect("the clip renamed");
    let turned_off =
        |instrument: &mut Instrument| instrument.set(&SOUND_ENGINE, Some(SoundEngine::Off));
    song.change_instrument(used.third, turned_off).expect("the engine changed");
    used.paste(item).expect("the track pasted");
    assert_eq!(used.grabbed(), None);
    let song = used.song().expect("the song");
    assert_eq!(song.instrument_owner(used.third), Some(used.third));
    assert_eq!(song.instrument_owner(used.first), Some(used.used));
}

#[test]
fn a_track_cut_and_pasted_into_another_song_is_used_by_nothing_there() {
    let mut used = UsedTrack::new().expect("a song that uses its second track");
    let item = used.cut().expect("the track cut");
    let mut other = UsedTrack::new().expect("another song");
    other.cut().expect("the other song's track cut");
    other.paste(item).expect("the track pasted");
    let song = other.song().expect("the other song");
    assert_eq!(other.grabbed(), None);
    assert_eq!(song.own(&PREVIEW_INSTRUMENT), None);
    assert_eq!(song.instrument_owner(other.first), Some(other.first));
    assert_eq!(song.instrument_owner(other.third), Some(other.first));
}
