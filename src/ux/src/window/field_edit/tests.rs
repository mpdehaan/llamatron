// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;
use std::mem::discriminant;

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::objects::track;
use llamatron_session::document::addressed::SharedRows;
use llamatron_session::document::addresses::TrackRef;
use llamatron_session::document::shown_numbers::whole_part;
use llamatron_session::document::sound_tabs::{mixer_pages, SoundRow};
use llamatron_session::set_session::SetSession;
use llamatron_session::testing::fixtures::{self, FIXTURES};
use llamatron_strings::text::labels::MSG_DESCRIPTION_LABEL;
use llamatron_strings::text::messages::{MSG_NOTHING_TO_UNDO, MSG_UNDONE};

use super::*;
use crate::actions::UiActionId;
use crate::description::details::UiColumnDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::keys::constants::{N, Y, Z};
use crate::testing::live_pages::{every_tab, live_addresses, with_every_generator};
use crate::window::input::{
    UiChosenAction, UiClickCount, UiKeyStroke, UiModifiers, UiPointerButton, UiPointerPress,
    UiTextEntry, UiUserInput,
};
use crate::window::targets::UiTargetId;

/// The keys a walk presses, as the web engine names them.
const STEP_UP: &str = "]";
const ENTER: &str = "Enter";
const BACKSPACE: &str = "Backspace";
const DOWN: &str = "ArrowDown";
const UP: &str = "ArrowUp";
const SPACE: &str = " ";
/// A name nothing in a fixture has, and a text typed into a text field.
const NEW_NAME: &str = "Walked";
/// The fewest settings the walk of every live field must meet.
const FEWEST_WALKED: usize = 100;

/// A key as the web engine sends it.
fn key(web: &str) -> UiUserInput {
    UiUserInput::Key(UiKeyStroke {
        key: web.to_string(),
        code: String::new(),
        modifiers: UiModifiers::default(),
        is_held: false,
    })
}

/// A letter pressed with Control held, as Undo's and Redo's keys are.
fn control(letter: &str) -> UiUserInput {
    let modifiers = UiModifiers { control: true, ..UiModifiers::default() };
    UiUserInput::Key(UiKeyStroke {
        key: letter.to_string(),
        code: String::new(),
        modifiers,
        is_held: false,
    })
}

fn press(window: &mut UiWindow, web: &str) {
    window.perform(key(web));
}

/// A field the walk changes: where it is, what it changes and how.
struct UiWalkedField {
    name: UiFieldName,
    rows: SharedRows,
    setting: SettingId,
    control: UiFieldControl,
}

/// The fields of the page shown that change a setting.
fn walked_fields(window: &UiWindow) -> Vec<UiWalkedField> {
    let Some(page) = window.live_page() else { return Vec::new() };
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let fields = columns.flat_map(|column| column.fields.iter().map(move |field| (column, field)));
    // A field is reached by its column's heading and its label, so the first of two alike is the one reached.
    let is_reached = |(column, field): &(&UiColumnDescription, &UiFieldDescription)| {
        page.field(&column.name_of(field)).is_some_and(|reached| reached.target == field.target)
    };
    let walked =
        fields.filter(is_reached).filter_map(|(column, field)| match field.edit.clone()? {
            UiFieldEdit::Setting { rows, setting } => Some(UiWalkedField {
                name: column.name_of(field),
                rows,
                setting,
                control: field.control.clone(),
            }),
            UiFieldEdit::Switch { .. }
            | UiFieldEdit::Name
            | UiFieldEdit::CurrentSong
            | UiFieldEdit::Size
            | UiFieldEdit::KitVoice { .. } => None,
        });
    walked.collect()
}

/// The walk's window on a fixture, and what it reads through the session.
struct UiFieldEditWalk {
    window: UiWindow,
}

impl UiFieldEditWalk {
    fn row(&self, field: &UiWalkedField) -> Option<ResolvedRow> {
        field.rows.row(&self.window.session.document, field.setting)
    }

    fn steps(&self) -> u64 {
        self.window.session.document.undo_step_count()
    }

    fn is_refused(&self) -> bool {
        self.window.notice.is_refusal
    }

    /// The cursor put on a field, as a click on its label would, nothing open over the page.
    fn put_cursor(&mut self, field: &UiWalkedField) {
        self.window.go_back_to_page();
        self.window.trail.top_mut().cursor = Some(UiCursorPlace::Field(field.name.clone()));
    }

    /// Undo every step made since a count, each through the Edit menu's key.
    fn undo_since(&mut self, steps: u64) {
        let made = self.steps() - steps;
        for _ in 0..made {
            self.window.perform(control(Z));
        }
    }

    /// Type a text into the box ENTER opens on a field, and answer YES; false where no box opened.
    fn type_in_box(&mut self, field: &UiWalkedField, text: &str) -> bool {
        self.put_cursor(field);
        press(&mut self.window, ENTER);
        let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &self.window.subwindow
        else {
            self.window.go_back_to_page();
            return false;
        };
        let target = text_box.target;
        self.window.perform(UiUserInput::Text(UiTextEntry { target, text: text.to_string() }));
        press(&mut self.window, ENTER);
        true
    }

    /// A field stepped, cleared, typed into and refused past its limit, each undone, the set back as it was after each,
    /// as the session reads it.
    fn walk(&mut self, field: &UiWalkedField, page: &str) {
        let Some(row) = self.row(field) else { return };
        let before = self.window.session.document.setlist().clone();
        let at = format!("{page}: {}", field.name.label);
        let is_number = row.range.is_some() && row.choices.is_none();
        match &field.control {
            UiFieldControl::Gauge { .. } | UiFieldControl::Stepped if is_number => {
                self.step_number(field, &row, &at);
                self.refuse_past_limit(field, &row, &at);
                self.clear(field, &at);
            }
            UiFieldControl::Choice { .. } => self.choose(field, &at),
            UiFieldControl::Toggle { .. } => self.flip(field, &at),
            UiFieldControl::Typed | UiFieldControl::TextArea(_) if row.control.is_typed() => {
                let steps = self.steps();
                assert!(self.type_in_box(field, NEW_NAME), "{at}: ENTER opens a box");
                let is_stored = self.row(field).is_some_and(|after| after.own != row.own);
                assert!(self.is_refused() || is_stored, "{at}: a typed text is stored or refused");
                self.undo_since(steps);
            }
            _ => {}
        }
        assert!(self.window.session.document.setlist() == &before, "{at}: undo gives the set back");
    }

    /// `]` moves a number one stride, or is refused at its end; undo takes the step back.
    fn step_number(&mut self, field: &UiWalkedField, row: &ResolvedRow, at: &str) {
        let steps = self.steps();
        self.put_cursor(field);
        press(&mut self.window, STEP_UP);
        let after = self.row(field).map(|after| after.own);
        let is_stepped = self.steps() == steps + 1 && after.as_ref() != Some(&row.own);
        assert!(self.is_refused() != is_stepped, "{at}: `]` steps or is refused");
        self.undo_since(steps);
    }

    /// The highest number typed in its box, then `]` past it is refused, lit in the status, and the number kept.
    fn refuse_past_limit(&mut self, field: &UiWalkedField, row: &ResolvedRow, at: &str) {
        let Some((_, highest)) = row.range else { return };
        let steps = self.steps();
        let setlist = self.window.session.document.setlist();
        let typed = numbered(&row.format, highest, setlist).to_string();
        assert!(self.type_in_box(field, &typed), "{at}: ENTER opens a box");
        let at_limit = self.row(field).map(|after| after.own);
        self.put_cursor(field);
        press(&mut self.window, STEP_UP);
        assert!(self.is_refused(), "{at}: `]` past {typed} is refused");
        assert_eq!(self.row(field).map(|after| after.own), at_limit, "{at}: the number is kept");
        self.undo_since(steps);
    }

    /// A number given a value of its own, then `Bksp` leaves it out where its row takes `Bksp`.
    fn clear(&mut self, field: &UiWalkedField, at: &str) {
        let steps = self.steps();
        self.put_cursor(field);
        press(&mut self.window, "1");
        let Some(held) = self.row(field).filter(|held| held.own != PlainValue::Nothing) else {
            self.undo_since(steps);
            return;
        };
        self.put_cursor(field);
        press(&mut self.window, BACKSPACE);
        let after = self.row(field).map(|after| after.own);
        if held.can_clear {
            assert_eq!(after, Some(PlainValue::Nothing), "{at}: `Bksp` leaves it out");
        }
        self.undo_since(steps);
    }

    /// `]` moves a choice to the next in its picker's order; the picker opened by ENTER stores the row chosen.
    fn choose(&mut self, field: &UiWalkedField, at: &str) {
        let steps = self.steps();
        self.put_cursor(field);
        press(&mut self.window, STEP_UP);
        assert!(self.steps() <= steps + 1, "{at}: a step is one undo step");
        self.undo_since(steps);
        let steps = self.steps();
        self.put_cursor(field);
        press(&mut self.window, ENTER);
        let Some(picker) = self.window.picker.as_ref() else {
            panic!("{at}: ENTER opens the picker");
        };
        let keys = self.row(field).map(|row| picker_of(&row).keys).unwrap_or_default();
        let chosen = (picker.cursor + 1).min(keys.len().saturating_sub(1));
        let key = keys.get(chosen).cloned().flatten();
        press(&mut self.window, DOWN);
        press(&mut self.window, ENTER);
        let Some(row) = self.row(field) else { return };
        let is_chosen = row.own == PlainValue::Nothing || row.own.choice_key() == key;
        assert!(
            is_chosen || self.is_refused(),
            "{at}: the picker stores {key:?}, not {:?}",
            row.own
        );
        self.undo_since(steps);
    }

    /// ENTER flips a switch, as one undo step.
    fn flip(&mut self, field: &UiWalkedField, at: &str) {
        let steps = self.steps();
        self.put_cursor(field);
        press(&mut self.window, ENTER);
        assert!(self.steps() == steps + 1 || self.is_refused(), "{at}: ENTER flips the switch");
        self.undo_since(steps);
    }
}

impl UiWindow {
    /// Close any subwindow, back to the page.
    fn go_back_to_page(&mut self) {
        if self.has_subwindow() {
            self.go_back();
        }
    }
}

/// Every field of every kind of page drawn from the set (a track's both sides, the Mixers page and a named generator's
/// page of every kind among them), on every tab, on every fixture, is stepped, typed into,
/// cleared, refused past its limit, picked or flipped as its kind takes, and each change is undone, the set as it was
/// after each. A setting met again on another page of the same kind, such as a second track's Mute, is walked once.
#[test]
fn every_live_field_steps_types_clears_and_refuses_and_undo_gives_the_set_back() {
    let mut walked = BTreeSet::new();
    for fixture in &FIXTURES {
        let document = with_every_generator((fixture.build)());
        let mut walk = UiFieldEditWalk { window: UiWindow::new(SetSession::new(document)) };
        for address in live_addresses(&walk.window.session.document) {
            walk.window.show_arrange();
            assert!(walk.window.open(address.clone()), "{address:?} opens");
            assert!(walk.window.live_page().is_some(), "{address:?} is drawn from the set");
            for title in every_tab(&mut walk.window) {
                let page = format!("{} {address:?} {title:?}", fixture.name);
                let kind = format!("{} {:?} {title:?}", fixture.name, discriminant(&address));
                walk.window.trail.top_mut().tab = title;
                walk.walk_tab(&page, &kind, &mut walked);
            }
        }
    }
    assert!(walked.len() > FEWEST_WALKED, "the walk met {} settings", walked.len());
}

impl UiFieldEditWalk {
    /// Every field of the tab shown whose setting the walk has not met on a page of the same kind; every field but one
    /// of a fixed text, of a page of its own or of several choices changes something.
    fn walk_tab(&mut self, page: &str, kind: &str, walked: &mut BTreeSet<String>) {
        let fields = self.window.live_page().map(|shown| shown.fields().cloned().collect());
        let fixed = |field: &&UiFieldDescription| {
            matches!(
                field.control,
                UiFieldControl::Fixed | UiFieldControl::OwnEditor | UiFieldControl::MultiPicker
            )
        };
        let fields: Vec<UiFieldDescription> = fields.unwrap_or_default();
        let unchanged: Vec<&String> = fields
            .iter()
            .filter(|field| !fixed(field) && field.edit.is_none())
            .map(|field| &field.label)
            .collect();
        assert!(unchanged.is_empty(), "{page}: nothing changes the fields {unchanged:?}");
        for field in walked_fields(&self.window) {
            if walked.insert(format!("{kind} {:?}", field.setting)) {
                self.walk(&field, page);
            }
        }
    }
}

/// Every setting shown as a percentage, on every page drawn from a set with a generator of every kind, a shape's Start
/// and End among them, is drawn as a gauge, and `]` moves its number a twentieth of its range where its setting
/// declares no gauge of its own, or is refused at its end.
#[test]
fn every_percentage_is_a_gauge_that_steps_a_twentieth_of_its_range() {
    let document = with_every_generator((FIXTURES[0].build)());
    let mut walk = UiFieldEditWalk { window: UiWindow::new(SetSession::new(document)) };
    let mut walked = 0;
    for address in live_addresses(&walk.window.session.document) {
        walk.window.show_arrange();
        assert!(walk.window.open(address.clone()), "{address:?} opens");
        for title in every_tab(&mut walk.window) {
            walk.window.trail.top_mut().tab = title.clone();
            let page = format!("{address:?} {title:?}");
            walked += walked_fields(&walk.window)
                .iter()
                .filter(|field| walk.step_percentage(field, &page))
                .count();
        }
    }
    assert!(walked > 0, "the walk met a percentage with no gauge of its own");
}

impl UiFieldEditWalk {
    /// A percentage's field is a gauge, and `]` moves it a twentieth of its range, or is refused at its end; whether
    /// the field was a percentage with no gauge of its own, which the step was tried on.
    fn step_percentage(&mut self, field: &UiWalkedField, page: &str) -> bool {
        let Some(row) = self.row(field).filter(|row| row.format.is_percent()) else {
            return false;
        };
        let at = format!("{page}: {}", field.name.label);
        let is_gauge = matches!(field.control, UiFieldControl::Gauge { .. });
        assert!(is_gauge, "{at}: a percentage is drawn as a gauge");
        let Some((lowest, highest)) = row.range.filter(|_| row.control == ControlKind::Stepped)
        else {
            return false;
        };
        let before = self.shown_number(&row);
        let steps = self.steps();
        self.put_cursor(field);
        press(&mut self.window, STEP_UP);
        let after = self.row(field).and_then(|after| self.shown_number(&after));
        let stride = ((highest - lowest) / PERCENT_STEPS).max(1);
        let moved = after.zip(before).map(|(after, before)| after - before);
        let is_stepped = moved.is_some_and(|moved| (1..=stride).contains(&moved));
        assert!(is_stepped || self.is_refused(), "{at}: `]` moves {before:?} to {after:?}");
        self.undo_since(steps);
        true
    }

    /// A row's number as its field shows it, or as it shows while the object leaves it out.
    fn shown_number(&self, row: &ResolvedRow) -> Option<i64> {
        let unset = row.unset_value.as_ref().and_then(whole_part);
        let held = whole_part(&row.effective).or(unset)?;
        Some(numbered(&row.format, held, self.window.session.document.setlist()))
    }
}

/// The steps of `]` across a percentage's range.
const PERCENT_STEPS: i64 = 20;

/// A track's page on the wizard's song, its Track side's first tab.
fn on_track_page() -> (UiWindow, String) {
    let document =
        fixtures::wizard_song(fixtures::arena_rock(), crate::testing::constants::WIZARD_SEED);
    let track = document.song().track_names()[0].to_string();
    let mut window = UiWindow::new(SetSession::new(document));
    assert!(window.open(UiPageAddress::Track { track: track.clone() }));
    (window, track)
}

/// The field of a label on the page shown.
fn field_named(window: &UiWindow, label: &str) -> UiFieldName {
    let page = window.live_page().expect("a live page");
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let found = columns.into_iter().find_map(|column| {
        column.fields.iter().find(|field| field.label == label).map(|field| column.name_of(field))
    });
    found.expect("the page shows the field")
}

/// A switch flipped is undone and redone by the keys, the status saying what each did, and by the Edit menu.
#[test]
fn undo_and_redo_take_an_edit_back_and_again() {
    let (mut window, name) = on_track_page();
    let held = TrackRef::named(&name);
    let mute = |window: &UiWindow| held.stored_value(&window.session.document, track::MUTE.id());
    let field = field_named(&window, track::MUTE.label());
    window.trail.top_mut().cursor = Some(UiCursorPlace::Field(field));
    let before = mute(&window);
    window.perform(key(SPACE));
    let flipped = mute(&window);
    assert_ne!(flipped, before, "Space flips the switch");
    window.perform(control(Z));
    assert_eq!(mute(&window), before);
    let undone = MSG_UNDONE.split('{').next().unwrap_or_default();
    assert!(window.notice.text.starts_with(undone), "{}", window.notice.text);
    window.perform(control(Y));
    assert_eq!(mute(&window), flipped);
    window.perform(UiUserInput::Action(UiChosenAction { action: UiActionId::Undo }));
    assert_eq!(mute(&window), before);
    window.perform(control(Z));
    assert_eq!(window.notice.text, MSG_NOTHING_TO_UNDO);
}

/// `N` renames the track a page shows: the box holds its name, YES renames it in the song, the page follows it, a name
/// another track has is refused, and undo gives the old name back, the page following.
#[test]
fn n_renames_what_the_page_shows_and_undo_gives_the_name_back() {
    let (mut window, old) = on_track_page();
    let other = window.session.document.song().track_names()[1].to_string();
    let rename = |window: &mut UiWindow, name: &str| {
        press(window, N);
        let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &window.subwindow
        else {
            panic!("N opens a box");
        };
        assert_eq!(text_box.text, old, "the box holds the name");
        let target = text_box.target;
        window.perform(UiUserInput::Text(UiTextEntry { target, text: name.to_string() }));
        press(window, ENTER);
    };
    rename(&mut window, &other);
    assert!(window.notice.is_refusal, "another track's name is refused");
    rename(&mut window, NEW_NAME);
    assert!(window.session.document.song().track_names().contains(&NEW_NAME));
    assert_eq!(window.page_address(), &UiPageAddress::Track { track: NEW_NAME.to_string() });
    window.perform(control(Z));
    assert!(window.session.document.song().track_names().contains(&old.as_str()));
    assert_eq!(window.page_address(), &UiPageAddress::Track { track: old.clone() });
}

/// A drag along a gauge moves it the steps `[` and `]` take, from the value it had where the drag began, one step for
/// each share of the gauge's width the pointer goes, wherever on the gauge the drag starts: a drag a fifth of the
/// width is two `]`, one across the whole width thirteen, never straight to the gauge's end, and with Shift pressed one;
/// each drag is one undo step.
#[test]
fn a_drag_along_a_gauge_moves_it_the_steps_of_its_brackets_from_where_it_stood() {
    let (window, _) = on_track_page();
    let mut walk = UiFieldEditWalk { window };
    let gauge = find_gauge(&mut walk.window);
    let value = |walk: &UiFieldEditWalk| walk.row(&gauge).map(|row| row.effective);
    // At its lowest, as an envelope's Attack of none, the drag starting near the gauge's far end.
    let row = walk.row(&gauge).expect("the gauge's row");
    let (lowest, _) = row.range.expect("the gauge's range");
    let typed = numbered(&row.format, lowest, walk.window.session.document.setlist());
    assert!(walk.type_in_box(&gauge, &typed.to_string()), "ENTER opens the gauge's box");
    let start = value(&walk);
    walk.drag(&gauge, &STILL, UiModifiers::default());
    assert_eq!(value(&walk), start, "a drag that starts anywhere leaves the gauge where it stood");
    let fine = UiModifiers { shift: true, ..UiModifiers::default() };
    for (places, modifiers, brackets) in [
        (A_FIFTH, UiModifiers::default(), A_FIFTHS_STEPS),
        (ACROSS, UiModifiers::default(), ACROSS_STEPS),
        (ACROSS, fine, FINE_ACROSS_STEPS),
    ] {
        let steps = walk.steps();
        walk.drag(&gauge, &places, modifiers);
        assert_eq!(walk.steps(), steps + 1, "one drag, one undo step");
        let dragged = value(&walk);
        walk.undo_since(steps);
        let steps = walk.steps();
        walk.put_cursor(&gauge);
        for _ in 0..brackets {
            press(&mut walk.window, STEP_UP);
        }
        assert_eq!(dragged, value(&walk), "{places:?} moves the gauge as {brackets} `]` do");
        walk.undo_since(steps);
    }
}

/// A double click on a gauge opens the box its value is typed in.
#[test]
fn a_double_click_on_a_gauge_opens_the_box_its_value_is_typed_in() {
    let (window, _) = on_track_page();
    let mut walk = UiFieldEditWalk { window };
    let gauge = find_gauge(&mut walk.window);
    walk.click(&gauge.name, UiClickCount::Double);
    let is_box =
        matches!(walk.window.subwindow, UiSubwindowDescription::Open { text_box: Some(_), .. });
    assert!(is_box, "a double click opens the box");
}

/// A click on a switch's field puts the cursor on it and leaves the switch as it was; a click on its square, which
/// follows with the page's Toggle, flips it, as Space and ENTER do.
#[test]
fn a_click_on_a_switchs_square_flips_it_and_on_its_field_moves_the_cursor_there() {
    let (window, name) = on_track_page();
    let mut walk = UiFieldEditWalk { window };
    let track_ref = TrackRef::named(&name);
    let mute = |walk: &UiFieldEditWalk| {
        track_ref.stored_value(&walk.window.session.document, track::MUTE.id())
    };
    let field = field_named(&walk.window, track::MUTE.label());
    let before = mute(&walk);
    walk.click(&field, UiClickCount::Single);
    assert_eq!(mute(&walk), before, "a click on the field leaves the switch");
    assert_eq!(walk.window.trail.top().cursor, Some(UiCursorPlace::Field(field.clone())));
    walk.window.perform(UiUserInput::Action(UiChosenAction { action: UiActionId::Toggle }));
    assert_ne!(mute(&walk), before, "the square's Toggle flips the switch");
}

/// A drag's places along a gauge's width, a place a step of the drag: one that stays where it starts, near the
/// gauge's end; one a fifth of the width; and one across the whole width.
const STILL: [f64; 4] = [0.9, 0.9, 0.9, 0.9];
const A_FIFTH: [f64; 4] = [0.5, 0.6, 0.65, 0.7];
const ACROSS: [f64; 4] = [0.0, 0.5, 1.0, 1.0];
/// The steps of `]` each drag moves: a fifth of the width, the whole width, and the whole width with Shift.
const A_FIFTHS_STEPS: usize = 2;
const ACROSS_STEPS: usize = 13;
const FINE_ACROSS_STEPS: usize = 1;
/// The range a gauge's drag is tried on: more than the steps of the longest drag.
const LONG_RANGE: i64 = 100;

impl UiFieldEditWalk {
    /// The target a field of the page shown is clicked or dragged by.
    fn target(&self, name: &UiFieldName) -> UiTargetId {
        let page = self.window.live_page().expect("a live page");
        let place = UiCursorPlace::Field(name.clone());
        UiTargetTable::of(page.places()).target(&place).expect("the field shows")
    }

    /// A field clicked with the main button, once or twice.
    fn click(&mut self, name: &UiFieldName, clicks: UiClickCount) {
        let target = self.target(name);
        let button = UiPointerButton::Main;
        let modifiers = UiModifiers::default();
        self.window.perform(UiUserInput::Pointer(UiPointerPress {
            target,
            button,
            clicks,
            modifiers,
        }));
    }

    /// A drag along a gauge through its places, one a step: started, moved and let go.
    fn drag(&mut self, field: &UiWalkedField, places: &[f64], modifiers: UiModifiers) {
        let phases = [UiDragPhase::Start, UiDragPhase::Move, UiDragPhase::Move, UiDragPhase::End];
        for (phase, place) in phases.into_iter().zip(places) {
            let target = self.target(&field.name);
            let step =
                UiDragStep { target, phase, fraction: *place, rows: 0, over: None, modifiers };
            self.window.perform(UiUserInput::Drag(step));
        }
    }
}

/// The first gauge of a long range on any page drawn from the set, on any of its tabs, that page and tab shown.
fn find_gauge(window: &mut UiWindow) -> UiWalkedField {
    for address in live_addresses(&window.session.document) {
        window.show_arrange();
        window.open(address);
        let tabs = window.live_page().map(|page| page.tabs).unwrap_or_default();
        for tab in tabs {
            window.trail.top_mut().tab = Some(tab.title);
            let document = &window.session.document;
            let is_long = |field: &UiWalkedField| {
                let range = field.rows.row(document, field.setting).and_then(|row| row.range);
                range.is_some_and(|(lowest, highest)| highest - lowest >= LONG_RANGE)
            };
            let is_gauge =
                |field: &UiWalkedField| matches!(field.control, UiFieldControl::Gauge { .. });
            let found =
                walked_fields(window).into_iter().find(|field| is_gauge(field) && is_long(field));
            if let Some(field) = found {
                return field;
            }
        }
    }
    panic!("a page of the set has a gauge of a long range");
}

/// Two lines typed into the set's Description.
const TWO_LINES: &str = "A set for the walk.\nIts second line.";

/// The File page's Description is an area of text of the size its setting declares: ENTER opens a box of that same
/// area, and the lines typed into it are stored and shown whole on the page, one undo step.
#[test]
fn the_sets_description_is_an_area_typed_in_on_several_lines() {
    let (mut window, _) = on_track_page();
    assert!(window.open(UiPageAddress::SetFile));
    let field = field_named(&window, MSG_DESCRIPTION_LABEL);
    let page = window.live_page().expect("the File page is live");
    let shown = page.field(&field).expect("the page shows Description");
    let UiFieldControl::TextArea(area) = shown.control else {
        panic!("Description is drawn as {:?}", shown.control);
    };
    let declared =
        shown.edit.as_ref().and_then(|edit| window.field_row(edit)).map(|row| row.control);
    let Some(ControlKind::TextArea(own)) = declared else { panic!("declared as {declared:?}") };
    assert_eq!((area.rows, area.columns), (own.rows, own.columns), "the size is the setting's");
    window.trail.top_mut().cursor = Some(UiCursorPlace::Field(field.clone()));
    press(&mut window, ENTER);
    let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &window.subwindow else {
        panic!("ENTER opens no box: {:?}", window.subwindow);
    };
    assert_eq!(text_box.area, Some(area), "the box is the field's area");
    let target = text_box.target;
    window.perform(UiUserInput::Text(UiTextEntry { target, text: TWO_LINES.to_string() }));
    press(&mut window, ENTER);
    let page = window.live_page().expect("the File page is live");
    let value = page.field(&field).map(|shown| shown.value_text.clone());
    assert_eq!(value.as_deref(), Some(TWO_LINES), "both lines are stored and shown");
    window.perform(control(Z));
    let page = window.live_page().expect("the File page is live");
    let value = page.field(&field).map(|shown| shown.value_text.clone());
    assert_ne!(value.as_deref(), Some(TWO_LINES), "one undo takes the lines back");
}

/// Each effect chosen in a mixer's first effect block, empty at the start, by ENTER on its FX choice and its row in the
/// picker, shows its own settings in the block, on a set other than the tests' own, each of which steps, types, clears
/// and is refused as every field does, undo giving the set back; undo then takes the choice back.
#[test]
fn every_effect_chosen_in_a_mixers_block_shows_its_settings_there_to_edit() {
    let mut walk =
        UiFieldEditWalk { window: UiWindow::new(SetSession::new(fixtures::empty_set())) };
    let document = &walk.window.session.document;
    let pages = mixer_pages(document);
    let tab = pages.first().expect("the song has mixers").mixer_tab(document);
    let block = tab.columns.first().and_then(|column| column.fields.first()).map(|field| field.row);
    let Some(SoundRow::Block { setting: effect, .. }) = block else {
        panic!("a mixer's first column is its first effect block, its FX choice first");
    };
    assert!(walk.window.open(UiPageAddress::Item { mode: UiModeId::Mixers, name: tab.label }));
    let fields = walked_fields(&walk.window);
    let choice = fields.iter().find(|field| field.setting == effect).expect("an FX choice");
    let shown: BTreeSet<String> = fields.iter().map(|field| format!("{:?}", field.name)).collect();
    let row = walk.row(choice).expect("the FX choice's row");
    let (keys, empty) = (picker_of(&row).keys, row.effective.choice_key());
    let mut chosen = 0;
    // Every effect but the empty block the mixer starts with.
    for (at, key) in keys.iter().enumerate().filter(|(_, key)| key.is_some() && **key != empty) {
        let steps = walk.steps();
        walk.put_cursor(choice);
        press(&mut walk.window, ENTER);
        let from = walk.window.picker.as_ref().map_or(0, |picker| picker.cursor);
        let arrow = if at < from { UP } else { DOWN };
        for _ in 0..at.abs_diff(from) {
            press(&mut walk.window, arrow);
        }
        press(&mut walk.window, ENTER);
        let stored = walk.row(choice).and_then(|row| row.own.choice_key());
        assert_eq!(stored.as_ref(), key.as_ref(), "the picker stores {key:?}");
        let is_added = |field: &UiWalkedField| !shown.contains(&format!("{:?}", field.name));
        let added: Vec<UiWalkedField> =
            walked_fields(&walk.window).into_iter().filter(is_added).collect();
        assert!(!added.is_empty(), "{key:?} shows no settings in its block");
        for field in &added {
            walk.walk(field, &format!("{key:?}"));
        }
        walk.undo_since(steps);
        chosen += 1;
    }
    assert!(chosen > 1, "the FX choice offers {keys:?}");
}
