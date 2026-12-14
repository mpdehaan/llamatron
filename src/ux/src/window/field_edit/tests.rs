// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;
use std::mem::discriminant;

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::file::constants::file_format::{SetSectionWords, DRAW_NAMES};
use llamatron_model::objects::track;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_session::document::addressed::SharedRows;
use llamatron_session::document::addresses::TrackRef;
use llamatron_session::document::sound_tabs::{mixer_pages, SoundRow};
use llamatron_session::document::Document;
use llamatron_session::set_session::SetSession;
use llamatron_session::testing::fixtures::{self, FIXTURES};
use llamatron_strings::text::labels::MSG_DESCRIPTION_LABEL;
use llamatron_strings::text::messages::{MSG_NOTHING_TO_UNDO, MSG_UNDONE};

use super::*;
use crate::actions::UiActionId;
use crate::description::details::UiColumnDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::keys::constants::{N, Y, Z};
use crate::window::input::{
    UiChosenAction, UiClickCount, UiKeyStroke, UiModifiers, UiPointerButton, UiPointerPress,
    UiTextEntry, UiUserInput,
};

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

/// Every page drawn from the set a fixture holds: its File page, its song's, each scene's, track's and clip's, each
/// scale's and each draw's, the Mixers page and each named generator's.
fn live_addresses(document: &Document) -> Vec<UiPageAddress> {
    let song = document.song();
    let scenes: Vec<String> =
        (0..song.scenes().len()).map(|index| song.scene_name(index)).collect();
    let tracks: Vec<String> = song.track_names().into_iter().map(str::to_string).collect();
    let mut addresses = vec![
        UiPageAddress::SetFile,
        UiPageAddress::Song { name: document.current_song_name().to_string() },
    ];
    addresses.extend(scenes.iter().map(|scene| UiPageAddress::Scene { scene: scene.clone() }));
    addresses.extend(tracks.iter().map(|track| UiPageAddress::Track { track: track.clone() }));
    for (index, scene) in scenes.iter().enumerate() {
        let held = |track: &&String| song.scenes()[index].clip_slot(track).is_some();
        let clips = tracks.iter().filter(held);
        addresses.extend(
            clips.map(|track| UiPageAddress::Clip { track: track.clone(), scene: scene.clone() }),
        );
    }
    let scales = document.names_of(SetSectionWords::SCALES);
    addresses.extend(
        scales.into_iter().map(|name| UiPageAddress::Item { mode: UiModeId::Scales, name }),
    );
    let draw = |name: &&str| UiPageAddress::Item { mode: UiModeId::Draws, name: name.to_string() };
    addresses.extend(DRAW_NAMES.iter().map(draw));
    // The Mixers page shows every mixer, a tab each, whichever mixer's row opens it.
    let mixers = mixer_pages(document).first().map(|page| page.mixer_tab(document).label);
    addresses.extend(mixers.map(|name| UiPageAddress::Item { mode: UiModeId::Mixers, name }));
    let generator = |(name, _)| UiPageAddress::Item { mode: UiModeId::Generators, name };
    addresses.extend(document.setlist().generators_in_order().into_iter().map(generator));
    addresses
}

/// A fixture with a named generator of every kind added, as the sidebar's Generators adds one.
fn with_every_generator(mut document: Document) -> Document {
    for entry in GENERATOR_REGISTRY {
        let name = format!("{} {NEW_NAME}", entry.name);
        document.add_generator(entry.section, &name).expect("a generator is added");
        document.record_edit();
    }
    document
}

/// A side or a tab of the page shown clicked, as a person's mouse clicks it: the page stays, drawn from the set on that
/// side or tab, never Arrange in its place (a track's Instrument side once closed its page on any set but the captures').
fn click_tab(window: &mut UiWindow, title: &str) {
    let address = window.page_address().clone();
    let page = window.live_page().unwrap_or_else(|| panic!("{address:?} is drawn from the set"));
    let mut labels = page.sides.iter().chain(&page.tabs);
    let label = labels.find(|label| label.title == title).expect("the side or tab is shown");
    window.perform(UiUserInput::Pointer(UiPointerPress {
        target: label.target,
        button: UiPointerButton::Main,
        clicks: UiClickCount::Single,
        modifiers: UiModifiers::default(),
    }));
    let shown = window.live_page().unwrap_or_else(|| panic!("{address:?} on {title} is not drawn"));
    let mut labels = shown.sides.iter().chain(&shown.tabs);
    let is_chosen = labels.any(|label| label.title == title && label.is_chosen);
    assert!(*window.page_address() == address && is_chosen, "{address:?}: {title} closes the page");
}

/// Every tab of the page shown, on each of its sides, each side and tab clicked in turn as a person does, by its
/// title; one of None for a page of no tabs.
fn every_tab(window: &mut UiWindow) -> Vec<Option<String>> {
    let sides = window.live_page().map(|page| page.sides).unwrap_or_default();
    let sides: Vec<Option<String>> = match sides.is_empty() {
        true => vec![None],
        false => sides.into_iter().map(|side| Some(side.title)).collect(),
    };
    let mut titles = Vec::new();
    for side in sides {
        if let Some(side) = &side {
            click_tab(window, side);
        }
        let tabs = window.live_page().map(|page| page.tabs).unwrap_or_default();
        for tab in tabs {
            click_tab(window, &tab.title);
            titles.push(Some(tab.title));
        }
    }
    if titles.is_empty() {
        titles.push(None);
    }
    titles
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
            UiFieldEdit::Switch { .. } | UiFieldEdit::Name => None,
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

    /// The highest number typed in its box, then `]` past it is refused, lit in the info bar, and the number kept.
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

/// A switch flipped is undone and redone by the keys, the info bar saying what each did, and by the Edit menu.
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

/// A drag along a gauge is one undo step however many moves it makes, and with Shift held it moves a tenth as far as
/// the pointer.
#[test]
fn a_drag_along_a_gauge_is_one_undo_step_and_shift_makes_it_fine() {
    let (mut window, _) = on_track_page();
    let gauge = find_gauge(&mut window);
    let target = |window: &UiWindow| {
        let page = window.live_page().expect("a live page");
        UiTargetTable::of(page.places())
            .target(&UiCursorPlace::Field(gauge.clone()))
            .expect("the gauge")
    };
    let fraction =
        |window: &UiWindow| match window.live_page().and_then(|page| page.field(&gauge).cloned()) {
            Some(UiFieldDescription {
                control: UiFieldControl::Gauge { fraction, .. }, ..
            }) => fraction,
            _ => panic!("the gauge shows"),
        };
    let drag = |window: &mut UiWindow, places: &[f64], modifiers: UiModifiers| {
        let phases = [UiDragPhase::Start, UiDragPhase::Move, UiDragPhase::Move, UiDragPhase::End];
        for (phase, place) in phases.into_iter().zip(places) {
            let step = UiDragStep {
                target: target(window),
                phase,
                fraction: *place,
                rows: 0,
                over: None,
                modifiers,
            };
            window.perform(UiUserInput::Drag(step));
        }
    };
    let steps = window.session.document.undo_step_count();
    drag(&mut window, &TO_THE_MIDDLE, UiModifiers::default());
    assert_eq!(window.session.document.undo_step_count(), steps + 1, "one drag, one undo step");
    let dragged = fraction(&window);
    assert!(
        (dragged - MIDDLE).abs() < f64::EPSILON,
        "the gauge stands where the pointer let go: {dragged}"
    );
    // The pointer goes the gauge's whole width; without Shift the gauge would go to its end.
    drag(&mut window, &ACROSS, UiModifiers { shift: true, ..UiModifiers::default() });
    let fine = fraction(&window);
    let is_fine = fine > dragged && fine <= dragged + FINE_MOST;
    assert!(is_fine, "Shift moves it a tenth as far, to the nearest step: {dragged} to {fine}");
}

/// The span a fine drag needs, so that a tenth of the pointer crossing the gauge still reaches a step, and the most
/// that drag moves the gauge: a step of that span.
const FINE_SPAN: i64 = 6;
const FINE_MOST: f64 = 1.0 / FINE_SPAN as f64;
/// A drag's places along the gauge, a place a step: one from its start to its middle, and one across its whole width.
const MIDDLE: f64 = 0.5;
const TO_THE_MIDDLE: [f64; 4] = [0.0, 0.2, 0.4, MIDDLE];
const ACROSS: [f64; 4] = [0.0, MIDDLE, 1.0, 1.0];

/// The first gauge of a long range on any page drawn from the set, on any of its tabs, that page and tab shown.
fn find_gauge(window: &mut UiWindow) -> UiFieldName {
    for address in live_addresses(&window.session.document) {
        window.show_arrange();
        window.open(address);
        let tabs = window.live_page().map(|page| page.tabs).unwrap_or_default();
        for tab in tabs {
            window.trail.top_mut().tab = Some(tab.title);
            let document = &window.session.document;
            let is_long = |field: &UiWalkedField| {
                let range = field.rows.row(document, field.setting).and_then(|row| row.range);
                range.is_some_and(|(lowest, highest)| highest - lowest >= FINE_SPAN)
            };
            let is_gauge =
                |field: &UiWalkedField| matches!(field.control, UiFieldControl::Gauge { .. });
            let found =
                walked_fields(window).into_iter().find(|field| is_gauge(field) && is_long(field));
            if let Some(field) = found {
                return field.name;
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
/// picker, shows its own settings in the block, on a set other than the captures', each of which steps, types, clears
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
