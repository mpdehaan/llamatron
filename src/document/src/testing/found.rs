// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds a song's track or scene by the name a person sees it by, its display name, as the tests name them.

use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::song::Song;

/// The id of the track a person sees by a name; None where no track shows by it.
pub fn track_named(song: &Song, name: &str) -> Option<TrackId> {
    song.track_ids().into_iter().find(|id| song.track_name(*id) == name)
}

/// The id of the scene a person sees by a name; None where no scene shows by it.
pub fn scene_named(song: &Song, name: &str) -> Option<SceneId> {
    let index = (0..song.scenes().len()).find(|index| song.scene_name(*index) == name)?;
    Some(song.scenes()[index].id())
}
