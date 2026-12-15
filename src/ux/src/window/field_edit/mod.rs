// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field of a page drawn from the open set changed through the session, written once for every page: `[` and `]`
//! step a number by its strides or a choice in its picker's order, `Bksp` gives the setting back to what it plays when
//! left out, digits type a number (all of a number's digits one undo step), a gauge is dragged (one drag one undo step,
//! Shift moving it a tenth as far), a switch flips, a choice is picked, and a text is typed in a box, the page's name
//! renaming what the page shows. Each action is one step of the set's history; a refusal is lit in the status and the
//! value kept.

use llamatron_core::data::Data;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::picker::EndBehavior;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::addressed::AddressedObject as _;
use llamatron_model::addresses::SceneRef;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::fields::shown_numbers::numbered;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::scene;
use llamatron_session::document::history::Renames;
use llamatron_session::document::{Document, GestureStart};
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::{
    MSG_RENAME_PATTERN_PROMPT, MSG_RENAME_SCALE_PROMPT, MSG_RENAME_SCENE_PROMPT,
    MSG_RENAME_SONG_PROMPT, MSG_RENAME_TRACK_PROMPT, MSG_RENAME_VOICE_PROMPT,
};
use llamatron_strings::text::window::MSG_WINDOW_REFUSAL;

use crate::actions::UiActionScope;
use crate::description::details::{UiFieldControl, UiFieldDescription, UiFieldEdit};
use crate::description::sidebar::UiModeId;
use crate::looks::details::{picker_of, UiPickerChoices};
use crate::looks::lists::songs_by_name;
use crate::subwindows::confirmation::UiConfirmation;
use crate::window::cursor_place::{UiCursorPlace, UiFieldName};
use crate::window::input::{UiDragPhase, UiDragStep};
use crate::window::page_address::UiPageAddress;
use crate::window::targets::UiTargetTable;
use crate::window::UiWindow;

#[cfg(test)]
mod tests;

/// The steps of `[` and `]` a drag across a gauge's whole width moves it: twenty, as a percentage's fives take, at
/// two-thirds of that pace (the user, 2026-12-14).
const DRAG_STEPS_ACROSS: f64 = 20.0 * 2.0 / 3.0;
/// How much slower a drag with Shift pressed steps a gauge.
const FINE_DRAG: f64 = 10.0;

/// What a person does to a field: steps it, clears it, types a digit into it, flips it, drags along it, or opens the
/// box its value is typed in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UiFieldInput {
    Step(i64),
    Clear,
    Digit(char),
    Flip,
    Drag(UiDragStep),
    Prompt,
}

/// The digits typed into a field, or on a row of a pattern's steps, so far, and where the gesture of typing them began,
/// so that the number's digits are one step.
#[derive(Clone, PartialEq)]
pub struct UiTypedDigits {
    place: UiCursorPlace,
    text: String,
    start: GestureStart,
}

impl UiTypedDigits {
    /// The digits typed on a place so far, from where their gesture began.
    pub fn on(place: UiCursorPlace, text: String, start: GestureStart) -> UiTypedDigits {
        UiTypedDigits { place, text, start }
    }

    /// The digits typed so far on a place; none where they were typed elsewhere.
    pub fn text_on(&self, place: &UiCursorPlace) -> Option<&str> {
        (self.place == *place).then_some(self.text.as_str())
    }
}

/// A drag along a gauge as it began: where the pointer was along the gauge, the steps of `[` and `]` it has moved the
/// gauge so far, and where its gesture began, so that the drag is one step.
#[derive(Clone, Copy, PartialEq)]
pub struct UiDragStart {
    pointer: f64,
    moved: i64,
    start: GestureStart,
}

impl UiWindow {
    /// What an input does to a field of the page shown, the cursor put on it; nothing on a field the page does not let
    /// be changed.
    pub(crate) fn edit_field(&mut self, name: UiFieldName, input: UiFieldInput) {
        self.trail.top_mut().cursor = Some(UiCursorPlace::Field(name.clone()));
        let Some(field) = self.live_page().and_then(|page| page.field(&name).cloned()) else {
            return;
        };
        let Some(edit) = field.edit.clone() else {
            return;
        };
        if edit == UiFieldEdit::CurrentSong {
            if let UiFieldInput::Step(by) = input {
                self.step_song(by);
            }
            return;
        }
        if edit == UiFieldEdit::Size {
            return self.edit_size(input);
        }
        match input {
            UiFieldInput::Prompt => self.open_prompt(name, &field, &edit),
            UiFieldInput::Step(by) => match self.stepped_choice(&edit, by) {
                Some(key) => self.change_field(&edit, FieldEdit::Choose(key.as_deref())),
                None => self.change_field(&edit, FieldEdit::Step(by)),
            },
            UiFieldInput::Clear => self.change_field(&edit, FieldEdit::Clear),
            UiFieldInput::Flip => self.change_field(&edit, FieldEdit::Flip),
            UiFieldInput::Digit(digit) => self.type_digit(name, &edit, digit),
            UiFieldInput::Drag(step) => self.drag_gauge(&field, &edit, step),
        }
    }

    /// Store the choice of a picker's row in the field it was opened from.
    pub(crate) fn choose_for_field(&mut self, name: &UiFieldName, row: usize) {
        let Some(edit) = self.field_edit(name) else {
            return;
        };
        if edit == UiFieldEdit::CurrentSong {
            return self.choose_song(row);
        }
        let key = self
            .field_row(&edit)
            .and_then(|row_facts| picker_of(&row_facts).keys.get(row).cloned());
        if let Some(key) = key {
            self.change_field(&edit, FieldEdit::Choose(key.as_deref()));
        }
    }

    /// Store a text typed in a field's box: a setting's value, or the page's new name.
    pub(crate) fn type_into_field(&mut self, name: &UiFieldName, text: &str) {
        if let Some(edit) = self.field_edit(name) {
            self.change_field(&edit, FieldEdit::Type(text));
        }
    }

    /// The switch the page's cursor is on, where the keys are on the page; none on any other field or place.
    pub(crate) fn toggle_under_cursor(&self) -> Option<UiFieldName> {
        if self.key_scope() != UiActionScope::Page {
            return None;
        }
        let (name, field) = self.field_under_cursor()?;
        matches!(field.control, UiFieldControl::Toggle { .. }).then_some(name)
    }

    /// The field the page's cursor is on, by its name; none where the cursor is on no field of the page shown.
    pub(crate) fn field_under_cursor(&self) -> Option<(UiFieldName, UiFieldDescription)> {
        let page = self.live_page()?;
        let table = UiTargetTable::of(page.places());
        let Some(UiCursorPlace::Field(name)) = table.place(page.cursor?).cloned() else {
            return None;
        };
        let field = page.field(&name)?.clone();
        Some((name, field))
    }

    /// What a field of the page shown changes.
    fn field_edit(&self, name: &UiFieldName) -> Option<UiFieldEdit> {
        self.live_page()?.field(name)?.edit.clone()
    }

    /// The facts of the setting a field changes; none for the page's name.
    fn field_row(&self, edit: &UiFieldEdit) -> Option<ResolvedRow> {
        match edit {
            UiFieldEdit::Setting { rows, setting } | UiFieldEdit::Switch { rows, setting, .. } => {
                rows.row(self.session.document.scope(), *setting)
            }
            UiFieldEdit::Name
            | UiFieldEdit::CurrentSong
            | UiFieldEdit::Size
            | UiFieldEdit::KitVoice { .. } => None,
        }
    }

    /// Change what a field changes, as one step of the set's history; a refusal is lit in the status and nothing
    /// changes. A row of names' switch only flips, and the page's name is only typed.
    fn change_field(&mut self, edit: &UiFieldEdit, change: FieldEdit<'_>) {
        let done = match (edit, change) {
            (UiFieldEdit::Setting { rows, setting }, _) => {
                self.session.document.change_set_in(|edited| rows.edit(edited, *setting, change))
            }
            (UiFieldEdit::Switch { rows, setting, name }, FieldEdit::Flip) => {
                let switch = FieldEdit::Switch(name);
                self.session.document.change_set_in(|edited| rows.edit(edited, *setting, switch))
            }
            (UiFieldEdit::Name, FieldEdit::Type(text)) => self.rename(text.trim()),
            (UiFieldEdit::KitVoice { number }, FieldEdit::Type(text)) => {
                self.rename_voice(*number, text)
            }
            (UiFieldEdit::KitVoice { number }, FieldEdit::Clear) => self.rename_voice(*number, ""),
            (
                UiFieldEdit::Switch { .. }
                | UiFieldEdit::Name
                | UiFieldEdit::CurrentSong
                | UiFieldEdit::Size
                | UiFieldEdit::KitVoice { .. },
                _,
            ) => Ok(()),
        };
        match done {
            Ok(()) => {
                self.session.document.record_edit();
            }
            Err(refusal) => self.show_failure(refusal_text(&refusal)),
        }
    }

    /// Make the song of a row of the set's songs by name current, or, on the row past them, add a song.
    fn choose_song(&mut self, row: usize) {
        if row < songs_by_name(&self.session.document).len() {
            self.load_song(row);
        } else {
            self.add_song();
        }
    }

    /// Make the song before or after the current one current, among the set's songs by name, stopping at either end.
    fn step_song(&mut self, by: i64) {
        let songs = songs_by_name(&self.session.document);
        let current = self.session.document.current_song_name();
        let Some(at) = songs.iter().position(|name| name == current) else {
            return;
        };
        let last = songs.len().saturating_sub(1);
        let stepped = at.saturating_add_signed(isize::try_from(by).unwrap_or_default()).min(last);
        if stepped != at {
            self.load_song(stepped);
        }
    }

    /// The key of the choice a step moves a choice field to, in its picker's order, past the choices that cannot be
    /// taken, stopping at either end, or going round where its picker does; none for a field of no choices.
    fn stepped_choice(&self, edit: &UiFieldEdit, by: i64) -> Option<Option<String>> {
        let row = self.field_row(edit).filter(|row| row.choices.is_some())?;
        let UiPickerChoices { shown, keys } = picker_of(&row);
        let current = usize::try_from(shown.current).unwrap_or_default();
        let is_taken = |key: &Option<String>| {
            let mut unavailable = row.unavailable.iter().filter_map(PlainValue::choice_key);
            key.as_ref().is_none_or(|key| !unavailable.any(|each| each == *key))
        };
        let places: Vec<usize> =
            (0..keys.len()).filter(|at| *at == current || is_taken(&keys[*at])).collect();
        let at = places.iter().position(|place| *place == current)? as i64;
        let count = places.len() as i64;
        let moved = match row.picker.ends {
            EndBehavior::Stop => (at + by).clamp(0, count - 1),
            EndBehavior::Wrap => (at + by).rem_euclid(count),
        };
        keys.get(*places.get(usize::try_from(moved).ok()?)?).cloned()
    }

    /// A digit typed into a number field: it ends the number typed so far on that field, else starts a new one, and the
    /// number is stored as typed.
    fn type_digit(&mut self, name: UiFieldName, edit: &UiFieldEdit, digit: char) {
        let gesture = self.session.document.gesture_start();
        let visit = self.trail.top_mut();
        let typed = match visit.typed.take() {
            Some(mut typed) if typed.place == UiCursorPlace::Field(name.clone()) => {
                typed.text.push(digit);
                typed
            }
            _ => UiTypedDigits {
                place: UiCursorPlace::Field(name),
                text: digit.to_string(),
                start: gesture,
            },
        };
        self.session.document.continue_gesture(typed.start);
        let text = typed.text.clone();
        self.trail.top_mut().typed = Some(typed);
        self.change_field(edit, FieldEdit::Type(&text));
    }

    /// A step of a drag along a gauge: from the value it had where the drag began, the gauge moves the steps `[` and
    /// `]` take, one for each share of its width the pointer has gone (`DRAG_STEPS_ACROSS`), a tenth as many with
    /// Shift pressed; every step after the first joins the drag's one undo step.
    fn drag_gauge(&mut self, field: &UiFieldDescription, edit: &UiFieldEdit, step: UiDragStep) {
        if !matches!(field.control, UiFieldControl::Gauge { .. }) {
            return;
        }
        let gesture = self.session.document.gesture_start();
        let visit = self.trail.top_mut();
        let start = match visit.drag.filter(|_| step.phase != UiDragPhase::Start) {
            Some(start) => start,
            None => UiDragStart { pointer: step.fraction, moved: 0, start: gesture },
        };
        let pace =
            if step.modifiers.shift { DRAG_STEPS_ACROSS / FINE_DRAG } else { DRAG_STEPS_ACROSS };
        let moved = ((step.fraction - start.pointer) * pace).trunc() as i64;
        visit.drag = (step.phase != UiDragPhase::End).then_some(UiDragStart { moved, ..start });
        for _ in 0..(moved - start.moved).abs() {
            self.session.document.continue_gesture(start.start);
            self.change_field(edit, FieldEdit::Step((moved - start.moved).signum()));
        }
    }

    /// Open the box a field's value is typed in, titled as its prompt and holding its value: the object's own value
    /// of a setting, in the numbering its field shows, or the page's name.
    fn open_prompt(&mut self, name: UiFieldName, field: &UiFieldDescription, edit: &UiFieldEdit) {
        let (title, text) = match edit {
            UiFieldEdit::Name => {
                let Some(prompt) = rename_prompt(self.page_address()) else {
                    return;
                };
                let old = field.value_text.clone();
                (named(prompt, &[(fill::NAME, old.as_str().into())]), old)
            }
            UiFieldEdit::KitVoice { .. } => {
                let old = field.label.clone();
                (named(MSG_RENAME_VOICE_PROMPT, &[(fill::NAME, old.as_str().into())]), old)
            }
            UiFieldEdit::Setting { .. } => {
                let Some(row) = self.field_row(edit) else {
                    return;
                };
                let title = row.title.clone().unwrap_or_else(|| row.label_with_number(row.label));
                let text = match row.own {
                    PlainValue::Whole(held) => {
                        numbered(&row.format, held, self.session.document.setlist()).to_string()
                    }
                    own => own.choice_text().unwrap_or_default(),
                };
                (title, text)
            }
            UiFieldEdit::Switch { .. } | UiFieldEdit::CurrentSong | UiFieldEdit::Size => return,
        };
        let area = match field.control {
            UiFieldControl::TextArea(area) => Some(area),
            _ => None,
        };
        self.confirm(UiConfirmation::typing(&title, text, name).in_area(area));
    }

    /// Rename what the page shows: a scene by its name setting, a track, a song, a scale or a pattern as an item of its
    /// section,
    /// every page open following it; refused where the name is empty or another's, nothing for the name it has.
    fn rename(&mut self, new: &str) -> Result<(), Refused> {
        match self.trail.top().address.clone() {
            UiPageAddress::Scene { scene } if scene != new => {
                let index = self.scene_index(&scene).ok_or_else(|| Refused::said(scene.clone()))?;
                let held = SceneRef { index };
                let name = Some(Data::text(new));
                let document = &mut self.session.document;
                document.change_set_in(|edited| held.write(edited, scene::NAME.id(), name))?;
                let renamed = self.session.document.song().scene_name(index);
                self.trail.top_mut().address = UiPageAddress::Scene { scene: renamed };
                Ok(())
            }
            address => {
                let Some((section, old)) =
                    renamed_item(&address, &self.session.document).filter(|(_, old)| old != new)
                else {
                    return Ok(());
                };
                let document = &mut self.session.document;
                document.rename_named(section, &old, new).map_err(Refused::said)?;
                let renames = Renames::one(section, &old, new);
                self.trail.pages_mut().for_each(|visit| visit.address.follow_renames(&renames));
                Ok(())
            }
        }
    }
}

/// The section of the set a page's object is an item of, and its name, the set's page's the current song's; none for a
/// page of no such item.
fn renamed_item(address: &UiPageAddress, document: &Document) -> Option<(&'static str, String)> {
    match address {
        UiPageAddress::SetFile => {
            Some((SetSectionWords::SONGS, document.current_song_name().to_string()))
        }
        UiPageAddress::Track { track } => Some((SetSectionWords::TRACKS, track.clone())),
        UiPageAddress::Item { mode: UiModeId::Scales, name } => {
            Some((SetSectionWords::SCALES, name.clone()))
        }
        UiPageAddress::Item { mode: UiModeId::Patterns, name } => {
            Some((SetSectionWords::PATTERNS, name.clone()))
        }
        _ => None,
    }
}

/// A refusal as the status says it: its title and its lines, else its lines.
pub(in crate::window) fn refusal_text(refusal: &Refused) -> String {
    let lines = refusal.lines.concat();
    match refusal.title {
        Some(title) => named(
            MSG_WINDOW_REFUSAL,
            &[(fill::TITLE, title.into()), (fill::TEXT, lines.as_str().into())],
        ),
        None => lines,
    }
}

/// The text UI's prompt that renames a page's object; none for a page that names nothing.
fn rename_prompt(address: &UiPageAddress) -> Option<&'static str> {
    match address {
        UiPageAddress::Track { .. } => Some(MSG_RENAME_TRACK_PROMPT),
        UiPageAddress::Scene { .. } => Some(MSG_RENAME_SCENE_PROMPT),
        UiPageAddress::SetFile => Some(MSG_RENAME_SONG_PROMPT),
        UiPageAddress::Item { mode: UiModeId::Scales, .. } => Some(MSG_RENAME_SCALE_PROMPT),
        UiPageAddress::Item { mode: UiModeId::Patterns, .. } => Some(MSG_RENAME_PATTERN_PROMPT),
        _ => None,
    }
}
