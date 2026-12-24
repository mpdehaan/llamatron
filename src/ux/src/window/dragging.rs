// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A press of the main button until it is let go. Let go where it was pressed, it is a click: on the sidebar's row it
//! shows the row's page. Moved off a scene's or a track's header, a clip, a row of the sidebar's Patterns, Grooves or
//! Scales, a row of a page's list, or an effect block's FX field or tile, it starts the session's drag of what it was
//! pressed on, each step telling the session the place of the page or of the sidebar's list under the pointer, and let
//! go, the session drops it there; called off, the drag is put back. A note of the piano roll moves or stretches with
//! the pointer; any other drag, such as along a gauge, goes to the page.

use llamatron_document::history::GestureStart;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::dragging::{Carried, DragPlace};
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;

use crate::window::input::{UiClickCount, UiDragPhase, UiDragStep, UiPointerPress};
use crate::window::pattern_mouse::UiRollPress;
use crate::window::targets::UiTargetId;
use crate::window::{KeyRegion, UiPageInput, UiWindow};

/// A press of the main button not yet let go: what it was pressed on, and whether it has moved.
pub struct UiPress {
    origin: UiPressOrigin,
    has_moved: bool,
}

/// What a press was on: a place of the page, the FX field or the tile of an effect block, a row of the sidebar's list by
/// its mode and name, a note of the piano roll, the whole pattern drawn small over the roll, by how many steps after the
/// first on screen, or a gauge's step, of a setting's own editor or of a pattern's Degree gauge, by where the press's
/// undo step began.
#[derive(Clone, Debug, PartialEq)]
pub enum UiPressOrigin {
    Page(Focus),
    EffectBlock { place: Focus, owner: SoundOwner, number: usize },
    Sidebar { place: Focus, mode: SidebarMode, name: String },
    RollNote(Box<UiRollPress>),
    Overview { offset: usize },
    GaugeStep(GestureStart),
}

impl UiPressOrigin {
    /// Whether what was pressed can be dragged.
    pub(crate) fn can_carry(&self) -> bool {
        self.carried().is_some()
    }

    /// What a drag of what was pressed moves: a scene or a track by its header, a cell of Arrange, which the session
    /// drags only where it has a clip, a row of the sidebar's list whose items a place names, a row of a page's list,
    /// which it drags only on a clip's Patterns, an item of a tab, which it drags only among a pending object's, or an
    /// effect block by its FX field; none for anything else.
    fn carried(&self) -> Option<Carried> {
        match self {
            &UiPressOrigin::Page(Focus::SceneHeader(id)) => Some(Carried::Scene(id)),
            &UiPressOrigin::Page(Focus::TrackHeader { track, .. }) => Some(Carried::Track(track)),
            &UiPressOrigin::Page(Focus::Clip { track, scene }) => {
                Some(Carried::Clip { track, scene })
            }
            UiPressOrigin::Page(Focus::Row(row)) => Some(Carried::Row(row.clone())),
            UiPressOrigin::Page(Focus::Field(FieldId::Item(item))) => {
                Some(Carried::TabItem(item.clone()))
            }
            UiPressOrigin::EffectBlock { place, owner, number } => Some(Carried::EffectBlock {
                owner: owner.clone(),
                number: *number,
                from: place.clone(),
            }),
            UiPressOrigin::Sidebar { mode, name, .. } => {
                let is_named_by_places = matches!(
                    mode,
                    SidebarMode::Patterns | SidebarMode::Grooves | SidebarMode::Scales
                );
                is_named_by_places.then(|| Carried::Item { mode: *mode, name: name.clone() })
            }
            UiPressOrigin::Page(_)
            | UiPressOrigin::RollNote(_)
            | UiPressOrigin::Overview { .. }
            | UiPressOrigin::GaugeStep(_) => None,
        }
    }
}

/// What a target clicked once showed as it was clicked: the target, the page, whether something stood open over it,
/// and the place of the page the target stood for, none where it stood for none, as a drawing of the steps the cursor
/// was not in.
#[derive(Clone, PartialEq)]
pub struct UiClickedPlace {
    target: UiTargetId,
    address: PageAddress,
    has_subwindow: bool,
    place: Option<Focus>,
}

impl UiWindow {
    /// Whether a press is the second of two clicks on a target whose first acted there: opening something over the
    /// page, as a row of choices' cell opens its picker under it; or, on a place of the page, showing another page or
    /// putting something else in the place, as a `+` of Arrange adds a track where the `+` stood. It is let be, so that
    /// two clicks do what ENTER does. A first click is noted.
    pub(crate) fn is_second_click_let_be(&mut self, press: &UiPointerPress) -> bool {
        let shown = UiClickedPlace {
            target: press.target,
            address: self.page_address().clone(),
            has_subwindow: self.has_subwindow(),
            place: self.page_place(press.target),
        };
        let first = std::mem::take(&mut self.first_click);
        if press.clicks == UiClickCount::Single {
            self.first_click = Some(shown);
            return false;
        }
        first.is_some_and(|first| {
            let has_opened = !first.has_subwindow && shown.has_subwindow;
            let has_acted = first.place.is_some() && first != shown;
            first.target == press.target && (has_opened || has_acted)
        })
    }

    /// What a press on a place of the page is on.
    pub(crate) fn page_origin(&self, place: Focus) -> UiPressOrigin {
        let (scope, visit) = (self.session.document.scope(), self.session.navigation.trail().top());
        match visit.effect_block_from(scope, &place) {
            Some((owner, number)) => UiPressOrigin::EffectBlock { place, owner, number },
            None => UiPressOrigin::Page(place),
        }
    }

    /// A press on a place of the page or a row of the sidebar begins.
    pub(crate) fn begin_press(&mut self, origin: UiPressOrigin) {
        self.press = Some(UiPress { origin, has_moved: false });
    }

    /// A step of a drag: a press on something a drag carries goes to the session's drag; a note of the piano roll moves
    /// or stretches with the pointer, where it is let go standing; a drag of anything else goes to the page; unmoved and
    /// let go, it is a click let go; called off, nothing. What a drag carries has moved only once the pointer leaves the
    /// target it was pressed on, so that a click whose pointer moves a little on its row, as a hand clicking quickly
    /// moves it, is still a click. A step with no press before it, such as the letting go of a second click, only frees
    /// the rows of the piano roll, as the end of every press does once its last step is made.
    pub(crate) fn drag(&mut self, step: &UiDragStep) {
        self.make_drag_step(step);
        if step.phase.ends_press() {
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
        let (has_moved, origin) = (press.has_moved, press.origin.clone());
        if step.phase.ends_press() {
            self.press = None;
        }
        let is_dragged = has_moved && step.phase != UiDragPhase::Cancel;
        match (&origin, carried) {
            (UiPressOrigin::RollNote(press), _) if is_dragged => self.drag_roll_note(press, step),
            (UiPressOrigin::GaugeStep(gesture), _) if is_dragged => {
                self.drag_on_gauge(*gesture, step);
            }
            (UiPressOrigin::Overview { offset }, _) if is_dragged => {
                self.drag_on_overview(*offset, step);
            }
            (
                UiPressOrigin::RollNote(_)
                | UiPressOrigin::Overview { .. }
                | UiPressOrigin::GaugeStep(_),
                _,
            ) => {}
            _ if step.phase == UiDragPhase::End && !has_moved => self.let_go(origin),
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

    /// The place of the page, a play button's the clip or the scene it plays, or the row or group's heading of the
    /// sidebar's list, a target stands for.
    fn drag_place(&self, target: UiTargetId) -> Option<DragPlace> {
        let page = self.page_place(target).or_else(|| self.play_button_place(target));
        let sidebar = || self.sidebar_place(target).map(DragPlace::Sidebar);
        page.map(DragPlace::Page).or_else(sidebar)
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

    /// A press let go where it began: on the sidebar's row, its page shows; on a place of the page a drag carries from,
    /// the page does what a click there does.
    fn let_go(&mut self, origin: UiPressOrigin) {
        let can_carry = origin.can_carry();
        match origin {
            UiPressOrigin::Sidebar { place, .. } => self.browse_sidebar(place),
            UiPressOrigin::Page(place) | UiPressOrigin::EffectBlock { place, .. } if can_carry => {
                self.perform_on_page(&UiPageInput::Click(place, UiClickCount::Single));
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
