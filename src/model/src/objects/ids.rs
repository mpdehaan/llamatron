// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The hidden ids a song gives its tracks and its scenes, by which everything refers to one, its name being only a comment,
//! and a clip by the two; a new one takes the lowest id of its kind that none of the song's has. And the id a song has
//! while the program runs.

use std::sync::atomic::{AtomicU64, Ordering};

use llamatron_core::data::Data;
use llamatron_core::editing::kind::TakesEveryValue;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::file::constants::file_format::FileLayout;
use crate::kinds::checked::CheckedKind;

/// The lowest id a new thing of a kind takes.
const FIRST_ID: i64 = 1;

/// A track's id in its song, which never changes while the track stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TrackId(i64);

/// A scene's id in its song, which never changes while the scene stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SceneId(i64);

/// A song's id while the program runs, which its undo steps have too, whatever its name; no file has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongId(u64);

impl SongId {
    /// An id that no song read or made before it has.
    pub(crate) fn new() -> SongId {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        SongId(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// A clip of a song, by the scene and the track it stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipId {
    pub scene: SceneId,
    pub track: TrackId,
}

/// The lowest id that none of those taken is.
fn first_free(taken: impl Iterator<Item = i64>) -> i64 {
    let mut taken: Vec<i64> = taken.collect();
    taken.sort_unstable();
    let mut free = FIRST_ID;
    for id in taken {
        if id == free {
            free += 1;
        }
    }
    free
}

impl TrackId {
    /// A track's id of a number, as the new set's first tracks take theirs.
    pub(crate) const fn new(id: i64) -> TrackId {
        TrackId(id)
    }

    /// The id as a file writes it, a whole number.
    pub fn to_data(self) -> Data {
        Data::Whole(self.0.into())
    }

    /// The id a file writes, where the data is a whole number an id can be.
    pub fn from_data(data: &Data) -> Option<TrackId> {
        whole_id(data).map(TrackId)
    }

    /// The lowest id that none of the tracks taken has.
    pub fn first_free(taken: impl Iterator<Item = TrackId>) -> TrackId {
        TrackId(first_free(taken.map(|id| id.0)))
    }
}

impl SceneId {
    /// A scene's id of a number, as the new set's first scene takes its.
    pub(crate) const fn new(id: i64) -> SceneId {
        SceneId(id)
    }

    /// The id as a file writes it, a whole number.
    pub fn to_data(self) -> Data {
        Data::Whole(self.0.into())
    }

    /// The id a file writes, where the data is a whole number an id can be.
    pub fn from_data(data: &Data) -> Option<SceneId> {
        whole_id(data).map(SceneId)
    }

    /// The lowest id that none of the scenes taken has.
    pub fn first_free(taken: impl Iterator<Item = SceneId>) -> SceneId {
        SceneId(first_free(taken.map(|id| id.0)))
    }
}

/// A whole number of data that an id can be: one or more.
fn whole_id(data: &Data) -> Option<i64> {
    match data {
        Data::Whole(whole) => i64::try_from(*whole).ok().filter(|id| *id >= FIRST_ID),
        _ => None,
    }
}

/// The id a track's or a scene's data holds under its key, refused where it holds none an id can be.
pub(crate) fn item_id<I>(item: &Data, id: fn(&Data) -> Option<I>) -> Result<I, NearestValueError> {
    item.get(FileLayout::ID).and_then(id).ok_or_else(|| {
        NearestValueError::new(named(errors::ERR_ITEM_NEEDS_ID, &[(fill::VALUE, item.into())]))
    })
}

/// An item's settings as a file writes them, its id first.
pub(crate) fn with_id(id: Data, settings: &Data) -> Data {
    let mut pairs = vec![(Data::text(FileLayout::ID), id)];
    pairs.extend(settings.pairs().iter().cloned());
    Data::Map(pairs)
}

/// A setting naming a track by its id takes any id put in it, the song's tracks being checked only as the set is read.
impl TakesEveryValue for CheckedKind<TrackId> {}

impl AsPlain for TrackId {
    fn to_plain(&self) -> PlainValue {
        PlainValue::Whole(self.0)
    }

    fn from_plain(plain: &PlainValue) -> Option<TrackId> {
        match plain {
            PlainValue::Whole(whole) => Some(TrackId(*whole)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ids the test's tracks have, out of order, with a gap after the first three, and the id the gap leaves free.
    const TAKEN: [i64; 4] = [1, 3, 2, 5];
    const FREE: i64 = 4;

    #[test]
    fn a_new_id_takes_the_lowest_one_free() {
        let taken = TAKEN.map(TrackId);
        assert_eq!(TrackId::first_free(taken.into_iter()), TrackId(FREE));
        assert_eq!(SceneId::first_free(std::iter::empty()), SceneId(FIRST_ID));
    }
}
