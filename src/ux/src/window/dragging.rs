// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A press of the main button until it is let go. Let go where it was pressed, it is a click: on the sidebar's row it
//! shows the row's page. Moved, it is a drag: a scene's header dragged onto another scene takes its place, a
//! track's header onto another track of its kind takes its place, and a row of the sidebar's Patterns, Grooves or
//! Scales dragged onto Arrange sets what the place there names of its kind: a pattern on a cell makes a clip of it, or
//! has the cell's clip play it; a groove or a scale sets the Groove or Scale of the clip, scene, track or song the
//! place stands for. While it moves, the cursor stands on the place it would land, drawn as the tracker draws a move.
//! Each drop is one undo step; one refused says why in the status. Any other drag, such as along a gauge, goes to the
//! page.

use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::addresses::addressed::SettingRows;
use llamatron_model::addresses::{ClipRef, SceneRef, SongRef, TrackRef};
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_session::document::clip_slots::ArrangeCell;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_TAKES_NO_ITEM;

use crate::description::sidebar::UiModeId;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::field_edit::refusal_text;
use crate::window::input::{UiClickCount, UiDragPhase, UiDragStep, UiPointerPress};
use crate::window::page_address::UiPageAddress;
use crate::window::pattern_mouse::UiRollPress;
use crate::window::targets::UiTargetId;
use crate::window::{UiKeyRegion, UiPageInput, UiWindow};

/// A press of the main button not yet let go: what it was pressed on, and whether it has moved.
pub struct UiPress {
    origin: UiPressOrigin,
    has_moved: bool,
}

/// What a press was on: a place of the page, a row of the sidebar's list by its mode and name, or a note of the piano
/// roll.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPressOrigin {
    Page(UiCursorPlace),
    Sidebar { place: UiCursorPlace, mode: UiModeId, name: String },
    RollNote(Box<UiRollPress>),
}

impl UiPressOrigin {
    /// Whether a drag of what was pressed carries it to a place of Arrange: a scene's or a track's header, or a row of
    /// a list whose items a place names.
    fn is_carried(&self) -> bool {
        match self {
            UiPressOrigin::Page(place) => {
                matches!(place, UiCursorPlace::SceneHeader(_) | UiCursorPlace::TrackHeader(_))
            }
            UiPressOrigin::Sidebar { mode, .. } => {
                matches!(mode, UiModeId::Patterns | UiModeId::Grooves | UiModeId::Scales)
            }
            UiPressOrigin::RollNote(_) => false,
        }
    }
}

/// What a place of the page clicked once showed as it was clicked: its target, the page, whether something stood open
/// over it, and the place the target stood for.
#[derive(Clone, PartialEq)]
pub struct UiClickedPlace {
    target: UiTargetId,
    address: UiPageAddress,
    has_subwindow: bool,
    place: UiCursorPlace,
}

impl UiWindow {
    /// Whether a press is the second of two clicks on a place of the page whose first acted there, opening something
    /// over the page, showing another page or putting something else in the place, as a `+` of Arrange adds a track
    /// where the `+` stood: it is let be, so that two clicks do what ENTER does. A first click on a place is noted.
    pub(crate) fn is_second_click_let_be(&mut self, press: &UiPointerPress) -> bool {
        let shown = self.page_place(press.target).map(|place| UiClickedPlace {
            target: press.target,
            address: self.page_address().clone(),
            has_subwindow: self.has_subwindow(),
            place,
        });
        let first = std::mem::take(&mut self.first_click);
        if press.clicks == UiClickCount::Single {
            self.first_click = shown;
            return false;
        }
        first.is_some_and(|first| first.target == press.target && Some(first) != shown)
    }

    /// A press on a place of the page or a row of the sidebar begins.
    pub(crate) fn begin_press(&mut self, origin: UiPressOrigin) {
        self.press = Some(UiPress { origin, has_moved: false });
    }

    /// Whether a drag carries something over Arrange now, the cursor drawn where it would land.
    pub(crate) fn is_carrying(&self) -> bool {
        self.press.as_ref().is_some_and(|press| press.has_moved && press.origin.is_carried())
    }

    /// A step of a drag: a press moving carries what it was on, the cursor going where it would land; let go, it drops
    /// it there, or, unmoved, is a click let go; called off, nothing. A note of the piano roll moves or stretches with the
    /// pointer, where it is let go standing. A drag of anything else goes to the page. A step
    /// with no press before it, such as the letting go of a second click, does nothing.
    pub(crate) fn drag(&mut self, step: &UiDragStep) {
        let Some(press) = self.press.as_mut() else {
            return;
        };
        press.has_moved |= matches!(step.phase, UiDragPhase::Start | UiDragPhase::Move);
        let (has_moved, is_carried) = (press.has_moved, press.origin.is_carried());
        let origin = press.origin.clone();
        if matches!(step.phase, UiDragPhase::End | UiDragPhase::Cancel) {
            self.press = None;
        }
        if let UiPressOrigin::RollNote(press) = &origin {
            if has_moved && step.phase != UiDragPhase::Cancel {
                self.drag_roll_note(press, step);
            }
            return;
        }
        match (step.phase, has_moved, is_carried) {
            (UiDragPhase::Cancel, ..) => {}
            (UiDragPhase::End, false, _) => self.let_go(origin),
            (UiDragPhase::End, true, true) => self.drop_carried(&origin, step),
            (_, _, true) => {
                if let Some(landing) = self.landing(&origin, step) {
                    self.trail.top_mut().cursor = Some(landing);
                }
            }
            (_, _, false) => self.drag_on_page(step),
        }
    }

    /// A step of a drag on the page, such as along a gauge.
    fn drag_on_page(&mut self, step: &UiDragStep) {
        if let Some(place) = self.page_place(step.target) {
            self.give_keys(UiKeyRegion::Page);
            self.perform_on_page(&UiPageInput::Drag(place, *step));
        }
    }

    /// A press let go where it began: on the sidebar's row, its page shows.
    fn let_go(&mut self, origin: UiPressOrigin) {
        if let UiPressOrigin::Sidebar { place, .. } = origin {
            self.browse_sidebar(place);
        }
    }

    /// The place of Arrange what is carried would land on under the pointer: a scene's header for a scene, from its
    /// header or a cell of its row; a track's header for a track, from its header or a cell of its column; any place
    /// for a row of the sidebar. None off Arrange.
    fn landing(&self, origin: &UiPressOrigin, step: &UiDragStep) -> Option<UiCursorPlace> {
        let is_on_arrange = *self.page_address() == UiPageAddress::Arrange;
        let over = step.over.filter(|_| is_on_arrange).and_then(|over| self.page_place(over))?;
        match (origin, over) {
            (
                UiPressOrigin::Page(UiCursorPlace::SceneHeader(_)),
                UiCursorPlace::SceneHeader(scene),
            )
            | (
                UiPressOrigin::Page(UiCursorPlace::SceneHeader(_)),
                UiCursorPlace::Clip { scene, .. },
            ) => Some(UiCursorPlace::SceneHeader(scene)),
            (
                UiPressOrigin::Page(UiCursorPlace::TrackHeader(_)),
                UiCursorPlace::TrackHeader(track),
            )
            | (
                UiPressOrigin::Page(UiCursorPlace::TrackHeader(_)),
                UiCursorPlace::Clip { track, .. },
            ) => Some(UiCursorPlace::TrackHeader(track)),
            (UiPressOrigin::Sidebar { .. }, over) => Some(over),
            _ => None,
        }
    }

    /// Drop what a drag carried where it lands, the keys going to the page.
    fn drop_carried(&mut self, origin: &UiPressOrigin, step: &UiDragStep) {
        let Some(landing) = self.landing(origin, step) else {
            return;
        };
        self.give_keys(UiKeyRegion::Page);
        match (origin, &landing) {
            (
                UiPressOrigin::Page(UiCursorPlace::SceneHeader(from)),
                UiCursorPlace::SceneHeader(to),
            ) => {
                let (Some(from), Some(to)) = (self.scene_index(from), self.scene_index(to)) else {
                    return;
                };
                self.session.document.move_scene_to(from, to);
                self.finish_edit(Some(self.scene_header_near(to)));
            }
            (
                UiPressOrigin::Page(UiCursorPlace::TrackHeader(from)),
                UiCursorPlace::TrackHeader(to),
            ) => match self.session.document.move_track_onto(from, to) {
                Ok(()) => self.finish_edit(Some(UiCursorPlace::TrackHeader(from.clone()))),
                Err(refusal) => self.refuse(refusal),
            },
            (UiPressOrigin::Sidebar { mode, name, .. }, _) => self.drop_item(*mode, name, &landing),
            _ => {}
        }
    }

    /// Drop an item of a sidebar's list on a place of Arrange: a pattern on a cell plays there; a groove or a scale
    /// sets the setting of its kind of what the place stands for; refused where the place has nothing of its kind.
    fn drop_item(&mut self, mode: UiModeId, name: &str, place: &UiCursorPlace) {
        self.trail.top_mut().cursor = Some(place.clone());
        let done = match (mode, place) {
            (UiModeId::Patterns, UiCursorPlace::Clip { track, scene }) => {
                let Some(scene) = self.scene_index(scene) else { return };
                self.session.document.drop_pattern(ArrangeCell { scene, track }, name)
            }
            _ => self.set_named_item(mode, name, place),
        };
        match done {
            Ok(()) => self.finish_edit(None),
            Err(refusal) => self.refuse(refusal),
        }
    }

    /// Set what a place names of a list's kind to an item of it, through the setting of the object it stands for;
    /// refused where it names nothing of that kind.
    fn set_named_item(
        &mut self,
        mode: UiModeId,
        name: &str,
        place: &UiCursorPlace,
    ) -> Result<(), String> {
        let section = mode.section().unwrap_or_default();
        let what = SetSection::from_word(section).map(SetSection::shown_name).unwrap_or_default();
        let named_by = self.place_rows(place).and_then(|rows| {
            let setting: SettingId = rows.setting_naming(self.session.document.scope(), section)?;
            Some((rows, setting))
        });
        let Some((rows, setting)) = named_by else {
            return Err(named(MSG_WINDOW_TAKES_NO_ITEM, &[(fill::WHAT, what.into())]));
        };
        let edit = FieldEdit::Choose(Some(name));
        let document = &mut self.session.document;
        document
            .change_set_in(|edited| rows.edit(edited, setting, edit))
            .map_err(|refused| refusal_text(&refused))
    }

    /// The rows of the object a place of Arrange stands for: the song's at the corner, a track's at its header, a
    /// scene's at its header and a clip's at a cell holding one; none elsewhere.
    fn place_rows(&self, place: &UiCursorPlace) -> Option<Box<dyn SettingRows>> {
        let rows: Box<dyn SettingRows> = match place {
            UiCursorPlace::Corner => Box::new(SongRef),
            UiCursorPlace::TrackHeader(track) => Box::new(TrackRef::named(track)),
            UiCursorPlace::SceneHeader(scene) => {
                Box::new(SceneRef { index: self.scene_index(scene)? })
            }
            UiCursorPlace::Clip { track, scene } => {
                let scene = self.scene_index(scene)?;
                self.session.document.song().scenes().get(scene)?.clip_slot(track)?;
                Box::new(ClipRef { scene, track: track.clone() })
            }
            _ => return None,
        };
        Some(rows)
    }
}

/// The page a pressed row of the sidebar shows, by its mode and name.
pub fn sidebar_origin(
    place: UiCursorPlace,
    address: Option<UiPageAddress>,
) -> Option<UiPressOrigin> {
    match address? {
        UiPageAddress::Item { mode, name } => Some(UiPressOrigin::Sidebar { place, mode, name }),
        _ => None,
    }
}
