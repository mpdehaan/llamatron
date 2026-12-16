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
use llamatron_model::commands::dialog::{Answer, Check};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::fields::shown_numbers::numbered;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::lists::songs_by_name;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::commands::dispatcher::KeyScope;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::gesture::{DragStart, TypedDigits};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::MSG_RENAME_VOICE_PROMPT;

use crate::description::details::{UiFieldControl, UiFieldDescription, UiFieldSubject};
use crate::subwindows::confirmation::{UiConfirmation, UiConfirmed};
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
    pub(crate) fn edit_field(&mut self, id: FieldId, input: UiFieldInput) {
        self.session.navigation.trail_mut().top_mut().cursor = Some(Focus::Field(id.clone()));
        let Some(field) = self.live_page().and_then(|page| page.field(&id).cloned()) else {
            return;
        };
        let Some(edit) = field.subject.clone() else {
            return;
        };
        if id == FieldId::CurrentSong {
            if let UiFieldInput::Step(by) = input {
                self.step_song(by);
            }
            return;
        }
        if id == FieldId::Size {
            return self.edit_size(input);
        }
        match input {
            UiFieldInput::Prompt => self.open_prompt(id, &field),
            UiFieldInput::Step(by) => self.change_field(&edit, FieldEdit::Step(by)),
            UiFieldInput::Clear => self.change_field(&edit, FieldEdit::Clear),
            UiFieldInput::Flip => self.change_field(&edit, FieldEdit::Flip),
            UiFieldInput::Digit(digit) => self.type_digit(&edit, digit),
            UiFieldInput::Drag(step) => self.drag_gauge(&field, &edit, step),
        }
    }

    /// Store the choice of a picker's row in the field it was opened from.
    pub(crate) fn choose_for_field(&mut self, id: &FieldId, row: usize) {
        let Some(edit) = self.field_subject(id) else {
            return;
        };
        if *id == FieldId::CurrentSong {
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
    pub(crate) fn type_into_field(&mut self, id: &FieldId, text: &str) {
        if let Some(edit) = self.field_subject(id) {
            self.change_field(&edit, FieldEdit::Type(text));
        }
    }

    /// The switch the page's cursor is on, where the keys are on the page; none on any other field or place.
    pub(crate) fn toggle_under_cursor(&self) -> Option<FieldId> {
        if self.key_scope() != KeyScope::Page {
            return None;
        }
        let (id, field) = self.field_under_cursor()?;
        matches!(field.control, UiFieldControl::Toggle { .. }).then_some(id)
    }

    /// The field the page's cursor is on, by its identity; none where the cursor is on no field of the page shown.
    pub(crate) fn field_under_cursor(&self) -> Option<(FieldId, UiFieldDescription)> {
        let page = self.live_page()?;
        let table = UiTargetTable::of(page.places());
        let Some(Focus::Field(id)) = table.place(page.cursor?).cloned() else {
            return None;
        };
        let field = page.field(&id)?.clone();
        Some((id, field))
    }

    /// What a field of the page shown is and changes.
    fn field_subject(&self, id: &FieldId) -> Option<UiFieldSubject> {
        self.live_page()?.field(id)?.subject.clone()
    }

    /// The facts of the setting a field changes; none for a field of no setting.
    fn field_row(&self, edit: &UiFieldSubject) -> Option<ResolvedRow> {
        let (rows, setting) = edit.row()?;
        rows.row(self.session.document.scope(), setting)
    }

    /// Change what a field changes, as one step of the set's history; a refusal is shown as every refusal is and
    /// nothing changes. A row of names' switch only flips, and the page's name is only typed.
    pub(in crate::window) fn change_field(&mut self, edit: &UiFieldSubject, change: FieldEdit<'_>) {
        let done = match (&edit.id, edit.row(), change) {
            (FieldId::Setting { .. }, Some((rows, setting)), _) => {
                self.session.document.change_set_in(|edited| rows.edit(edited, setting, change))
            }
            (FieldId::Switch { name, .. }, Some((rows, setting)), FieldEdit::Flip) => {
                let switch = FieldEdit::Switch(name);
                self.session.document.change_set_in(|edited| rows.edit(edited, setting, switch))
            }
            (FieldId::Name, _, FieldEdit::Type(text)) => return self.rename(text),
            (FieldId::KitVoice(number), _, FieldEdit::Type(text)) => {
                return self.rename_voice(*number, text);
            }
            (FieldId::KitVoice(number), _, FieldEdit::Clear) => {
                return self.rename_voice(*number, "");
            }
            _ => Ok(()),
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
    fn type_digit(&mut self, edit: &UiFieldSubject, digit: char) {
        let gesture = self.session.document.gesture_start();
        let visit = self.session.navigation.trail_mut().top_mut();
        let place = Focus::Field(edit.id.clone());
        let typed = TypedDigits::with_digit(visit.typed.take(), place, digit, gesture);
        self.session.document.continue_gesture(typed.start());
        let text = typed.text().to_string();
        self.session.navigation.trail_mut().top_mut().typed = Some(typed);
        self.change_field(edit, FieldEdit::Type(&text));
    }

    /// A step of a drag along a gauge: from the value it had where the drag began, the gauge moves the steps `[` and
    /// `]` take, one for each share of its width the pointer has gone (`DRAG_STEPS_ACROSS`), a tenth as many with
    /// Shift pressed; every step after the first joins the drag's one undo step.
    fn drag_gauge(&mut self, field: &UiFieldDescription, edit: &UiFieldSubject, step: UiDragStep) {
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
    /// of a setting, in the numbering its field shows, or the page's name, the box taking at most a name's characters.
    fn open_prompt(&mut self, id: FieldId, field: &UiFieldDescription) {
        let (title, text, check) = match &id {
            FieldId::Name => {
                let Some(item) = renamed_item(self.page_address(), &self.session.document) else {
                    return;
                };
                let old = field.value_text.clone();
                (rename_title(&item, &old), old, Check::Name)
            }
            FieldId::KitVoice(_) => {
                let old = field.label.clone();
                let title = named(MSG_RENAME_VOICE_PROMPT, &[(fill::NAME, old.as_str().into())]);
                (title, old, Check::Text)
            }
            FieldId::Setting { .. } => {
                let row = field.subject.as_ref().and_then(|edit| self.field_row(edit));
                let Some(row) = row else {
                    return;
                };
                let (title, text) = typed_prompt(&row, self.session.document.setlist());
                (title, text, Check::Text)
            }
            FieldId::Switch { .. }
            | FieldId::NoSwitches { .. }
            | FieldId::Fixed(_)
            | FieldId::CurrentSong
            | FieldId::Size => return,
        };
        let area = match field.control {
            UiFieldControl::TextArea(area) => Some(area),
            _ => None,
        };
        let typing = UiConfirmation::typing(&title, text, UiConfirmed::Field(id)).in_area(area);
        self.confirm(typing.taking_at_most(check.longest()));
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
