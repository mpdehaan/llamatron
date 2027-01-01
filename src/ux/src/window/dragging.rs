// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A press of the main button until it is let go. Let go where it was pressed, it is a click: on the sidebar's row it
//! shows the row's page. Moved off what can be dragged, it starts the session's drag of it, each step telling the
//! session the place under the pointer, and let go, the session drops it there; called off, the drag is put back. A note
//! of a pattern moves or stretches with the pointer; any other drag, such as along a gauge, goes to the page.

use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::dragging::{Carried, DragPlace};
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::gesture::GestureOwner;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::open_dialog::DialogSpot;
use llamatron_session::patterns_window::PatternsSpot;

use crate::window::input::{
    UiClickCount, UiDragPhase, UiDragStep, UiPointerButton, UiPointerPress,
};
use crate::window::pattern_mouse::UiNotePress;
use crate::window::targets::{UiTargetId, UiTargetRange};
use crate::window::{KeyRegion, UiPageInput, UiWindow};

/// A press of the main button not yet let go: what it was pressed on, whether the page's cursor was there before it, and
/// whether it has moved.
#[derive(Clone)]
pub struct UiPress {
    origin: UiPressOrigin,
    was_on_cursor: bool,
    has_moved: bool,
}

/// What a press was on.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPressOrigin {
    Page(Focus),
    /// The FX field or the tile of an effect block.
    EffectBlock {
        place: Focus,
        owner: SoundOwner,
        number: usize,
    },
    Sidebar {
        place: Focus,
        mode: SidebarMode,
        name: String,
    },
    /// A tile of the window of the patterns, by its pattern.
    PatternTile(String),
    Note(Box<UiNotePress>),
    /// The whole pattern drawn small over its grid, by how many steps after the first on screen.
    Overview {
        offset: usize,
    },
    GaugeStep,
}

impl UiPressOrigin {
    /// Whether what was pressed can be dragged.
    pub(crate) fn can_carry(&self) -> bool {
        self.carried().is_some()
    }

    /// What a drag of what was pressed moves; none for what cannot be dragged. The session drags a cell of Arrange only
    /// where it has a clip, and a row of a page's list only on a clip's Patterns.
    fn carried(&self) -> Option<Carried> {
        match self {
            &UiPressOrigin::Page(Focus::SceneHeader(id)) => Some(Carried::Scene(id)),
            &UiPressOrigin::Page(Focus::TrackHeader(track)) => Some(Carried::Track(track)),
            &UiPressOrigin::Page(Focus::Clip { track, scene }) => {
                Some(Carried::Clip { track, scene })
            }
            UiPressOrigin::Page(Focus::Row(row)) => Some(Carried::Row(row.clone())),
            UiPressOrigin::EffectBlock { owner, number, .. } => {
                Some(Carried::EffectBlock { owner: owner.clone(), number: *number })
            }
            UiPressOrigin::Sidebar { mode, name, .. } => {
                let is_named_by_places = matches!(mode, SidebarMode::Grooves | SidebarMode::Scales);
                is_named_by_places.then(|| Carried::Item { mode: *mode, name: name.clone() })
            }
            UiPressOrigin::PatternTile(name) => {
                Some(Carried::Item { mode: SidebarMode::Patterns, name: name.clone() })
            }
            UiPressOrigin::Page(_)
            | UiPressOrigin::Note(_)
            | UiPressOrigin::Overview { .. }
            | UiPressOrigin::GaugeStep => None,
        }
    }
}

/// What a target clicked once showed as it was clicked: the target, the page, how many things were open one over
/// another over it, and the place of the page the target stood for, none where it stood for none, as a drawing of the
/// steps the cursor was not in.
#[derive(Clone, PartialEq)]
pub struct UiClickedPlace {
    target: UiTargetId,
    address: PageAddress,
    subwindows: usize,
    place: Option<Focus>,
}

impl UiWindow {
    /// Whether a press is the second of two clicks whose first acted: opening something over what was shown, which is
    /// then under the pointer; or, on a place of the page, showing another page or
    /// putting something else in the place, as a `+` of Arrange adds a track where the `+` stood. It is let be, so that
    /// two clicks do what ENTER does. A first click is noted.
    pub(crate) fn is_second_click_let_be(&mut self, press: &UiPointerPress) -> bool {
        let shown = UiClickedPlace {
            target: press.target,
            address: self.page_address().clone(),
            subwindows: self.subwindows(),
            place: self.page_place(press.target),
        };
        let first = std::mem::take(&mut self.first_click);
        if press.clicks == UiClickCount::Single {
            self.first_click = Some(shown);
            return false;
        }
        first.is_some_and(|first| {
            let has_opened = first.subwindows < shown.subwindows;
            let is_same_target = first.target == press.target;
            has_opened || (is_same_target && first.place.is_some() && first != shown)
        })
    }

    /// The pattern of the tile of the window of the patterns that a single press of the main button is on.
    pub(crate) fn pressed_tile(&self, press: &UiPointerPress) -> Option<String> {
        if press.button != UiPointerButton::Main {
            return None;
        }
        let Some(DialogSpot::Patterns(PatternsSpot::Pattern(tile))) = self.dialog_spot(press)
        else {
            return None;
        };
        let shown = self.session.patterns_window()?.shown(&self.session.document);
        shown.names().get(tile).cloned()
    }

    /// What a press on a place of the page is on.
    pub(crate) fn page_origin(&self, place: Focus) -> UiPressOrigin {
        let (scope, visit) = (self.session.document.scope(), self.session.navigation.trail().top());
        match visit.effect_block_from(scope, &place) {
            Some((owner, number)) => UiPressOrigin::EffectBlock { place, owner, number },
            None => UiPressOrigin::Page(place),
        }
    }

    /// A press on a place of the page or a row of the sidebar begins, before the press moves the cursor or the keys.
    pub(crate) fn begin_press(&mut self, origin: UiPressOrigin) {
        let is_on_page = self.session.navigation.region() == KeyRegion::Page;
        let cursor = self.page_cursor_place().filter(|_| is_on_page);
        let was_on_cursor =
            matches!(&origin, UiPressOrigin::Page(place) if cursor.as_ref() == Some(place));
        self.press = Some(UiPress { origin, was_on_cursor, has_moved: false });
    }

    /// A step of a drag: a press on something that can be dragged goes to the session's drag; a note of the piano roll
    /// moves or stretches with the pointer, staying where it is let go; a drag of anything else goes to the page; unmoved
    /// and let go, it is a click let go; called off, nothing. What is dragged has moved only once the pointer leaves the
    /// target it was pressed on, so that a click whose pointer moves a little on its row, as a hand clicking quickly
    /// moves it, is still a click. A step with no press before it, such as the letting go of a second click, only ends
    /// the press's undo step and frees the rows of the piano roll, as the end of every press does once its last step is
    /// made.
    pub(crate) fn drag(&mut self, step: &UiDragStep) {
        self.make_drag_step(step);
        if step.phase.ends_press() {
            self.session.end_gesture_of(&GestureOwner::Press);
            self.session.navigation.free_roll_rows();
        }
    }

    /// What a step of a drag does by what was pressed; nothing with no press before it.
    fn make_drag_step(&mut self, step: &UiDragStep) {
        let Some(press) = self.press.as_mut() else {
            return;
        };
        let carried = press.origin.carried();
        let is_moving = matches!(step.phase, UiDragPhase::Start | UiDragPhase::Move);
        let has_left = carried.is_none() || step.over != Some(step.target);
        let had_moved = press.has_moved;
        press.has_moved |= is_moving && has_left;
        let press = press.clone();
        if step.phase.ends_press() {
            self.press = None;
        }
        let has_moved = press.has_moved;
        let is_dragged = has_moved && step.phase != UiDragPhase::Cancel;
        match (&press.origin, carried) {
            (UiPressOrigin::Note(press), _) if is_dragged => self.drag_note(press, step),
            (UiPressOrigin::GaugeStep, _) if is_dragged => self.drag_on_own_editor(step),
            (UiPressOrigin::Overview { offset }, _) if is_dragged => {
                self.drag_on_overview(*offset, step);
            }
            (
                UiPressOrigin::Note(_) | UiPressOrigin::Overview { .. } | UiPressOrigin::GaugeStep,
                _,
            ) => {}
            _ if step.phase == UiDragPhase::End && !has_moved => self.let_go(press),
            (_, Some(carried)) => self.carry(carried, step, has_moved && !had_moved),
            _ if step.phase != UiDragPhase::Cancel => self.drag_on_page(step),
            _ => {}
        }
    }

    /// A step of a drag carrying something: the session's drag of it started once the press has moved off it; the place
    /// of the page under the pointer told the session; let go, dropped there, the window then doing its part of what
    /// the drop changed; called off, put back. Once ESC has put the drag back, its steps do nothing.
    fn carry(&mut self, carried: Carried, step: &UiDragStep, is_starting: bool) {
        if is_starting {
            self.session.start_drag(carried);
        }
        if step.phase == UiDragPhase::Cancel {
            return self.session.cancel_drag();
        }
        let over = step.over.and_then(|over| self.drag_place(over));
        self.session.drag_over(over);
        if step.phase == UiDragPhase::End {
            if let Some(outcome) = self.session.drop_dragged() {
                self.follow_outcome(outcome);
            }
        }
    }

    /// The place that a target stands for: with the window of the patterns open, the group of a row of its list; else the
    /// place of the page, a play button's being the clip or the scene it plays.
    fn drag_place(&self, target: UiTargetId) -> Option<DragPlace> {
        if self.session.patterns_window().is_some() {
            let row = UiTargetRange::PatternListRows.place_of(target)?;
            return self.session.group_of_row(row).map(DragPlace::PatternGroup);
        }
        let page = self.page_place(target).or_else(|| self.play_button_place(target));
        page.map(DragPlace::Page)
    }

    /// A step of a drag on the page, such as along a gauge.
    fn drag_on_page(&mut self, step: &UiDragStep) {
        if let Some(place) = self.page_place(step.target) {
            self.session.navigation.give_keys(KeyRegion::Page);
            self.perform_on_page(&UiPageInput::Drag(place, *step));
        }
    }

    /// A press let go where it began: on the sidebar's row, its page shows; on a place of the page a drag carries from,
    /// the page does what a click there does, then what one does where the cursor was already.
    fn let_go(&mut self, press: UiPress) {
        let can_carry = press.origin.can_carry();
        match press.origin {
            UiPressOrigin::Sidebar { place, .. } => self.browse_sidebar(place),
            UiPressOrigin::Page(place) | UiPressOrigin::EffectBlock { place, .. } if can_carry => {
                self.perform_on_page(&UiPageInput::Click(place.clone(), UiClickCount::Single));
                if press.was_on_cursor {
                    self.perform_on_page(&UiPageInput::ClickOnCursor(place));
                }
            }
            _ => {}
        }
    }
}

/// The page a pressed row of the sidebar shows, by its mode and name.
pub fn sidebar_origin(place: Focus, address: Option<PageAddress>) -> Option<UiPressOrigin> {
    match address? {
        PageAddress::Item { mode, name } => Some(UiPressOrigin::Sidebar { place, mode, name }),
        _ => None,
    }
}
