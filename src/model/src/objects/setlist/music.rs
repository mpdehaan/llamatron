// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a set's songs play as notes, apart from how they sound: the set without its instruments' sounds and its songs'
//! mixers, and of each sound only what the notes read of it.

use llamatron_core::editing::described::HasSettings as _;

use crate::objects::instrument::SOUND;
use crate::objects::setlist::Setlist;
use crate::objects::song::{MASTER, MIXERS};

/// A set's music: two sets whose music is alike realize the same notes however their sounds differ, so that an edit
/// of a sound alone is told from an edit of the music.
#[derive(Clone, Debug, PartialEq)]
pub struct SetMusic {
    set: Setlist,
    /// What the notes read of each instrument's sound, in the songs' and their tracks' order.
    sounds_read: Vec<SoundRead>,
}

/// What a track's notes read of its instrument's sound: whether its glides play, and its kit's notes.
#[derive(Clone, Debug, PartialEq)]
struct SoundRead {
    glides: bool,
    kit_notes: Vec<(i64, i64)>,
}

impl Setlist {
    /// The set's music, its sounds left out.
    pub fn music(&self) -> SetMusic {
        let mut set = self.clone();
        let mut sounds_read = Vec::new();
        for name in self.song_names() {
            let Some(song) = set.song_mut(name) else {
                continue;
            };
            song.unset(&MIXERS);
            song.unset(&MASTER);
            for track in song.track_ids() {
                let Some(instrument) = song.track_mut(track).map(|held| held.instrument_mut())
                else {
                    continue;
                };
                sounds_read.push(SoundRead {
                    glides: instrument.glides(),
                    kit_notes: instrument.kit_notes(),
                });
                instrument.unset(&SOUND);
            }
        }
        SetMusic { set, sounds_read }
    }
}
