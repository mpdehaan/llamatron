// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The legends the places of the page shown can have, on any of its tabs, whose longest the page makes room for, so
//! that the legend's line stays where it is wherever the cursor goes: each kind of place of a page declared as the
//! facts a place of it can have, so that no place is walked as a page opens or a key is pressed.

use std::iter;

use llamatron_model::commands::availability::{CommandContext, Fact};
use llamatron_model::pages::own_editors::EditedSetting;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::commands::dispatcher::{CommandDispatcher, KeyScope};
use llamatron_session::navigation::open_pages::PageVisit;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::own_editor::EditorPage;

use crate::description::legend::UiLegendKey;
use crate::window::command_context::{note_facts, taken_facts};
use crate::window::legend::legend_of;
use crate::window::UiWindow;

/// The facts a place of one kind can have.
type UiPlaceFacts = &'static [Fact];

/// The places of Arrange: its corner, a track's header, a scene's, a clip, a cell without one, and the cells that add
/// a track and a scene; while the song plays, Loop acts on each.
const CORNER: UiPlaceFacts = &[Fact::OnCorner, Fact::OnLoopable, Fact::OnClips, Fact::Playing];
const TRACK_HEADER: UiPlaceFacts = &[
    Fact::OnTrackHeading,
    Fact::OnTrack,
    Fact::OnClips,
    Fact::Playing,
    Fact::CanAdd,
    Fact::AddKeyReaches,
];
const SCENE_HEADER: UiPlaceFacts = &[
    Fact::OnSceneHeading,
    Fact::OnSceneOrClip,
    Fact::OnClips,
    Fact::Playing,
    Fact::CanAdd,
    Fact::AddKeyReaches,
];
const CLIP: UiPlaceFacts = &[
    Fact::OnClip,
    Fact::OnSceneOrClip,
    Fact::OnTrack,
    Fact::OnClips,
    Fact::Playing,
    Fact::CanAdd,
    Fact::AddKeyReaches,
];
const EMPTY_CELL: UiPlaceFacts = &[
    Fact::OnSceneOrClip,
    Fact::OnTrack,
    Fact::OnEmptyCell,
    Fact::Playing,
    Fact::CanAdd,
    Fact::AddKeyReaches,
];
const ADD_TRACK: UiPlaceFacts =
    &[Fact::OnAddTrack, Fact::Playing, Fact::CanAdd, Fact::AddKeyReaches];
const ADD_SCENE: UiPlaceFacts =
    &[Fact::OnAddScene, Fact::OnSceneOrClip, Fact::Playing, Fact::CanAdd, Fact::AddKeyReaches];

/// A tab in the row of tabs of a page that has others, and the one of a clip's that shows a pattern's notes.
const TAB: UiPlaceFacts = &[Fact::HasOtherTabs];
const NOTES_TAB: UiPlaceFacts =
    &[Fact::OnPattern, Fact::ManipulateKeyReaches, Fact::HasOtherTabs];

/// The places of a page of settings: a setting beside the page's name; one that a click alone changes, as a scale's do;
/// and a row of a list that a person adds to.
const NAMED_SETTING: UiPlaceFacts = &[Fact::CanAdjust, Fact::CanClear, Fact::HasName];
const CLICKED_SETTING: UiPlaceFacts = &[Fact::CanAdjust, Fact::ClickAdjusts, Fact::HasName];
const LIST_ROW: UiPlaceFacts = &[Fact::CanAdd, Fact::AddKeyReaches];

/// The places over a pattern's notes: a setting of the pattern; and in the row of a clip's patterns, a pattern's name and
/// how many times it plays.
const PATTERN_SETTING: UiPlaceFacts = &[
    Fact::OnPattern,
    Fact::ManipulateKeyReaches,
    Fact::CanAdjust,
    Fact::CanClear,
    Fact::HasName,
];
const CLIP_PATTERN: UiPlaceFacts =
    &[Fact::OnPattern, Fact::OnMovableRow, Fact::CanAdd, Fact::AddKeyReaches, Fact::HasName];
const CLIP_PATTERN_COUNT: UiPlaceFacts = &[
    Fact::OnPattern,
    Fact::ManipulateKeyReaches,
    Fact::CanAdjust,
    Fact::CanClear,
    Fact::CanAdd,
    Fact::AddKeyReaches,
    Fact::HasName,
];

/// The places of a sound's page, an instrument's or a mixer's, with all that one engine or another adds to them, so that
/// the room is the same on all of them, whichever engine is chosen: a tab of a part of a sound that starts again, a
/// setting of one, and one of a sound that says words.
const SOUND_TAB: UiPlaceFacts = &[Fact::OnInstrumentPage, Fact::OnReset, Fact::HasOtherTabs];
const SOUND_SETTING: UiPlaceFacts = &[
    Fact::OnInstrumentPage,
    Fact::CanAdjust,
    Fact::CanClear,
    Fact::OnReset,
    Fact::HasOwnSound,
    Fact::HasOtherTabs,
];
const WORDS_SETTING: UiPlaceFacts = &[
    Fact::OnInstrumentPage,
    Fact::CanAdjust,
    Fact::CanClear,
    Fact::OnReset,
    Fact::HasOwnSound,
    Fact::SaysWords,
    Fact::HasOtherTabs,
];

/// The places of a pattern's drawings: a cell of the Roll, the button of a box under it, a cell of the Kit, and one of its
/// Velocity lane; each cell with both keys that edit one, whose room is wide enough for one of them alone.
const ROLL_CELL: UiPlaceFacts = &[
    Fact::OnPattern,
    Fact::ManipulateKeyReaches,
    Fact::OnSteps,
    Fact::OnRoll,
    Fact::OnNote,
    Fact::CanRemoveStep,
    Fact::CanAdjust,
    Fact::CanClear,
    Fact::CanEditCell,
    Fact::CanToggleCell,
    Fact::CanOpenCell,
];
const BOX_BUTTON: UiPlaceFacts =
    &[Fact::OnPattern, Fact::ManipulateKeyReaches, Fact::HasSections, Fact::OnSection];
const KIT_CELL: UiPlaceFacts = &[
    Fact::OnPattern,
    Fact::ManipulateKeyReaches,
    Fact::OnSteps,
    Fact::OnKit,
    Fact::CanRemoveStep,
    Fact::CanAdjust,
    Fact::CanClear,
    Fact::CanEditCell,
    Fact::CanToggleCell,
    Fact::CanOpenCell,
];
const KIT_VELOCITY: UiPlaceFacts = &[
    Fact::OnPattern,
    Fact::ManipulateKeyReaches,
    Fact::OnSteps,
    Fact::OnKit,
    Fact::CanRemoveStep,
    Fact::CanAdjust,
    Fact::CanClear,
    Fact::ClearGivesDefault,
    Fact::CanEditCell,
    Fact::CanToggleCell,
    Fact::CanOpenCell,
];

/// The facts that differ from one place of a page to another, from one of its tabs to another, or from one engine of an
/// instrument to another, none of which the place the cursor is on gives to the others.
const OF_PLACES: [Fact; 40] = [
    Fact::ClickAdjusts,
    Fact::ClickClears,
    Fact::KeysTaken,
    Fact::CanAdd,
    Fact::AddKeyReaches,
    Fact::Playing,
    Fact::OnTrack,
    Fact::OnTrackHeading,
    Fact::OnSceneHeading,
    Fact::OnClip,
    Fact::OnCorner,
    Fact::OnSceneOrClip,
    Fact::OnEmptyCell,
    Fact::OnLoopable,
    Fact::OnClips,
    Fact::OnAddTrack,
    Fact::OnAddScene,
    Fact::OnReset,
    Fact::HasOwnSound,
    Fact::SaysWords,
    Fact::OnSection,
    Fact::HasSections,
    Fact::OnSteps,
    Fact::OnRoll,
    Fact::OnNote,
    Fact::OnKit,
    Fact::CanRemoveStep,
    Fact::HasCellLength,
    Fact::HasReadyMade,
    Fact::CanAdjust,
    Fact::CanClear,
    Fact::ClearGivesDefault,
    Fact::CanEditCell,
    Fact::CanToggleCell,
    Fact::CanOpenCell,
    Fact::HasName,
    Fact::OnMovableRow,
    Fact::CarryingRow,
    Fact::OnPattern,
    Fact::ManipulateKeyReaches,
];

impl UiWindow {
    /// The legends the places of the page shown can have, on any of its tabs: each once, and none whose keys another
    /// has too, so that the room of the longest is the room of these; none while the legend is hidden.
    pub(super) fn legend_rooms(&self) -> Vec<Vec<UiLegendKey>> {
        if !self.is_legend_shown() {
            return Vec::new();
        }
        let on_first_tab = self.visit_on_first_tab();
        let of_notes = note_facts(self.roll_on(&on_first_tab).as_ref());
        let page = of_notes
            .into_iter()
            .fold(self.page_context(), |context, (fact, is_true)| context.with(fact, is_true));
        let mut legends: Vec<Vec<UiLegendKey>> = Vec::new();
        for facts in self.page_places() {
            let context = place_context(page.clone(), &facts);
            let legend = legend_of(&CommandDispatcher::new(context, KeyScope::Page));
            if !legends.iter().any(|other| has_keys_of(other, &legend)) {
                legends.retain(|other| !has_keys_of(&legend, other));
                legends.push(legend);
            }
        }
        legends
    }

    /// The page shown as it is on its first tab, the one that a pattern's notes are on.
    fn visit_on_first_tab(&self) -> PageVisit {
        let mut visit = self.session.navigation.trail().top().clone();
        visit.show_tab(None);
        visit
    }

    /// The facts the places of the page shown can have, a kind of place each.
    fn page_places(&self) -> Vec<Vec<Fact>> {
        if let Some(edited) = self.page_address().edited_setting() {
            return vec![self.edited_row_place(&edited)];
        }
        let tab = self.has_other_tabs().then_some(TAB);
        let places: Vec<UiPlaceFacts> = match self.page_address() {
            PageAddress::Arrange => {
                vec![CORNER, TRACK_HEADER, SCENE_HEADER, CLIP, EMPTY_CELL, ADD_TRACK, ADD_SCENE]
            }
            PageAddress::Track { half: TrackHalf::Instrument, .. }
            | PageAddress::Item { mode: SidebarMode::Mixers, .. } => {
                vec![SOUND_TAB, SOUND_SETTING, WORDS_SETTING]
            }
            PageAddress::Track { half: TrackHalf::Track, .. } | PageAddress::Scene { .. } => {
                vec![NAMED_SETTING, LIST_ROW]
            }
            PageAddress::Clip { .. } => {
                let patterns = self.visit_on_first_tab().clip_patterns(self.session.document.scope());
                let has_order = patterns.is_some_and(|names| names.len() > 1);
                let moved = has_order.then_some(CLIP_PATTERN);
                let others = [CLIP_PATTERN_COUNT, NOTES_TAB, NAMED_SETTING];
                moved.into_iter().chain(others).chain(self.drawing_places()).collect()
            }
            PageAddress::Item { mode: SidebarMode::Patterns, .. } => {
                iter::once(PATTERN_SETTING).chain(self.drawing_places()).collect()
            }
            PageAddress::Item { mode: SidebarMode::Scales, .. } => vec![CLICKED_SETTING],
            PageAddress::SetFile | PageAddress::Item { .. } => vec![NAMED_SETTING],
            PageAddress::Global
            | PageAddress::Window { .. }
            | PageAddress::Chord(_)
            | PageAddress::OwnEditor(_)
            | PageAddress::StressTable => Vec::new(),
        };
        places.into_iter().chain(tab).map(<[Fact]>::to_vec).collect()
    }

    /// The places of the drawing of the patterns that the page on the glass shows: a kit's grid or a piano roll.
    fn drawing_places(&self) -> Vec<UiPlaceFacts> {
        if self.shows_note_patterns() {
            vec![ROLL_CELL, BOX_BUTTON]
        } else {
            vec![KIT_CELL, KIT_VELOCITY]
        }
    }

    /// The facts a step of a setting edited as a row can have; none where the setting is locked.
    fn edited_row_place(&self, edited: &EditedSetting) -> Vec<Fact> {
        let row = EditorPage { document: &self.session.document, edited, step: 0 };
        let (Some(editor), None) = (edited.editor(), row.lock()) else { return Vec::new() };
        let of_row = [
            (Fact::OnSteps, true),
            (Fact::CanRemoveStep, true),
            (Fact::HasCellLength, editor.cell.is_some()),
            (Fact::HasReadyMade, editor.ready_made.is_some()),
        ];
        let facts = of_row.into_iter().chain(taken_facts(|key| row.act(key, "").is_some()));
        facts.filter_map(|(fact, is_true)| is_true.then_some(fact)).collect()
    }
}

/// The facts of a place of the page, by those the place has: the page's own, without those that differ from place to
/// place, and the place's. The page has values where a place of it takes the keys that edit one, whichever tab is
/// shown.
fn place_context(page: CommandContext, place: &[Fact]) -> CommandContext {
    let context = OF_PLACES
        .iter()
        .chain(place)
        .fold(page, |context, fact| context.with(*fact, place.contains(fact)));
    let edits = [Fact::CanAdjust, Fact::CanClear, Fact::HasName];
    context
        .with(Fact::HasValues, edits.iter().any(|fact| place.contains(fact)))
        .with(Fact::UnderTabs, ![TAB, NOTES_TAB, SOUND_TAB].contains(&place))
}

/// Whether a legend has every key of another.
fn has_keys_of(legend: &[UiLegendKey], other: &[UiLegendKey]) -> bool {
    other.iter().all(|key| legend.contains(key))
}
