// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The track's description as its page shows it: each setting's row, with its label, its value, the values it allows
//! and where its value comes from when the track leaves it out, worked out where the track stands.

use llamatron_description::above::{Above, Source};
use llamatron_description::allowed::Allowed;
use llamatron_description::control::Control;
use llamatron_description::plain::Plain;
use llamatron_description::row::Row;
use llamatron_description::shown::Shown;
use llamatron_strings::labels;

use super::{Track, TrackField};
use crate::objects::row_choices::described_range;
use crate::objects::song::Song;

/// Where a track stands: its song, which holds the instrument it may play through from another track.
pub struct TrackSurroundings<'a> {
    pub song: &'a Song,
}

impl TrackField {
    /// The field's row on the track's page; None for a field its page draws in its own way, its kind, its groove, its
    /// chains and its solo.
    pub fn row<'a>(self) -> Option<Row<Track, TrackSurroundings<'a>>> {
        let (label, control) = match self {
            TrackField::Mute => (labels::MSG_MUTE_LABEL, Control::Toggle),
            TrackField::Transpose => (labels::MSG_TRANSPOSE_LABEL, Control::Stepped),
            TrackField::LowestOctave => (labels::MSG_LOWEST_OCTAVE_LABEL, Control::Stepped),
            TrackField::HighestOctave => (labels::MSG_HIGHEST_OCTAVE_LABEL, Control::Stepped),
            TrackField::DefaultVelocity => (labels::MSG_DEFAULT_VELOCITY_LABEL, Control::Stepped),
            TrackField::Accent => (labels::MSG_ACCENT_LABEL, Control::Stepped),
            TrackField::Velocity => (labels::MSG_VELOCITY_PERCENT_LABEL, Control::Stepped),
            _ => return None,
        };
        let allowed = match control {
            Control::Toggle => Allowed::YesOrNo,
            _ => described_range(self.described()),
        };
        Some(Row {
            label,
            value: self.value(),
            allowed,
            control,
            shown: Shown::Always,
            above: self.above(),
        })
    }

    /// Where the field's value comes from when the track leaves it out; None where it then plays its default.
    fn above<'a>(self) -> Option<Above<Track, TrackSurroundings<'a>>> {
        match self {
            TrackField::DefaultVelocity => Some(Above {
                source: Source::Instrument,
                value: instrument_velocity,
            }),
            _ => None,
        }
    }
}

/// The default velocity the track's instrument gives it.
fn instrument_velocity(track: &Track, around: &TrackSurroundings<'_>) -> Plain {
    Plain::Whole(around.song.default_velocity_of(track))
}
