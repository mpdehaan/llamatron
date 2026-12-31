// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the rest of a song uses a track for: the clips that grab its notes, the tracks that play through its instrument
//! and the song's preview instrument, given back to a track that was cut once it is pasted.

use llamatron_core::editing::described::HasSettings as _;

use super::{Song, PREVIEW_INSTRUMENT};
use crate::objects::clip::{self, ClipSlot};
use crate::objects::ids::{SceneId, SongId, TrackId};
use crate::objects::instrument::{Instrument, TRACK};
use crate::objects::track::Track;
use crate::objects::track_type::TRACK_TYPE;

/// What a song uses one of its tracks for.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackUses {
    song: SongId,
    /// The clips that grab its notes, by their cells, each as the cut leaves it.
    grabbing: Vec<(SceneId, TrackId, ClipSlot)>,
    /// The other tracks that play through its instrument, in the file's order, each with its own instrument.
    sharing: Vec<(TrackId, Instrument)>,
    is_preview: bool,
}

impl TrackUses {
    pub(crate) fn of(song: &Song, track: TrackId) -> TrackUses {
        let shares = |each: &&Track| each.own_instrument().other_track() == Some(track);
        let with_instrument = |each: &Track| (each.id(), each.own_instrument().clone());
        let without_grab = |(scene, cell, clip): (SceneId, TrackId, &ClipSlot)| {
            let mut clip = clip.clone();
            clip.forget_grab(track);
            (scene, cell, clip)
        };
        TrackUses {
            song: song.id(),
            grabbing: song.grabbing_clips(track).map(without_grab).collect(),
            sharing: song.tracks().iter().filter(shares).map(with_instrument).collect(),
            is_preview: song.own(&PREVIEW_INSTRUMENT) == Some(track),
        }
    }
}

impl Song {
    /// The clips that grab a track's notes, by their cells.
    pub(crate) fn grabbing_clips(
        &self,
        track: TrackId,
    ) -> impl Iterator<Item = (SceneId, TrackId, &ClipSlot)> + '_ {
        let clips = self.scenes().iter().flat_map(|scene| {
            scene.clip_slots().iter().map(|(cell, clip)| (scene.id(), *cell, clip))
        });
        clips.filter(move |(_, _, clip)| clip.own(&clip::GRAB_TRACK) == Some(track))
    }

    /// Has the clips that grabbed a track's notes when it was cut from the song, and the song's preview instrument, use
    /// it again once it is pasted, by its id; what was changed since the cut stays as it is.
    pub(crate) fn give_back_uses(&mut self, uses: &TrackUses, track: TrackId) {
        if uses.song != self.id() {
            return;
        }
        for grabbing in &uses.grabbing {
            self.give_back_grab(grabbing, track);
        }
        if uses.is_preview && self.own(&PREVIEW_INSTRUMENT).is_none() {
            self.put(&PREVIEW_INSTRUMENT, Some(track));
        }
    }

    /// Has the clip of a cell grab a track's notes again, unless it has changed since the cut or would close a circle.
    fn give_back_grab(
        &mut self,
        (scene, cell, left): &(SceneId, TrackId, ClipSlot),
        track: TrackId,
    ) {
        let Some(index) = self.scene_index(*scene) else { return };
        if self.grab_circle(index, *cell, track).is_some() {
            return;
        }
        let clip = self.scene_mut(index).and_then(|scene| scene.clip_slot_mut(*cell));
        if let Some(clip) = clip.filter(|clip| *clip == left) {
            clip.put(&clip::GRAB_TRACK, Some(track));
        }
    }

    /// Has the tracks that shared the instrument of a track cut from the song play through that track again, each with
    /// the instrument it had, unless its instrument has changed since the cut: the first of them was then given the
    /// track's own, and the others played through that one's. This is done before the track is inserted, because the
    /// first of them has its MIDI device or its FluidSynth channel until then.
    pub(crate) fn give_back_instrument(&mut self, cut: &Track, uses: &TrackUses) {
        if uses.song != self.id() {
            return;
        }
        let track = self.id_to_insert(cut);
        let Some((first, _)) = uses.sharing.first() else { return };
        for (sharer, instrument) in &uses.sharing {
            let Some(sharer) = self.track_mut(*sharer) else { continue };
            let is_unchanged = if sharer.id() == *first {
                let mut given = cut.own_instrument().clone();
                given.fit_sound(sharer.get(&TRACK_TYPE));
                *sharer.own_instrument() == given
            } else {
                sharer.own_instrument().other_track() == Some(*first)
            };
            if is_unchanged {
                sharer.set_instrument(instrument.clone());
                sharer.instrument_mut().put(&TRACK, Some(track));
            }
        }
    }
}
