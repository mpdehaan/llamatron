// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the notes of a scene's tracks as they sound, over the scene's bars: the melodic tracks on one piano roll, each
//! in a color of its own, and under it a strip for each drum track.

mod columns;
mod drum_strips;
mod melodic_roll;
mod names;
mod shared_rows;

use llamatron_math::Rational;
use llamatron_model::fundamentals::heard_chords::SoundingNote;
use llamatron_model::objects::pattern::kit_rows::KitRow;

use crate::drawn::{Drawing, Primitive, TrackColor, TrackSound, DOTS_DOWN};
use crate::geometry::Size;
use crate::scene::columns::SceneColumns;
use crate::scene::drum_strips::DrumStrips;
use crate::scene::melodic_roll::MelodicRoll;
use crate::text::Text;

/// The colors there are of the melodic tracks and of the drum tracks, before they are used again.
const MELODIC_COLORS: usize = 12;
const DRUM_COLORS: usize = 8;

impl TrackColor {
    /// The color of a track by its place, from 0, among the song's melodic tracks or its drum tracks.
    pub fn new(sound: TrackSound, place: usize) -> TrackColor {
        let colors = match sound {
            TrackSound::Melodic => MELODIC_COLORS,
            TrackSound::Drum => DRUM_COLORS,
        };
        TrackColor { sound, number: (place % colors) as u32 }
    }
}

/// A track that plays notes in a scene: its name, its color, its notes, their times from the scene's start, and for a
/// kit the drums it plays, from the lowest row.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneTrack {
    pub name: String,
    pub color: TrackColor,
    pub notes: Vec<SoundingNote>,
    pub drums: Vec<KitRow>,
}

/// What a scene plays: its tracks that play notes, in the order of Arrange, and how long the scene, a beat and a bar
/// last, in whole notes.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneSounds {
    pub tracks: Vec<SceneTrack>,
    pub length: Rational,
    pub beat: Rational,
    pub bar: Rational,
}

impl SceneSounds {
    fn tracks_of(&self, sound: TrackSound) -> Vec<&SceneTrack> {
        self.tracks.iter().filter(|track| track.color.sound == sound).collect()
    }

    /// The scene drawn in a room of columns and lines, taller than the room only where its rows do not fit there.
    pub fn drawing(&self, room: Size) -> Drawing {
        let columns = SceneColumns::new(self, room.width);
        let strips = DrumStrips { tracks: self.tracks_of(TrackSound::Drum), columns: &columns };
        let height = (room.height as u32 * DOTS_DOWN).saturating_sub(strips.height());
        let roll = MelodicRoll::new(self.tracks_of(TrackSound::Melodic), &columns, height);
        let mut primitives = roll.shapes();
        primitives.extend(strips.shapes(roll.bottom()));
        let bottom = roll.bottom() + strips.height();
        Drawing::of_shapes(primitives, bottom)
    }
}

impl Drawing {
    /// Shapes alone, over as many blank lines as reach past a dot down.
    fn of_shapes(primitives: Vec<Primitive>, bottom: u32) -> Drawing {
        let lines = vec![Text::default(); (bottom / DOTS_DOWN + 1) as usize];
        let mut drawing = Drawing { primitives, ..Drawing::from_lines(&lines) };
        drawing.widen_to_shapes();
        drawing
    }
}
