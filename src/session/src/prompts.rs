// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The prompt state machine: an operation run on a target asks its prompts one at a time, each reply checked into an
//! answer, and is applied once it asks nothing more, its change one undo step, its result applied once (the pages
//! following it, the status, a notice, a refusal shown); a pattern page's question, and a page's
//! field typed in its box or chosen in its dropdown, the songs' dropdown and the sidebar's groups' ask their one prompt
//! the same way, the answer handed back for the page's edit. The prompt waiting is the dialog shown, with its cursor.

use llamatron_core::editing::control::TextArea;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_document::history::Renames;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::commands::dialog::{Answer, ChoiceRow, Dialog, DialogInput};
use llamatron_model::commands::operation::{Change, Operation, Request};
use llamatron_model::commands::outcome::{Outcome, Status};
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::fields::picker::{FieldPicker, PickerChoice};
use llamatron_model::pages::lists::songs_by_name;
use llamatron_strings::text::window::MSG_WINDOW_ADD_ROW;

use crate::dialog_values::DialogValues;
use crate::file_dialog::FileDialog;
use crate::navigation::focus::FieldId;
use crate::open_dialog::{AnswerButton, OpenDialog};
use crate::pattern_page::questions::PageQuestion;
use crate::picker_search::PickerSearch;
use crate::set_session::SetSession;
use crate::settings_dialog::SettingsDialog;

/// What waits on a dialog, the dialog shown, its values, the row of its choices its cursor is on (none until it
/// moves, on the choice it opens on), the text its choices are searched by, the answer button its cursor is on, the
/// area its box takes where it has several lines, and the dialog that asks for a file where it was asked over that one,
/// which is open again once it is answered or closed.
#[derive(Clone)]
pub struct PromptState {
    asking: Asking,
    dialog: Dialog,
    values: DialogValues,
    cursor: Option<usize>,
    pub(crate) search: PickerSearch,
    pub(crate) button: AnswerButton,
    area: Option<TextArea>,
    files: Option<Box<FileDialog>>,
}

/// What waits on a prompt: an operation with its request so far, a pattern page's question, a page's field typed in
/// its box, the name of a folder to make in the one the dialog that asks for a file shows, or a choice in a dropdown,
/// with the rows its field reads where it is a setting's, whose edit the front end makes once answered.
#[derive(Clone)]
enum Asking {
    Operation { operation: &'static Operation, request: Request },
    Page(PageQuestion),
    Field(FieldId),
    NewFolder,
    Dropdown(Dropdown, Option<SharedRows>),
}

/// What a dropdown opened from: a choice field of the page, the field under the cursor of a settings dialog, which is
/// shown again once the choice is made or refused, the song's button, or the cell under a pattern's grid's cursor, with
/// the question its choice answers.
#[derive(Clone, Debug, PartialEq)]
pub enum Dropdown {
    Field(FieldId),
    DialogField(Box<SettingsDialog>),
    Songs,
    Cell(PageQuestion),
}

/// What a reply to the prompt led to: the operation's outcome, its result applied, a pattern page's question with its
/// answer, or a page's field with the text typed in its box or the place of the choice chosen in its dropdown.
pub enum Answered {
    Operation(Box<Outcome>),
    Page(PageQuestion, Answer),
    Field(FieldId, Answer, CursorAfter),
}

/// Where the page's cursor goes once a field's box or dropdown is answered: it stays on the field, or, a box of several
/// lines left by Tab, moves on to the next field (3502 A).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorAfter {
    Stays,
    NextField,
}

/// A reply to the prompt shown: YES, with the text its box contains where it has one; the set's changes discarded; a
/// box of several lines left by ESC or Tab, its text saved as YES does (3502 A), with where the cursor then goes; a
/// choice of its picker by the key it stores, none for the choice that leaves a field's setting out; or a dialog of its
/// own answered, its change applied, with the outcome to follow.
#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    Yes,
    Discard,
    Leave(CursorAfter),
    Choice(Option<String>),
    Applied(Box<Outcome>),
}

impl Reply {
    /// Where the page's cursor goes once the reply answers a field: on to the next field where it leaves a box by Tab,
    /// else it stays.
    fn cursor_after(&self) -> CursorAfter {
        match self {
            Reply::Leave(after) => *after,
            _ => CursorAfter::Stays,
        }
    }
}

impl PromptState {
    /// What waits on a dialog, the dialog's values as it starts, its cursor on YES and on the choice it opens on.
    fn new(asking: Asking, dialog: Dialog, area: Option<TextArea>) -> PromptState {
        let values = DialogValues::of(&dialog);
        let button = AnswerButton::Yes;
        let search = PickerSearch::default();
        PromptState { asking, dialog, values, cursor: None, search, button, area, files: None }
    }

    /// The dialog that asks for a file the prompt was asked over, where it was.
    pub fn file_dialog(&self) -> Option<&FileDialog> {
        self.files.as_deref()
    }

    /// The dialog shown.
    pub fn dialog(&self) -> &Dialog {
        &self.dialog
    }

    /// The dropdown the choice stands in, where it stands in one.
    pub fn dropdown(&self) -> Option<&Dropdown> {
        match &self.asking {
            Asking::Dropdown(dropdown, _) => Some(dropdown),
            _ => None,
        }
    }

    /// The row of some choices the cursor is on.
    pub fn cursor(&self, choices: &FieldPicker) -> usize {
        self.cursor.unwrap_or(choices.current)
    }

    /// Put the cursor on a row of the choices.
    pub(crate) fn move_cursor(&mut self, row: usize) {
        self.cursor = Some(row);
    }

    /// The answer button the cursor is on.
    pub fn button(&self) -> AnswerButton {
        self.button
    }

    /// The area the box takes, where it has several lines.
    pub fn area(&self) -> Option<TextArea> {
        self.area
    }

    /// Whether the box has several lines, which ESC and Tab leave keeping what it holds (3502 A).
    pub fn is_area(&self) -> bool {
        self.area.is_some()
    }

    /// Whether the dialog's picker marks the choice it opens on: a field's marks its value, as on its page; the
    /// dialog's own choice marks only one its values hold.
    pub fn marks_current(&self) -> bool {
        match self.dialog.input() {
            Some(DialogInput::Field { .. }) => true,
            _ => self.values.has_choice(),
        }
    }

    /// The rows of settings the operation's target's fields show, which a field's prompt asks of, or the rows a
    /// dropdown's field reads; none for a page's question or a target with none.
    pub(crate) fn rows(&self) -> Option<SharedRows> {
        match &self.asking {
            Asking::Operation { request, .. } => request.target.rows(),
            Asking::Dropdown(_, rows) => rows.clone(),
            Asking::Page(_) | Asking::Field(_) | Asking::NewFolder => None,
        }
    }

    /// The text in the dialog's box, empty where nothing is typed there; none for a question, which has no box.
    pub fn text(&self) -> Option<String> {
        self.dialog.input().map(|_| self.values.text())
    }

    /// The answer a reply gives the dialog: YES, a field's choice or text, or the dialog's own choice or text stored in
    /// its values and read back, a box left as YES answers it; nothing where the reply does not answer this dialog.
    fn answer(&mut self, reply: Reply) -> Option<Result<Answer, Refused>> {
        let text = self.values.text();
        match (self.dialog.input(), reply) {
            (Some(DialogInput::Choice(_)), Reply::Choice(key)) => {
                self.values.answer(&self.dialog, FieldEdit::Choose(key.as_deref()))
            }
            (Some(DialogInput::TextInput(_)), Reply::Yes | Reply::Leave(_)) => {
                self.values.answer(&self.dialog, FieldEdit::Type(&text))
            }
            (None, Reply::Yes) => Some(Ok(Answer::Yes)),
            (None, Reply::Discard) => Some(Ok(Answer::Discard)),
            (Some(DialogInput::Field { .. }), Reply::Yes | Reply::Leave(_)) => {
                Some(Ok(Answer::Text(text)))
            }
            (Some(DialogInput::Field { .. }), Reply::Choice(key)) => Some(Ok(Answer::Choice(key))),
            _ => None,
        }
    }
}

/// Some choices as a dialog's rows, each by its name with the text beside it, the heading over it and the text under the
/// list where it has them, choosing it giving its place.
fn choice_rows(choices: &FieldPicker) -> Vec<ChoiceRow> {
    let row = |(at, choice): (usize, &PickerChoice)| {
        ChoiceRow::new(
            [Some(choice.name.clone()), choice.description.clone()].into_iter().flatten().collect(),
            Answer::Number(i64::try_from(at).unwrap_or_default()),
        )
        .under(choice.heading)
        .with_footnote(choice.footnote.clone())
        .taken_where(choice.is_available)
    };
    choices.choices.iter().enumerate().map(row).collect()
}

impl SetSession {
    /// Run an operation on a request, answered so far as it is: its next prompt shown and waiting, or, where it asks
    /// nothing more, its change made and its result applied (`apply_result`). The outcome where it was applied, for what
    /// the front end still does of it; none while a prompt waits or where it was refused.
    pub fn run(&mut self, operation: &'static Operation, request: Request) -> Option<Outcome> {
        let was_live = self.live_pages();
        let result = match operation.dialog(self.document.scope(), &request) {
            Err(refused) => Err(refused),
            Ok(Some(dialog)) => {
                let area = self.asked_area(&request, &dialog);
                self.ask(Asking::Operation { operation, request }, dialog, area);
                return None;
            }
            Ok(None) => self.apply(operation, &request),
        };
        self.apply_result(result, &was_live)
    }

    /// The area a dialog's field of a request's target is typed in, as the field's own box is; none where its text has
    /// one line.
    fn asked_area(&self, request: &Request, dialog: &Dialog) -> Option<TextArea> {
        let DialogInput::Field { setting, .. } = dialog.input()? else { return None };
        let row = request.target.rows()?.row(self.document.scope(), *setting)?;
        row.control.typing_area()
    }

    /// An operation's result applied once, its undo step made: a refusal shown; else every page open following what
    /// it renamed or took away, the note it wrote heard, its line in the status and its notice in a dialog.
    pub(crate) fn apply_result(
        &mut self,
        result: Result<Outcome, Refused>,
        was_live: &[bool],
    ) -> Option<Outcome> {
        let outcome = result.map_err(|refusal| self.show_refusal(refusal)).ok()?;
        let renames = outcome.renamed.as_ref().map_or_else(Renames::default, |renamed| {
            Renames::one(renamed.section, &renamed.old, &renamed.new)
        });
        self.follow_set_change(was_live, &renames);
        if let Some(start) = outcome.heard_note {
            self.hear_note(start);
        }
        match outcome.status.clone() {
            Some(Status::Told(text)) => self.tell(text),
            Some(Status::Refusal(refusal)) => self.show_refusal(refusal),
            None => {}
        }
        if let Some(notice) = outcome.notice.clone() {
            self.open_dialog(OpenDialog::Notice(notice));
        }
        Some(outcome)
    }

    /// The prompt waiting, where one is.
    pub fn prompt(&self) -> Option<&PromptState> {
        self.prompt.as_ref()
    }

    /// The facts of the field the prompt waiting asks by, as a page's field's: a setting of the operation's target, or
    /// the dialog's own choice or box; none for a question.
    pub fn prompted_row(&self) -> Option<ResolvedRow> {
        let state = self.prompt.as_ref()?;
        match state.dialog.input()? {
            DialogInput::Field { setting, .. } => {
                state.rows()?.row(self.document.scope(), *setting)
            }
            DialogInput::Choice(_) | DialogInput::TextInput(_) => state.values.row(&state.dialog),
        }
    }

    /// Close the prompt waiting unanswered, as ESC refuses it: what waited on it is not done, and the dialog whose field
    /// asked a choice, or that asked for a file, is shown again.
    pub fn close_prompt(&mut self) {
        let Some(state) = self.prompt.take() else { return };
        self.dialog = match (state.asking, state.files) {
            (Asking::Dropdown(Dropdown::DialogField(dialog), _), _) => {
                Some(OpenDialog::Settings(dialog))
            }
            (_, Some(files)) => Some(OpenDialog::Files(files)),
            _ => self.dialog.take(),
        };
    }

    /// Ask a dialog, waiting on its answer, in place of any dialog open, one that asks for a file being open again once
    /// it is answered or closed.
    fn ask(&mut self, asking: Asking, dialog: Dialog, area: Option<TextArea>) {
        let files = self.take_file_dialog();
        self.close_dialog();
        self.prompt = Some(PromptState { files, ..PromptState::new(asking, dialog, area) });
    }

    /// Ask the name of a folder to make in the one the dialog that asks for a file shows.
    pub(crate) fn ask_new_folder(&mut self, dialog: Dialog) {
        self.ask(Asking::NewFolder, dialog, None);
    }

    /// Ask a pattern page's question by its dialog, waiting on the answer: a choice in a dropdown under the cell under
    /// the grid's cursor, as a choice field's stands under the field (3373 B); a text in its dialog's box.
    pub fn ask_on_page(&mut self, question: PageQuestion, dialog: Dialog) {
        let asking = match dialog.input() {
            Some(DialogInput::Choice(_)) => Asking::Dropdown(Dropdown::Cell(question), None),
            _ => Asking::Page(question),
        };
        self.ask(asking, dialog, None);
    }

    /// Ask a page's field by the box its value is typed in, the box in an area where it has several lines, waiting on
    /// the text typed.
    pub fn ask_in_box(&mut self, field: FieldId, dialog: Dialog, area: Option<TextArea>) {
        self.ask(Asking::Field(field), dialog, area);
    }

    /// Ask a choice in a dropdown under what it opened from, with the rows its field reads where it is a setting's, the
    /// cursor on the current choice, marked.
    pub fn ask_in_dropdown(
        &mut self,
        dropdown: Dropdown,
        rows: Option<SharedRows>,
        choices: &FieldPicker,
    ) {
        let dialog = Dialog::choice("", choice_rows(choices))
            .with_list_title(choices.title.as_deref())
            .with_current(choices.current);
        self.ask(Asking::Dropdown(dropdown, rows), dialog, None);
    }

    /// Ask a song of the set in the dropdown under the song's button: the songs by name in the order of the alphabet
    /// whatever their letters' case, the current one current, and last the row that adds a song.
    pub fn ask_song(&mut self) {
        let songs = songs_by_name(self.document.setlist());
        let current = songs.iter().position(|name| name == self.document.current_song_name());
        let names = songs.into_iter().chain([MSG_WINDOW_ADD_ROW.to_string()]);
        let choices = names.map(PickerChoice::from_name).collect();
        let current = current.unwrap_or_default();
        let choices = FieldPicker { title: None, choices, current, keys: Vec::new(), above: None };
        self.ask_in_dropdown(Dropdown::Songs, None, &choices);
    }

    /// The choices of the prompt waiting, where it asks by a picker: the field's or the dialog's own choices.
    pub fn prompt_choices(&self) -> Option<FieldPicker> {
        self.prompted_row().filter(|row| row.choices.is_some()).map(|row| FieldPicker::of(&row))
    }

    /// Put a text typed or pasted into the box of the prompt waiting in place of what it held, as the box takes it;
    /// nothing where none waits.
    pub fn type_in_box(&mut self, text: &str) {
        let limit = self.prompted_row().map(|row| row.text_limit);
        if let (Some(state), Some(limit)) = (self.prompt.as_mut(), limit) {
            state.values.type_text(limit.fit(text));
        }
    }

    /// Answer the prompt waiting: an operation's next prompt shown, or its result applied once it asks nothing more; a
    /// page's question given its answer; a field's or the songs' dropdown's choice handed back; a group of the
    /// sidebar's list shown, the keys going to the list; a text that is no answer refused, as every refusal is shown.
    /// None while a prompt waits, where none did, or where the answer or the operation was refused. A dialog of its own
    /// answered, its change applied, hands its outcome on.
    pub fn answer(&mut self, reply: Reply) -> Option<Answered> {
        if let Reply::Applied(outcome) = reply {
            return Some(Answered::Operation(outcome));
        }
        let mut state = self.prompt.take()?;
        if let Some(files) = state.files.take() {
            self.dialog = Some(OpenDialog::Files(files));
        }
        let after = reply.cursor_after();
        let answer = match state.answer(reply)? {
            Ok(answer) => answer,
            Err(refused) => {
                self.show_refusal(refused);
                return None;
            }
        };
        match state.asking {
            Asking::Operation { operation, mut request } => {
                request.answers.push(answer);
                self.run(operation, request).map(|outcome| Answered::Operation(Box::new(outcome)))
            }
            Asking::Page(question) | Asking::Dropdown(Dropdown::Cell(question), _) => {
                Some(Answered::Page(question, answer))
            }
            Asking::NewFolder => {
                let Answer::Text(name) = answer else { return None };
                self.make_folder(&name);
                None
            }
            Asking::Field(field) | Asking::Dropdown(Dropdown::Field(field), _) => {
                Some(Answered::Field(field, answer, after))
            }
            Asking::Dropdown(Dropdown::Songs, _) => {
                Some(Answered::Field(FieldId::CurrentSong, answer, after))
            }
            Asking::Dropdown(Dropdown::DialogField(dialog), _) => {
                let Answer::Number(row) = answer else { return None };
                self.choose_in_dialog(dialog, usize::try_from(row).ok()?);
                None
            }
        }
    }

    /// What the operation does of the request: its request of the program, which changes nothing of the set; or its
    /// change of the set, made as every edit is (`edit`).
    fn apply(&mut self, operation: &Operation, request: &Request) -> Result<Outcome, Refused> {
        if let Change::Request(requesting) = operation.change() {
            return Ok(requesting(request));
        }
        self.edit(|scope, random| operation.apply(scope, request, random))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::refused::Refused;
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::commands::dialog::{Answer, Check, Dialog};
    use llamatron_model::commands::operation::{Change, Operation, Request, Target};
    use llamatron_model::commands::outcome::{Outcome, ProgramRequest};
    use llamatron_model::file::constants::file_format::SetSectionWords;
    use llamatron_model::file::set_file::QUIT;
    use llamatron_strings::text::window::ActionTitle;

    use crate::navigation::focus::FieldId;
    use crate::prompts::{Answered, PromptState, Reply};
    use crate::set_session::SetSession;

    /// A page's field asked in its box holds the text typed there in the prompt, which starts as the field's value and
    /// is handed back with the field on YES.
    #[test]
    fn a_fields_box_hands_back_the_text_typed_in_it() {
        let mut session = SetSession::new(empty_set());
        let (first, typed) = ("bass", "lead");
        let dialog = Dialog::text_input(String::new(), first.to_string(), Check::Name);
        session.ask_in_box(FieldId::Name, dialog, None);
        let held = session.prompt().and_then(PromptState::text);
        assert_eq!(held.as_deref(), Some(first), "the box starts with the field's value");
        session.type_in_box(typed);
        let Some(Answered::Field(field, Answer::Text(text), _)) = session.answer(Reply::Yes) else {
            panic!("YES hands the field back");
        };
        assert_eq!((field, text.as_str()), (FieldId::Name, typed));
        assert!(session.prompt().is_none(), "nothing waits once answered");
    }

    /// An operation that copies each of the set's patterns, then is refused.
    static COPIES_THEN_REFUSES: Operation = Operation::immediate(
        ActionTitle::FRACTURE,
        Change::Edit(|scope, _, _| {
            for name in scope.setlist.names_of(SetSectionWords::PATTERNS) {
                scope.setlist.copy_listed(SetSectionWords::PATTERNS, &name)?;
            }
            Err(Refused::said(String::new()))
        }),
    );

    /// An operation that asks YES or NO, then copies each of the set's patterns.
    static ASKS_THEN_COPIES: Operation = Operation::asks_once(
        ActionTitle::FRACTURE,
        |_, _| Ok(Some(Dialog::yes_no(String::new(), Vec::new()))),
        Change::Edit(|scope, _, _| {
            for name in scope.setlist.names_of(SetSectionWords::PATTERNS) {
                scope.setlist.copy_listed(SetSectionWords::PATTERNS, &name)?;
            }
            Ok(Outcome::default())
        }),
    );

    /// A prompt closed unanswered, as ESC closes it, leaves nothing waiting: a YES after it answers nothing and
    /// changes nothing.
    #[test]
    fn a_prompt_closed_unanswered_leaves_nothing_waiting() {
        let mut session = SetSession::new(empty_set());
        let before = session.document.setlist().clone();
        let result = session.run(&ASKS_THEN_COPIES, Request::new(Target::Song));
        assert!(result.is_none(), "the operation waits on its question");
        session.close_prompt();
        assert!(session.prompt().is_none(), "nothing waits");
        assert!(session.answer(Reply::Yes).is_none(), "a YES answers nothing");
        assert_eq!(session.document.setlist(), &before, "the set is as it was");
    }

    /// An operation refused partway through its change leaves the set as it was, unsaved changes and history alike.
    #[test]
    fn a_refusal_partway_through_an_operation_changes_nothing() {
        let mut session = SetSession::new(empty_set());
        let before = session.document.setlist().clone();
        let result = session.run(&COPIES_THEN_REFUSES, Request::new(Target::Song));
        assert!(result.is_none(), "the operation is refused");
        assert!(session.status().is_refusal, "the refusal is lit in the status");
        assert_eq!(session.document.setlist(), &before, "the set is as it was");
        assert!(!session.document.is_dirty(), "nothing is unsaved");
    }

    /// Quit on a set with no unsaved changes asks nothing and asks the program to quit, changing nothing of the set.
    #[test]
    fn an_operation_asking_the_program_changes_nothing_of_the_set() {
        let mut session = SetSession::new(empty_set());
        let before = session.document.setlist().clone();
        let result = session.run(&QUIT, Request::new(Target::File(session.document.set_file())));
        let outcome = result.expect("Quit asks nothing and is not refused");
        assert_eq!(outcome.request, Some(ProgramRequest::Quit));
        assert_eq!(session.document.setlist(), &before, "the set is as it was");
        assert!(!session.document.is_dirty(), "nothing is unsaved");
    }
}
