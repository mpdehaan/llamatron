// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every setting a tab places, entered as a person enters it, with samples its declaration gives: a number's lowest and
//! highest typed in its box (or stepped to, where it is only stepped), then `[` at the lowest and `]` at the highest,
//! and a gauge dragged past either end, each leaving the value there with no message and no undo step; a word typed in
//! a number's box refused, and a number past either limit typed taking that limit; each of a choice's values picked in
//! its picker, one that cannot be taken where the object stands refused, and every field a choice brings onto the tab
//! (an oscillator's, a filter's or an effect's own settings) entered in turn as every field is; a gauge of choices'
//! first and last typed, a step out from either kept as at a number's ends; `[` and `]` once from where a number or a
//! choice stands; a switch flipped by ENTER, by Space, by a click on its square and by a double click; texts
//! typed, with marks a file or a page gives a meaning, of the most characters and longer, and with characters that show
//! nothing. Each value is stored, shown, and read back the same from the set's file and the global settings' file; each
//! field is drawn as its setting's kind is (a kind that lists its values a picker of exactly those), every change of
//! the set changes what the field shows, as every flip and step does unless refused with its reason, and undo gives the
//! set back after each change. A setting edited on a page of its own shows there is a step once one is put in there,
//! and none once it is taken back. The heading More is opened by a click and closed by ENTER, with no undo step, and
//! every field that comes under it entered as every field is. A setting the walk cannot enter, or that keeps its value silently, fails, named by
//! its object and key.

use std::collections::BTreeSet;

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::commands::command::Command;
use llamatron_model::fields::field_edits::in_effect;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::fields::shown_numbers::{numbered, whole_part};
use llamatron_model::fields::shown_rows::shown_row;
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::marks::MSG_NONE_SHOWN;

use super::{UiChange, UiEnteredSettings, UiPageWalk};
use crate::description::details::{UiFieldControl, UiFieldDescription};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::{
    INSERT_STEP_KEY, INVISIBLE_TEXT, MARKED_TEXTS, VISIBLE_LINES, VISIBLE_TEXT,
};
use crate::testing::subwindow_list;
use crate::window::input::{UiClickCount, UiTextEntry, UiUserInput};

/// The keys this file presses, each by what it does here.
const FIRST_DIGIT_KEY: Key = Key::Character('1');

/// A text typed into a setting offered as any text, and the texts typed into a number's box that are no number, one of
/// them a number no computer holds.
const WALKED_TEXT: &str = "Walked";
const NOT_NUMBERS: [&str; 2] = [WALKED_TEXT, "1e9999"];
/// The most steps a walk takes a number only stepped to either end.
const MOST_STEPS: usize = 2000;

/// What a setting's declaration says it takes, which decides how a person enters it.
#[derive(Debug, PartialEq)]
enum UiTakes {
    Number { lowest: i64, highest: i64 },
    SteppedChoice,
    Choice,
    Flag,
    Text,
    Prompted,
    Editor,
}

impl UiTakes {
    fn of(row: &ResolvedRow) -> Option<UiTakes> {
        Some(match row.control {
            ControlKind::Toggle => UiTakes::Flag,
            ControlKind::OwnEditor | ControlKind::MultiPicker => UiTakes::Editor,
            ControlKind::Gauge(_) if row.choices.is_some() => UiTakes::SteppedChoice,
            _ if row.choices.is_some() => UiTakes::Choice,
            ControlKind::Prompted => UiTakes::Prompted,
            control if control.typing_area().is_some() => UiTakes::Text,
            _ => match row.range {
                Some((lowest, highest)) => UiTakes::Number { lowest, highest },
                None if row.control == ControlKind::Typed => UiTakes::Text,
                None => return None,
            },
        })
    }

    /// Whether a field is drawn as the kind its setting takes.
    fn is_drawn_by(&self, control: &UiFieldControl) -> bool {
        match self {
            UiTakes::Number { .. } => {
                matches!(control, UiFieldControl::Gauge { .. } | UiFieldControl::Stepped)
            }
            UiTakes::SteppedChoice => matches!(control, UiFieldControl::Gauge { .. }),
            UiTakes::Choice => matches!(control, UiFieldControl::Choice { choices: Some(_) }),
            UiTakes::Flag => matches!(control, UiFieldControl::Toggle { .. }),
            UiTakes::Text => matches!(control, UiFieldControl::Typed | UiFieldControl::TextArea(_)),
            UiTakes::Prompted => matches!(control, UiFieldControl::Prompted),
            UiTakes::Editor => {
                matches!(control, UiFieldControl::OwnEditor | UiFieldControl::MultiPicker)
            }
        }
    }
}

/// A setting's field on the tab: where it is, and what it changes.
#[derive(Clone)]
struct UiWalkedSetting {
    name: FieldId,
    label: String,
    rows: SharedRows,
    setting: SettingId,
}

impl UiWalkedSetting {
    /// The field named in a problem: its label and its setting's file key.
    fn at(&self) -> String {
        format!("{} ({})", self.label, self.setting.name())
    }

    /// The field's identity on the page, as a text a set of fields holds.
    fn key(&self) -> String {
        format!("{:?}", self.name)
    }
}

/// Every field of the tab: a setting entered as its declaration says, a switch of a row of names flipped, and every
/// other one of a fixed text, of a page of its own or of several choices; the settings entered are added to a list.
pub(super) fn walk(walk: &mut UiPageWalk, entered: &UiEnteredSettings) {
    let UiPageDescription::Details(page) = &*walk.window.describe_page() else { return };
    let page = page.clone();
    for field in page.column_fields() {
        let Some(subject) = field.subject.clone() else {
            walk.problem(&format!("nothing names the field {}", field.label));
            continue;
        };
        let name = subject.id.clone();
        match (&subject.id, subject.row()) {
            (FieldId::Setting { .. }, Some((rows, setting))) => {
                let walked = UiWalkedSetting {
                    name,
                    label: field.label.clone(),
                    rows: rows.clone(),
                    setting,
                };
                entered.insert(format!("{} {}", walk.at, walked.at()));
                walk_setting(walk, &walked, &field.control, entered);
            }
            (FieldId::Switch { .. }, _) => flip_every_way(walk, (&name, &field.label)),
            (FieldId::Name | FieldId::CurrentSong | FieldId::Size | FieldId::Item(_), _) => {}
            _ if field.control == UiFieldControl::OwnEditor => {
                open_editor(walk, (&name, &field.label));
            }
            _ if field.control == UiFieldControl::Heading => {
                open_and_close_more(walk, (&name, &field.label), entered);
            }
            _ if matches!(field.control, UiFieldControl::Fixed | UiFieldControl::MultiPicker) => {}
            _ => walk.problem(&format!("nothing changes the field {}", field.label)),
        }
    }
}

impl UiPageWalk {
    /// The facts of a field as it now stands: read through the rows the page now shows it by, since those of an object
    /// a person fills in hold the object as it stood, else through those it was found by.
    fn row(&self, field: &UiWalkedSetting) -> Option<ResolvedRow> {
        let subject = self.field(field).and_then(|shown| shown.subject);
        let rows = subject.as_ref().and_then(|subject| subject.row()).map(|(rows, _)| rows);
        rows.unwrap_or(&field.rows).row(self.window.session.document.scope(), field.setting)
    }

    /// The cursor put on a field by a click, nothing left open over the page.
    fn put_cursor(&mut self, name: &FieldId) {
        self.close_subwindow();
        self.click_place(&Focus::Field(name.clone()), UiClickCount::Single);
        self.close_subwindow();
    }

    /// A field of the page shown, by its identity.
    fn field(&self, field: &UiWalkedSetting) -> Option<UiFieldDescription> {
        let shown = self.window.describe_page();
        let UiPageDescription::Details(page) = &*shown else { return None };
        page.field(&field.name).cloned()
    }

    /// Type a text into the box ENTER opens on a field, and answer it; false where no box opened.
    fn type_in_box(&mut self, name: &FieldId, text: &str) -> bool {
        self.put_cursor(name);
        self.press(Key::Enter);
        let UiSubwindowDescription::Open { text_box: Some(text_box), .. } =
            &self.window.subwindow()
        else {
            self.close_subwindow();
            return false;
        };
        let target = text_box.target;
        self.perform(UiUserInput::Text(UiTextEntry { target, text: text.to_string() }));
        self.press(Key::Enter);
        true
    }
}

/// A setting entered as its declaration says, the set given back by undo after each change; the settings a choice of
/// it brings onto the tab entered too, each added to the list of those entered.
fn walk_setting(
    walk: &mut UiPageWalk,
    field: &UiWalkedSetting,
    control: &UiFieldControl,
    entered: &UiEnteredSettings,
) {
    let at = field.at();
    let Some(row) = walk.row(field) else {
        return walk.problem(&format!("{at} has no row"));
    };
    if row.locked.is_some() {
        if *control != UiFieldControl::Fixed {
            walk.problem(&format!("{at} is fixed where it stands but drawn as {control:?}"));
        }
        return;
    }
    let Some(takes) = UiTakes::of(&row) else {
        return walk.problem(&format!("{at}: the walk cannot enter a {:?}", row.control));
    };
    if !takes.is_drawn_by(control) {
        walk.problem(&format!("{at} takes {takes:?} but is drawn as {control:?}"));
    }
    match takes {
        UiTakes::Number { lowest, highest } => enter_numbers(walk, field, &row, (lowest, highest)),
        UiTakes::SteppedChoice => step_through_choices(walk, field, &row),
        UiTakes::Choice => pick_every_choice(walk, field, &row, entered),
        UiTakes::Flag => flip_every_way(walk, (&field.name, &field.label)),
        UiTakes::Text => enter_texts(walk, field, &row),
        UiTakes::Prompted => enter_prompted(walk, field),
        UiTakes::Editor => {
            open_editor(walk, (&field.name, &field.label));
            if row.control == ControlKind::OwnEditor {
                put_in_step(walk, field, &row);
            }
        }
    }
}

/// What a change must do: store a value, or be refused with its reason where the object takes it, as a choice the
/// object cannot take where it stands is; be refused; change what the field shows, or be refused with its reason; or
/// anything.
enum UiExpected {
    Stored(PlainValue),
    StoredOrRefused(PlainValue),
    Refused,
    Changed,
    Anything,
}

/// What a field shows: its value's text, its control, and where its value comes from.
#[derive(Debug, PartialEq)]
struct UiShownField {
    value: String,
    control: UiFieldControl,
    source: Option<String>,
}

/// The ways a person flips a switch: a key with the cursor on it, a click on its square, which puts the cursor there
/// and sends the square's Toggle, and a double click on its field, which does what ENTER does.
#[derive(Clone, Copy, Debug)]
enum UiFlip {
    Press(Key),
    SquareClicked,
    DoubleClicked,
}

/// Every way a person flips a switch.
const FLIPS: [UiFlip; 4] = [
    UiFlip::Press(Key::Enter),
    UiFlip::Press(Key::Space),
    UiFlip::SquareClicked,
    UiFlip::DoubleClicked,
];

/// Check one change: refused with its reason where it must be, else the value stored as expected (where one is), shown
/// on the page, and one undo step at most, which undo takes back.
fn check_change(
    walk: &mut UiPageWalk,
    field: &UiWalkedSetting,
    change: UiChange,
    expected: UiExpected,
) {
    let at = format!("{}: {}", field.at(), change.what);
    let is_refused = walk.is_refused_with_reason();
    let must_change = matches!(expected, UiExpected::Changed) && !is_refused;
    walk.close_subwindow();
    let row = walk.row(field);
    match expected {
        UiExpected::Refused if !is_refused => {
            walk.problem(&format!("{at} is not refused with a reason"));
        }
        UiExpected::StoredOrRefused(_) if is_refused => {}
        UiExpected::Stored(value) | UiExpected::StoredOrRefused(value) => {
            let stored = row.as_ref().map(|row| stored_value(row, &value));
            if stored.as_ref() != Some(&value) {
                let said = &walk.window.session.status().text;
                walk.problem(&format!("{at} stores {stored:?}, not {value:?}: {said}"));
            }
            read_back(walk, &at);
        }
        UiExpected::Refused | UiExpected::Changed | UiExpected::Anything => {}
    }
    if let Some(row) = &row {
        let shown = shown_row(row, walk.window.session.document.setlist()).text;
        let on_page = walk.field(field).map(|shown| shown.value_text);
        if on_page.as_ref() != Some(&shown) {
            walk.problem(&format!("{at} shows {on_page:?}, not {shown:?}"));
        }
    }
    take_back_shown(walk, (&field.name, &at), change, must_change);
}

/// The set and the global settings as they stand written to their files' data, read back and written again, the same
/// data each time.
fn read_back(walk: &mut UiPageWalk, at: &str) {
    let document = &walk.window.session.document;
    let (set, global) = (document.setlist().to_data(), document.global().to_data());
    let set_again = Setlist::from_data(&set).map(|read| read.to_data());
    let global_again = GlobalSettings::from_data(&global).map(|read| read.to_data());
    if set_again.ok() != Some(set) {
        walk.problem(&format!("{at}: the set does not read back the same from its file"));
    }
    if global_again.ok() != Some(global) {
        walk.problem(&format!(
            "{at}: the global settings do not read back the same from their file"
        ));
    }
}

/// Take a change back: it makes one undo step at most, and changes what the field shows where it must; undo gives the
/// set back.
fn take_back_shown(
    walk: &mut UiPageWalk,
    (name, at): (&FieldId, &str),
    change: UiChange,
    must_change: bool,
) {
    if walk.made(&change) > 1 {
        walk.problem(&format!("{at} makes {} undo steps", walk.made(&change)));
    }
    let shown = walk.shown(name);
    walk.take_back(change);
    if must_change && walk.shown(name) == shown {
        walk.problem(&format!("{at} changes nothing the field shows: {shown:?}"));
    }
}

/// The value a row plays, in the shape of a sample: a number's whole part (the one number of a list of them), a
/// choice's key (what the object holds, else what it plays), else what the object holds.
fn stored_value(row: &ResolvedRow, sample: &PlainValue) -> PlainValue {
    let one_of_list = |value: &PlainValue| match value {
        PlainValue::Names(names) if names.len() == 1 => names[0].parse().ok(),
        other => whole_part(other),
    };
    match sample {
        PlainValue::Whole(_) => {
            one_of_list(&row.effective).map_or(PlainValue::Nothing, PlainValue::Whole)
        }
        PlainValue::Text(_) if row.choices.is_some() => {
            let mut played = [&row.own, &row.effective].into_iter().chain(&row.default);
            played.find_map(PlainValue::choice_key).map_or(PlainValue::Nothing, PlainValue::Text)
        }
        _ => row.own.clone(),
    }
}

/// A number's lowest and highest entered, a step out from each and a drag past each kept there, a word refused, a
/// number past either limit taking that limit, one step from where it stands, and Bksp leaving it out where it takes
/// Bksp.
fn enter_numbers(
    walk: &mut UiPageWalk,
    field: &UiWalkedSetting,
    row: &ResolvedRow,
    (lowest, highest): (i64, i64),
) {
    let setlist = walk.window.session.document.setlist();
    let typed = |held: i64| numbered(&row.format, held, setlist);
    let ends = [(lowest, typed(lowest), UiOutward::Down), (highest, typed(highest), UiOutward::Up)];
    let past = [(typed(highest) + 1, highest), (typed(lowest) - 1, lowest)];
    for (held, shown, outward) in ends {
        let change = walk.begin(format!("{held} entered, then {outward:?} past it"));
        if !walk.type_in_box(&field.name, &shown.to_string()) {
            step_to_end(walk, field, outward.key());
        }
        let stored = walk.row(field).map(|row| stored_value(&row, &PlainValue::Whole(held)));
        if stored != Some(PlainValue::Whole(held)) {
            walk.problem(&format!("{}: {held} entered stores {stored:?}", field.at()));
        }
        keep_at_end(walk, field, outward);
        walk.take_back(change);
    }
    if refuse_words(walk, field) {
        for (typed_past, limit) in past {
            let change = walk.begin(format!("{typed_past} typed"));
            walk.type_in_box(&field.name, &typed_past.to_string());
            check_change(walk, field, change, UiExpected::Stored(PlainValue::Whole(limit)));
        }
    }
    step_once(walk, field);
    clear(walk, field);
    light_gauge(walk, field, row, (lowest, highest));
}

/// A gauge of choices, such as an Over: its picker's first and last choices typed in its box (nothing typed for a
/// choice that leaves it out), each stored, and a step out from either and a drag past either kept there; a word typed
/// refused; `[` and `]` once from where it stands; Bksp leaving it out.
fn step_through_choices(walk: &mut UiPageWalk, field: &UiWalkedSetting, row: &ResolvedRow) {
    let keys = FieldPicker::of(row).keys;
    let ends = [
        (keys.first().cloned().flatten(), UiOutward::Down),
        (keys.last().cloned().flatten(), UiOutward::Up),
    ];
    for (key, outward) in ends {
        let change = walk.begin(format!("{key:?} typed, then {outward:?} past it"));
        walk.type_in_box(&field.name, key.as_deref().unwrap_or_default());
        let stored = walk.row(field).and_then(|row| row.own.choice_key());
        if stored != key {
            walk.problem(&format!("{}: {key:?} typed stores {stored:?}", field.at()));
        }
        keep_at_end(walk, field, outward);
        walk.take_back(change);
    }
    refuse_words(walk, field);
    step_once(walk, field);
    clear(walk, field);
}

/// Texts that are no number typed in a number's box, each refused; false where the field opens no box.
fn refuse_words(walk: &mut UiPageWalk, field: &UiWalkedSetting) -> bool {
    NOT_NUMBERS.into_iter().all(|text| {
        let change = walk.begin(format!("{text} typed"));
        let is_typed = walk.type_in_box(&field.name, text);
        if is_typed {
            check_change(walk, field, change, UiExpected::Refused);
        } else {
            walk.take_back(change);
        }
        is_typed
    })
}

/// A gauge lights no segment at the number it fills from (zero where its range runs either side of zero, else its
/// lowest), and one at least at the next number (the user, 2026-12-14), typed as a person types them.
fn light_gauge(
    walk: &mut UiPageWalk,
    field: &UiWalkedSetting,
    row: &ResolvedRow,
    (lowest, highest): (i64, i64),
) {
    if !matches!(walk.control(&field.name), UiFieldControl::Gauge { .. }) {
        return;
    }
    let origin = if lowest < 0 && highest > 0 { 0 } else { lowest };
    let setlist = walk.window.session.document.setlist();
    let samples = [(origin, false), (origin + 1, true)]
        .map(|(held, is_lit)| (numbered(&row.format, held, setlist).to_string(), held, is_lit));
    for (typed, held, is_lit) in samples.into_iter().filter(|(_, held, _)| *held <= highest) {
        let change = walk.begin(format!("{typed} typed into a gauge"));
        if !walk.type_in_box(&field.name, &typed) {
            walk.take_back(change);
            return;
        }
        let lit = match walk.control(&field.name) {
            UiFieldControl::Gauge { lit, .. } => lit.iter().filter(|segment| **segment).count(),
            _ => 0,
        };
        if (lit > 0) != is_lit {
            walk.problem(&format!("{}: at {held} its gauge lights {lit} segments", field.at()));
        }
        walk.take_back(change);
    }
}

/// Press a bracket until the value stops moving, as a person steps a number only stepped to its end.
fn step_to_end(walk: &mut UiPageWalk, field: &UiWalkedSetting, key: Key) {
    walk.put_cursor(&field.name);
    for _ in 0..MOST_STEPS {
        let before = walk.row(field).map(|row| row.effective);
        walk.press(key);
        if walk.row(field).map(|row| row.effective) == before {
            return;
        }
    }
}

/// Which way out from an end of its range a value is pushed: down past its lowest, up past its highest.
#[derive(Clone, Copy, Debug)]
enum UiOutward {
    Down,
    Up,
}

impl UiOutward {
    /// The bracket that steps the value this way.
    fn key(self) -> Key {
        match self {
            UiOutward::Down => Key::Character('['),
            UiOutward::Up => Key::Character(']'),
        }
    }

    /// The pointer's places along a gauge as a drag goes this way, past the gauge's end from wherever the value stands:
    /// where it is pressed, two moves and where it is let go, as shares of the gauge's width.
    fn drag_places(self) -> [f64; DRAG_PLACES] {
        match self {
            UiOutward::Down => [DRAG_MIDDLE, DRAG_MIDDLE, -DRAG_PAST, -DRAG_PAST],
            UiOutward::Up => [DRAG_MIDDLE, DRAG_MIDDLE, 1.0 + DRAG_PAST, 1.0 + DRAG_PAST],
        }
    }
}

/// Where a drag along a gauge is pressed, and how far past either end of the gauge it goes, as shares of its width.
const DRAG_MIDDLE: f64 = 0.5;
const DRAG_PAST: f64 = 0.5;
/// The pointer's places a drag along a gauge sends: pressed, two moves, let go.
const DRAG_PLACES: usize = 4;

/// A value standing at an end of its range pushed out from it, by its bracket and, on a gauge, by a drag past that end
/// of its track, as a person does: each leaves the value where it was, the field showing it, with no refusal and no
/// undo step.
fn keep_at_end(walk: &mut UiPageWalk, field: &UiWalkedSetting, outward: UiOutward) {
    let is_gauge = matches!(walk.control(&field.name), UiFieldControl::Gauge { .. });
    let pushes = [Some(UiPush::Bracket), is_gauge.then_some(UiPush::Drag)];
    for push in pushes.into_iter().flatten() {
        let change = walk.begin(format!("{push:?} {outward:?} past its end"));
        let (own, shown) = (walk.row(field).map(|row| row.own), walk.shown(&field.name));
        walk.put_cursor(&field.name);
        match push {
            UiPush::Bracket => walk.press(outward.key()),
            UiPush::Drag => walk.drag_gauge(&field.name, &outward.drag_places()),
        }
        let at = format!("{}: {}", field.at(), change.what);
        let status = walk.window.session.status();
        if status.is_refusal {
            walk.problem(&format!("{at} is refused: {:?}", status.text));
        }
        if walk.made(&change) != 0 {
            walk.problem(&format!("{at} makes {} undo steps", walk.made(&change)));
        }
        if walk.row(field).map(|row| row.own) != own || walk.shown(&field.name) != shown {
            walk.problem(&format!("{at} moves the value from {shown:?}"));
        }
        walk.take_back(change);
    }
}

/// How a person pushes a value: by its bracket, or by a drag along its gauge.
#[derive(Clone, Copy, Debug)]
enum UiPush {
    Bracket,
    Drag,
}

/// A number given a value of its own, then Bksp leaves it out where its row takes Bksp.
fn clear(walk: &mut UiPageWalk, field: &UiWalkedSetting) {
    let change = walk.begin("a digit typed, then Bksp".to_string());
    walk.put_cursor(&field.name);
    walk.press(FIRST_DIGIT_KEY);
    let held = walk.row(field).filter(|held| held.own != PlainValue::Nothing);
    if held.as_ref().is_some_and(|held| held.can_clear) {
        walk.put_cursor(&field.name);
        walk.press(Key::Backspace);
        let own = walk.row(field).map(|row| row.own);
        if own != Some(PlainValue::Nothing) {
            walk.problem(&format!("{}: Bksp leaves {own:?}", field.at()));
        }
    }
    walk.take_back(change);
}

/// Every row of a choice's picker clicked, each storing its choice, one that cannot be taken refused with its reason;
/// the picker lists exactly the choices the setting offers; every field a choice brings onto the tab entered as every
/// field is; `]` moves it one choice.
fn pick_every_choice(
    walk: &mut UiPageWalk,
    field: &UiWalkedSetting,
    row: &ResolvedRow,
    entered: &UiEnteredSettings,
) {
    let picker = FieldPicker::of(row);
    let offered: BTreeSet<String> = row.choice_values().unwrap_or_default().into_iter().collect();
    let above = row.inherited.as_ref().and_then(|(_, value)| value.choice_key());
    let listed: BTreeSet<String> = picker.keys.iter().flatten().cloned().chain(above).collect();
    if listed != offered {
        walk.problem(&format!("{}: the picker lists {listed:?}, not {offered:?}", field.at()));
    }
    let shown_before = field_names(walk);
    let mut bringing = Vec::new();
    for (at, key) in picker.keys.iter().enumerate() {
        let change = walk.begin(format!("picking {key:?}"));
        if !pick(walk, field, at) {
            walk.take_back(change);
            continue;
        }
        if setting_fields(walk).iter().any(|shown| !shown_before.contains(&shown.key())) {
            bringing.push((at, key.clone()));
        }
        let expected = match (key, is_unavailable(row, key)) {
            (_, true) => UiExpected::Refused,
            (Some(key), false) => UiExpected::StoredOrRefused(PlainValue::Text(key.clone())),
            (None, false) => UiExpected::Anything,
        };
        check_change(walk, field, change, expected);
    }
    for (at, key) in bringing {
        enter_brought(walk, (field, at, &key), &shown_before, entered);
    }
    step_once(walk, field);
}

/// The row of a choice's picker at a place clicked, the picker opened by a click on its field; false, the problem
/// named, where the click opens no such row.
fn pick(walk: &mut UiPageWalk, field: &UiWalkedSetting, at: usize) -> bool {
    walk.put_cursor(&field.name);
    walk.click_place(&Focus::Field(field.name.clone()), UiClickCount::Single);
    let subwindow = walk.window.subwindow();
    let rows = subwindow_list(&subwindow);
    let Some(target) = rows.and_then(|list| list.rows.get(at)).map(|row| row.target) else {
        walk.problem(&format!("{}: a click opens no picker row {at}", field.at()));
        return false;
    };
    walk.click(target, UiClickCount::Single);
    true
}

/// A choice picked again, and each field it brings onto the tab entered as every field is, once for each choice of
/// each setting of that name on any page the walk meets (an oscillator's Type picking Drone brings Drone's Voices,
/// walked on the first track met), a choice among them bringing its own in turn; undo then takes the choice back.
fn enter_brought(
    walk: &mut UiPageWalk,
    (field, at, key): (&UiWalkedSetting, usize, &Option<String>),
    shown_before: &BTreeSet<String>,
    entered: &UiEnteredSettings,
) {
    let change = walk.begin(format!("{key:?} picked for its own fields"));
    if pick(walk, field, at) {
        let brought =
            setting_fields(walk).into_iter().filter(|shown| !shown_before.contains(&shown.key()));
        for shown in brought.collect::<Vec<_>>() {
            let (setting, brought) = (field.setting.name(), shown.setting.name());
            if entered.insert(format!("{setting} {key:?} brings {brought}")) {
                let control = walk.control(&shown.name);
                walk_setting(walk, &shown, &control, entered);
            }
        }
    }
    walk.take_back(change);
}

/// A heading More opened by a click, every setting that then stands under it entered as every field is, and the heading
/// closed by ENTER, which gives the page back; neither is an undo step.
fn open_and_close_more(
    walk: &mut UiPageWalk,
    (name, label): (&FieldId, &str),
    entered: &UiEnteredSettings,
) {
    let change = walk.begin(format!("a click on {label}"));
    let shown_before = field_names(walk);
    let place = Focus::Field(name.clone());
    walk.click_place(&place, UiClickCount::Single);
    let under: Vec<UiWalkedSetting> = setting_fields(walk)
        .into_iter()
        .filter(|shown| !shown_before.contains(&shown.key()))
        .collect();
    if under.is_empty() {
        walk.problem(&format!("{label}: a click shows nothing under it"));
    }
    for shown in under {
        entered.insert(format!("{} {}", walk.at, shown.at()));
        let control = walk.control(&shown.name);
        walk_setting(walk, &shown, &control, entered);
    }
    walk.window.session.navigation.trail_mut().top_mut().cursor = Some(place);
    walk.press(Key::Enter);
    if field_names(walk) != shown_before {
        walk.problem(&format!("{label}: ENTER does not close it"));
    }
    if walk.made(&change) != 0 {
        walk.problem(&format!("{label}: opening and closing it makes undo steps"));
    }
}

/// The fields of the page shown that change a setting, each by its identity.
fn field_names(walk: &UiPageWalk) -> BTreeSet<String> {
    setting_fields(walk).iter().map(UiWalkedSetting::key).collect()
}

/// `[` and `]` each pressed once from where the value stands, each changing what the field shows, or refused with its
/// reason; a choice goes round past either end, so only one with no other choice it can take may stay as it is, and a
/// number or a gauge of choices stays where it stands at the end the key steps toward (as `keep_at_end` holds).
fn step_once(walk: &mut UiPageWalk, field: &UiWalkedSetting) {
    for outward in [UiOutward::Down, UiOutward::Up] {
        let Some(row) = walk.row(field) else { return };
        let picker = FieldPicker::of(&row);
        let mut others = picker.keys.iter().enumerate().filter(|(at, _)| *at != picker.current);
        let has_no_other =
            row.choices.is_some() && others.all(|(_, other)| is_unavailable(&row, other));
        let key = outward.key();
        let change = walk.begin(format!("{key:?} once"));
        walk.put_cursor(&field.name);
        walk.press(key);
        let may_stay = has_no_other || is_at_end(&row, outward);
        let expected = if may_stay { UiExpected::Anything } else { UiExpected::Changed };
        check_change(walk, field, change, expected);
    }
}

/// Whether a value stands at the end of its range a step goes toward: a number at its lowest or highest, a gauge of
/// choices at its first or last; never a choice that goes round.
fn is_at_end(row: &ResolvedRow, outward: UiOutward) -> bool {
    if row.choices.is_some() {
        let offset = match outward {
            UiOutward::Down => -1,
            UiOutward::Up => 1,
        };
        return row.gauge().is_some() && FieldPicker::of(row).stepped_key(row, offset).is_none();
    }
    let Some((lowest, highest)) = row.range else { return false };
    let end = match outward {
        UiOutward::Down => lowest,
        UiOutward::Up => highest,
    };
    in_effect(row).unwrap_or(lowest) == end
}

/// Whether a picker's choice, by its key, is one the row offers but cannot take where the object stands; the choice
/// that leaves the setting out always can be.
fn is_unavailable(row: &ResolvedRow, key: &Option<String>) -> bool {
    key.as_ref().is_some_and(|key| {
        row.unavailable.iter().any(|value| value.choice_key().as_ref() == Some(key))
    })
}

/// A switch flipped every way a person flips it, each as one undo step changing what it shows, which undo takes back;
/// or refused with its reason.
fn flip_every_way(walk: &mut UiPageWalk, (name, label): (&FieldId, &str)) {
    for flip in FLIPS {
        let change = walk.begin(format!("{flip:?} on {label}"));
        walk.put_cursor(name);
        match flip {
            UiFlip::Press(key) => walk.press(key),
            UiFlip::SquareClicked => walk.choose(Command::Toggle),
            UiFlip::DoubleClicked => {
                walk.click_place(&Focus::Field(name.clone()), UiClickCount::Double);
            }
        }
        let is_refused = walk.is_refused_with_reason();
        if walk.made(&change) != 1 && !is_refused {
            walk.problem(&format!("{label}: {flip:?} does not flip the switch"));
        }
        take_back_shown(walk, (name, &format!("{label}: {flip:?}")), change, !is_refused);
    }
}

/// Texts typed, those with marks a file or a page gives a meaning among them, and one of the most characters, each
/// stored as typed; a longer one cut to the most characters, and one with invisible characters stored without them.
fn enter_texts(walk: &mut UiPageWalk, field: &UiWalkedSetting, row: &ResolvedRow) {
    let longest = row.text_limit.longest() as usize;
    let filled: String = WALKED_TEXT.chars().cycle().take(longest).collect();
    let visible = match row.control.typing_area() {
        Some(_) => VISIBLE_LINES,
        None => VISIBLE_TEXT,
    };
    let as_typed = [WALKED_TEXT].into_iter().chain(MARKED_TEXTS).chain([filled.as_str()]);
    let mut samples: Vec<(String, String)> =
        as_typed.map(|text| (text.to_string(), text.to_string())).collect();
    samples.push((format!("{filled}{WALKED_TEXT}"), filled.clone()));
    samples.push((INVISIBLE_TEXT.to_string(), visible.to_string()));
    for (typed, stored) in samples {
        let change = walk.begin(format!("{typed:?} typed"));
        if !walk.type_in_box(&field.name, &typed) {
            walk.take_back(change);
            return walk.problem(&format!("{}: ENTER opens no box", field.at()));
        }
        check_change(walk, field, change, UiExpected::Stored(PlainValue::Text(stored)));
    }
}

/// A prompt's box opens on ENTER; a text typed there is stored, or refused with its reason.
fn enter_prompted(walk: &mut UiPageWalk, field: &UiWalkedSetting) {
    let change = walk.begin("a text typed in its prompt".to_string());
    if !walk.type_in_box(&field.name, WALKED_TEXT) {
        walk.take_back(change);
        return walk.problem(&format!("{}: ENTER opens no box", field.at()));
    }
    if walk.made(&change) != 1 && !walk.is_refused_with_reason() {
        walk.problem(&format!("{}: a typed text is neither stored nor refused", field.at()));
    }
    check_change(walk, field, change, UiExpected::Anything);
}

/// ENTER on a field edited on a page or dialog of its own opens it, and ESC from a page it opened goes back.
fn open_editor(walk: &mut UiPageWalk, (name, label): (&FieldId, &str)) {
    let address = walk.window.page_address().clone();
    walk.put_cursor(name);
    walk.press(Key::Enter);
    let is_page_opened = *walk.window.page_address() != address;
    if is_page_opened {
        walk.press(Key::Escape);
        if *walk.window.page_address() != address {
            walk.problem(&format!("{label}: ESC does not go back from its page"));
        }
    }
    let is_opened = walk.window.has_subwindow() || is_page_opened;
    if !is_opened {
        walk.problem(&format!(
            "{label}: ENTER opens nothing to edit it in: {}",
            walk.window.session.status().text
        ));
    }
}

/// A step put in on the page of its own a setting is edited on: its field then shows something other than none, and
/// undo gives back what it showed before, none where nothing was set and the field has no text of its own.
fn put_in_step(walk: &mut UiPageWalk, field: &UiWalkedSetting, row: &ResolvedRow) {
    let at = field.at();
    let shown = |walk: &UiPageWalk| walk.field(field).map(|field| field.value_text);
    let before = shown(walk);
    let shows_none = before.as_deref() == Some(MSG_NONE_SHOWN);
    if row.shown.is_none() && shows_none == row.is_set {
        walk.problem(&format!("{at} shows {before:?}, set: {}", row.is_set));
    }
    let change = walk.begin("a step put in on its page".to_string());
    walk.put_cursor(&field.name);
    for key in [Key::Enter, INSERT_STEP_KEY, Key::Escape] {
        walk.press(key);
    }
    let made = walk.made(&change);
    if made != 1 {
        walk.problem(&format!("{at}: Insert step on its page makes {made} undo steps"));
    }
    let holding = shown(walk);
    if holding.as_deref().is_none_or(|text| text == MSG_NONE_SHOWN) {
        walk.problem(&format!("{at} shows {holding:?} with a step put in"));
    }
    walk.take_back(change);
    let cleared = shown(walk);
    if cleared != before {
        walk.problem(&format!("{at} shows {cleared:?} with the step taken back, not {before:?}"));
    }
}

/// The fields of the page shown that change a setting.
fn setting_fields(walk: &UiPageWalk) -> Vec<UiWalkedSetting> {
    let UiPageDescription::Details(page) = &*walk.window.describe_page() else {
        return Vec::new();
    };
    let settings = page.column_fields().filter_map(|field| {
        let subject = field.subject.as_ref()?;
        let (rows, setting) =
            subject.row().filter(|_| matches!(subject.id, FieldId::Setting { .. }))?;
        let label = field.label.clone();
        Some(UiWalkedSetting { name: subject.id.clone(), label, rows: rows.clone(), setting })
    });
    settings.collect()
}

impl UiPageWalk {
    /// What the page shown shows of a field; None where it shows no such field.
    fn shown(&self, name: &FieldId) -> Option<UiShownField> {
        let UiPageDescription::Details(page) = &*self.window.describe_page() else { return None };
        page.field(name).map(|field| UiShownField {
            value: field.value_text.clone(),
            control: field.control.clone(),
            source: field.source_text.clone(),
        })
    }

    /// How the page shown draws a field; fixed where it shows no such field.
    fn control(&self, name: &FieldId) -> UiFieldControl {
        let control = match &*self.window.describe_page() {
            UiPageDescription::Details(page) => page.field(name).map(|field| field.control.clone()),
            _ => None,
        };
        control.unwrap_or(UiFieldControl::Fixed)
    }
}
