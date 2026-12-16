// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field of a page drawn from the open set changed through the session, written once for every page: `[` and `]`
//! step a number by its strides or a choice in its picker's order, `Bksp` gives the setting back to what it plays when
//! left out, digits type a number (all of a number's digits one undo step), a gauge is dragged (one drag one undo step,
//! Shift moving it a tenth as far), a switch flips, a choice is picked, and a text is typed in a box, the page's name
//! renaming what the page shows. Each action is one step of the set's history; a refusal is lit in the status and the
//! value kept.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_document::Document;
use llamatron_model::addresses::listed_item::{rename_title, ListedItem, RENAME};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::commands::prompt::Answer;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::fields::shown_numbers::numbered;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::lists::songs_by_name;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::focus::{FieldName, Focus};
use llamatron_session::navigation::gesture::{DragStart, TypedDigits};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::MSG_RENAME_VOICE_PROMPT;

use crate::actions::UiActionScope;
use crate::description::details::{UiFieldControl, UiFieldDescription, UiFieldEdit};
use crate::subwindows::confirmation::UiConfirmation;
use crate::window::input::{UiDragPhase, UiDragStep};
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

impl UiWindow {
    /// What an input does to a field of the page shown, the cursor put on it; nothing on a field the page does not let
    /// be changed.
    pub(crate) fn edit_field(&mut self, name: FieldName, input: UiFieldInput) {
        self.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Field(name.clone()));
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
            UiFieldInput::Step(by) => self.change_field(&edit, FieldEdit::Step(by)),
            UiFieldInput::Clear => self.change_field(&edit, FieldEdit::Clear),
            UiFieldInput::Flip => self.change_field(&edit, FieldEdit::Flip),
            UiFieldInput::Digit(digit) => self.type_digit(name, &edit, digit),
            UiFieldInput::Drag(step) => self.drag_gauge(&field, &edit, step),
        }
    }

    /// Store the choice of a picker's row in the field it was opened from.
    pub(crate) fn choose_for_field(&mut self, name: &FieldName, row: usize) {
        let Some(edit) = self.field_edit(name) else {
            return;
        };
        if edit == UiFieldEdit::CurrentSong {
            return self.choose_song(row);
        }
        let key = self
            .field_row(&edit)
            .and_then(|row_facts| FieldPicker::of(&row_facts).keys.get(row).cloned());
        if let Some(key) = key {
            self.change_field(&edit, FieldEdit::Choose(key.as_deref()));
        }
    }

    /// Store a text typed in a field's box: a setting's value, or the page's new name.
    pub(crate) fn type_into_field(&mut self, name: &FieldName, text: &str) {
        if let Some(edit) = self.field_edit(name) {
            self.change_field(&edit, FieldEdit::Type(text));
        }
    }

    /// The switch the page's cursor is on, where the keys are on the page; none on any other field or place.
    pub(crate) fn toggle_under_cursor(&self) -> Option<FieldName> {
        if self.key_scope() != UiActionScope::Page {
            return None;
        }
        let (name, field) = self.field_under_cursor()?;
        matches!(field.control, UiFieldControl::Toggle { .. }).then_some(name)
    }

    /// The field the page's cursor is on, by its name; none where the cursor is on no field of the page shown.
    pub(crate) fn field_under_cursor(&self) -> Option<(FieldName, UiFieldDescription)> {
        let page = self.live_page()?;
        let table = UiTargetTable::of(page.places());
        let Some(Focus::Field(name)) = table.place(page.cursor?).cloned() else {
            return None;
        };
        let field = page.field(&name)?.clone();
        Some((name, field))
    }

    /// What a field of the page shown changes.
    fn field_edit(&self, name: &FieldName) -> Option<UiFieldEdit> {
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

    /// Change what a field changes, as one step of the set's history; a refusal is shown as every refusal is and
    /// nothing changes. A row of names' switch only flips, and the page's name is only typed.
    pub(in crate::window) fn change_field(&mut self, edit: &UiFieldEdit, change: FieldEdit<'_>) {
        let done = match (edit, change) {
            (UiFieldEdit::Setting { rows, setting }, _) => {
                self.session.document.change_set_in(|edited| rows.edit(edited, *setting, change))
            }
            (UiFieldEdit::Switch { rows, setting, name }, FieldEdit::Flip) => {
                let switch = FieldEdit::Switch(name);
                self.session.document.change_set_in(|edited| rows.edit(edited, *setting, switch))
            }
            (UiFieldEdit::Name, FieldEdit::Type(text)) => return self.rename(text),
            (UiFieldEdit::KitVoice { number }, FieldEdit::Type(text)) => {
                return self.rename_voice(*number, text);
            }
            (UiFieldEdit::KitVoice { number }, FieldEdit::Clear) => {
                return self.rename_voice(*number, "");
            }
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
            Err(refusal) => self.show_refusal(refusal),
        }
    }

    /// Make the song of a row of the set's songs by name current, or, on the row past them, add a song.
    fn choose_song(&mut self, row: usize) {
        if row < songs_by_name(self.session.document.setlist()).len() {
            self.load_song(row);
        } else {
            self.add_song();
        }
    }

    /// Make the song before or after the current one current, among the set's songs by name, stopping at either end.
    fn step_song(&mut self, by: i64) {
        let songs = songs_by_name(self.session.document.setlist());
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

    /// A digit typed into a number field: it ends the number typed so far on that field, else starts a new one, and the
    /// number is stored as typed.
    fn type_digit(&mut self, name: FieldName, edit: &UiFieldEdit, digit: char) {
        let gesture = self.session.document.gesture_start();
        let visit = self.session.navigation.trail_mut().top_mut();
        let typed = TypedDigits::with_digit(visit.typed.take(), Focus::Field(name), digit, gesture);
        self.session.document.continue_gesture(typed.start());
        let text = typed.text().to_string();
        self.session.navigation.trail_mut().top_mut().typed = Some(typed);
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
        let visit = self.session.navigation.trail_mut().top_mut();
        let start = match visit.drag.filter(|_| step.phase != UiDragPhase::Start) {
            Some(start) => start,
            None => DragStart::new(step.fraction, gesture),
        };
        let pace =
            if step.modifiers.shift { DRAG_STEPS_ACROSS / FINE_DRAG } else { DRAG_STEPS_ACROSS };
        let moved = ((step.fraction - start.pointer()) * pace).trunc() as i64;
        visit.drag = (step.phase != UiDragPhase::End).then_some(start.with_moved(moved));
        for _ in 0..(moved - start.moved()).abs() {
            self.session.document.continue_gesture(start.start());
            self.change_field(edit, FieldEdit::Step((moved - start.moved()).signum()));
        }
    }

    /// Open the box a field's value is typed in, titled as its prompt and holding its value: the object's own value
    /// of a setting, in the numbering its field shows, or the page's name.
    fn open_prompt(&mut self, name: FieldName, field: &UiFieldDescription, edit: &UiFieldEdit) {
        let (title, text) = match edit {
            UiFieldEdit::Name => {
                let Some(item) = renamed_item(self.page_address(), &self.session.document) else {
                    return;
                };
                let old = field.value_text.clone();
                (rename_title(&item, &old), old)
            }
            UiFieldEdit::KitVoice { .. } => {
                let old = field.label.clone();
                (named(MSG_RENAME_VOICE_PROMPT, &[(fill::NAME, old.as_str().into())]), old)
            }
            UiFieldEdit::Setting { .. } => {
                let Some(row) = self.field_row(edit) else {
                    return;
                };
                typed_prompt(&row, self.session.document.setlist())
            }
            UiFieldEdit::Switch { .. } | UiFieldEdit::CurrentSong | UiFieldEdit::Size => return,
        };
        let area = match field.control {
            UiFieldControl::TextArea(area) => Some(area),
            _ => None,
        };
        self.confirm(UiConfirmation::typing(&title, text, name).in_area(area));
    }

    /// Rename what the page shows by the name typed, as Rename does.
    fn rename(&mut self, typed: &str) {
        if let Some(item) = renamed_item(self.page_address(), &self.session.document) {
            let is_playing = self.session.playback.transport().is_playing();
            let request = Request {
                target: Target::Listed { item, is_playing },
                answers: vec![Answer::Text(typed.to_string())],
            };
            self.run_operation(&RENAME, request);
        }
    }
}

/// The title and first text of the box a setting's field is typed in: its prompt, else its label, and the object's own
/// value, in the numbering its field shows.
pub(crate) fn typed_prompt(row: &ResolvedRow, setlist: &Setlist) -> (String, String) {
    let title = row.title.clone().unwrap_or_else(|| row.label_with_number(row.label));
    let text = match &row.own {
        PlainValue::Whole(held) => numbered(&row.format, *held, setlist).to_string(),
        own => own.choice_text().unwrap_or_default(),
    };
    (title, text)
}

/// The item a page stands for: a scene, a track, the set's page's current song, a scale or a pattern; none for a page
/// of no such item.
fn renamed_item(address: &PageAddress, document: &Document) -> Option<ListedItem> {
    let named = |section, name: &String| ListedItem::Named { section, name: name.clone() };
    match address {
        PageAddress::Scene { scene } => Some(ListedItem::Scene(*scene)),
        PageAddress::Track { track } => Some(ListedItem::Track(*track)),
        PageAddress::SetFile => Some(ListedItem::song(document.current_song_name())),
        PageAddress::Item { mode: SidebarMode::Scales, name } => {
            Some(named(SetSectionWords::SCALES, name))
        }
        PageAddress::Item { mode: SidebarMode::Patterns, name } => {
            Some(named(SetSectionWords::PATTERNS, name))
        }
        _ => None,
    }
}
