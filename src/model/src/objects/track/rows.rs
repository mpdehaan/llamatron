// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The track's description as its page shows it: each setting's row, with its label, its value, the values it allows
//! and where its value comes from when the track leaves it out, worked out where the track stands.

use std::ops::RangeInclusive;

use llamatron_core::editing::above::{Above, Source};
use llamatron_core::editing::allowed::Allowed;
use llamatron_core::editing::control::Control;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::plain::Plain;
use llamatron_core::editing::row::Row;
use llamatron_core::editing::shown::{Locked, Shown};
use llamatron_strings::text::fill;
use llamatron_strings::{labels, marks};

use super::{Track, TrackField};
use crate::objects::row_choices::described_range;
use crate::objects::song::Song;
use crate::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};

/// Where a track stands: its song, which holds the instrument it may play through from another track.
pub struct TrackSurroundings<'a> {
    pub song: &'a Song,
}

impl TrackField {
    /// How a page shows the field's value where it is a whole number.
    fn format(self) -> Format {
        match self {
            TrackField::Transpose => Format::signed(),
            TrackField::LowestOctave | TrackField::HighestOctave => Format::octave(),
            TrackField::Velocity => Format::filled(marks::MSG_PERCENT_SHOWN, fill::PERCENT),
            TrackField::Accent => Format::filled(marks::MSG_ACCENT_SHOWN, fill::ACCENT),
            _ => Format::plain(),
        }
    }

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
        let allowed = match self {
            TrackField::Mute => Allowed::YesOrNo,
            TrackField::LowestOctave => Allowed::Range(lowest_octaves),
            TrackField::HighestOctave => Allowed::Range(highest_octaves),
            _ => described_range(self.described()),
        };
        Some(Row {
            label,
            short_label: None,
            setting: None,
            line: None,
            number: None,
            value: self.value(),
            allowed,
            control,
            format: self.format(),
            measured: None,
            prompt: None,
            shown: Shown::Always,
            locked: self.locked(),
            above: self.above(),
        })
    }

    /// Where the field stands fixed: a drum track's notes are not transposed.
    fn locked(self) -> Option<Locked<Track>> {
        match self {
            TrackField::Transpose => {
                Some(Locked { when: Track::is_drum, text: marks::MSG_DRUM_TRACK_SHOWN })
            }
            _ => None,
        }
    }

    /// Where the field's value comes from when the track leaves it out; None where it then plays its default.
    fn above<'a>(self) -> Option<Above<Track, TrackSurroundings<'a>>> {
        match self {
            TrackField::DefaultVelocity => {
                Some(Above { source: Source::Instrument, value: instrument_velocity })
            }
            _ => None,
        }
    }
}

/// The default velocity the track's instrument gives it.
/// The octaves the track's lowest may take: up to its highest, so that the two never cross.
fn lowest_octaves(track: &Track, _around: &TrackSurroundings<'_>) -> RangeInclusive<i64> {
    MIN_OCTAVE..=track.highest_octave()
}

/// The octaves the track's highest may take: down to its lowest, so that the two never cross.
fn highest_octaves(track: &Track, _around: &TrackSurroundings<'_>) -> RangeInclusive<i64> {
    track.lowest_octave()..=MAX_OCTAVE
}

fn instrument_velocity(track: &Track, around: &TrackSurroundings<'_>) -> Plain {
    Plain::Whole(around.song.default_velocity_of(track))
}
