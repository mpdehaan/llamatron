// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog open over the page, the only one: which dialog it is and where its cursor stands, the window drawing it;
//! the keys and clicks a pattern's step dialog takes; ESC closes it one layer at a time, and the prompt waiting with it
//! where it showed that prompt.

use llamatron_core::editing::control::TextArea;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::dialog::Dialog;
use llamatron_model::objects::pattern::step_rows::StepWrite;
use llamatron_model::pages::chord_lists::ChordList;

use crate::chord_dialog::home::ChordHome;
use crate::chord_dialog::open::ChordDialog;
use crate::input::key::Key;
use crate::keyswitch_dialog::{step_keyswitch_dialog, KeyswitchPicker};
use crate::navigation::focus::FieldId;
use crate::set_session::SetSession;

/// The dialog open: a picker, Help on a tab, the prompt waiting asked by a question or a box, a notice, or a pattern's
/// step dialog, the Chord dialog or the Keyswitch dialog.
#[derive(Clone, Debug, PartialEq)]
pub enum OpenDialog {
    Picker(OpenPicker),
    Help(TabName),
    Confirmation(Confirmation),
    Notice(Dialog),
    Chord(Box<ChordDialog>),
    Keyswitch(KeyswitchPicker),
}

/// What a picker chooses: the sidebar's group shown, a choice field's value, a song of the set, or the answer to the
/// prompt waiting.
#[derive(Clone, Debug, PartialEq)]
pub enum PickerSubject {
    SidebarGroup,
    Field(FieldId),
    Songs,
    Prompt,
}

/// A picker open: what it chooses and the row its cursor is on.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenPicker {
    subject: PickerSubject,
    cursor: usize,
}

impl OpenPicker {
    /// A picker of a subject, its cursor on a row.
    pub fn new(subject: PickerSubject, cursor: usize) -> OpenPicker {
        OpenPicker { subject, cursor }
    }

    /// What the picker chooses.
    pub fn subject(&self) -> &PickerSubject {
        &self.subject
    }

    /// The row the cursor is on.
    pub fn cursor(&self) -> usize {
        self.cursor
    }
}

/// An answer button of a dialog: YES (or OK) and NO (or Cancel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerButton {
    Yes,
    No,
}

/// The prompt waiting, asked in a dialog: the answer button its cursor is on, and the area its box takes where the
/// box has several lines.
#[derive(Clone, Debug, PartialEq)]
pub struct Confirmation {
    cursor: AnswerButton,
    area: Option<TextArea>,
}

impl Confirmation {
    /// A confirmation, its cursor on YES, its box in an area where it has one.
    pub fn new(area: Option<TextArea>) -> Confirmation {
        Confirmation { cursor: AnswerButton::Yes, area }
    }

    /// The answer button the cursor is on.
    pub fn cursor(&self) -> AnswerButton {
        self.cursor
    }

    /// The area the box takes, where it has several lines.
    pub fn area(&self) -> Option<TextArea> {
        self.area
    }
}

impl SetSession {
    /// The dialog open, where one is.
    pub fn dialog(&self) -> Option<&OpenDialog> {
        self.dialog.as_ref()
    }

    /// Open a dialog over the page, in place of any open.
    pub fn open_dialog(&mut self, dialog: OpenDialog) {
        self.dialog = Some(dialog);
    }

    /// Close the dialog open, what waits on it still waiting; the Chord dialog puts its chord back, as NO does.
    pub fn close_dialog(&mut self) {
        if let Some(OpenDialog::Chord(chord)) = self.dialog.take() {
            chord.answer(self, AnswerButton::No);
        }
    }

    /// Close the dialog open one layer: the Chord dialog's fly-out alone where it is open, else the dialog.
    pub fn step_back_in_dialog(&mut self) {
        let is_flyout_closed = self.with_chord(|chord, session| chord.close_flyout(session));
        if is_flyout_closed != Some(true) {
            self.close_dialog();
        }
    }

    /// ESC on the dialog open: it closes one layer, and where it showed the prompt waiting, the prompt is refused, so
    /// that nothing waits on it.
    pub fn refuse_dialog(&mut self) {
        let is_prompt = match &self.dialog {
            Some(OpenDialog::Picker(picker)) => picker.subject == PickerSubject::Prompt,
            Some(OpenDialog::Confirmation(_)) => true,
            _ => false,
        };
        if is_prompt {
            self.close_prompt();
        }
        self.step_back_in_dialog();
    }

    /// Open the Chord dialog on a pattern's step or a progression's chord, its cursor on a list, where the set holds
    /// that chord.
    pub fn pick_chord(&mut self, home: ChordHome, opens_on: ChordList) {
        if let Some(chord) = ChordDialog::of(&self.document, home, opens_on) {
            self.open_dialog(OpenDialog::Chord(Box::new(chord)));
        }
    }

    /// Open the Keyswitch dialog on a step of a pattern.
    pub fn pick_keyswitches(&mut self, pattern: &str, step: usize) {
        let picker = step_keyswitch_dialog(&self.document, pattern, None, step);
        self.open_dialog(OpenDialog::Keyswitch(picker));
    }

    /// Whether a pattern's step dialog is open.
    pub fn has_step_dialog(&self) -> bool {
        matches!(self.dialog, Some(OpenDialog::Chord(_) | OpenDialog::Keyswitch(_)))
    }

    /// A key on the pattern's step dialog open: what it does there; YES where it chooses.
    pub fn press_in_step_dialog(&mut self, key: Key) -> Option<AnswerButton> {
        match self.dialog.as_mut()? {
            OpenDialog::Keyswitch(picker) => picker.press(key),
            _ => self.with_chord(|chord, session| chord.press(session, key)).flatten(),
        }
    }

    /// A click on a row of a list of the Chord dialog open.
    pub fn click_chord_row(&mut self, list: ChordList, row: usize) {
        self.with_chord(|chord, session| chord.click_row(session, list, row));
    }

    /// A click on a row of the Chord dialog's fly-out.
    pub fn click_chord_flyout_row(&mut self, row: usize) {
        self.with_chord(|chord, session| chord.click_flyout_row(session, row));
    }

    /// A slot of the Keyswitch dialog open flipped, as a click on it flips it.
    pub fn toggle_keyswitch_slot(&mut self, slot: usize) {
        if let Some(OpenDialog::Keyswitch(picker)) = self.dialog.as_mut() {
            picker.toggle_slot(slot);
        }
    }

    /// Answer the pattern's step dialog open, which closes: the Chord dialog keeps its chord or puts it back; the
    /// Keyswitch dialog gives back what YES writes to its step.
    pub fn answer_step_dialog(&mut self, answer: AnswerButton) -> Option<StepWrite> {
        match self.dialog.take() {
            Some(OpenDialog::Chord(chord)) => {
                chord.answer(self, answer);
                None
            }
            Some(OpenDialog::Keyswitch(picker)) => picker.answer(answer),
            other => {
                self.dialog = other;
                None
            }
        }
    }

    /// Something done to the Chord dialog open with the session it writes its chord to; none where it is not open.
    fn with_chord<T>(
        &mut self,
        act: impl FnOnce(&mut ChordDialog, &mut SetSession) -> T,
    ) -> Option<T> {
        let mut chord = match self.dialog.take() {
            Some(OpenDialog::Chord(chord)) => chord,
            other => {
                self.dialog = other;
                return None;
            }
        };
        let done = act(&mut chord, self);
        self.dialog = Some(OpenDialog::Chord(chord));
        Some(done)
    }

    /// The picker open, where one is.
    pub fn picker(&self) -> Option<&OpenPicker> {
        match &self.dialog {
            Some(OpenDialog::Picker(picker)) => Some(picker),
            _ => None,
        }
    }

    /// Put the open picker's cursor on a row.
    pub fn move_picker_cursor(&mut self, row: usize) {
        if let Some(OpenDialog::Picker(picker)) = self.dialog.as_mut() {
            picker.cursor = row;
        }
    }

    /// Put the open confirmation's cursor on an answer button.
    pub fn move_answer_cursor(&mut self, button: AnswerButton) {
        if let Some(OpenDialog::Confirmation(confirmation)) = self.dialog.as_mut() {
            confirmation.cursor = button;
        }
    }

    /// Show a tab of Help, where it is open.
    pub fn show_help_tab(&mut self, tab: TabName) {
        if let Some(OpenDialog::Help(shown)) = self.dialog.as_mut() {
            *shown = tab;
        }
    }

    /// The notice open, where one is.
    pub fn notice(&self) -> Option<&Dialog> {
        match &self.dialog {
            Some(OpenDialog::Notice(notice)) => Some(notice),
            _ => None,
        }
    }

    /// Tell a notice under its title, in place of any dialog open, open until it is closed.
    pub fn show_notice(&mut self, notice: Dialog) {
        self.open_dialog(OpenDialog::Notice(notice));
    }
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::commands::dialog::{Check, Dialog};

    use crate::navigation::focus::FieldId;
    use crate::open_dialog::{Confirmation, OpenDialog, OpenPicker, PickerSubject};
    use crate::set_session::SetSession;

    /// ESC on a dialog showing the prompt waiting refuses the prompt; on any other dialog it leaves the prompt waiting.
    #[test]
    fn esc_refuses_the_prompt_only_where_the_dialog_showed_it() {
        let mut session = SetSession::new(empty_set());
        let name = "bass";
        session
            .ask_in_box(FieldId::Name, Dialog::text_input(String::new(), name.into(), Check::Name));
        assert!(session.prompt().is_some(), "the Name field's box waits");
        session.open_dialog(OpenDialog::Picker(OpenPicker::new(PickerSubject::Songs, 0)));
        session.refuse_dialog();
        assert!(session.dialog().is_none(), "ESC closes the picker");
        assert!(session.prompt().is_some(), "the prompt still waits");
        session.open_dialog(OpenDialog::Confirmation(Confirmation::new(None)));
        session.refuse_dialog();
        assert!(session.prompt().is_none(), "ESC on the prompt's dialog refuses it");
    }

    /// A notice shown opens as the dialog, in place of any open, and closes as every dialog does.
    #[test]
    fn a_notice_is_the_dialog_open_until_closed() {
        let mut session = SetSession::new(empty_set());
        session.open_dialog(OpenDialog::Picker(OpenPicker::new(PickerSubject::Songs, 0)));
        session.show_notice(Dialog::notice("", Vec::new()));
        assert!(session.notice().is_some(), "the notice is open");
        assert!(session.picker().is_none(), "in place of the picker");
        session.close_dialog();
        assert!(session.notice().is_none(), "closed");
    }
}
