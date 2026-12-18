// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A press of the main button until it is let go. Let go where it was pressed, it is a click: on the sidebar's row it
//! shows the row's page. Moved, it is a drag: a scene's header dragged onto another scene takes its place, a
//! track's header onto another track of its kind takes its place, and a row of the sidebar's Patterns, Grooves or
//! Scales dragged onto Arrange sets what the place there names of its kind: a pattern on a cell makes a clip of it, or
//! has the cell's clip play it; a groove or a scale sets the Groove or Scale of the clip, scene, track or song the
//! place stands for. While it moves, the cursor stands on the place it would land.
//! Each drop is one undo step; one refused says why in the status. Any other drag, such as along a gauge, goes to the
//! page.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::GestureStart;
use llamatron_model::addresses::addressed::{SettingRows as _, SharedRows};
use llamatron_model::addresses::listed_item::MOVE;
use llamatron_model::addresses::{ClipRef, SceneRef, SongRef, TrackRef};
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::song::clip_patterns::DROP_PATTERN;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_TAKES_NO_ITEM;

use crate::description::details::UiFieldSubject;
use crate::window::arrange_edits::listed_item_of;
use crate::window::input::{UiClickCount, UiDragPhase, UiDragStep, UiPointerPress};
use crate::window::pattern_mouse::UiRollPress;
use crate::window::targets::UiTargetId;
use crate::window::{KeyRegion, UiPageInput, UiWindow};

/// A press of the main button not yet let go: what it was pressed on, and whether it has moved.
pub struct UiPress {
    origin: UiPressOrigin,
    has_moved: bool,
}

/// What a press was on: a place of the page, a row of the sidebar's list by its mode and name, a note of the piano
/// roll, or a gauge's step, of a setting's own editor or of a pattern's Degree gauge, by where the press's undo step
/// began.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPressOrigin {
    Page(Focus),
    Sidebar { place: Focus, mode: SidebarMode, name: String },
    RollNote(Box<UiRollPress>),
    GaugeStep(GestureStart),
}

impl UiPressOrigin {
    /// Whether a drag of what was pressed carries it to a place of Arrange: a scene's or a track's header, or a row of
    /// a list whose items a place names.
    fn is_carried(&self) -> bool {
        match self {
            UiPressOrigin::Page(place) => {
                matches!(place, Focus::SceneHeader(_) | Focus::TrackHeader(_))
            }
            UiPressOrigin::Sidebar { mode, .. } => {
                matches!(mode, SidebarMode::Patterns | SidebarMode::Grooves | SidebarMode::Scales)
            }
            UiPressOrigin::RollNote(_) | UiPressOrigin::GaugeStep(_) => false,
        }
    }
}

/// What a place of the page clicked once showed as it was clicked: its target, the page, whether something stood open
/// over it, and the place the target stood for.
#[derive(Clone, PartialEq)]
pub struct UiClickedPlace {
    target: UiTargetId,
    address: PageAddress,
    has_subwindow: bool,
    place: Focus,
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
    /// it there, or, unmoved, is a click let go; called off, nothing. What a drag carries has moved only once the
    /// pointer leaves the target it was pressed on, so that a click whose pointer moves a little on its row, as a hand
    /// clicking quickly moves it, is still a click. A note of the piano roll moves or stretches with the pointer, where
    /// it is let go standing. A drag of anything else goes to the page. A step with no press before it, such as the
    /// letting go of a second click, does nothing.
    pub(crate) fn drag(&mut self, step: &UiDragStep) {
        let Some(press) = self.press.as_mut() else {
            return;
        };
        let is_moving = matches!(step.phase, UiDragPhase::Start | UiDragPhase::Move);
        let has_left = !press.origin.is_carried() || step.over != Some(step.target);
        press.has_moved |= is_moving && has_left;
        let (has_moved, is_carried) = (press.has_moved, press.origin.is_carried());
        let origin = press.origin.clone();
        if matches!(step.phase, UiDragPhase::End | UiDragPhase::Cancel) {
            self.press = None;
        }
        let is_dragged = has_moved && step.phase != UiDragPhase::Cancel;
        match &origin {
            UiPressOrigin::RollNote(press) if is_dragged => {
                return self.drag_roll_note(press, step)
            }
            UiPressOrigin::GaugeStep(gesture) if is_dragged => {
                return self.drag_on_gauge(*gesture, step)
            }
            UiPressOrigin::RollNote(_) | UiPressOrigin::GaugeStep(_) => return,
            _ => {}
        }
        match (step.phase, has_moved, is_carried) {
            (UiDragPhase::Cancel, ..) => {}
            (UiDragPhase::End, false, _) => self.let_go(origin),
            (UiDragPhase::End, true, true) => self.drop_carried(&origin, step),
            (_, _, true) => {
                if let Some(landing) = self.landing(&origin, step) {
                    self.session.navigation.trail_mut().top_mut().cursor = Some(landing);
                }
            }
            (_, _, false) => self.drag_on_page(step),
        }
        if is_carried && self.press.is_none() {
            self.leave_drop_place();
        }
    }

    /// Once a carry ends, the cursor off a place only a drag lands on, onto the place the keys reach in its stead.
    fn leave_drop_place(&mut self) {
        let top = self.session.navigation.trail_mut().top_mut();
        top.cursor = top.cursor.as_ref().map(Focus::cursor_place);
    }

    /// A step of a drag on the page, such as along a gauge.
    fn drag_on_page(&mut self, step: &UiDragStep) {
        if let Some(place) = self.page_place(step.target) {
            self.session.navigation.give_keys(KeyRegion::Page);
            self.perform_on_page(&UiPageInput::Drag(place, *step));
        }
    }

    /// A step of a drag begun on a gauge's step: along a setting's own editor's gauge where one is on top, else along a
    /// pattern's Degree gauge.
    fn drag_on_gauge(&mut self, gesture: GestureStart, step: &UiDragStep) {
        match self.own_editor() {
            Some(_) => self.drag_on_own_editor(gesture, step),
            None => self.drag_on_degree_gauge(gesture, step),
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
    fn landing(&self, origin: &UiPressOrigin, step: &UiDragStep) -> Option<Focus> {
        let is_on_arrange = *self.page_address() == PageAddress::Arrange;
        let over = step.over.filter(|_| is_on_arrange).and_then(|over| self.page_place(over))?;
        match (origin, over) {
            (UiPressOrigin::Page(Focus::SceneHeader(_)), Focus::SceneHeader(scene))
            | (UiPressOrigin::Page(Focus::SceneHeader(_)), Focus::Clip { scene, .. }) => {
                Some(Focus::SceneHeader(scene))
            }
            (UiPressOrigin::Page(Focus::TrackHeader(_)), Focus::TrackHeader(track))
            | (UiPressOrigin::Page(Focus::TrackHeader(_)), Focus::Clip { track, .. }) => {
                Some(Focus::TrackHeader(track))
            }
            (UiPressOrigin::Sidebar { .. }, over) => Some(over),
            _ => None,
        }
    }

    /// Drop what a drag carried where it lands, the keys going to the page.
    fn drop_carried(&mut self, origin: &UiPressOrigin, step: &UiDragStep) {
        let Some(landing) = self.landing(origin, step) else {
            return;
        };
        self.session.navigation.give_keys(KeyRegion::Page);
        match origin {
            UiPressOrigin::Page(from) => {
                if let (Some(item), Some(onto)) = (listed_item_of(from), listed_item_of(&landing)) {
                    self.run_operation(&MOVE, Request::new(Target::Moving { item, onto }));
                }
            }
            UiPressOrigin::Sidebar { mode, name, .. } => self.drop_item(*mode, name, &landing),
            UiPressOrigin::RollNote(_) | UiPressOrigin::GaugeStep(_) => {}
        }
    }

    /// Drop an item of a sidebar's list on a place of Arrange: a pattern on a cell, a `+` cell or a cell of the row
    /// that adds a scene plays there; a groove or a scale sets the setting of its kind of what the place stands for;
    /// refused where the place has nothing of its kind.
    fn drop_item(&mut self, mode: SidebarMode, name: &str, place: &Focus) {
        self.session.navigation.trail_mut().top_mut().cursor = Some(place.clone());
        if let (SidebarMode::Patterns, Some(dropped)) = (mode, place.drop_place()) {
            let request = Request {
                target: Target::Dropped(dropped),
                answers: vec![Answer::Name(name.to_string())],
            };
            return self.run_operation(&DROP_PATTERN, request);
        }
        match self.naming_field(mode, place) {
            Ok(field) => self.change_field(&field, FieldEdit::Choose(Some(name))),
            Err(refusal) => self.session.show_refusal(refusal),
        }
    }

    /// The field of the object a place stands for whose setting names an item of a list's kind; refused where the
    /// place names nothing of that kind.
    fn naming_field(&self, mode: SidebarMode, place: &Focus) -> Result<UiFieldSubject, Refused> {
        let section = mode.list().section().unwrap_or_default();
        let named_by = self.place_rows(place).and_then(|rows| {
            let setting: SettingId = rows.setting_naming(self.session.document.scope(), section)?;
            Some(UiFieldSubject::setting(&rows, setting))
        });
        named_by.ok_or_else(|| {
            let what = SetSection::from_word(section).map(SetSection::shown_name);
            let what = what.unwrap_or_default();
            Refused::said(named(MSG_WINDOW_TAKES_NO_ITEM, &[(fill::WHAT, what.into())]))
        })
    }

    /// The rows of the object a place of Arrange stands for: the song's at the corner, a track's at its header, a
    /// scene's at its header and a clip's at a cell holding one; none elsewhere.
    fn place_rows(&self, place: &Focus) -> Option<SharedRows> {
        let rows = match place {
            Focus::Corner => SongRef.shared(),
            &Focus::TrackHeader(id) => TrackRef { id }.shared(),
            &Focus::SceneHeader(scene) => SceneRef { index: self.scene_index(scene)? }.shared(),
            &Focus::Clip { track, scene } => {
                let scene = self.session.document.song().clip_scene(scene, track)?;
                ClipRef { scene, track }.shared()
            }
            _ => return None,
        };
        Some(rows)
    }
}

/// The page a pressed row of the sidebar shows, by its mode and name.
pub fn sidebar_origin(place: Focus, address: Option<PageAddress>) -> Option<UiPressOrigin> {
    match address? {
        PageAddress::Item { mode, name } => Some(UiPressOrigin::Sidebar { place, mode, name }),
        _ => None,
    }
}
