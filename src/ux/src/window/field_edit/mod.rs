// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field of a page drawn from the open set changed through the session, written once for every page: `[` and `]`
//! step a number by its strides or a choice in its picker's order, `Bksp` gives the setting back to what it plays when
//! left out, digits type a number (all of a number's digits one undo step), a gauge is dragged (one drag one undo step,
//! Shift moving it a tenth as far), a switch flips, a choice is picked, and a text is typed in a box, the page's name
//! renaming what the page shows. Each action is one step of the set's history, but `[` and `]` on a gauge, which are
//! one step until the cursor leaves it; a refusal is lit in the status and the value stays.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::addresses::listed_item::{rename_title, RENAME};
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::commands::dialog::{Answer, Check, Dialog};
use llamatron_model::commands::operation::Request;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::pages::lists::songs_by_name;
use llamatron_session::commands::dispatcher::KeyScope;
use llamatron_session::editing::GaugeField;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::gesture::{GestureOwner, TypedDigits};

use crate::description::details::{UiFieldControl, UiFieldDescription, UiFieldSubject};
use crate::description::page::UiPageDescription;
use crate::window::input::{UiDragPhase, UiDragStep};
use crate::window::page_moves::{details_stops, step_along, UiPageMove};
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
    /// What an input does to a field of the page shown, the cursor put where it is while the field is changed; nothing on
    /// a field the page does not let be changed.
    pub(crate) fn edit_field(&mut self, id: FieldId, input: UiFieldInput) {
        let page = self.live_page();
        let place = page.as_ref().map(|page| page.cursor_place_of(&id));
        self.session.navigation.trail_mut().top_mut().cursor =
            Some(place.unwrap_or_else(|| Focus::Field(id.clone())));
        let Some(field) = page.and_then(|page| page.field(&id).cloned()) else {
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
        if let FieldId::RollSource(source) = id {
            return match input {
                UiFieldInput::Step(by) => self.session.step_roll_source(source, by),
                UiFieldInput::Clear => self.session.clear_roll_source(source),
                _ => {}
            };
        }
        match input {
            UiFieldInput::Prompt => self.open_prompt(id, &field),
            UiFieldInput::Step(by) => self.step_field(&edit, by),
            UiFieldInput::Clear => self.change_field(&edit, FieldEdit::Clear),
            UiFieldInput::Flip => self.change_field(&edit, FieldEdit::Flip),
            UiFieldInput::Digit(digit) => self.type_digit(&edit, digit),
            UiFieldInput::Drag(step) => self.drag_gauge(&edit, step),
        }
    }

    /// Store a field's answer: the choice of the row chosen in its dropdown, a song made current or added on the Song
    /// field's and the songs' dropdown, where what is behind a piano roll's notes is from; or a text typed in its box, a
    /// setting's value or the page's new name.
    pub(crate) fn answer_field(&mut self, id: &FieldId, answer: Answer) {
        let chosen = match &answer {
            Answer::Number(row) => usize::try_from(*row).ok(),
            _ => None,
        };
        if let (FieldId::CurrentSong, Some(row)) = (id, chosen) {
            return self.choose_song(row);
        }
        if let (&FieldId::RollSource(source), Some(row)) = (id, chosen) {
            return self.session.choose_roll_source_at(source, row);
        }
        let Some(edit) = self.field_subject(id) else {
            return;
        };
        let key =
            |row: usize| Some(FieldPicker::of(&self.field_row(&edit)?).keys.get(row)?.clone());
        match (answer, chosen.and_then(key)) {
            (_, Some(key)) => self.change_field(&edit, FieldEdit::Choose(key.as_deref())),
            (Answer::Text(text), _) => self.change_field(&edit, FieldEdit::Type(&text)),
            _ => {}
        }
    }

    /// The page's cursor moved on from a field to the next place in the page's order, as Tab leaving a box of several
    /// lines moves it (3502 A); left on the field where it is the page's last.
    pub(crate) fn move_past_field(&mut self, id: &FieldId) {
        let page = self.describe_page();
        let UiPageDescription::Details(details) = &*page else { return };
        let field = Focus::Field(id.clone());
        if let UiPageMove::Cursor(next) =
            step_along(&details_stops(details), Some(&field), Key::Down)
        {
            self.session.navigation.trail_mut().top_mut().cursor = Some(next);
        }
    }

    /// The switch the page's cursor is on, where the keys are on the page: a field that is one, or the one that the
    /// switch of the tab under the cursor flips; none on any other field or place.
    pub(crate) fn toggle_under_cursor(&self) -> Option<FieldId> {
        if self.key_scope() != KeyScope::Page {
            return None;
        }
        if let Some(name) = self.tab_under_cursor() {
            return self.tab_switch(name);
        }
        let (id, field) = self.field_under_cursor()?;
        matches!(field.control, UiFieldControl::Toggle { .. }).then_some(id)
    }

    /// The tab the page's cursor is on, by its name; none where the cursor is on no tab.
    pub(crate) fn tab_under_cursor(&self) -> Option<TabName> {
        match self.page_cursor_place() {
            Some(Focus::Tab(name)) => Some(name),
            _ => None,
        }
    }

    /// The field that the switch of a tab of the page shown flips; none for a tab with no switch.
    fn tab_switch(&self, name: TabName) -> Option<FieldId> {
        let (_, page) = self.laid_out_page();
        let UiPageDescription::Details(details) = &*page else { return None };
        details.tabs.labels.iter().find(|tab| tab.name == Some(name))?.flips.clone()
    }

    /// The field that the keys change where the page's cursor is, by its identity: the one that it is on, or the type of
    /// the part whose tile it is on; none where it is on no field of the page shown.
    pub(crate) fn field_under_cursor(&self) -> Option<(FieldId, UiFieldDescription)> {
        let place = self.page_cursor_place()?;
        let (_, page) = self.laid_out_page();
        let UiPageDescription::Details(details) = &*page else { return None };
        let field = match place {
            Focus::Field(id) => details.field(&id)?,
            Focus::Tab(name) => details.type_of_tab(name)?,
            _ => return None,
        };
        Some((field.id()?.clone(), field.clone()))
    }

    /// What a field of the page shown is and changes.
    pub(in crate::window) fn field_subject(&self, id: &FieldId) -> Option<UiFieldSubject> {
        self.live_page()?.field(id)?.subject.clone()
    }

    /// The facts of the setting a field changes; none for a field of no setting.
    pub(in crate::window) fn field_row(&self, edit: &UiFieldSubject) -> Option<ResolvedRow> {
        let (rows, setting) = edit.row()?;
        rows.row(self.session.document.scope(), setting)
    }

    /// Change what a field changes, as one step of the set's history; a refusal is shown as every refusal is and
    /// nothing changes. A row of names' switch only flips, and the page's name is only typed.
    pub(in crate::window) fn change_field(&mut self, edit: &UiFieldSubject, change: FieldEdit<'_>) {
        let done = match (&edit.id, edit.row(), change) {
            (FieldId::Setting { .. }, Some((rows, setting)), _) => {
                let edited = |scope: &mut EditScope<'_>| rows.edit(scope, setting, change);
                match self.session.plugin_field_place(&rows.address(), setting) {
                    Some(place) => self.session.edit_plugin_field(place, edited),
                    None => self.session.edit(|scope, _| edited(scope)),
                }
            }
            (FieldId::Switch { name, .. }, Some((rows, setting)), FieldEdit::Flip) => {
                let switch = FieldEdit::Switch(name);
                self.session.edit(|edited, _| rows.edit(edited, setting, switch))
            }
            (FieldId::Name, _, FieldEdit::Type(text)) => return self.rename(text),
            _ => self.session.edit(|_, _| Ok(())),
        };
        if let Err(refusal) = done {
            self.session.show_refusal(refusal);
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

    /// A step through a field's values: a step of its own to undo, or, on a gauge or a setting whose steps join, part of
    /// the one step that those made until the cursor leaves the field make.
    fn step_field(&mut self, edit: &UiFieldSubject, by: i64) {
        let place = Focus::Field(edit.id.clone());
        let step = |window: &mut UiWindow| window.change_field(edit, FieldEdit::Step(by));
        if let Some(gauge) = self.gauge_of(edit) {
            let owner = self.steps_owner(place);
            self.session.step_gauge(owner, &gauge, by);
        } else if self.field_row(edit).is_some_and(|row| row.joins_steps) {
            self.change_by_steps(place, step);
        } else {
            step(self);
        }
    }

    /// The gauge a field is drawn as; none for any other field.
    fn gauge_of<'a>(&self, edit: &'a UiFieldSubject) -> Option<GaugeField<'a>> {
        self.field_row(edit)?.gauge()?;
        let (rows, setting) = edit.row()?;
        Some(GaugeField { rows, setting })
    }

    /// A digit typed into a number field: it ends the number typed so far on that field, else starts a new one, and the
    /// number is stored as typed.
    fn type_digit(&mut self, edit: &UiFieldSubject, digit: char) {
        let place = Focus::Field(edit.id.clone());
        let visit = self.session.navigation.trail().top();
        let before = visit.typed.as_ref().and_then(|typed| typed.text_on(&place));
        let text = format!("{}{digit}", before.unwrap_or_default());
        self.change_by_digits(TypedDigits::on(place, text.clone()), |window| {
            window.change_field(edit, FieldEdit::Type(&text));
        });
    }

    /// A step of a drag along a gauge: the value it had as the drag began, stepped as `[` and `]` step it to where the
    /// pointer is, so that the same spot always gives the same value; part of the press's one undo step.
    fn drag_gauge(&mut self, edit: &UiFieldSubject, step: UiDragStep) {
        let Some(gauge) = self.gauge_of(edit) else { return };
        let start = self.drag_start(&step);
        self.session.move_gauge(GestureOwner::Press, &gauge, steps_dragged(start, &step));
        let is_over = step.phase == UiDragPhase::End;
        self.session.navigation.trail_mut().top_mut().drag_start = (!is_over).then_some(start);
    }

    /// Where the pointer was along the gauge as the drag that a step is of began: the drag going on, else one that begins
    /// now, as where another edit has ended the press's undo step.
    fn drag_start(&self, step: &UiDragStep) -> f64 {
        let is_going_on = step.phase != UiDragPhase::Start
            && self.session.gesture_owner() == Some(&GestureOwner::Press);
        let start = self.session.navigation.trail().top().drag_start;
        start.filter(|_| is_going_on).unwrap_or(step.fraction)
    }

    /// Open the box a field's value is typed in, titled as its prompt and holding its value: the object's own value
    /// of a setting, in the numbering its field shows, or the page's name, the box taking at most a name's characters.
    fn open_prompt(&mut self, id: FieldId, field: &UiFieldDescription) {
        let (dialog, area) = match &id {
            FieldId::Name => {
                let Some(item) = self.page_item() else {
                    return;
                };
                let old = field.value_text.clone();
                (Dialog::text_input(rename_title(&item, &old), old, Check::Name), None)
            }
            FieldId::Setting { .. } => {
                let row = field.subject.as_ref().and_then(|edit| self.field_row(edit));
                let Some(row) = row else {
                    return;
                };
                let area = row.control.typing_area();
                (Dialog::of_field(&row), area)
            }
            FieldId::Switch { .. }
            | FieldId::NoSwitches { .. }
            | FieldId::Fixed(_)
            | FieldId::CurrentSong
            | FieldId::Item(_)
            | FieldId::NewItem
            | FieldId::RollSource(_)
            | FieldId::Button { .. }
            | FieldId::Size => return,
        };
        self.session.ask_in_box(id, dialog, area);
    }

    /// Rename what the page shows by the name typed, as Rename does.
    fn rename(&mut self, typed: &str) {
        if let Some(item) = self.page_item() {
            let answers = vec![Answer::Text(typed.to_string())];
            self.run_operation(&RENAME, Request { target: self.listed_target(item), answers });
        }
    }
}

/// The steps of `[` and `]` a drag along a gauge has moved it where a step of the drag has the pointer: one for each share
/// of the gauge's width the pointer is from where the drag started (`DRAG_STEPS_ACROSS`), a tenth as many with Shift
/// pressed.
fn steps_dragged(start: f64, step: &UiDragStep) -> i64 {
    let pace = if step.modifiers.shift { DRAG_STEPS_ACROSS / FINE_DRAG } else { DRAG_STEPS_ACROSS };
    ((step.fraction - start) * pace).trunc() as i64
}
