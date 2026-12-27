// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The places of the tests' set a case drags from and onto, as a table's row names them.

use llamatron_core::data::Data;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::objects::generators::chords::PROGRESSION;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::song::clip_patterns::DropTrack;
use llamatron_model::pages::lists::{ListGroupKind, ListRowId};
use llamatron_model::pages::own_editors::EditedSetting;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;

use crate::dragging::{Carried, DragPlace};
use crate::navigation::focus::Focus;
use crate::set_session::SetSession;
use crate::testing::constants::PROGRESSION_GENERATOR;

/// A place: a scene's or a track's header by its number, a cell by its track's and its scene's, the `+` that adds a
/// scene, the `+` of the melodic tracks in the first scene's row, the row that adds a scene under a track or under that
/// `+`; a row of a clip's Patterns or the one that adds a pattern; an item of the sidebar's list, the heading of a group
/// of its patterns or of those in none; or an effect's slot by its number, of the instrument whose page is shown.
#[derive(Clone, Copy, Debug)]
pub enum Place {
    Scene(i64),
    Track(i64),
    Cell(i64, i64),
    AddScene,
    NewTrack,
    NewScene(i64),
    NewSceneAndTrack,
    Row(&'static str),
    AddRow,
    Item(SidebarMode, &'static str),
    Group(&'static str),
    Ungrouped,
    Effect(usize),
}

/// The scene of a number, as its name ends in it.
pub(super) fn scene_id(number: i64) -> Option<SceneId> {
    SceneId::from_data(&Data::Whole(number.into()))
}

/// The track of a number: 1 is main1, 2 drum1 and 3 main2.
pub(super) fn track_id(number: i64) -> Option<TrackId> {
    TrackId::from_data(&Data::Whole(number.into()))
}

/// The instrument whose page is shown, whose effects a case reads and moves.
pub(super) fn effect_owner(session: &SetSession) -> Option<SoundOwner> {
    session.sounding_instrument().map(SoundOwner::Instrument)
}

/// The progression of the set's Chords generator, as its own page edits it.
pub(super) fn progression() -> EditedSetting {
    let name = PROGRESSION_GENERATOR.to_string();
    let generator = GeneratorAddress::Named { section: generators::CHORDS, name };
    EditedSetting { rows: generator.shared(), setting: PROGRESSION.id() }
}

impl Place {
    /// The place as a drag is over it and a cursor on it.
    pub fn focus(self, session: &SetSession) -> Option<DragPlace> {
        let in_sidebar = |focus| Some(DragPlace::Sidebar(focus));
        Some(DragPlace::Page(match self {
            Place::Scene(scene) => Focus::SceneHeader(scene_id(scene)?),
            Place::Track(track) => {
                Focus::TrackHeader { track: track_id(track)?, half: TrackHalf::Track }
            }
            Place::Cell(track, scene) => {
                Focus::Clip { track: track_id(track)?, scene: scene_id(scene)? }
            }
            Place::AddScene => Focus::AddScene,
            Place::NewTrack => Focus::AddTrack { is_drums: false, scene: scene_id(1) },
            Place::NewScene(track) => Focus::NewSceneCell(DropTrack::Existing(track_id(track)?)),
            Place::NewSceneAndTrack => Focus::NewSceneCell(DropTrack::New { is_drums: false }),
            Place::Row(name) => Focus::Row(ListRowId::new(name)),
            Place::AddRow => Focus::NewItem,
            Place::Effect(number) => Focus::effect_block_head(effect_owner(session)?, number),
            Place::Item(_, name) => return in_sidebar(Focus::Row(ListRowId::new(name))),
            Place::Group(name) => {
                return in_sidebar(Focus::Group(ListGroupKind::Named(name.to_string())))
            }
            Place::Ungrouped => return in_sidebar(Focus::Group(ListGroupKind::Ungrouped)),
        }))
    }

    /// What a drag from the place moves; none from a place of nothing that is dragged.
    pub(super) fn carried(self, session: &SetSession) -> Option<Carried> {
        Some(match (self, self.focus(session)?) {
            (Place::Item(mode, name), _) => Carried::Item { mode, name: name.to_string() },
            (Place::Effect(number), DragPlace::Page(from)) => {
                Carried::EffectBlock { owner: effect_owner(session)?, number, from }
            }
            (_, DragPlace::Page(Focus::SceneHeader(scene))) => Carried::Scene(scene),
            (_, DragPlace::Page(Focus::TrackHeader { track, .. })) => Carried::Track(track),
            (_, DragPlace::Page(Focus::Clip { track, scene })) => Carried::Clip { track, scene },
            (_, DragPlace::Page(Focus::Row(row))) => Carried::Row(row),
            _ => return None,
        })
    }
}
