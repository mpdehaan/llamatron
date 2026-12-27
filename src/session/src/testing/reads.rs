// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person reads after a case, each with what a row expects of it.

use std::fmt::Debug;

use llamatron_core::data::Data;
use llamatron_model::addresses::addressed::AddressedObject as _;
use llamatron_model::addresses::{ClipRef, SceneRef};
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::keyswitches::instrument_keyswitches;
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::{clip, scene};
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_model::pages::own_editors::HeldSteps;
use llamatron_playback::realtime::preview::PreviewSource;

use crate::dragging::DragPlace;
use crate::keyswitch_dialog::KeyswitchSlots;
use crate::keyswitch_map::{KeyswitchMap, MapPlace};
use crate::open_dialog::OpenDialog;
use crate::set_session::SetSession;
use crate::testing::constants::{EFFECT, EFFECTS, NOTE_HEARD, TUNE};
use crate::testing::places::{effect_owner, progression, scene_id, track_id, Place};
use crate::testing::DropResult;

/// What is between the names of several things read.
const JOIN: &str = " ";

/// One thing a person reads, the last value of each what a row expects: how the last drag lands on a place; the place
/// the cursor is on; the scenes, the tracks and the rows of the clip's page shown, by name in their order; the patterns
/// that a cell's clip plays; a pattern's group; a scene's groove; a cell's scale; the instrument's effects, a slot each;
/// the status; how many steps Undo has; whether the set has unsaved changes; whether a dialog is open, and whether its
/// fly-out is; what a row of the tune's first step has, and its keyswitches; the quality of the progression's first
/// chord; what is heard, a note or the pattern listened to; a slot of the instrument's keyswitch map; and, of the
/// Keyswitch Map open, its cursor's place, the note its picker is on and the name typed.
#[derive(Clone, Copy, Debug)]
pub enum Read {
    LandsOn(Place, DropResult),
    CursorOn(Place),
    Scenes(&'static [&'static str]),
    Tracks(&'static [&'static str]),
    Rows(&'static [&'static str]),
    Clip(i64, i64, &'static [&'static str]),
    Effects(&'static [&'static str]),
    InGroup(&'static str, &'static str),
    Groove(i64, &'static str),
    Scale(i64, i64, &'static str),
    Status(&'static str),
    UndoSteps(u64),
    Unsaved(bool),
    DialogOpen(bool),
    FlyoutOpen(bool),
    Step(&'static str, &'static str),
    Keyswitches(&'static [i128]),
    Quality(&'static str),
    Heard(&'static str),
    Slot(usize, &'static str),
    MapCursor(MapPlace),
    PickedNote(Option<i64>),
    TypedName(&'static str),
}

/// What is found of a reading, and whether it is what the row expects.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub shown: String,
    pub is_expected: bool,
}

impl Found {
    /// A value found, compared with the one expected.
    pub fn new<F: Debug + PartialEq<E>, E>(found: &F, expected: &E) -> Found {
        Found { shown: format!("{found:?}"), is_expected: found == expected }
    }
}

impl Read {
    /// What the session has of it, an empty text or list where it has none.
    pub fn found(self, session: &SetSession) -> Found {
        let text = |found: Option<String>, name| Found::new(&found.unwrap_or_default(), &name);
        match self {
            Read::LandsOn(_, expected) => Found::new(&None, &Some(expected)),
            Read::CursorOn(place) => Found::new(&is_cursor_on(session, place), &true),
            Read::Status(expected) => text(Some(session.status().text.clone()), expected),
            Read::UndoSteps(expected) => Found::new(&session.document.undo_step_count(), &expected),
            Read::Unsaved(expected) => Found::new(&session.document.is_dirty(), &expected),
            Read::DialogOpen(expected) => Found::new(&session.dialog().is_some(), &expected),
            Read::FlyoutOpen(expected) => Found::new(&has_flyout(session), &expected),
            Read::Keyswitches(expected) => Found::new(&keyswitches(session), &expected),
            Read::Quality(expected) => text(first_quality(session), expected),
            Read::Heard(expected) => text(heard(session), expected),
            Read::MapCursor(expected) => {
                Found::new(&map(session).map(KeyswitchMap::place), &Some(expected))
            }
            Read::PickedNote(expected) => {
                Found::new(&map(session).and_then(KeyswitchMap::picked_note), &expected)
            }
            Read::TypedName(expected) => {
                text(map(session).and_then(|map| Some(map.typed_name()?.to_string())), expected)
            }
            Read::Scenes(expected)
            | Read::Tracks(expected)
            | Read::Rows(expected)
            | Read::Clip(.., expected)
            | Read::Effects(expected) => {
                Found::new(&self.names(session).unwrap_or_default(), &expected)
            }
            Read::InGroup(_, expected)
            | Read::Groove(_, expected)
            | Read::Scale(.., expected)
            | Read::Step(_, expected)
            | Read::Slot(_, expected) => text(self.set_text(session), expected),
        }
    }

    /// The names a list of it has, in their order.
    fn names(self, session: &SetSession) -> Option<Vec<String>> {
        let (scope, song) = (session.document.scope(), session.document.song());
        match self {
            Read::Scenes(_) => {
                Some((0..song.scenes().len()).map(|at| song.scene_name(at)).collect())
            }
            Read::Tracks(_) => {
                let tracks = song.shown_tracks();
                Some(tracks.into_iter().map(|track| song.track_name(track.id())).collect())
            }
            Read::Rows(_) => shown_rows(session),
            Read::Clip(track, scene, _) => cell(session, track, scene)?.patterns(song),
            Read::Effects(_) => {
                let effects = effect_owner(session)?.sound_in(scope)?.synth().items(EFFECTS);
                let name = |slot: &Data| slot.get(EFFECT).map(text).unwrap_or_default();
                Some(effects.iter().map(name).collect())
            }
            _ => None,
        }
    }

    /// What the set has of it, as text.
    fn set_text(self, session: &SetSession) -> Option<String> {
        let scope = session.document.scope();
        Some(match self {
            Read::InGroup(pattern, _) => match session.document.setlist().pattern_group(pattern)? {
                ListGroupKind::Named(group) => group,
                ListGroupKind::Ungrouped => return None,
            },
            Read::Groove(scene, _) => {
                let index = session.document.song().scene_index(scene_id(scene)?)?;
                text(&SceneRef { index }.stored_value(scope, scene::GROOVE.id())?)
            }
            Read::Scale(track, scene, _) => {
                text(&cell(session, track, scene)?.stored_value(scope, clip::SCALE.id())?)
            }
            Read::Step(row, _) => text(value(session.document.setlist().pattern(TUNE)?, row, 0)?),
            Read::Slot(slot, _) => {
                let instrument = session.sounding_instrument();
                let keyswitches = instrument_keyswitches(scope, instrument.as_deref());
                let slots = KeyswitchSlots::new(&keyswitches);
                let shown = [slots.name(slot), slots.note(slot)].into_iter().flatten();
                joined(shown.map(str::to_string))
            }
            _ => return None,
        })
    }
}

/// The clip of a track on a scene, by their numbers.
fn cell(session: &SetSession, track: i64, scene: i64) -> Option<ClipRef> {
    let scene = session.document.song().scene_index(scene_id(scene)?)?;
    Some(ClipRef { scene, track: track_id(track)? })
}

/// Data as a row writes it: a text as it is, a list's texts one after the other.
fn text(data: &Data) -> String {
    match data {
        Data::Text(text) => text.clone(),
        Data::List(items) => joined(items.iter().map(text)),
        _ => format!("{data:?}"),
    }
}

/// Several names as one text, in their order.
fn joined(names: impl Iterator<Item = String>) -> String {
    names.collect::<Vec<_>>().join(JOIN)
}

/// Whether the cursor of the page or of the sidebar's list is on a place.
fn is_cursor_on(session: &SetSession, place: Place) -> bool {
    match place.focus(session) {
        Some(DragPlace::Page(place)) => session.page().cursor == Some(place),
        Some(DragPlace::Sidebar(place)) => session.navigation.sidebar().cursor == Some(place),
        None => false,
    }
}

/// The patterns of the clip whose page is shown, a row picked up where it is moved to.
fn shown_rows(session: &SetSession) -> Option<Vec<String>> {
    let (_, mut names) = session.listed_patterns()?;
    if let Some(picked_up) = session.page().carried_row {
        picked_up.move_in(&mut names);
    }
    Some(names)
}

/// The keyswitches of the tune's first step.
fn keyswitches(session: &SetSession) -> Vec<i128> {
    let tune = session.document.setlist().pattern(TUNE);
    let slots = tune.and_then(|tune| value(tune, PatternRowWords::KEYSWITCH, 0)?.as_list());
    slots.into_iter().flatten().filter_map(Data::as_whole).collect()
}

/// The quality of the progression's first chord; none where the chord has the scale's own.
fn first_quality(session: &SetSession) -> Option<String> {
    let edited = progression();
    match edited.editor()?.held(&edited.rows, session.document.scope())? {
        HeldSteps::Progression(held) => held.chords.first()?.quality.clone(),
        _ => None,
    }
}

/// What is listened to: a note, or a pattern by its name.
fn heard(session: &SetSession) -> Option<String> {
    match session.playback.preview().playing()? {
        PreviewSource::Note(_) => Some(NOTE_HEARD.to_string()),
        PreviewSource::Pattern(heard) => Some(heard.pattern.clone()),
        _ => None,
    }
}

/// Whether the fly-out of the Chord dialog is open.
fn has_flyout(session: &SetSession) -> bool {
    matches!(session.dialog(), Some(OpenDialog::Chord(chord)) if chord.picker().has_flyout())
}

/// The Keyswitch Map open.
fn map(session: &SetSession) -> Option<&KeyswitchMap> {
    match session.dialog()? {
        OpenDialog::KeyswitchMap(map) => Some(map),
        _ => None,
    }
}
