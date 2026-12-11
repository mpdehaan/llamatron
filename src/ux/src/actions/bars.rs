// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every bar of buttons, as the user's decisions name them (`FRONT_END.md`, 1118 A, 1123, 1120 A): each its buttons in
//! order, group by group, a gap before each group after the first. A button shows where its action is not absent; an
//! action no bar and no menu lists is a key alone.

use crate::actions::ActionId;

/// A bar's buttons in order, group by group.
pub type BarGroups = &'static [&'static [ActionId]];

/// The top bar's, on every page.
pub static TOP_BAR: BarGroups = &[&[
    ActionId::PreviewPattern,
    ActionId::Play,
    ActionId::Listen,
    ActionId::Stop,
    ActionId::Silence,
]];

/// The page's own bars, beside the info bar, each shown on its own page.
pub static PAGE_BARS: [BarGroups; 3] = [ARRANGE_BAR, INSTRUMENT_BAR, PATTERN_BAR];

static ARRANGE_BAR: BarGroups =
    &[&[ActionId::InsertScene, ActionId::Fracture, ActionId::SceneView]];

static INSTRUMENT_BAR: BarGroups = &[&[ActionId::KeyswitchMap, ActionId::ResetPart]];

/// Steps or piano roll alone first; then what both views do; then the piano roll's alone.
static PATTERN_BAR: BarGroups = &[
    &[ActionId::StepsOrPianoRoll],
    &[
        ActionId::InsertStep,
        ActionId::RemoveStep,
        ActionId::Size,
        ActionId::Munge,
        ActionId::Reconfigure,
        ActionId::LoadOver,
        ActionId::Chord,
        ActionId::Keyswitch,
        ActionId::Grab,
    ],
    &[ActionId::Split, ActionId::SharpOrFlat, ActionId::EntrySize],
];

/// The sidebar's foot's, beside the Patterns mode's group, each shown in the modes it belongs to: the Set mode's; then
/// New first, a song's Load, the Patterns mode's Group and Ungroup, and Sort.
pub static SIDEBAR_FOOT: BarGroups = &[&[
    ActionId::NewSet,
    ActionId::SaveAs,
    ActionId::LoadMidi,
    ActionId::SongWizard,
    ActionId::New,
    ActionId::Load,
    ActionId::Group,
    ActionId::Ungroup,
    ActionId::Sort,
]];
