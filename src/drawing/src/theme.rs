// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Decides the style for each kind of thing that widgets draw.

use crate::drawn::Role;
use crate::Styles;

pub fn style_of(role: Role) -> &'static str {
    match role {
        // A note, a kit's hit and a drag handle are drawn as primitives, their text plain.
        Role::Plain | Role::Value | Role::Edge => Styles::PLAIN,
        Role::Note | Role::ChordNote | Role::HollowNote | Role::OnNote => Styles::PLAIN,
        Role::DragHandle | Role::Gauge => Styles::PLAIN,
        Role::Glide | Role::CornerMark => Styles::PLAIN,
        Role::StepLine | Role::BeatLine | Role::GroupLine | Role::BarLine => Styles::PLAIN,
        Role::OctaveBoundary | Role::PitchLine | Role::OutsideRow => Styles::PLAIN,
        Role::CursorGap | Role::CursorLabel => Styles::PLAIN,
        Role::ChordCell | Role::NoteBehind => Styles::PLAIN,
        Role::PartOnScreen | Role::OffScreen | Role::MapLine => Styles::PLAIN,
        Role::TrackNote | Role::TrackName | Role::ManyTracks | Role::BlackKeyRow => Styles::PLAIN,
        Role::Chosen | Role::Heading => Styles::BOLD,
        Role::Remark | Role::DimEdge | Role::Blocked => Styles::DIM,
        Role::PianoKey | Role::ChosenPianoKey => Styles::PLAIN,
        Role::RootName => Styles::ROOT_NAME,
        Role::Sounding => Styles::SOUNDING,
        Role::Stock => Styles::DETAILS_STOCK,
        Role::GridFrame => Styles::GRID_FRAME,
        Role::GridLine => Styles::DETAILS_DIVIDER,
        Role::Key => Styles::REVERSE,
        Role::ChosenEdge => Styles::SELECTED_EDGE,
        Role::ValueError => Styles::REFUSAL,
        Role::Cursor => Styles::CURSOR,
        Role::ChordName => Styles::CHORD_NAME,
        Role::BeatNumber => Styles::BEAT_NUMBER,
        Role::OverSteps => Styles::OVER_STEPS,
        Role::Label => Styles::LABEL,
    }
}
