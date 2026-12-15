// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every setting a tab places, entered as a person enters it, with samples its declaration gives: a number's lowest and
//! highest typed in its box (or stepped to, where it is only stepped), a step past either refused with its reason, a
//! word typed in a number's box refused, and a number past its limits typed taking the nearest; each of a choice's
//! values picked in its picker, one that cannot be taken where the object stands refused; a switch flipped by ENTER and
//! by Space; a text typed, at its longest and past it, and a name already taken refused. Each value is stored and
//! shown, each field is drawn as its setting's kind is (a kind that lists its values a picker of exactly those), and
//! undo gives the set back after each change. A setting the walk cannot enter fails, named by its object and key.

use std::collections::BTreeSet;

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::objects::generators::{accompaniment, arp, chords, musician, timing};
use llamatron_session::document::addressed::SharedRows;
use llamatron_session::document::shown_numbers::{numbered, whole_part};
use llamatron_session::document::shown_rows::shown_row;
use llamatron_session::document::sound_tabs::{mixer_pages, SoundRow};
use llamatron_session::input::key::Key;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_NOT_BUILT;

use super::{UiChange, UiPageWalk};
use crate::description::details::{UiFieldControl, UiFieldDescription, UiFieldEdit};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::details::picker_of;
use crate::testing::subwindow_list;
use crate::window::cursor_place::{UiCursorPlace, UiFieldName};
use crate::window::input::{UiClickCount, UiTextEntry, UiUserInput};

/// The keys this file presses, each by what it does here.
const FIRST_DIGIT_KEY: Key = Key::Character('1');

/// A text typed into a setting offered as any text, and a word typed into a number's box.
const WALKED_TEXT: &str = "Walked";
/// The most steps a walk takes a number only stepped to either end.
const MOST_STEPS: usize = 2000;

/// What a setting's declaration says it takes, which decides how a person enters it.
#[derive(Debug, PartialEq)]
enum UiTakes {
    Number { lowest: i64, highest: i64 },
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
            _ if row.choices.is_some() => UiTakes::Choice,
            ControlKind::Prompted => UiTakes::Prompted,
            ControlKind::TextArea(_) => UiTakes::Text,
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

/// The settings edited on a page of their own that is not built yet, whose ENTER says so, by their labels: an
/// Accompaniment's Bar, an Arp's Offsets, a Chords generator's chords, a Musician's Sections and a Timing part's steps.
const NOT_BUILT: [&str; 8] = [
    accompaniment::MSG_BAR_LABEL,
    arp::MSG_OFFSETS_LABEL,
    chords::MSG_LABEL,
    musician::MSG_SECTIONS_CAPTION,
    timing::MSG_RUSH_STEPS_LABEL,
    timing::MSG_DRAG_STEPS_LABEL,
    timing::MSG_SHORTEN_STEPS_LABEL,
    timing::MSG_GLIDE_STEPS_LABEL,
];

/// A setting's field on the tab: where it is, and what it changes.
struct UiWalkedSetting {
    name: UiFieldName,
    rows: SharedRows,
    setting: SettingId,
}

impl UiWalkedSetting {
    /// The field named in a problem: its label and its setting's file key.
    fn at(&self) -> String {
        format!("{} ({})", self.name.label, self.setting.name())
    }
}

/// Every field of the tab: a setting entered as its declaration says, a switch of a row of names flipped, and every
/// other one of a fixed text, of a page of its own or of several choices; the settings entered are added to a list.
pub(super) fn walk(walk: &mut UiPageWalk, entered: &mut BTreeSet<String>) {
    let UiPageDescription::Details(page) = &*walk.window.describe_page() else { return };
    let page = page.clone();
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let fields: Vec<(UiFieldName, UiFieldDescription)> = columns
        .flat_map(|column| {
            column.fields.iter().map(move |field| (column.name_of(field), field.clone()))
        })
        .collect();
    for (name, field) in fields {
        // A field is reached by its column's heading and its label, so the first of two alike is the one reached.
        if page.field(&name).is_none_or(|reached| reached.target != field.target) {
            continue;
        }
        match field.edit.clone() {
            Some(UiFieldEdit::Setting { rows, setting }) => {
                let walked = UiWalkedSetting { name, rows, setting };
                walk_setting(walk, &walked, &field.control);
                entered.insert(format!("{} {}", walk.at, walked.at()));
            }
            Some(UiFieldEdit::Switch { .. }) => flip(walk, &name, Key::Enter),
            Some(
                UiFieldEdit::Name
                | UiFieldEdit::CurrentSong
                | UiFieldEdit::Size
                | UiFieldEdit::KitVoice { .. },
            ) => {}
            None if field.control == UiFieldControl::OwnEditor => open_editor(walk, &name),
            None if matches!(
                field.control,
                UiFieldControl::Fixed | UiFieldControl::MultiPicker
            ) => {}
            None => walk.problem(&format!("nothing changes the field {}", name.label)),
        }
    }
}

impl UiPageWalk {
    fn row(&self, field: &UiWalkedSetting) -> Option<ResolvedRow> {
        field.rows.row(&self.window.session.document, field.setting)
    }

    /// The cursor put on a field by a click, nothing left open over the page.
    fn put_cursor(&mut self, name: &UiFieldName) {
        self.close_subwindow();
        self.click_place(&UiCursorPlace::Field(name.clone()), UiClickCount::Single);
        self.close_subwindow();
    }

    /// A field of the page shown: by its name, else, where a change named its column anew, by its label and setting.
    fn field(&self, field: &UiWalkedSetting) -> Option<UiFieldDescription> {
        let shown = self.window.describe_page();
        let UiPageDescription::Details(page) = &*shown else { return None };
        if let Some(found) = page.field(&field.name) {
            return Some(found.clone());
        }
        let is_it = |shown: &&UiFieldDescription| {
            shown.label == field.name.label
                && matches!(&shown.edit, Some(UiFieldEdit::Setting { setting, .. }) if *setting == field.setting)
        };
        let found = page.fields().find(is_it).cloned();
        found
    }

    /// Type a text into the box ENTER opens on a field, and answer it; false where no box opened.
    fn type_in_box(&mut self, name: &UiFieldName, text: &str) -> bool {
        self.put_cursor(name);
        self.press(Key::Enter);
        let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &self.window.subwindow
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

/// A setting entered as its declaration says, the set given back by undo after each change.
fn walk_setting(walk: &mut UiPageWalk, field: &UiWalkedSetting, control: &UiFieldControl) {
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
        UiTakes::Choice => pick_every_choice(walk, field, &row),
        UiTakes::Flag => {
            flip(walk, &field.name, Key::Enter);
            flip(walk, &field.name, Key::Space);
        }
        UiTakes::Text => enter_texts(walk, field, &row),
        UiTakes::Prompted => enter_prompted(walk, field),
        UiTakes::Editor => open_editor(walk, &field.name),
    }
}

/// What a change must do: store a value, or be refused with its reason where the object takes it, as a choice the
/// object cannot take where it stands is; be refused; or anything.
enum UiExpected {
    Stored(PlainValue),
    StoredOrRefused(PlainValue),
    Refused,
    Anything,
}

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
                let said = &walk.window.notice.text;
                walk.problem(&format!("{at} stores {stored:?}, not {value:?}: {said}"));
            }
        }
        UiExpected::Refused | UiExpected::Anything => {}
    }
    if let Some(row) = &row {
        let shown = shown_row(row, walk.window.session.document.setlist()).text;
        let on_page = walk.field(field).map(|shown| shown.value_text);
        if on_page.as_ref() != Some(&shown) {
            walk.problem(&format!("{at} shows {on_page:?}, not {shown:?}"));
        }
    }
    if walk.made(&change) > 1 {
        walk.problem(&format!("{at} makes {} undo steps", walk.made(&change)));
    }
    walk.take_back(change);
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

/// A number's lowest and highest entered, a step past each refused, a word refused, a number past its limits taking the
/// nearest, one step from where it stands, and Bksp leaving it out where it takes Bksp.
fn enter_numbers(
    walk: &mut UiPageWalk,
    field: &UiWalkedSetting,
    row: &ResolvedRow,
    (lowest, highest): (i64, i64),
) {
    let setlist = walk.window.session.document.setlist();
    let typed = |held: i64| numbered(&row.format, held, setlist);
    let ends = [
        (lowest, typed(lowest), Key::Character('[')),
        (highest, typed(highest), Key::Character(']')),
    ];
    let past_highest = (typed(highest) + 1).to_string();
    for (held, shown, past) in ends {
        let change = walk.begin(format!("{held} entered, then {past:?} past it"));
        if !walk.type_in_box(&field.name, &shown.to_string()) {
            step_to_end(walk, &field.name, past);
        }
        let stored = walk.row(field).map(|row| stored_value(&row, &PlainValue::Whole(held)));
        if stored != Some(PlainValue::Whole(held)) {
            walk.problem(&format!("{}: {held} entered stores {stored:?}", field.at()));
        }
        walk.put_cursor(&field.name);
        walk.press(past);
        check_change(walk, field, change, UiExpected::Refused);
    }
    let change = walk.begin("a word typed".to_string());
    if walk.type_in_box(&field.name, WALKED_TEXT) {
        check_change(walk, field, change, UiExpected::Refused);
        let change = walk.begin(format!("{past_highest} typed"));
        walk.type_in_box(&field.name, &past_highest);
        check_change(walk, field, change, UiExpected::Stored(PlainValue::Whole(highest)));
    } else {
        walk.take_back(change);
    }
    let change = walk.begin("] once".to_string());
    walk.put_cursor(&field.name);
    walk.press(Key::Character(']'));
    check_change(walk, field, change, UiExpected::Anything);
    clear(walk, field);
    light_gauge(walk, field, row, (lowest, highest));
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
            UiFieldControl::Gauge { lit } => lit.iter().filter(|segment| **segment).count(),
            _ => 0,
        };
        if (lit > 0) != is_lit {
            walk.problem(&format!("{}: at {held} its gauge lights {lit} segments", field.at()));
        }
        walk.take_back(change);
    }
}

/// Press a bracket until it is refused, as a person steps a number only stepped to its end.
fn step_to_end(walk: &mut UiPageWalk, name: &UiFieldName, key: Key) {
    walk.put_cursor(name);
    for _ in 0..MOST_STEPS {
        walk.press(key);
        if walk.window.notice.is_refusal {
            return;
        }
    }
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
/// the picker lists exactly the choices the setting offers; `]` moves it one choice.
fn pick_every_choice(walk: &mut UiPageWalk, field: &UiWalkedSetting, row: &ResolvedRow) {
    let picker = picker_of(row);
    let offered: BTreeSet<String> = row.choice_values().unwrap_or_default().into_iter().collect();
    let above = row.inherited.as_ref().and_then(|(_, value)| value.choice_key());
    let listed: BTreeSet<String> = picker.keys.iter().flatten().cloned().chain(above).collect();
    if listed != offered {
        walk.problem(&format!("{}: the picker lists {listed:?}, not {offered:?}", field.at()));
    }
    for (at, key) in picker.keys.iter().enumerate() {
        let change = walk.begin(format!("picking {key:?}"));
        walk.put_cursor(&field.name);
        walk.click_place(&UiCursorPlace::Field(field.name.clone()), UiClickCount::Single);
        let rows = subwindow_list(&walk.window.subwindow);
        let Some(target) = rows.and_then(|list| list.rows.get(at)).map(|row| row.target) else {
            walk.problem(&format!("{}: a click opens no picker row {at}", field.at()));
            walk.take_back(change);
            continue;
        };
        walk.click(target, UiClickCount::Single);
        let is_unavailable = key.as_ref().is_some_and(|key| {
            row.unavailable.iter().any(|value| value.choice_key().as_ref() == Some(key))
        });
        let expected = match (key, is_unavailable) {
            (_, true) => UiExpected::Refused,
            (Some(key), false) => UiExpected::StoredOrRefused(PlainValue::Text(key.clone())),
            (None, false) => UiExpected::Anything,
        };
        check_change(walk, field, change, expected);
    }
    let change = walk.begin("] once".to_string());
    walk.put_cursor(&field.name);
    walk.press(Key::Character(']'));
    check_change(walk, field, change, UiExpected::Anything);
}

/// A switch flipped by a key, as one undo step, which undo takes back.
fn flip(walk: &mut UiPageWalk, name: &UiFieldName, key: Key) {
    let change = walk.begin(format!("{key:?} on {}", name.label));
    walk.put_cursor(name);
    walk.press(key);
    if walk.made(&change) != 1 && !walk.is_refused_with_reason() {
        walk.problem(&format!("{}: {key:?} does not flip the switch", name.label));
    }
    walk.take_back(change);
}

/// A text typed, and at its longest where it has one, stored; past its longest, and a name another item has, refused.
fn enter_texts(walk: &mut UiPageWalk, field: &UiWalkedSetting, row: &ResolvedRow) {
    let mut samples = vec![(WALKED_TEXT.to_string(), true)];
    if let Some(longest) = row.longest {
        samples.push((WALKED_TEXT.repeat(longest).chars().take(longest).collect(), true));
        samples.push((WALKED_TEXT.repeat(longest + 1).chars().take(longest + 1).collect(), false));
    }
    samples.extend(row.names_taken.first().map(|taken| (taken.clone(), false)));
    for (text, is_valid) in samples {
        let change = walk.begin(format!("{text:?} typed"));
        if !walk.type_in_box(&field.name, &text) {
            walk.take_back(change);
            return walk.problem(&format!("{}: ENTER opens no box", field.at()));
        }
        let expected = match is_valid {
            true => UiExpected::Stored(PlainValue::Text(text)),
            false => UiExpected::Refused,
        };
        check_change(walk, field, change, expected);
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

/// ENTER on a field edited on a page or dialog of its own opens it; where that page is not built yet, ENTER says so,
/// and the field is one of those known not to be built.
fn open_editor(walk: &mut UiPageWalk, name: &UiFieldName) {
    let address = walk.window.page_address().clone();
    walk.put_cursor(name);
    walk.press(Key::Enter);
    let is_opened = walk.window.has_subwindow() || *walk.window.page_address() != address;
    let not_built = named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, name.label.as_str().into())]);
    let is_not_built = walk.window.notice.text == not_built;
    let is_known = NOT_BUILT.contains(&name.label.as_str());
    if !is_opened && !(is_not_built && is_known) {
        walk.problem(&format!(
            "{}: ENTER opens nothing to edit it in: {}",
            name.label, walk.window.notice.text
        ));
    }
    if is_opened && is_known {
        walk.problem(&format!("{} is built now: take it out of the walk's list", name.label));
    }
}

/// Each effect chosen in a mixer's first effect block, by a click on its FX choice and on its row in the picker, shows
/// its own settings in the block, each entered as every setting is; undo then takes the choice back.
pub(super) fn walk_every_effect(walk: &mut UiPageWalk, entered: &mut BTreeSet<String>) {
    let document = &walk.window.session.document;
    let Some(page) = mixer_pages(document).into_iter().next() else { return };
    let tab = page.mixer_tab(document);
    let block = tab.columns.first().and_then(|column| column.fields.first()).map(|field| field.row);
    let Some(SoundRow::Block { setting: effect, .. }) = block else {
        return walk.problem("a mixer's first column is not its first effect block");
    };
    let shown = setting_fields(walk);
    let Some(choice) = shown.iter().find(|field| field.setting == effect) else {
        return walk.problem("the mixer's page shows no FX choice");
    };
    let choice =
        UiWalkedSetting { name: choice.name.clone(), rows: choice.rows.clone(), setting: effect };
    let Some(row) = walk.row(&choice) else { return };
    let (keys, empty) = (picker_of(&row).keys, row.effective.choice_key());
    // The effects are walked where the block starts empty, as on a new set.
    if keys.first() != Some(&empty) {
        return;
    }
    let names: BTreeSet<String> = shown.iter().map(|field| format!("{:?}", field.name)).collect();
    for (at, key) in keys.iter().enumerate().filter(|(_, key)| key.is_some() && **key != empty) {
        let change = walk.begin(format!("{key:?} chosen"));
        walk.put_cursor(&choice.name);
        walk.click_place(&UiCursorPlace::Field(choice.name.clone()), UiClickCount::Single);
        let rows = subwindow_list(&walk.window.subwindow);
        let target = rows.and_then(|list| list.rows.get(at)).map(|row| row.target);
        if let Some(target) = target {
            walk.click(target, UiClickCount::Single);
        }
        let added: Vec<UiWalkedSetting> = setting_fields(walk)
            .into_iter()
            .filter(|field| !names.contains(&format!("{:?}", field.name)))
            .collect();
        if added.is_empty() {
            walk.problem(&format!("{key:?} shows no settings in its block"));
        }
        for field in &added {
            let control = walk.control(&field.name);
            walk_setting(walk, field, &control);
            entered.insert(format!("{} {key:?} {}", walk.at, field.setting.name()));
        }
        walk.take_back(change);
    }
}

/// The fields of the page shown that change a setting.
fn setting_fields(walk: &UiPageWalk) -> Vec<UiWalkedSetting> {
    let UiPageDescription::Details(page) = &*walk.window.describe_page() else {
        return Vec::new();
    };
    let columns = page.groups.iter().flat_map(|group| &group.columns);
    let fields = columns
        .flat_map(|column| column.fields.iter().map(move |field| (column.name_of(field), field)));
    // A field is reached by its column's heading and its label, so the first of two alike is the one reached.
    let reached = fields.filter(|(name, field)| {
        page.field(name).is_some_and(|reached| reached.target == field.target)
    });
    let settings = reached.filter_map(|(name, field)| match field.edit.clone()? {
        UiFieldEdit::Setting { rows, setting } => Some(UiWalkedSetting { name, rows, setting }),
        _ => None,
    });
    settings.collect()
}

impl UiPageWalk {
    /// How the page shown draws a field; fixed where it shows no such field.
    fn control(&self, name: &UiFieldName) -> UiFieldControl {
        let control = match &*self.window.describe_page() {
            UiPageDescription::Details(page) => page.field(name).map(|field| field.control.clone()),
            _ => None,
        };
        control.unwrap_or(UiFieldControl::Fixed)
    }
}
