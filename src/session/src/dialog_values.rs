// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog's values, held beside the open dialog: the row its choice is chosen from and the text typed in its box,
//! each a declared setting, so that the model's field code chooses, types and checks them as it does a page's field.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::text_limit::TextLimit;
use llamatron_model::commands::dialog::{
    Answer, Choice, ChoiceRow, Dialog, DialogInput, TextInput,
};
use llamatron_model::constants::tabs::NO_TAB;
use llamatron_model::fields::field_edits::{edit_object, FieldEdit, SettingEdit};
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::text::labels::{MSG_CHOICE_LABEL, MSG_TEXT_LABEL};

use crate::constants::DialogValueWords;

/// The row of a dialog's choice chosen, by its place among the rows in its digits.
static CHOICE: Setting<TypedTextKind> =
    Setting::optional(DialogValueWords::CHOICE, MSG_CHOICE_LABEL, TypedTextKind)
        .drawn(ControlKind::Chosen);
/// The text typed in a dialog's box.
static TEXT: Setting<TypedTextKind> =
    Setting::optional(DialogValueWords::TEXT, MSG_TEXT_LABEL, TypedTextKind);

/// A dialog's values: the row of its choice chosen, where one is, and the text in its box.
#[derive(Clone, Debug, PartialEq)]
pub struct DialogValues {
    settings: Settings,
}

impl DialogValues {
    /// The values a dialog starts with: the row of its current choice, where it marks one, and its box's first text.
    pub fn of(dialog: &Dialog) -> DialogValues {
        let mut values = DialogValues { settings: Settings::default() };
        match dialog.input() {
            Some(DialogInput::Choice(choice)) => {
                values.put(&CHOICE, choice.chosen.map(|row| row.to_string()));
            }
            Some(DialogInput::TextInput(TextInput { first_text, .. }))
            | Some(DialogInput::Field { first_text, .. }) => {
                values.put(&TEXT, Some(first_text.clone()));
            }
            None => {}
        }
        values
    }

    /// The text in the dialog's box, empty where nothing is typed there.
    pub fn text(&self) -> String {
        self.own(&TEXT).unwrap_or_default()
    }

    /// Put a text typed or pasted into the dialog's box in place of what it held.
    pub fn type_text(&mut self, text: String) {
        self.put(&TEXT, Some(text));
    }

    /// Whether the values hold a choice of the dialog's own, which its picker marks.
    pub fn has_choice(&self) -> bool {
        self.own(&CHOICE).is_some()
    }

    /// The facts of the row the dialog asks by: its choice or its box; none for a question or a field of the
    /// operation's target.
    pub fn row(&self, dialog: &Dialog) -> Option<ResolvedRow> {
        let entry = DialogValues::layout().into_setting(asked_by(dialog)?)?;
        Some(ResolvedRow::of(&entry, self, dialog, self))
    }

    /// A person's edit of the dialog's row stored, as a page's field stores it, and the answer the values then give:
    /// the chosen row's answer, or the text checked into one; refused where the edit or the check refuses it.
    pub fn answer(
        &mut self,
        dialog: &Dialog,
        edit: FieldEdit<'_>,
        setlist: &Setlist,
    ) -> Option<Result<Answer, Refused>> {
        let edit = SettingEdit { setting: asked_by(dialog)?, edit };
        if let Err(refusal) = edit_object(self, dialog, edit, setlist) {
            return Some(Err(refusal));
        }
        match dialog.input()? {
            DialogInput::Choice(choice) => {
                let chosen = self.own(&CHOICE).and_then(|row| row.parse().ok());
                let row = choice.rows.get(chosen.unwrap_or(choice.current))?;
                Some(Ok(row.answer.clone()))
            }
            DialogInput::TextInput(input) => Some(input.check.answer(&self.text())),
            DialogInput::Field { .. } => None,
        }
    }
}

impl HasSettings for DialogValues {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout<Dialog> for DialogValues {
    fn of(settings: Settings) -> DialogValues {
        DialogValues { settings }
    }

    /// The choice offers the dialog's rows in their order, each by its first cell with its second beside it, under the
    /// dialog's title and the rows' own, with each row's text under them and those that cannot be taken told, playing
    /// the cursor's row while none is chosen; the box takes the text its check allows.
    fn layout() -> ObjectLayout<DialogValues, Dialog> {
        ObjectLayout::column(
            NO_TAB,
            vec![
                ObjectSetting::of(&CHOICE)
                    .offering(choice_rows)
                    .detailed_by(second_cell)
                    .footnoted_by(footnote)
                    .unavailable(rows_not_taken)
                    .in_offered_order()
                    .titled_by(title)
                    .list_titled_by(list_title)
                    .defaulting_by(cursor_row),
                ObjectSetting::of(&TEXT).titled_by(title).text_limited_by(box_limit),
            ],
        )
    }
}

/// The setting a dialog asks by: its choice's or its box's; none for a question or a field of the operation's target.
fn asked_by(dialog: &Dialog) -> Option<SettingId> {
    match dialog.input()? {
        DialogInput::Choice(_) => Some(CHOICE.id()),
        DialogInput::TextInput(_) => Some(TEXT.id()),
        DialogInput::Field { .. } => None,
    }
}

/// The choice a dialog asks; none where it asks something else.
fn asked_choice(dialog: &Dialog) -> Option<&Choice> {
    match dialog.input()? {
        DialogInput::Choice(choice) => Some(choice),
        _ => None,
    }
}

/// The rows of a dialog's choice, none where it asks something else.
fn rows_asked(dialog: &Dialog) -> &[ChoiceRow] {
    asked_choice(dialog).map(|choice| choice.rows.as_slice()).unwrap_or_default()
}

/// The row of a dialog's choice of a key, its place.
fn row_of<'d>(dialog: &'d Dialog, key: &str) -> Option<&'d ChoiceRow> {
    rows_asked(dialog).get(key.parse::<usize>().ok()?)
}

/// The rows of a dialog's choice, each keyed by its place, shown by its first cell under its heading.
fn choice_rows(_values: &DialogValues, dialog: &Dialog) -> Vec<LabeledChoice> {
    let row = |(at, row): (usize, &ChoiceRow)| {
        let label = row.cells.first().cloned().unwrap_or_default();
        LabeledChoice::word(&at.to_string(), label).under(row.heading)
    };
    rows_asked(dialog).iter().enumerate().map(row).collect()
}

/// The second cell of a dialog's choice's row by its key, empty where it has none.
fn second_cell(_values: &DialogValues, dialog: &Dialog, key: &str) -> String {
    row_of(dialog, key).and_then(|row| row.cells.get(1).cloned()).unwrap_or_default()
}

/// The text under a dialog's choice's rows for one of them, by its key, empty where it has none.
fn footnote(_values: &DialogValues, dialog: &Dialog, key: &str) -> String {
    row_of(dialog, key).and_then(|row| row.footnote.clone()).unwrap_or_default()
}

/// The keys of a dialog's choice's rows that cannot be taken.
fn rows_not_taken(_values: &DialogValues, dialog: &Dialog) -> Vec<PlainValue> {
    let rows = rows_asked(dialog).iter().enumerate().filter(|(_, row)| !row.is_available);
    rows.map(|(at, _)| PlainValue::Text(at.to_string())).collect()
}

/// The title over a dialog's choice's rows, empty where they have none.
fn list_title(_values: &DialogValues, dialog: &Dialog) -> String {
    asked_choice(dialog).and_then(|choice| choice.list_title.clone()).unwrap_or_default()
}

/// The dialog's title, which its choice and its box are asked under.
fn title(_values: &DialogValues, dialog: &Dialog) -> String {
    dialog.title.clone()
}

/// The row a dialog's choice plays while none is chosen: the cursor's.
fn cursor_row(_values: &DialogValues, dialog: &Dialog) -> PlainValue {
    asked_choice(dialog)
        .map_or(PlainValue::Nothing, |choice| PlainValue::Text(choice.current.to_string()))
}

/// What a dialog's box may hold, as its check declares.
fn box_limit(_values: &DialogValues, dialog: &Dialog) -> TextLimit {
    match dialog.input() {
        Some(DialogInput::TextInput(input)) => input.check.text_limit(),
        _ => TextLimit::ONE_LINE,
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::typed::WholeRange;
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::commands::dialog::{Answer, Check, ChoiceRow, Dialog};
    use llamatron_model::fields::field_edits::FieldEdit;
    use llamatron_model::fields::picker::FieldPicker;

    use super::DialogValues;

    const TITLE: &str = "Munge";
    const WORDS: [&str; 3] = ["Reverse", "Rotate", "Shuffle"];
    const GROUP: &str = "Order";

    /// A choice of three words, the second beside a group's name.
    fn words_dialog() -> Dialog {
        let row = |(at, word): (usize, &&'static str)| {
            let group = (at == 1).then(|| GROUP.to_string());
            ChoiceRow::new(
                [Some(word.to_string()), group].into_iter().flatten().collect(),
                Answer::Word(word),
            )
        };
        Dialog::choice(TITLE, WORDS.iter().enumerate().map(row).collect())
    }

    /// A dialog's choice is a field's picker under the dialog's title, each row by its cells, opening on the cursor's
    /// row with none chosen; choosing a row answers with that row's answer.
    #[test]
    fn a_dialogs_choice_is_picked_as_a_field_and_answers_with_its_row() {
        let document = empty_set();
        let cursor = 1;
        let dialog = words_dialog().with_cursor(cursor);
        let mut values = DialogValues::of(&dialog);
        let row = values.row(&dialog).expect("the choice's row");
        let picker = FieldPicker::of(&row);
        assert_eq!(row.title.as_deref(), Some(TITLE));
        assert_eq!(picker.current, cursor, "the picker opens on the cursor's row");
        assert_eq!(picker.choices[cursor].description.as_deref(), Some(GROUP));
        assert_eq!(picker.choices[0].description, None, "a row of one cell has nothing beside it");
        assert!(!values.has_choice(), "nothing is chosen yet");
        let last = WORDS.len() - 1;
        let key = picker.keys[last].clone();
        let answer = values.answer(&dialog, FieldEdit::Choose(key.as_deref()), document.setlist());
        assert_eq!(answer, Some(Ok(Answer::Word(WORDS[last]))));
    }

    /// Choosing the row the cursor started on answers with it, though the values then leave the choice out.
    #[test]
    fn choosing_the_cursors_row_answers_with_it() {
        let document = empty_set();
        let cursor = 2;
        let dialog = words_dialog().with_cursor(cursor);
        let mut values = DialogValues::of(&dialog);
        let picker = FieldPicker::of(&values.row(&dialog).expect("the choice's row"));
        let key = picker.keys[cursor].clone();
        let answer = values.answer(&dialog, FieldEdit::Choose(key.as_deref()), document.setlist());
        assert_eq!(answer, Some(Ok(Answer::Word(WORDS[cursor]))));
    }

    /// A choice marked current holds it from the start.
    #[test]
    fn a_choice_marked_current_is_held_from_the_start() {
        let current = 1;
        let dialog = words_dialog().with_current(current);
        let values = DialogValues::of(&dialog);
        assert!(values.has_choice());
        let picker = FieldPicker::of(&values.row(&dialog).expect("the choice's row"));
        assert_eq!(picker.current, current);
    }

    /// A dialog's box holds its first text and takes at most a name's characters where it asks a name; a text typed is
    /// checked into the answer, a whole number past either end of its range taking that end and a word refused.
    #[test]
    fn a_dialogs_box_holds_its_first_text_and_checks_what_is_typed() {
        let document = empty_set();
        let name = "bass";
        let first_text = String::from(name);
        let named = Dialog::text_input(TITLE.to_string(), first_text.clone(), Check::Name);
        let row = DialogValues::of(&named).row(&named).expect("the box's row");
        assert_eq!(row.own.choice_text(), Some(first_text));
        assert_eq!(row.text_limit, Check::Name.text_limit());
        let (lowest, highest) = (1, 16);
        let range = WholeRange { lowest, highest };
        let number = Dialog::text_input(TITLE.to_string(), lowest.to_string(), Check::Whole(range));
        let mut values = DialogValues::of(&number);
        let typed = highest.to_string();
        let answer = values.answer(&number, FieldEdit::Type(&typed), document.setlist());
        assert_eq!(answer, Some(Ok(Answer::Number(highest))));
        for (past, limit) in [(highest + 1, highest), (lowest - 1, lowest)] {
            let typed = past.to_string();
            let answer = values.answer(&number, FieldEdit::Type(&typed), document.setlist());
            assert_eq!(answer, Some(Ok(Answer::Number(limit))), "{past} takes the nearer limit");
        }
        let word = "many";
        let refused = values.answer(&number, FieldEdit::Type(word), document.setlist());
        assert!(matches!(refused, Some(Err(_))), "a word is refused");
    }
}
