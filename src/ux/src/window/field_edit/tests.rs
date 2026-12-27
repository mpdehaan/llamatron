// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_document::testing::fixtures::{self, FIXTURES};
use llamatron_document::Document;
use llamatron_model::addresses::addressed::{AddressedObject as _, SharedRows};
use llamatron_model::addresses::TrackRef;
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::fields::shown_numbers::{numbered, whole_part};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::generators::chords::EVERY;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::shapes::SWELL;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::objects::scene::settings::{ARTICULATE, DENSITY};
use llamatron_model::objects::{pattern, setlist, track};
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{
    MSG_ACCENT_LABEL, MSG_DEFAULT_WORDS, MSG_DESCRIPTION_LABEL, MSG_DETAILS_TAB,
    MSG_LOWEST_OCTAVE_LABEL, MSG_OVER_SHAPE_PART, MSG_PROTECTED_LABEL, MSG_SPEECH_HEADING,
    MSG_WORDS_LABEL, MSG_WORDS_REMARK,
};
use llamatron_strings::text::marks::MSG_NONE_SHOWN;
use llamatron_strings::text::synths::{MSG_FILTER_TAB, MSG_OSCILLATORS_TAB};

use super::*;
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::{REDO_KEY, TEST_TRACK, UNDO_KEY, WINDOW_TESTS_FOLDER};
use crate::testing::live_pages::{
    every_tab, live_addresses, reader_on_generator, reader_on_progression, with_every_generator,
};
use crate::testing::{
    click_on, gauge_drag_inputs, key_stroke, press_keys, UiDescriptionReader, UiReaderOpening,
};
use crate::window::input::{
    UiChosenAction, UiChosenPath, UiClickCount, UiModifiers, UiTextEntry, UiUserInput,
};
use crate::window::targets::{UiTargetId, UiTargetTable};

/// The keys this file presses, each by what it does here.
const RENAME_KEY: Key = Key::Character('n');

/// The keys a walk presses, as the web engine names them.
const STEP_UP: Key = Key::Character(']');
const ENTER: Key = Key::Enter;
const SPACE: Key = Key::Space;
/// A name nothing in a fixture has, and a text typed into a text field.
const NEW_NAME: &str = "Walked";

/// A key as the web engine sends it.
fn key(key: Key) -> UiUserInput {
    UiUserInput::Key(key_stroke(key))
}

/// A field the walk changes: where it is, what it changes and how.
struct UiWalkedField {
    name: FieldId,
    label: String,
    rows: SharedRows,
    setting: SettingId,
    control: UiFieldControl,
}

/// The fields of the page shown's columns that change a setting.
fn walked_fields(window: &UiWindow) -> Vec<UiWalkedField> {
    let Some(page) = window.live_page() else { return Vec::new() };
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let walked = columns.flat_map(|column| &column.fields).filter_map(|field| {
        let subject = field.subject.as_ref()?;
        let (rows, setting) =
            subject.row().filter(|_| matches!(subject.id, FieldId::Setting { .. }))?;
        Some(UiWalkedField {
            name: subject.id.clone(),
            label: field.label.clone(),
            rows: rows.clone(),
            setting,
            control: field.control.clone(),
        })
    });
    walked.collect()
}

/// The walk's window on a fixture, and what it reads through the session.
struct UiFieldEditWalk {
    window: UiWindow,
}

impl UiFieldEditWalk {
    fn row(&self, field: &UiWalkedField) -> Option<ResolvedRow> {
        field.rows.row(self.window.session.document.scope(), field.setting)
    }

    fn steps(&self) -> u64 {
        self.window.session.document.undo_step_count()
    }

    fn is_refused(&self) -> bool {
        self.window.session.status().is_refusal
    }

    /// The cursor put on a field, as a click on its label would, nothing open over the page.
    fn put_cursor(&mut self, field: &UiWalkedField) {
        self.window.go_back_to_page();
        self.window.session.navigation.trail_mut().top_mut().cursor =
            Some(Focus::Field(field.name.clone()));
    }

    /// Undo every step made since a count, each through the Edit menu's key.
    fn undo_since(&mut self, steps: u64) {
        let made = self.steps() - steps;
        for _ in 0..made {
            self.window.perform(key(UNDO_KEY));
        }
    }

    /// Type a text into the box ENTER opens on a field, and answer YES; false where no box opened.
    fn type_in_box(&mut self, field: &UiWalkedField, text: &str) -> bool {
        self.put_cursor(field);
        press_keys(&mut self.window, &[ENTER]);
        let UiSubwindowDescription::Open { text_box: Some(text_box), .. } =
            &self.window.subwindow()
        else {
            self.window.go_back_to_page();
            return false;
        };
        let target = text_box.target;
        self.window.perform(UiUserInput::Text(UiTextEntry { target, text: text.to_string() }));
        press_keys(&mut self.window, &[ENTER]);
        true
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

/// Every setting shown as a percentage, on every page drawn from a set with a generator of every kind, a shape's Start
/// and End among them, is drawn as a gauge, and `]` moves its number a twentieth of its range where its setting
/// declares no gauge of its own, or leaves it at its end, never refused.
#[test]
fn every_percentage_is_a_gauge_that_steps_a_twentieth_of_its_range() {
    let document = with_every_generator((FIXTURES[0].build)());
    let mut walk = UiFieldEditWalk { window: UiWindow::new(SetSession::new(document)) };
    let mut walked = 0;
    for address in live_addresses(&walk.window.session.document) {
        walk.window.show_arrange();
        assert!(walk.window.open(address.clone()), "{address:?} opens");
        for tab in every_tab(&mut walk.window) {
            walk.window.session.navigation.trail_mut().top_mut().show_tab(tab);
            let page = format!("{address:?} {tab:?}");
            walked += walked_fields(&walk.window)
                .iter()
                .filter(|field| walk.step_percentage(field, &page))
                .count();
        }
    }
    assert!(walked > 0, "the walk met a percentage with no gauge of its own");
}

/// A double click on every number's field, stepped or a gauge, on every page drawn from a set with a generator of every
/// kind, as a person makes it, a click and then a second one, opens the box its value is typed in (2558).
#[test]
fn a_double_click_on_every_number_opens_the_box_its_value_is_typed_in() {
    let document = with_every_generator((FIXTURES[0].build)());
    let mut walk = UiFieldEditWalk { window: UiWindow::new(SetSession::new(document)) };
    let mut failed = Vec::new();
    for address in live_addresses(&walk.window.session.document) {
        walk.window.show_arrange();
        assert!(walk.window.open(address.clone()), "{address:?} opens");
        for tab in every_tab(&mut walk.window) {
            walk.window.session.navigation.trail_mut().top_mut().show_tab(tab);
            let page = format!("{address:?} {tab:?}");
            failed.extend(walk.numbers_a_double_click_leaves_shut(&page));
        }
    }
    assert!(failed.is_empty(), "no box: {failed:#?}");
}

impl UiFieldEditWalk {
    /// The numbers, stepped or gauges, of the tab shown that a double click, a click and then a second one, opens no
    /// box on, each by its page and label.
    fn numbers_a_double_click_leaves_shut(&mut self, page: &str) -> Vec<String> {
        let numbers = walked_fields(&self.window).into_iter().filter(|field| {
            matches!(field.control, UiFieldControl::Stepped | UiFieldControl::Gauge { .. })
        });
        let mut shut = Vec::new();
        for field in numbers.collect::<Vec<_>>() {
            self.window.go_back_to_page();
            self.click(&field.name, UiClickCount::Double);
            let is_box = matches!(
                self.window.subwindow(),
                UiSubwindowDescription::Open { text_box: Some(_), .. }
            );
            if !is_box {
                shut.push(format!("{page} {}", field.label));
            }
        }
        shut
    }
}

impl UiFieldEditWalk {
    /// A percentage's field is a gauge, and `]` moves it a twentieth of its range, or leaves it at its end; whether
    /// the field was a percentage with no gauge of its own, which the step was tried on.
    fn step_percentage(&mut self, field: &UiWalkedField, page: &str) -> bool {
        let Some(row) = self.row(field).filter(|row| row.format.is_percent()) else {
            return false;
        };
        let at = format!("{page}: {}", field.label);
        let is_gauge = matches!(field.control, UiFieldControl::Gauge { .. });
        assert!(is_gauge, "{at}: a percentage is drawn as a gauge");
        let Some((lowest, highest)) = row.range.filter(|_| row.control == ControlKind::Stepped)
        else {
            return false;
        };
        let before = self.shown_number(&row);
        let steps = self.steps();
        self.put_cursor(field);
        press_keys(&mut self.window, &[STEP_UP]);
        let after = self.row(field).and_then(|after| self.shown_number(&after));
        let stride = ((highest - lowest) / PERCENT_STEPS).max(1);
        let moved = after.zip(before).map(|(after, before)| after - before);
        let is_stepped = moved.is_some_and(|moved| (1..=stride).contains(&moved));
        let is_at_end = before == Some(numbered(&row.format, highest));
        let is_kept = is_at_end && moved == Some(0);
        assert!(is_stepped || is_kept, "{at}: `]` moves {before:?} to {after:?}");
        assert!(!self.is_refused(), "{at}: `]` is refused");
        self.undo_since(steps);
        true
    }

    /// A row's number as its field shows it, or as it shows while the object leaves it out.
    fn shown_number(&self, row: &ResolvedRow) -> Option<i64> {
        let unset = row.unset_value.as_ref().and_then(whole_part);
        let held = whole_part(&row.effective).or(unset)?;
        Some(numbered(&row.format, held))
    }
}

/// The steps of `]` across a percentage's range.
const PERCENT_STEPS: i64 = 20;

/// The key that steps a value down.
const STEP_DOWN: Key = Key::Character('[');

/// A Chords' Every in its Progression mode and every shape's Over, on every page drawn from a set with a generator of
/// every kind, a scene's among them, are stepped by `]` through each bar length they offer, in order, and by `[` back through each,
/// Every going round past either end (N.1, 4011) and Over, a gauge, stopping at its ends (3312).
#[test]
fn every_and_over_step_through_the_bar_lengths_they_offer() {
    let lengths = [EVERY.id(), DENSITY.over.id(), SWELL.over.id(), ARTICULATE.over.id()];
    let window = reader_on_progression((FIXTURES[0].build)()).into_window();
    let mut walk = UiFieldEditWalk { window };
    let mut walked = Vec::new();
    for address in live_addresses(&walk.window.session.document) {
        walk.window.show_arrange();
        assert!(walk.window.open(address.clone()), "{address:?} opens");
        for tab in every_tab(&mut walk.window) {
            walk.window.session.navigation.trail_mut().top_mut().show_tab(tab);
            let page = format!("{address:?} {tab:?}");
            walked.extend(walk.step_through_lengths(&lengths, &page));
        }
    }
    for length in lengths {
        assert!(walked.contains(&length), "the walk met {length:?}");
    }
}

impl UiFieldEditWalk {
    /// Every field of the tab shown whose setting is one of the lengths stepped through its choices, and the settings
    /// of those met.
    fn step_through_lengths(&mut self, lengths: &[SettingId], page: &str) -> Vec<SettingId> {
        let mut met = walked_fields(&self.window);
        met.retain(|field| lengths.contains(&field.setting));
        for field in &met {
            self.step_through_choices(field, page);
        }
        met.into_iter().map(|field| field.setting).collect()
    }

    /// The place in its picker a field's value stands at after each of a count of presses of a key on it.
    fn places_stepped(&mut self, field: &UiWalkedField, step: &Key, count: usize) -> Vec<usize> {
        let mut places = Vec::new();
        for _ in 0..count {
            self.put_cursor(field);
            press_keys(&mut self.window, std::slice::from_ref(step));
            places.extend(self.row(field).map(|row| FieldPicker::of(&row).current));
        }
        places
    }

    /// `]` pressed on a field once for each choice of its picker steps through each in order, a field of choices going
    /// round from its last to its first, back to where it stood, and a gauge stopping at its last; `[` as often steps
    /// back through each, going round from the first to the last, or stopping at the first.
    fn step_through_choices(&mut self, field: &UiWalkedField, page: &str) {
        let at = format!("{page}: {}", field.label);
        let steps = self.steps();
        let row = self.row(field).expect("the field's row");
        let picker = FieldPicker::of(&row);
        let count = picker.keys.len();
        assert!(count > 1, "{at} offers bar lengths");
        let (from, last) = (picker.current, count - 1);
        let is_gauge = row.gauge().is_some();
        let up: Vec<usize> = (1..=count)
            .map(|by| if is_gauge { (from + by).min(last) } else { (from + by) % count })
            .collect();
        assert_eq!(
            self.places_stepped(field, &STEP_UP, count),
            up,
            "{at}: `]` steps through each length in order"
        );
        let top = if is_gauge { last } else { from };
        let down: Vec<usize> = (1..=count)
            .map(|by| if is_gauge { top.saturating_sub(by) } else { (count + top - by) % count })
            .collect();
        assert_eq!(
            self.places_stepped(field, &STEP_DOWN, count),
            down,
            "{at}: `[` steps back through each length"
        );
        self.undo_since(steps);
    }
}

/// A track's page on the wizard's song, its Track side's first tab.
fn on_track_page() -> (UiWindow, TrackId) {
    let document =
        fixtures::wizard_song(fixtures::arena_rock(), crate::testing::constants::WIZARD_SEED);
    let track = document.song().track_ids()[0];
    let mut window = UiWindow::new(SetSession::new(document));
    assert!(window.open(PageAddress::Track { track, half: TrackHalf::Track }));
    (window, track)
}

/// The field of a label on the page shown.
fn field_named(window: &UiWindow, label: &str) -> FieldId {
    let page = window.live_page().expect("a live page");
    let found = page.fields().find(|field| field.label == label).and_then(|field| field.id());
    found.cloned().expect("the page shows the field")
}

/// `[` on a number at the lowest of its range leaves it as it was, and leaves the set with no unsaved changes and no
/// undo step (3090 A).
#[test]
fn a_step_that_leaves_a_number_as_it_was_leaves_nothing_unsaved() {
    let (window, _) = on_track_page();
    let mut walk = UiFieldEditWalk { window };
    assert!(!walk.window.session.document.is_dirty(), "the set opens with nothing unsaved");
    let at_lowest = walked_fields(&walk.window).into_iter().find(|field| {
        walk.row(field).is_some_and(|row| {
            matches!((row.effective, row.range), (PlainValue::Whole(held), Some((lowest, _))) if held == lowest)
        })
    });
    let field = at_lowest.expect("a number at the lowest of its range on the track's page");
    let steps = walk.steps();
    walk.put_cursor(&field);
    press_keys(&mut walk.window, &[STEP_DOWN]);
    assert_eq!(walk.steps(), steps, "no undo step");
    assert!(!walk.window.session.document.is_dirty(), "nothing is unsaved");
}

/// A switch flipped is undone and redone by the keys and by the Edit menu, the status saying nothing, nor where there is
/// nothing more to undo.
#[test]
fn undo_and_redo_take_an_edit_back_and_again() {
    let (mut window, id) = on_track_page();
    let held = TrackRef { id };
    let mute =
        |window: &UiWindow| held.stored_value(window.session.document.scope(), track::MUTE.id());
    let field = field_named(&window, track::MUTE.label());
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Field(field));
    let before = mute(&window);
    window.perform(key(SPACE));
    let flipped = mute(&window);
    assert_ne!(flipped, before, "Space flips the switch");
    window.perform(key(UNDO_KEY));
    assert_eq!(mute(&window), before);
    assert_eq!(window.session.status().text, "");
    window.perform(key(REDO_KEY));
    assert_eq!(mute(&window), flipped);
    assert_eq!(window.session.status().text, "");
    window.perform(UiUserInput::Action(UiChosenAction { action: Command::Undo }));
    assert_eq!(mute(&window), before);
    window.perform(key(UNDO_KEY));
    assert_eq!(mute(&window), before);
    assert_eq!(window.session.status().text, "");
}

/// `N` renames the track a page shows: the box holds its name, YES renames it in the song, the page staying on it, a
/// name another track has is taken, and undo gives the old name back.
#[test]
fn n_renames_what_the_page_shows_and_undo_gives_the_name_back() {
    let (mut window, track) = on_track_page();
    let song = |window: &UiWindow| window.session.document.song().clone();
    let old = song(&window).track_own_name(track);
    let other = song(&window).track_own_name(song(&window).track_ids()[1]);
    let rename = |window: &mut UiWindow, name: &str| {
        press_keys(window, &[RENAME_KEY]);
        let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &window.subwindow()
        else {
            panic!("N opens a box");
        };
        let target = text_box.target;
        let held = text_box.text.clone();
        window.perform(UiUserInput::Text(UiTextEntry { target, text: name.to_string() }));
        press_keys(window, &[ENTER]);
        held
    };
    assert_eq!(rename(&mut window, NEW_NAME), old, "the box holds the name");
    assert_eq!(song(&window).track_own_name(track), NEW_NAME);
    assert_eq!(window.page_address(), &PageAddress::Track { track, half: TrackHalf::Track });
    window.perform(key(UNDO_KEY));
    assert_eq!(song(&window).track_own_name(track), old);
    rename(&mut window, &other);
    assert!(!window.session.status().is_refusal, "another track's name is taken");
    assert_eq!(song(&window).track_own_name(track), other);
    assert_eq!(window.page_address(), &PageAddress::Track { track, half: TrackHalf::Track });
}

/// A name typed past a name's longest into the box `N` opens stops at the longest, and OK takes the name as the box
/// holds it (2700).
#[test]
fn a_name_typed_past_its_longest_stops_there_and_ok_takes_it() {
    let (window, track) = on_track_page();
    let mut reader = UiDescriptionReader::of(window);
    let longest = usize::try_from(MAX_NAME_LENGTH).expect("a name's longest is a count");
    let typed = NEW_NAME.repeat(longest);
    let held: String = typed.chars().take(longest).collect();
    reader.press(RENAME_KEY);
    assert!(reader.type_in_box(&typed), "N opens a box");
    let shown = match reader.subwindow() {
        Some(UiSubwindowDescription::Open { text_box: Some(text_box), .. }) => {
            Some((text_box.text.clone(), i64::from(text_box.longest)))
        }
        _ => None,
    };
    assert_eq!(shown, Some((held.clone(), MAX_NAME_LENGTH)), "the box holds a name's longest");
    reader.press(ENTER);
    assert_eq!(reader.window().session.document.song().track_own_name(track), held);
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
    let typed = numbered(&row.format, lowest);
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
            press_keys(&mut walk.window, &[STEP_UP]);
        }
        assert_eq!(dragged, value(&walk), "{places:?} moves the gauge as {brackets} `]` do");
        walk.undo_since(steps);
    }
}

/// A click on a switch's field puts the cursor on it and leaves the switch as it was; a click on its square, which
/// follows with the page's Toggle, flips it, as Space and ENTER do.
#[test]
fn a_click_on_a_switchs_square_flips_it_and_on_its_field_moves_the_cursor_there() {
    let (window, id) = on_track_page();
    let mut walk = UiFieldEditWalk { window };
    let track_ref = TrackRef { id };
    let mute = |walk: &UiFieldEditWalk| {
        track_ref.stored_value(walk.window.session.document.scope(), track::MUTE.id())
    };
    let field = field_named(&walk.window, track::MUTE.label());
    let before = mute(&walk);
    walk.click(&field, UiClickCount::Single);
    assert_eq!(mute(&walk), before, "a click on the field leaves the switch");
    assert_eq!(
        walk.window.session.navigation.trail().top().cursor,
        Some(Focus::Field(field.clone()))
    );
    walk.window.perform(UiUserInput::Action(UiChosenAction { action: Command::Toggle }));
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
    fn target(&self, name: &FieldId) -> UiTargetId {
        let page = self.window.live_page().expect("a live page");
        let place = Focus::Field(name.clone());
        UiTargetTable::of(page.places()).target(&place).expect("the field shows")
    }

    /// A field clicked with the main button, once or twice.
    fn click(&mut self, name: &FieldId, clicks: UiClickCount) {
        let target = self.target(name);
        click_on(&mut self.window, target, clicks);
    }

    /// A drag along a gauge through its places, one a step: started, moved and let go.
    fn drag(&mut self, field: &UiWalkedField, places: &[f64], modifiers: UiModifiers) {
        let target = self.target(&field.name);
        for input in gauge_drag_inputs(target, places, modifiers) {
            self.window.perform(input);
        }
    }
}

/// The first gauge of a long range on any page drawn from the set, on any of its tabs, that page and tab shown.
fn find_gauge(window: &mut UiWindow) -> UiWalkedField {
    // The set's page also shows the global settings, which no undo step stores.
    let addresses = live_addresses(&window.session.document);
    for address in addresses.into_iter().filter(|address| *address != PageAddress::SetFile) {
        window.show_arrange();
        window.open(address);
        let tabs = window.live_page().map(|page| page.tabs.labels).unwrap_or_default();
        for tab in tabs {
            window.session.navigation.trail_mut().top_mut().show_tab(tab.name);
            let document = &window.session.document;
            let is_long = |field: &UiWalkedField| {
                let range =
                    field.rows.row(document.scope(), field.setting).and_then(|row| row.range);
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

/// The set's page shown on its Set tab, as Tab shows it from the Global tab the page opens on.
fn show_set_tab(window: &mut UiWindow) {
    assert!(window.open(PageAddress::SetFile));
    press_keys(window, &[Key::Tab]);
}

/// The set's page on its Set tab, from a track's page on the wizard's song.
fn on_set_page() -> UiWindow {
    let (mut window, _) = on_track_page();
    show_set_tab(&mut window);
    window
}

/// A track's page on the wizard's song.
fn on_a_track_page() -> UiWindow {
    on_track_page().0
}

/// A field's value changed: the field clicked, then `]` pressed.
fn step_up(reader: &mut UiDescriptionReader, label: &str) {
    assert!(reader.click(label, UiClickCount::Single), "the page shows {label}");
    reader.press(STEP_UP);
}

/// A switch turned on, away from its default of off: the field clicked, then ENTER pressed where it is off.
fn turn_on(reader: &mut UiDescriptionReader, label: &str) {
    assert!(reader.click(label, UiClickCount::Single), "the page shows {label}");
    let is_on = |reader: &UiDescriptionReader| {
        matches!(shown(reader, label), Some((_, UiFieldControl::Toggle { is_on: true })))
    };
    if !is_on(reader) {
        reader.press(ENTER);
    }
    assert!(is_on(reader), "ENTER turns {label} on");
}

/// A text typed into a field's box: the field clicked, ENTER, the text, ENTER.
fn type_text(reader: &mut UiDescriptionReader, label: &str) {
    assert!(reader.click(label, UiClickCount::Single), "the page shows {label}");
    reader.press(ENTER);
    assert!(reader.type_in_box(NEW_NAME), "ENTER opens the box of {label}");
    reader.press(ENTER);
}

/// A field of a label changed alike on two readers of the same page; on the first Bksp gives it back, on the second a
/// click with the secondary button: both show the same value, not the changed one.
fn give_back_both_ways(
    page: fn() -> UiWindow,
    label: &str,
    change: fn(&mut UiDescriptionReader, &str),
) -> UiDescriptionReader {
    let mut pressed = UiDescriptionReader::of(page());
    let mut clicked = UiDescriptionReader::of(page());
    for reader in [&mut pressed, &mut clicked] {
        change(reader, label);
    }
    let changed = shown(&clicked, label);
    pressed.press(Key::Backspace);
    assert!(clicked.click_field_with_secondary(label), "the page shows {label}");
    assert_eq!(shown(&clicked, label), shown(&pressed, label), "{label} given back as Bksp does");
    assert_ne!(shown(&clicked, label), changed, "{label} changes back");
    clicked
}

/// What a field of a label shows: its value's text and its control, a switch's square among them.
fn shown(reader: &UiDescriptionReader, label: &str) -> Option<(String, UiFieldControl)> {
    reader.field(label).map(|field| (field.value_text.clone(), field.control.clone()))
}

/// A click with the secondary button on a number's field gives its value back as Bksp does.
#[test]
fn a_secondary_click_on_a_number_gives_its_value_back_as_bksp_does() {
    give_back_both_ways(on_a_track_page, track::TRANSPOSE.label(), step_up);
}

/// A click with the secondary button on a switch gives its value back as Bksp does.
#[test]
fn a_secondary_click_on_a_switch_gives_its_value_back_as_bksp_does() {
    give_back_both_ways(on_a_track_page, track::MUTE.label(), turn_on);
}

/// A click with the secondary button on a text field gives its value back as Bksp does.
#[test]
fn a_secondary_click_on_a_text_field_gives_its_value_back_as_bksp_does() {
    give_back_both_ways(on_set_page, MSG_DESCRIPTION_LABEL, type_text);
}

/// A click with the secondary button on a field already given back leaves it and the set as they were, no undo step
/// made.
#[test]
fn a_secondary_click_on_a_field_already_given_back_changes_nothing() {
    let label = track::TRANSPOSE.label();
    let mut reader = give_back_both_ways(on_a_track_page, label, step_up);
    let steps = reader.window().session.document.undo_step_count();
    let value = shown(&reader, label);
    assert!(reader.click_field_with_secondary(label), "the page shows {label}");
    assert_eq!(shown(&reader, label), value);
    assert_eq!(reader.window().session.document.undo_step_count(), steps, "no undo step");
}

/// Two lines typed into the set's Description.
const TWO_LINES: &str = "A set for the walk.\nIts second line.";

/// The File page's Description is an area of text of the size its setting declares: ENTER opens a box of that same
/// area, and the lines typed into it are stored and shown whole on the page, one undo step.
#[test]
fn the_sets_description_is_an_area_typed_in_on_several_lines() {
    let (mut window, _) = on_track_page();
    show_set_tab(&mut window);
    let field = field_named(&window, MSG_DESCRIPTION_LABEL);
    let page = window.live_page().expect("the File page is live");
    let shown = page.field(&field).expect("the page shows Description");
    let UiFieldControl::TextArea(area) = shown.control else {
        panic!("Description is drawn as {:?}", shown.control);
    };
    let declared =
        shown.subject.as_ref().and_then(|edit| window.field_row(edit)).map(|row| row.control);
    let Some(ControlKind::TextArea(own)) = declared else { panic!("declared as {declared:?}") };
    assert_eq!((area.rows, area.columns), (own.rows, own.columns), "the size is the setting's");
    type_description(&mut window, &field, TWO_LINES);
    press_keys(&mut window, &[ENTER]);
    let page = window.live_page().expect("the File page is live");
    let value = page.field(&field).map(|shown| shown.value_text.clone());
    assert_eq!(value.as_deref(), Some(TWO_LINES), "both lines are stored and shown");
    window.perform(key(UNDO_KEY));
    let page = window.live_page().expect("the File page is live");
    let value = page.field(&field).map(|shown| shown.value_text.clone());
    assert_ne!(value.as_deref(), Some(TWO_LINES), "one undo takes the lines back");
}

/// The File page's Description, typed in the box ENTER opens: the box an area of the size its setting declares, holding
/// every line.
fn type_description(window: &mut UiWindow, field: &FieldId, typed: &str) {
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Field(field.clone()));
    press_keys(window, &[ENTER]);
    let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &window.subwindow() else {
        panic!("ENTER opens no box: {:?}", window.subwindow());
    };
    let page = window.live_page().expect("the File page is live");
    let subject = page.field(field).and_then(|shown| shown.subject.clone());
    let area =
        subject.and_then(|edit| window.field_row(&edit)).and_then(|row| row.control.typing_area());
    assert!(area.is_some() && text_box.area == area, "the box is the setting's area");
    let target = text_box.target;
    window.perform(UiUserInput::Text(UiTextEntry { target, text: typed.to_string() }));
}

/// The place the page's cursor is on.
fn page_cursor(window: &UiWindow) -> Option<Focus> {
    window.session.navigation.trail().top().cursor.clone()
}

/// ESC leaves the Description's box keeping the lines typed, one undo step, the cursor on Description (3502 A).
#[test]
fn esc_leaves_the_sets_description_keeping_the_lines_typed() {
    let (mut window, _) = on_track_page();
    show_set_tab(&mut window);
    let field = field_named(&window, MSG_DESCRIPTION_LABEL);
    let steps = window.session.document.undo_step_count();
    type_description(&mut window, &field, TWO_LINES);
    press_keys(&mut window, &[Key::Escape]);
    assert!(!window.has_subwindow(), "the box is closed");
    let stored = window.session.document.setlist().own(&setlist::DESCRIPTION);
    assert_eq!(stored.as_deref(), Some(TWO_LINES), "the lines are stored");
    assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
    assert_eq!(page_cursor(&window), Some(Focus::Field(field)), "the cursor on Description");
}

/// Tab leaves the Description's box keeping the lines typed, the cursor moving on to the next field, Protected (3502 A).
#[test]
fn tab_leaves_the_sets_description_keeping_the_lines_and_moves_to_the_next_field() {
    let (mut window, _) = on_track_page();
    show_set_tab(&mut window);
    let field = field_named(&window, MSG_DESCRIPTION_LABEL);
    let next = field_named(&window, MSG_PROTECTED_LABEL);
    type_description(&mut window, &field, TWO_LINES);
    press_keys(&mut window, &[Key::Tab]);
    assert!(!window.has_subwindow(), "the box is closed");
    let stored = window.session.document.setlist().own(&setlist::DESCRIPTION);
    assert_eq!(stored.as_deref(), Some(TWO_LINES), "the lines are stored");
    assert_eq!(page_cursor(&window), Some(Focus::Field(next)), "the cursor on the next field");
}

/// The Details tab of the first pattern of the wizard's song, clicked on its page, and the pattern's name.
fn on_patterns_details() -> (UiDescriptionReader, String) {
    let (mut window, _) = on_track_page();
    let names = window.session.document.setlist().names_of(SetSectionWords::PATTERNS);
    let name = names.into_iter().next().expect("the wizard's song has a pattern");
    assert!(window.open(PageAddress::pattern(&name)));
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.click(MSG_DETAILS_TAB, UiClickCount::Single), "the page shows Details");
    (reader, name)
}

/// The Words box of a pattern's Details, opened and typed into.
fn words_typed(typed: &str) -> (UiDescriptionReader, String) {
    let (mut reader, name) = on_patterns_details();
    assert!(reader.move_to(MSG_WORDS_LABEL));
    reader.press(ENTER);
    assert!(reader.type_in_box(typed), "ENTER opens the box of Words");
    (reader, name)
}

/// ESC leaves a pattern's Words box keeping the lines typed, the cursor on Words (3502 A).
#[test]
fn esc_leaves_a_patterns_words_keeping_the_lines_typed() {
    let (mut reader, name) = words_typed(TYPED_WORDS);
    let words = reader.field_place(Some(MSG_SPEECH_HEADING), MSG_WORDS_LABEL);
    reader.press(Key::Escape);
    assert!(!reader.window().has_subwindow(), "the box is closed");
    let lines: Vec<String> = TYPED_WORDS.lines().map(str::to_string).collect();
    assert_eq!(pattern_words(&reader, &name), Some(lines), "the lines are stored");
    assert_eq!(reader.cursor(), Some(words), "the cursor on Words");
}

/// Tab leaves a pattern's Words box keeping the lines typed, and the page's tab stays Details, the cursor moving on
/// from Words to the next place, else staying on Words, the tab's last field (3502 A).
#[test]
fn tab_leaves_a_patterns_words_keeping_the_lines_typed() {
    let (mut reader, name) = words_typed(TYPED_WORDS);
    let words = reader.field_place(Some(MSG_SPEECH_HEADING), MSG_WORDS_LABEL);
    reader.press(Key::Tab);
    assert!(!reader.window().has_subwindow(), "the box is closed");
    let lines: Vec<String> = TYPED_WORDS.lines().map(str::to_string).collect();
    assert_eq!(pattern_words(&reader, &name), Some(lines), "the lines are stored");
    let details = tabs::DETAILS.label();
    assert_eq!(reader.chosen_tab(), Some(details.as_str()), "Tab shows no other tab");
    assert_eq!(reader.cursor(), Some(words), "Words is the tab's last field");
}

/// The lines typed into a pattern's Words, a blank one among them.
const TYPED_WORDS: &str = "three\ntwo\n\none\ngo";

/// The words a pattern of the open set holds; none where the set has no such pattern.
fn pattern_words(reader: &UiDescriptionReader, name: &str) -> Option<Vec<String>> {
    let setlist = reader.window().session.document.setlist();
    setlist.pattern(name).map(|pattern| pattern.get(&pattern::WORDS))
}

/// Words on a pattern's Details, the remark that only a speech synth says them directly under its box, shows the line
/// that counts until lines are typed into the box its ENTER opens, which holds that line; OK stores each line as one
/// line of the pattern's words and shows them all, one undo step, and undo takes them back.
#[test]
fn words_typed_on_a_patterns_details_are_stored_a_line_each_as_one_undo_step() {
    let (mut reader, name) = on_patterns_details();
    let remark = reader.field(MSG_WORDS_LABEL).and_then(|field| field.remark.as_deref());
    assert_eq!(remark, Some(MSG_WORDS_REMARK), "the remark stands under the Words box");
    assert_eq!(reader.value(MSG_WORDS_LABEL), Some(MSG_DEFAULT_WORDS));
    let steps = reader.window().session.document.undo_step_count();
    assert!(reader.move_to(MSG_WORDS_LABEL));
    reader.press(ENTER);
    assert_eq!(reader.box_text(), Some(MSG_DEFAULT_WORDS), "the box holds the line that counts");
    reader.press(ENTER);
    assert_eq!(reader.window().session.document.undo_step_count(), steps, "nothing is changed");
    reader.press(ENTER);
    assert!(reader.type_in_box(TYPED_WORDS), "ENTER opens the box of Words");
    reader.press(ENTER);
    let lines: Vec<String> = TYPED_WORDS.lines().map(str::to_string).collect();
    assert_eq!(pattern_words(&reader, &name), Some(lines));
    assert_eq!(reader.value(MSG_WORDS_LABEL), Some(TYPED_WORDS), "every line is shown");
    assert_eq!(reader.window().session.document.undo_step_count(), steps + 1, "one undo step");
    reader.press(UNDO_KEY);
    let counting = Some(vec![MSG_DEFAULT_WORDS.to_string()]);
    assert_eq!(pattern_words(&reader, &name), counting, "undo takes the words back");
}

/// Words cleared in their box leave the pattern silent, shown as (none), and Bksp on the field gives back the line that
/// counts.
#[test]
fn a_patterns_words_cleared_in_their_box_are_none_until_bksp_gives_the_line_back() {
    let (mut reader, name) = words_typed("");
    reader.press(ENTER);
    assert_eq!(pattern_words(&reader, &name), Some(Vec::new()), "cleared");
    assert_eq!(reader.value(MSG_WORDS_LABEL), Some(MSG_NONE_SHOWN));
    reader.press(Key::Backspace);
    assert_eq!(reader.value(MSG_WORDS_LABEL), Some(MSG_DEFAULT_WORDS));
}

/// Two gauges of the Filter tab of the tests' track's instrument, one beside the other.
const CUTOFF: &str = "Cutoff";
const RESONANCE: &str = "Resonance";
/// The places of a pointer dragged along a gauge, as shares of its width: up; away and back to where it began, part of
/// the width, all of it from the low end and all of it from the high end; and to the middle, straight and from past it.
const DRAG_UP: [f64; 4] = [0.2, 0.4, 0.6, 0.6];
const DRAG_AWAY_AND_BACK: [f64; 4] = [0.2, 0.6, 0.2, 0.2];
const DRAG_ACROSS_AND_BACK: [f64; 4] = [0.0, 1.0, 0.0, 0.0];
const DRAG_BACK_AND_ACROSS: [f64; 4] = [1.0, 0.0, 1.0, 1.0];
const DRAG_TO_THE_MIDDLE: [f64; 3] = [0.0, 0.5, 0.5];
const DRAG_BACK_TO_THE_MIDDLE: [f64; 4] = [0.0, 1.0, 0.5, 0.5];
/// The presses of `]` that light more of Resonance's bar, and those of a run of them on any other field.
const LIGHTING_STEPS: usize = 4;
const PRESSES: usize = 3;
/// The key that resets the tab the cursor is on.
const RESET_PART_KEY: Key = Key::Character('r');
/// The key that saves the set, and the file its test saves to.
const SAVE_KEY: Key = Key::Control('s');
const STEPPED_SET: &str = "saved_on_a_gauge.yml";

/// What a person does on the Filter tab.
#[derive(Clone, Copy)]
enum UiGaugeAct {
    /// `]` pressed a number of times, one after another.
    PressUp(usize),
    /// The cursor's gauge dragged up and let go.
    DragUp,
    /// The cursor moved by the arrows to a field.
    MoveTo(&'static str),
    /// Another tab shown by a click on it.
    ShowTab(&'static str),
}

/// The Filter tab of the tests' track's Instrument page, the cursor on Cutoff.
fn on_cutoff() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK));
    assert!(reader.click(MSG_FILTER_TAB, UiClickCount::Single));
    assert!(reader.move_to(CUTOFF));
    reader
}

/// A field's value as the page shows it.
fn shown_value(reader: &UiDescriptionReader, label: &str) -> String {
    reader.value(label).expect("the page shows the field").to_string()
}

fn perform_on_filter(reader: &mut UiDescriptionReader, act: UiGaugeAct) {
    match act {
        UiGaugeAct::PressUp(count) => (0..count).for_each(|_| {
            reader.press(STEP_UP);
        }),
        UiGaugeAct::DragUp => assert!(reader.drag(CUTOFF, &DRAG_UP)),
        UiGaugeAct::MoveTo(label) => assert!(reader.move_to(label)),
        UiGaugeAct::ShowTab(tab) => assert!(reader.click(tab, UiClickCount::Single)),
    }
}

/// Each time Cutoff is changed, by presses of `]` one after another or by one drag, is one undo step, whether the cursor
/// then leaves it or not: one Ctrl+Z gives back the value from before the first press or from before the drag.
#[test]
fn ctrl_z_takes_back_each_time_a_gauge_was_changed_as_one_step() {
    use UiGaugeAct::{DragUp, MoveTo, PressUp, ShowTab};
    // What a person does, in rows of one undo step each.
    let cases: &[(&str, &[&[UiGaugeAct]])] = &[
        ("presses, then the cursor on Resonance", &[&[PressUp(PRESSES), MoveTo(RESONANCE)]]),
        ("presses, the cursor still on Cutoff", &[&[PressUp(PRESSES)]]),
        ("a drag", &[&[DragUp]]),
        (
            "a press, Resonance and back, and a press",
            &[&[PressUp(1), MoveTo(RESONANCE), MoveTo(CUTOFF)], &[PressUp(1)]],
        ),
        (
            "presses, another tab and back, and presses",
            &[
                &[
                    PressUp(PRESSES),
                    ShowTab(MSG_OSCILLATORS_TAB),
                    ShowTab(MSG_FILTER_TAB),
                    MoveTo(CUTOFF),
                ],
                &[PressUp(PRESSES)],
            ],
        ),
        ("a drag, then presses", &[&[DragUp], &[PressUp(PRESSES)]]),
    ];
    for (case, steps) in cases {
        let mut reader = on_cutoff();
        let mut values = vec![shown_value(&reader, CUTOFF)];
        for acts in *steps {
            acts.iter().for_each(|act| perform_on_filter(&mut reader, *act));
            values.push(shown_value(&reader, CUTOFF));
        }
        let mut undone = values.clone();
        undone.dedup();
        assert_eq!(undone.len(), steps.len() + 1, "{case}: each step changes Cutoff");
        for before in values.iter().rev().skip(1) {
            reader.press(UNDO_KEY);
            assert_eq!(&shown_value(&reader, CUTOFF), before, "{case}: one Ctrl+Z a step");
        }
        assert_eq!(reader.window().session.document.undo_step_count(), 0, "{case}: no other step");
    }
}

/// A gauge dragged away and back to where the drag began has the value it had, also where its steps are longer at higher
/// values, as Cutoff's are, and leaves no undo step and nothing unsaved.
#[test]
fn a_gauge_dragged_back_to_where_it_was_leaves_no_undo_step_and_nothing_unsaved() {
    let on_track = || UiDescriptionReader::of(on_a_track_page());
    let cases: &[(&str, UiReaderOpening, &str, &[f64])] = &[
        ("Accent up", on_track, MSG_ACCENT_LABEL, &DRAG_AWAY_AND_BACK),
        ("Cutoff up across the width", on_cutoff, CUTOFF, &DRAG_ACROSS_AND_BACK),
        ("Cutoff down across the width", on_cutoff, CUTOFF, &DRAG_BACK_AND_ACROSS),
    ];
    for (case, open, label, places) in cases {
        let mut reader = open();
        let before = shown_value(&reader, label);
        assert!(reader.drag(label, places));
        assert_eq!(shown_value(&reader, label), before, "{case}: the value it had");
        let document = &reader.window().session.document;
        assert_eq!(document.undo_step_count(), 0, "{case}: no undo step");
        assert!(!document.is_dirty(), "{case}: nothing is unsaved");
    }
}

/// While a gauge is dragged, the same spot gives the same value, whether the pointer comes to it straight or from further
/// along the gauge: on Cutoff, whose steps are longer at higher values, and on a shape's Over, whose last bar length the
/// longer drag goes past.
#[test]
fn a_spot_along_a_dragged_gauge_gives_the_same_value_from_either_side() {
    let on_shape = || reader_on_generator(generators::SHAPES);
    let cases: &[(UiReaderOpening, &str)] = &[(on_cutoff, CUTOFF), (on_shape, MSG_OVER_SHAPE_PART)];
    for (open, label) in cases {
        let let_go_at_the_spot = |places: &[f64]| {
            let mut reader = open();
            assert!(reader.drag(label, places), "the page shows {label}");
            shown_value(&reader, label)
        };
        let straight = let_go_at_the_spot(&DRAG_TO_THE_MIDDLE);
        assert_eq!(let_go_at_the_spot(&DRAG_BACK_TO_THE_MIDDLE), straight, "{label}");
        assert_ne!(straight, shown_value(&open(), label), "the drag moves {label}");
    }
}

/// While a gauge is stepped or dragged, before it is let go or left, each change is in its value, in its bar and in the
/// set that plays at once.
#[test]
fn a_gauge_shows_and_plays_each_change_while_it_is_stepped_or_dragged() {
    let on_resonance = || {
        let mut reader = on_cutoff();
        assert!(reader.move_to(RESONANCE));
        reader
    };
    let target = on_resonance().field(RESONANCE).expect("the page shows Resonance").target;
    let drag = gauge_drag_inputs(target, &DRAG_UP, UiModifiers::default());
    let is_move = |input: &UiUserInput| matches!(input, UiUserInput::Drag(step) if step.phase == UiDragPhase::Move);
    let first_move = drag.iter().position(is_move).expect("the pointer moves");
    let moves = drag.iter().filter(|input| is_move(input)).cloned().collect();
    // What begins each, then the inputs that each change the gauge.
    let cases = [
        ("stepped by keys", Vec::new(), vec![key(STEP_UP); LIGHTING_STEPS]),
        ("dragged by the pointer", drag[..first_move].to_vec(), moves),
    ];
    let bar =
        |reader: &UiDescriptionReader| reader.field(RESONANCE).map(|field| field.control.clone());
    let set = |reader: &UiDescriptionReader| reader.window().session.document.setlist().clone();
    for (case, beginning, changes) in cases {
        let mut reader = on_resonance();
        for input in beginning {
            reader.send(input);
        }
        let first_bar = bar(&reader);
        for change in changes {
            let (value, playing) = (shown_value(&reader, RESONANCE), set(&reader));
            reader.send(change);
            assert_ne!(shown_value(&reader, RESONANCE), value, "{case}: the value follows");
            assert_ne!(set(&reader), playing, "{case}: the set that plays follows");
        }
        assert_ne!(bar(&reader), first_bar, "{case}: the bar follows");
    }
}

/// Another change made while the cursor stays on the gauge, as the tab reset by R, is an undo step of its own, between
/// the presses before it and those after it.
#[test]
fn a_change_made_with_the_cursor_on_a_gauge_is_an_undo_step_of_its_own() {
    let mut reader = on_cutoff();
    let mut values = vec![shown_value(&reader, CUTOFF)];
    perform_on_filter(&mut reader, UiGaugeAct::PressUp(PRESSES));
    values.push(shown_value(&reader, CUTOFF));
    reader.press(RESET_PART_KEY);
    reader.press(ENTER);
    assert_eq!(reader.cursor_name().as_deref(), Some(CUTOFF), "the cursor is still on Cutoff");
    values.push(shown_value(&reader, CUTOFF));
    perform_on_filter(&mut reader, UiGaugeAct::PressUp(PRESSES));
    for before in values.iter().rev() {
        assert_ne!(&shown_value(&reader, CUTOFF), before, "each step changes Cutoff");
        reader.press(UNDO_KEY);
        assert_eq!(&shown_value(&reader, CUTOFF), before);
    }
}

/// Ctrl+S with the cursor still on the gauge just stepped saves the value shown, and the presses after it are an undo
/// step of their own.
#[test]
fn saving_with_the_cursor_on_a_gauge_saves_the_value_shown() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(WINDOW_TESTS_FOLDER);
    std::fs::create_dir_all(&folder).expect("the tests' folder is made");
    let file = folder.join(STEPPED_SET);
    let mut reader = on_cutoff();
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::SaveAs }));
    reader.send(UiUserInput::Chosen(UiChosenPath { path: Some(file.display().to_string()) }));
    perform_on_filter(&mut reader, UiGaugeAct::PressUp(PRESSES));
    let saved = shown_value(&reader, CUTOFF);
    reader.press(SAVE_KEY);
    let document = &reader.window().session.document;
    assert!(!document.is_dirty(), "the set is saved");
    let read = Document::open(&file).expect("the saved set opens");
    assert_eq!(read.file_text(), document.file_text(), "the file has the value shown");
    perform_on_filter(&mut reader, UiGaugeAct::PressUp(PRESSES));
    assert_ne!(shown_value(&reader, CUTOFF), saved);
    reader.press(UNDO_KEY);
    assert_eq!(shown_value(&reader, CUTOFF), saved, "the presses after the save are one step");
}

/// On a number that is not a gauge, a track's Lowest octave, each press of `]` is an undo step of its own.
#[test]
fn each_press_on_a_number_that_is_no_gauge_is_an_undo_step_of_its_own() {
    let (window, _) = on_track_page();
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.move_to(MSG_LOWEST_OCTAVE_LABEL));
    let mut values = Vec::new();
    for _ in 0..PRESSES {
        values.push(shown_value(&reader, MSG_LOWEST_OCTAVE_LABEL));
        reader.press(STEP_UP);
        assert_ne!(Some(&shown_value(&reader, MSG_LOWEST_OCTAVE_LABEL)), values.last());
    }
    for before in values.iter().rev() {
        reader.press(UNDO_KEY);
        assert_eq!(&shown_value(&reader, MSG_LOWEST_OCTAVE_LABEL), before);
    }
}
