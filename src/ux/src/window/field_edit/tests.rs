// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_document::testing::fixtures::{self, FIXTURES};
use llamatron_model::addresses::addressed::{AddressedObject as _, SharedRows};
use llamatron_model::addresses::TrackRef;
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::fields::shown_numbers::{numbered, whole_part};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::generators::shapes::SWELL;
use llamatron_model::objects::generators::EVERY;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::objects::scene::settings::{ARTICULATE, DENSITY};
use llamatron_model::objects::{pattern, setlist, track};
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{
    MSG_DESCRIPTION_LABEL, MSG_DETAILS_TAB, MSG_NOTES_LABEL, MSG_PROTECTED_LABEL, MSG_WORDS_LABEL,
    MSG_WORDS_REMARK,
};
use llamatron_strings::text::marks::MSG_NONE_SHOWN;
use llamatron_strings::text::messages::{MSG_NOTHING_TO_UNDO, MSG_UNDONE};

use super::*;
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::live_pages::{every_tab, live_addresses, with_every_generator};
use crate::testing::{click_on, gauge_drag_inputs, key_stroke, press_keys, UiDescriptionReader};
use crate::window::input::{UiChosenAction, UiClickCount, UiModifiers, UiTextEntry, UiUserInput};
use crate::window::targets::UiTargetId;

/// The keys this file presses, each by what it does here.
const REDO_KEY: Key = Key::Control('y');
const RENAME_KEY: Key = Key::Character('n');
const UNDO_KEY: Key = Key::Control('z');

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
            walk.window.session.navigation.trail_mut().top_mut().tab = tab;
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
            walk.window.session.navigation.trail_mut().top_mut().tab = tab;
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
            self.click(&field.name, UiClickCount::Single);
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
        let setlist = self.window.session.document.setlist();
        let is_at_end = before == Some(numbered(&row.format, highest, setlist));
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
        Some(numbered(&row.format, held, self.window.session.document.setlist()))
    }
}

/// The steps of `]` across a percentage's range.
const PERCENT_STEPS: i64 = 20;

/// The key that steps a value down.
const STEP_DOWN: Key = Key::Character('[');

/// A generator's Every and every shape's Over, on every page drawn from a set with a generator of every kind, a
/// scene's among them, are stepped by `]` through each bar length they offer, in order, and by `[` back through each,
/// Every going round past either end (N.1, 4011) and Over, a gauge, stopping at its ends (3312).
#[test]
fn every_and_over_step_through_the_bar_lengths_they_offer() {
    let lengths = [EVERY.id(), DENSITY.over.id(), SWELL.over.id(), ARTICULATE.over.id()];
    let document = with_every_generator((FIXTURES[0].build)());
    let mut walk = UiFieldEditWalk { window: UiWindow::new(SetSession::new(document)) };
    let mut walked = Vec::new();
    for address in live_addresses(&walk.window.session.document) {
        walk.window.show_arrange();
        assert!(walk.window.open(address.clone()), "{address:?} opens");
        for tab in every_tab(&mut walk.window) {
            walk.window.session.navigation.trail_mut().top_mut().tab = tab;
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

/// A switch flipped is undone and redone by the keys, the status saying what each did, and by the Edit menu.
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
    let undone = MSG_UNDONE.split('{').next().unwrap_or_default();
    assert!(window.session.status().text.starts_with(undone), "{}", window.session.status().text);
    window.perform(key(REDO_KEY));
    assert_eq!(mute(&window), flipped);
    window.perform(UiUserInput::Action(UiChosenAction { action: Command::Undo }));
    assert_eq!(mute(&window), before);
    window.perform(key(UNDO_KEY));
    assert_eq!(window.session.status().text, MSG_NOTHING_TO_UNDO);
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
            Some((text_box.text.clone(), text_box.longest))
        }
        _ => None,
    };
    let declared = u32::try_from(longest).ok();
    assert_eq!(shown, Some((held.clone(), declared)), "the box holds a name's longest");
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
    for address in live_addresses(&window.session.document) {
        window.show_arrange();
        window.open(address);
        let tabs = window.live_page().map(|page| page.tabs.labels).unwrap_or_default();
        for tab in tabs {
            window.session.navigation.trail_mut().top_mut().tab = tab.name;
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

/// The set's page shown on its Set tab, as PgDn shows it from the Global tab the page opens on.
fn show_set_tab(window: &mut UiWindow) {
    assert!(window.open(PageAddress::SetFile));
    press_keys(window, &[Key::PageDown]);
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
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Field(field.clone()));
    press_keys(&mut window, &[ENTER]);
    let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &window.subwindow() else {
        panic!("ENTER opens no box: {:?}", window.subwindow());
    };
    assert_eq!(text_box.area, Some(area), "the box is the field's area");
    let target = text_box.target;
    window.perform(UiUserInput::Text(UiTextEntry { target, text: TWO_LINES.to_string() }));
    press_keys(&mut window, &[ENTER]);
    let page = window.live_page().expect("the File page is live");
    let value = page.field(&field).map(|shown| shown.value_text.clone());
    assert_eq!(value.as_deref(), Some(TWO_LINES), "both lines are stored and shown");
    window.perform(key(UNDO_KEY));
    let page = window.live_page().expect("the File page is live");
    let value = page.field(&field).map(|shown| shown.value_text.clone());
    assert_ne!(value.as_deref(), Some(TWO_LINES), "one undo takes the lines back");
}

/// The File page's Notes, typed in its box: the box an area of the size its setting declares, holding every line.
fn type_notes(window: &mut UiWindow, field: &FieldId, typed: &str) -> UiTargetId {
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
    target
}

/// The notes' value as the File page's Notes field shows it; none off the File page.
fn shown_notes(window: &UiWindow, field: &FieldId) -> Option<String> {
    window.live_page()?.field(field).map(|shown| shown.value_text.clone())
}

/// The File page's Notes shows its first line, as the text UI's did; ENTER opens a box holding every line, where the
/// lines typed are stored whole on OK, one undo step, as the text UI's Notes page stored them on Save.
#[test]
fn the_sets_notes_show_their_first_line_and_are_typed_whole_in_their_box() {
    let (mut window, _) = on_track_page();
    show_set_tab(&mut window);
    let field = field_named(&window, MSG_NOTES_LABEL);
    type_notes(&mut window, &field, TWO_LINES);
    press_keys(&mut window, &[ENTER]);
    let first = TWO_LINES.lines().next().map(str::to_string);
    assert_eq!(shown_notes(&window, &field), first, "the row shows the first line");
    let stored = window.session.document.setlist().own(&setlist::NOTES);
    assert_eq!(stored.as_deref(), Some(TWO_LINES), "every line is stored");
    window.perform(key(UNDO_KEY));
    assert_eq!(window.session.document.setlist().own(&setlist::NOTES), None, "one undo step");
}

/// The place the page's cursor is on.
fn page_cursor(window: &UiWindow) -> Option<Focus> {
    window.session.navigation.trail().top().cursor.clone()
}

/// ESC leaves the Notes' box keeping the lines typed, one undo step, the cursor on Notes (3502 A).
#[test]
fn esc_leaves_the_sets_notes_keeping_the_lines_typed() {
    let (mut window, _) = on_track_page();
    show_set_tab(&mut window);
    let field = field_named(&window, MSG_NOTES_LABEL);
    let steps = window.session.document.undo_step_count();
    type_notes(&mut window, &field, TWO_LINES);
    press_keys(&mut window, &[Key::Escape]);
    assert!(!window.has_subwindow(), "the box is closed");
    let stored = window.session.document.setlist().own(&setlist::NOTES);
    assert_eq!(stored.as_deref(), Some(TWO_LINES), "the lines are stored");
    assert_eq!(window.session.document.undo_step_count(), steps + 1, "one undo step");
    assert_eq!(page_cursor(&window), Some(Focus::Field(field)), "the cursor on Notes");
}

/// Tab leaves the Notes' box keeping the lines typed, the cursor moving on to the next field, Protected (3502 A).
#[test]
fn tab_leaves_the_sets_notes_keeping_the_lines_and_moves_to_the_next_field() {
    let (mut window, _) = on_track_page();
    show_set_tab(&mut window);
    let field = field_named(&window, MSG_NOTES_LABEL);
    let next = field_named(&window, MSG_PROTECTED_LABEL);
    type_notes(&mut window, &field, TWO_LINES);
    press_keys(&mut window, &[Key::Tab]);
    assert!(!window.has_subwindow(), "the box is closed");
    let stored = window.session.document.setlist().own(&setlist::NOTES);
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
    let words = reader.field_place(None, MSG_WORDS_LABEL);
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
    let words = reader.field_place(None, MSG_WORDS_LABEL);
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

/// Words on a pattern's Details, the remark that only a speech synth says them directly under its box, shows (none)
/// until lines are typed into
/// the box its ENTER opens; OK stores each line as one line of the pattern's words and shows them all, one undo step,
/// and undo takes them back.
#[test]
fn words_typed_on_a_patterns_details_are_stored_a_line_each_as_one_undo_step() {
    let (mut reader, name) = on_patterns_details();
    let remark = reader.field(MSG_WORDS_LABEL).and_then(|field| field.remark.as_deref());
    assert_eq!(remark, Some(MSG_WORDS_REMARK), "the remark stands under the Words box");
    assert_eq!(reader.value(MSG_WORDS_LABEL), Some(MSG_NONE_SHOWN));
    let steps = reader.window().session.document.undo_step_count();
    assert!(reader.move_to(MSG_WORDS_LABEL));
    reader.press(ENTER);
    assert!(reader.type_in_box(TYPED_WORDS), "ENTER opens the box of Words");
    reader.press(ENTER);
    let lines: Vec<String> = TYPED_WORDS.lines().map(str::to_string).collect();
    assert_eq!(pattern_words(&reader, &name), Some(lines));
    assert_eq!(reader.value(MSG_WORDS_LABEL), Some(TYPED_WORDS), "every line is shown");
    assert_eq!(reader.window().session.document.undo_step_count(), steps + 1, "one undo step");
    reader.press(UNDO_KEY);
    assert_eq!(pattern_words(&reader, &name), Some(Vec::new()), "undo takes the words back");
}
