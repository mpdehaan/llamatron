// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The legends the places of the page shown can have, on any of its tabs, whose longest the page makes room for, so
//! that the legend's line stays where it is wherever the cursor goes: each kind of place of a page declared as the
//! facts a place of it can have, so that no place is walked as a page opens or a key is pressed.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::availability::{CommandContext, Fact};
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_model::pages::own_editors::{EditedSetting, StepPlace};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::commands::dispatcher::{CommandDispatcher, KeyScope};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::own_editor::EditorPage;

use crate::description::legend::UiLegendKey;
use crate::description::page::UiPageDescription;
use crate::window::command_context::taken_facts;
use crate::window::legend::legend_of;
use crate::window::UiWindow;

/// The facts a place of one kind can have.
type UiPlaceFacts = &'static [Fact];

/// The places of Arrange: its corner, a track's header, a scene's, a clip, a cell without one, and the cells that add
/// a track and a scene; while the song plays, Loop acts on each.
const CORNER: UiPlaceFacts = &[Fact::OnLoopable, Fact::OnClips, Fact::Playing];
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

/// A tab in the row of tabs of a page that has others.
const TAB: UiPlaceFacts = &[Fact::HasOtherTabs];

/// The places of a page of settings: a setting beside the page's name; one that a click alone changes, as a scale's do;
/// one beside a list a person adds to; a row of such a list on a tab of no settings.
const NAMED_SETTING: UiPlaceFacts = &[Fact::CanAdjust, Fact::CanClear, Fact::HasName];
const CLICKED_SETTING: UiPlaceFacts = &[Fact::CanAdjust, Fact::ClickAdjusts, Fact::HasName];
const LISTED_SETTING: UiPlaceFacts =
    &[Fact::CanAdjust, Fact::CanClear, Fact::CanAdd, Fact::AddKeyReaches];
const LIST_ROW: UiPlaceFacts = &[Fact::CanAdd, Fact::AddKeyReaches];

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

/// The places of a new song's pages: a setting beside its sections and its name, and a section, which moves.
const NEW_SONG_SETTING: UiPlaceFacts =
    &[Fact::CanAdjust, Fact::CanClear, Fact::HasName, Fact::CanAdd, Fact::AddKeyReaches];
const SONG_SECTION: UiPlaceFacts =
    &[Fact::OnMovableRow, Fact::HasName, Fact::CanAdd, Fact::AddKeyReaches];

/// The places of a pattern's drawings: a step's cell and a section's heading on the Grid, a cell of the Roll, and a
/// cell of the Kit.
const STEP: UiPlaceFacts =
    &[Fact::OnGrid, Fact::CanRemoveStep, Fact::CanAdjust, Fact::CanClear, Fact::CanEditCell];
const STEPS_HEADING: UiPlaceFacts =
    &[Fact::OnGrid, Fact::CanRemoveStep, Fact::HasSections, Fact::OnSection];
const ROLL_CELL: UiPlaceFacts = &[Fact::OnRoll, Fact::CanAdjust, Fact::CanClear, Fact::CanEditCell];
const KIT_CELL: UiPlaceFacts =
    &[Fact::OnKit, Fact::HasKitInstrument, Fact::CanAdjust, Fact::CanClear, Fact::CanEditCell];

/// The facts that differ from one place of a page to another, from one of its tabs to another, or from one engine of an
/// instrument to another, none of which the place the cursor is on gives to the others.
const OF_PLACES: [Fact; 36] = [
    Fact::ClickAdjusts,
    Fact::ClickClears,
    Fact::KeysTaken,
    Fact::CanAdd,
    Fact::AddKeyReaches,
    Fact::Playing,
    Fact::OnTrack,
    Fact::OnTrackHeading,
    Fact::OnSceneHeading,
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
    Fact::OnGrid,
    Fact::OnRoll,
    Fact::OnKit,
    Fact::TypesNotes,
    Fact::CanRemoveStep,
    Fact::HasCellLength,
    Fact::HasReadyMade,
    Fact::HasReadyProgressions,
    Fact::HasKitInstrument,
    Fact::CanAdjust,
    Fact::CanClear,
    Fact::CanEditCell,
    Fact::HasName,
    Fact::OnMovableRow,
    Fact::CarryingRow,
    Fact::OnPending,
];

impl UiWindow {
    /// The legends the places of the page shown can have, on any of its tabs: each once, and none whose keys another
    /// has too, so that the room of the longest is the room of these.
    pub(super) fn legend_rooms(&self) -> Vec<Vec<UiLegendKey>> {
        let page = self.page_context();
        let mut legends: Vec<Vec<UiLegendKey>> = Vec::new();
        for facts in self.page_places() {
            let context = place_context(page, &facts);
            let legend = legend_of(&CommandDispatcher::new(context, KeyScope::Page));
            if !legends.iter().any(|other| has_keys_of(other, &legend)) {
                legends.retain(|other| !has_keys_of(&legend, other));
                legends.push(legend);
            }
        }
        legends
    }

    /// The facts the places of the page shown can have, a kind of place each.
    fn page_places(&self) -> Vec<Vec<Fact>> {
        if let Some(edited) = self.page_address().edited_setting() {
            return self.row_places(&edited);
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
            PageAddress::Clip { .. } => vec![LISTED_SETTING],
            PageAddress::Pending(_) => vec![NEW_SONG_SETTING, SONG_SECTION],
            PageAddress::Item { mode: SidebarMode::Patterns, .. } => {
                let drawings = self.tab_names().into_iter().flat_map(drawing_places);
                [NAMED_SETTING].into_iter().chain(drawings.copied()).collect()
            }
            PageAddress::Item { mode: SidebarMode::Scales, .. } => vec![CLICKED_SETTING],
            PageAddress::SetFile | PageAddress::Item { .. } => vec![NAMED_SETTING],
            PageAddress::OwnEditor(_) | PageAddress::StressTable => Vec::new(),
        };
        places.into_iter().chain(tab).map(<[Fact]>::to_vec).collect()
    }

    /// The names of the tabs of the page shown.
    fn tab_names(&self) -> Vec<TabName> {
        let (_, page) = self.laid_out_page();
        let UiPageDescription::Details(details) = &*page else { return Vec::new() };
        details.tabs.labels.iter().filter_map(|label| label.name).collect()
    }

    /// The facts a step of a setting edited as a row can have, on each line of the row; one place with none where the
    /// setting is locked.
    fn row_places(&self, edited: &EditedSetting) -> Vec<Vec<Fact>> {
        let document = &self.session.document;
        let at = |place: StepPlace| EditorPage { document, edited, place };
        let row = at(StepPlace::from_step(0));
        let (Some(editor), None) = (edited.editor(), row.lock()) else { return vec![Vec::new()] };
        let ready_made = editor.ready_made.as_ref().map(|ready_made| ready_made.command);
        let of_row = [
            (Fact::OnGrid, true),
            (Fact::CanRemoveStep, true),
            (Fact::HasCellLength, editor.cell.is_some()),
            (Fact::HasReadyMade, ready_made == Some(Command::ReadyMade)),
            (Fact::HasReadyProgressions, ready_made == Some(Command::PickProgression)),
        ];
        let on_line = |place: StepPlace| {
            let facts =
                of_row.into_iter().chain(taken_facts(|key| at(place).act(key, "").is_some()));
            facts.filter_map(|(fact, is_true)| is_true.then_some(fact)).collect()
        };
        row.on_each_line().into_iter().map(on_line).collect()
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
        .with(Fact::UnderTabs, ![TAB, SOUND_TAB].contains(&place))
}

/// The places of a pattern's drawing on a tab; none on a tab of its settings.
fn drawing_places(tab: TabName) -> &'static [UiPlaceFacts] {
    match tab {
        tabs::GRID => &[STEP, STEPS_HEADING],
        tabs::ROLL => &[ROLL_CELL],
        tabs::KIT => &[KIT_CELL],
        _ => &[],
    }
}

/// Whether a legend has every key of another.
fn has_keys_of(legend: &[UiLegendKey], other: &[UiLegendKey]) -> bool {
    other.iter().all(|key| legend.contains(key))
}
