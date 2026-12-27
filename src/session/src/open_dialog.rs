// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog shown over the page, the only one, and every input to it: a dialog of its own (Help on a tab, a notice, a
//! pattern's step dialog) or else the prompt waiting; its keys, a click on the place of it the view found under the
//! pointer, and its answers, ESC closing it one layer at a time; the reply to the prompt handed back to be answered.

use std::ops::Range;

use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::commands::action::DialogAnswer;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::dialog::{ChoiceTab, Dialog};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::commands::pending_object::{ANSWER_PENDING, DELETE_PENDING};
use llamatron_model::constants::tabs::{ABOUT, HELP_KEYS};
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::objects::pattern::step_rows::WRITE_STEP;
use llamatron_model::pages::chord_lists::ChordList;

use crate::chord_dialog::home::ChordHome;
use crate::chord_dialog::open::ChordDialog;
use crate::commands::dispatcher::{place_round, BACK_ONE, ON_ONE};
use crate::exporting::ProgressDialog;
use crate::input::key::Key;
use crate::keyswitch_dialog::{step_keyswitch_dialog, KeyswitchPicker};
use crate::keyswitch_map::{KeyswitchMap, MapColumn};
use crate::prompts::{CursorAfter, PromptState, Reply};
use crate::set_session::SetSession;
use crate::settings_dialog::SettingsDialog;

/// Help's tabs in their order.
pub const HELP_TABS: [TabName; 2] = [HELP_KEYS, ABOUT];

/// A dialog open of its own, over the prompt's: Help on a tab, a notice, a pattern's step dialog, the Chord dialog or
/// the Keyswitch dialog, an instrument's Keyswitch Map, a dialog of an object's settings, such as Import MIDI, or how
/// far an export has got.
#[derive(Clone, Debug, PartialEq)]
pub enum OpenDialog {
    Help(TabName),
    Notice(Dialog),
    Chord(Box<ChordDialog>),
    Keyswitch(KeyswitchPicker),
    KeyswitchMap(Box<KeyswitchMap>),
    Settings(Box<SettingsDialog>),
    Progress(ProgressDialog),
}

/// A button of a dialog: YES (or OK), Delete, which deletes what the dialog edits, Measure, which measures its latency and
/// leaves the dialog open, and NO (or Cancel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerButton {
    Yes,
    Delete,
    Measure,
    No,
}

impl AnswerButton {
    const ALL: [AnswerButton; 4] =
        [AnswerButton::Yes, AnswerButton::Delete, AnswerButton::Measure, AnswerButton::No];

    /// The command it runs.
    pub fn command(self) -> Command {
        match self {
            AnswerButton::Yes => Command::Yes,
            AnswerButton::Delete => Command::DeleteEdited,
            AnswerButton::Measure => Command::MeasureLatency,
            AnswerButton::No => Command::No,
        }
    }

    /// The answer button of a command; none for a command that answers no dialog.
    pub(crate) fn from_command(command: Command) -> Option<AnswerButton> {
        AnswerButton::ALL.into_iter().find(|button| button.command() == command)
    }
}

/// A place of the dialog shown under the pointer, as the view found it: a tab of its row of tabs, a row of a picker, a
/// row of a list of the Chord dialog or of its fly-out, a slot of the Keyswitch dialog, a slot's cell of the Keyswitch
/// Map clicked once or twice, a key of its note picker by its pitch class, a settings dialog's field by its setting
/// clicked once or twice, or the button beside one, or elsewhere on a drawn dialog's drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DialogSpot {
    Tab(usize),
    Row(usize),
    ChordRow(ChordList, usize),
    FlyoutRow(usize),
    Slot(usize),
    MapCell(usize, MapColumn),
    OpenMapCell(usize, MapColumn),
    NoteKey(i64),
    Field(SettingId),
    OpenField(SettingId),
    FieldButton(AnswerButton),
    Drawing,
}

/// The rows a picker of so many rows shows: those of the tab its cursor's row stands in, else every row.
pub fn shown_rows(tabs: &[ChoiceTab], cursor: usize, count: usize) -> Range<usize> {
    let tab = tabs.iter().find(|tab| tab.rows.contains(&cursor));
    tab.map_or(0..count, |tab| tab.rows.clone())
}

/// The tab a key shows in a dialog's row of tabs, from the tab at a place among so many: Left the tab before and Right
/// the tab after, stopping at either end; Tab the tab after and Shift+Tab the tab before, past either end round to the
/// other, as on a page; none for any other key.
pub(crate) fn stepped_tab(key: Key, at: usize, count: usize) -> Option<usize> {
    Some(match key {
        Key::Left => at.saturating_sub(1),
        Key::Right => (at + 1).min(count.saturating_sub(1)),
        Key::Tab => place_round(at, ON_ONE, count),
        Key::ShiftTab => place_round(at, BACK_ONE, count),
        _ => return None,
    })
}

impl SetSession {
    /// The dialog of its own open, where one is.
    pub fn dialog(&self) -> Option<&OpenDialog> {
        self.dialog.as_ref()
    }

    /// The notice open, where one is.
    pub fn notice(&self) -> Option<&Dialog> {
        match &self.dialog {
            Some(OpenDialog::Notice(notice)) => Some(notice),
            _ => None,
        }
    }

    /// Open a dialog over the page, in place of any dialog open and of the prompt waiting, which is refused.
    pub fn open_dialog(&mut self, dialog: OpenDialog) {
        self.close_dialog();
        self.close_prompt();
        self.dialog = Some(dialog);
    }

    /// Close the dialog of its own open; the Chord dialog puts its chord back, as NO does.
    pub fn close_dialog(&mut self) {
        if let Some(OpenDialog::Chord(chord)) = self.dialog.take() {
            chord.answer(self, AnswerButton::No);
        }
    }

    /// Leave the dialog shown other than by its buttons or ESC, as a click beside it and the key that opened it do: it
    /// closes as ESC closes it, but for an export's progress, which stays, so that no export is cancelled by accident.
    pub fn leave_dialog(&mut self) -> Option<Reply> {
        if self.shown_progress().is_some() {
            return None;
        }
        self.go_back()
    }

    /// ESC: close the topmost thing, one layer at a time: a drag under way, put back; an export under way, cancelled; the
    /// Chord dialog's fly-out, the Keyswitch Map's note picker or name's box, a settings dialog's box, a dialog; a box of several lines left keeping
    /// what it holds, the reply that answers it handed back with the cursor staying on its field (3502 A); the prompt
    /// waiting, refused (a sound's trial on its picker stopped), a row picked up on the page, put back, then the page on
    /// top, never Arrange.
    pub fn go_back(&mut self) -> Option<Reply> {
        if self.is_dragging() {
            self.cancel_drag();
            return None;
        }
        if self.shown_progress().is_some() {
            self.cancel_export();
            return None;
        }
        if self.with_chord(|chord, session| chord.close_flyout(session)) == Some(true) {
            return None;
        }
        let is_layer_closed = match self.dialog.as_mut() {
            Some(OpenDialog::KeyswitchMap(map)) => map.close_layer(),
            Some(OpenDialog::Settings(dialog)) => dialog.close_layer(),
            _ => false,
        };
        if is_layer_closed {
            return None;
        }
        if self.dialog.is_some() {
            self.close_dialog();
        } else if self.prompt.as_ref().is_some_and(PromptState::is_area) {
            return Some(Reply::Leave(CursorAfter::Stays));
        } else if self.prompt.is_some() {
            self.close_prompt();
            self.stop_sound_trial_left(None);
        } else if !self.put_back_row() {
            let below = self.navigation.trail().pages().count().saturating_sub(1);
            self.return_to_page(below);
        }
        None
    }

    /// A key on the dialog shown (`press_on_dialog`), a sound's trial stopped where the key leaves its sound.
    pub fn press_in_dialog(&mut self, key: Key) -> Option<Reply> {
        let reply = self.press_on_dialog(key);
        self.stop_sound_trial_left(reply)
    }

    /// A key on the dialog shown: on Help, the keys that show another tab; on a pattern's step dialog, its own, ENTER
    /// answering YES; on a settings dialog, its own, an edit it refuses shown; on the prompt's, its picker's or its
    /// answer buttons' (`press_on_prompt`); nothing on a notice or an export's progress.
    fn press_on_dialog(&mut self, key: Key) -> Option<Reply> {
        if let Some(OpenDialog::Settings(dialog)) = self.dialog.as_mut() {
            let pressed = dialog.press(key, self.document.scope())?;
            return self.follow_dialog_press(&pressed);
        }
        let answer = match self.dialog.as_mut() {
            None => return self.press_on_prompt(key),
            Some(OpenDialog::Help(shown)) => {
                let at = HELP_TABS.iter().position(|tab| tab == shown).unwrap_or_default();
                *shown = *HELP_TABS.get(stepped_tab(key, at, HELP_TABS.len())?)?;
                return None;
            }
            Some(OpenDialog::Keyswitch(picker)) => picker.press(key)?,
            Some(OpenDialog::KeyswitchMap(map)) => map.press(key)?,
            Some(OpenDialog::Chord(_)) => {
                self.with_chord(|chord, session| chord.press(session, key)).flatten()?
            }
            Some(OpenDialog::Notice(_) | OpenDialog::Settings(_) | OpenDialog::Progress(_)) => {
                return None
            }
        };
        self.answer_with(answer)
    }

    /// A key on the prompt's dialog: on its picker, one that types its search, else one that moves its cursor or
    /// chooses; on a question or a box, Left and Right put the cursor on YES and NO, and ENTER answers with it; Tab
    /// leaves a box of several lines keeping what it holds, the cursor moving on to the next field (3502 A).
    fn press_on_prompt(&mut self, key: Key) -> Option<Reply> {
        let Some(choices) = self.prompt_choices() else {
            let state = self.prompt.as_mut()?;
            match key {
                Key::Tab if state.is_area() => return Some(Reply::Leave(CursorAfter::NextField)),
                Key::Left => state.button = AnswerButton::Yes,
                Key::Right => state.button = AnswerButton::No,
                Key::Enter => {
                    let button = state.button;
                    return self.answer_with(button);
                }
                _ => {}
            }
            return None;
        };
        let is_searched = self.picker_search().is_some();
        let state = self.prompt.as_mut()?;
        if is_searched && state.search_choices(key, &choices) {
            return None;
        }
        state.press_on_choices(key, &choices)
    }

    /// A click on the place of the dialog shown the view found under the pointer (`click_on_dialog`), a sound's trial
    /// stopped where the click leaves its sound.
    pub fn click_in_dialog(&mut self, spot: Option<DialogSpot>) -> Option<Reply> {
        let reply = self.click_on_dialog(spot);
        self.stop_sound_trial_left(reply)
    }

    /// A click on the place of the dialog shown the view found under the pointer: a tab shown, a picker's row chosen, a
    /// slot flipped, a chord list's row or the fly-out's taken as the Chord dialog takes it, a Keyswitch Map's cell
    /// stood on or opened, its note picker's key taken, or a settings dialog's field clicked as a settings page's is; a
    /// click elsewhere, none, leaves the dialog (`leave_dialog`), as a click on the glass round it does (2559).
    fn click_on_dialog(&mut self, spot: Option<DialogSpot>) -> Option<Reply> {
        let Some(spot) = spot else {
            return self.leave_dialog();
        };
        if let Some(OpenDialog::Settings(dialog)) = self.dialog.as_mut() {
            let pressed = dialog.click(spot, self.document.scope())?;
            return self.follow_dialog_press(&pressed);
        }
        match (self.dialog.as_mut(), spot) {
            (None, DialogSpot::Tab(at)) => {
                let choices = self.prompt_choices()?;
                self.prompt.as_mut()?.show_choice_tab(at, &choices);
            }
            (None, DialogSpot::Row(row)) => {
                return Some(Reply::Choice(self.prompt_choices()?.keys.get(row)?.clone()));
            }
            (Some(OpenDialog::Help(shown)), DialogSpot::Tab(at)) => *shown = *HELP_TABS.get(at)?,
            (Some(OpenDialog::Keyswitch(picker)), DialogSpot::Slot(slot)) => {
                picker.toggle_slot(slot);
            }
            (Some(OpenDialog::KeyswitchMap(map)), DialogSpot::MapCell(slot, column)) => {
                map.click_cell(slot, column);
            }
            (Some(OpenDialog::KeyswitchMap(map)), DialogSpot::OpenMapCell(slot, column)) => {
                map.open_cell(slot, column);
            }
            (Some(OpenDialog::KeyswitchMap(map)), DialogSpot::NoteKey(pitch_class)) => {
                map.click_note_key(pitch_class);
            }
            (Some(OpenDialog::Chord(_)), DialogSpot::ChordRow(list, row)) => {
                self.with_chord(|chord, session| chord.click_row(session, list, row));
            }
            (Some(OpenDialog::Chord(_)), DialogSpot::FlyoutRow(row)) => {
                self.with_chord(|chord, session| chord.click_flyout_row(session, row));
            }
            _ => {}
        }
        None
    }

    /// An answer given the dialog shown by its button or its key: YES, Delete or NO, or a picker's row under its cursor
    /// chosen; a sound's trial on the picker stopped.
    pub fn answer_dialog(&mut self, answer: DialogAnswer) -> Option<Reply> {
        let reply = match answer {
            DialogAnswer::Yes => self.answer_with(AnswerButton::Yes),
            DialogAnswer::Delete => self.answer_with(AnswerButton::Delete),
            DialogAnswer::Measure => self.answer_with(AnswerButton::Measure),
            DialogAnswer::No => self.answer_with(AnswerButton::No),
            DialogAnswer::Choose if self.dialog.is_none() => self.press_on_prompt(Key::Enter),
            DialogAnswer::Choose => None,
        };
        self.stop_sound_trial_left(reply)
    }

    /// The dialog shown answered with a button, which closes it: the Chord dialog keeps its chord or puts it back; YES
    /// on the Keyswitch dialog writes its slots to its step, OK on the Keyswitch Map its slots to its instrument, a
    /// settings dialog's own as `answer_settings` says; on the prompt's question or box YES is the
    /// reply and NO refuses it; a picker takes no such answer.
    pub(crate) fn answer_with(&mut self, button: AnswerButton) -> Option<Reply> {
        match self.dialog.take() {
            Some(OpenDialog::Settings(dialog)) => return self.answer_settings(dialog, button),
            Some(OpenDialog::Chord(chord)) => chord.answer(self, button),
            Some(OpenDialog::Keyswitch(picker)) => {
                if let Some(write) = picker.answer(button) {
                    self.run(&WRITE_STEP, Request::new(Target::Step(write)));
                }
            }
            Some(OpenDialog::KeyswitchMap(map)) => {
                if let Some((instrument, slots)) = map.answer(button) {
                    self.write_keyswitch_map(&instrument, slots);
                }
            }
            Some(other) => self.dialog = Some(other),
            None if self.prompt_choices().is_some() => {}
            None if button == AnswerButton::Yes => return self.prompt.as_ref().map(|_| Reply::Yes),
            None => self.close_prompt(),
        }
        None
    }

    /// A settings dialog answered with a button: its first changes the set as its object says, Delete deletes what the
    /// object edits, Measure measures its latency with the dialog open, and the last changes nothing. An answer that is
    /// refused on the status line leaves the dialog open, as it was filled in.
    fn answer_settings(
        &mut self,
        dialog: Box<SettingsDialog>,
        button: AnswerButton,
    ) -> Option<Reply> {
        let operation = match button {
            AnswerButton::Yes => &ANSWER_PENDING,
            AnswerButton::Delete => &DELETE_PENDING,
            AnswerButton::Measure => {
                self.dialog = Some(OpenDialog::Settings(dialog));
                self.measure_shown_device();
                return None;
            }
            AnswerButton::No => return None,
        };
        let request = Request::new(Target::Pending(dialog.object().clone()));
        let answered = Some(OpenDialog::Settings(dialog));
        let outcome = self.run_answering(operation, request, answered.clone());
        if outcome.is_none() && self.dialog.is_none() && self.prompt.is_none() {
            self.dialog = answered;
        }
        Some(Reply::Applied(Box::new(outcome?)))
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

    /// Open the Chord dialog on a pattern's step or a progression's chord, its cursor on a list, where the set holds
    /// that chord.
    pub fn pick_chord(&mut self, home: ChordHome, opens_on: ChordList) {
        if let Some(chord) = ChordDialog::of(&self.document, home, opens_on) {
            self.open_dialog(OpenDialog::Chord(Box::new(chord)));
        }
    }

    /// Open the Keyswitch dialog on a step of a pattern, its slots those of the instrument of the track whose clip opened
    /// the pattern's page, where one did, as the text UI found them.
    pub fn pick_keyswitches(&mut self, pattern: &str, step: usize) {
        let opened = self.navigation.trail().top().opened_track();
        let picker = step_keyswitch_dialog(&self.document, pattern, opened, step);
        self.open_dialog(OpenDialog::Keyswitch(picker));
    }

    /// A text typed or pasted into the box of the dialog shown: the Keyswitch Map's slot being renamed, a settings
    /// dialog's field, else the prompt waiting's (`type_in_box`).
    pub fn type_in_dialog(&mut self, text: &str) {
        match self.dialog.as_mut() {
            Some(OpenDialog::KeyswitchMap(map)) => map.type_name(text),
            Some(OpenDialog::Settings(dialog)) => dialog.type_text(text, self.document.scope()),
            _ => self.type_in_box(text),
        }
    }

    /// The choices of the prompt waiting, where it asks by a picker, with the row its cursor is on.
    pub fn picker(&self) -> Option<(FieldPicker, usize)> {
        let choices = self.prompt_choices().filter(|_| self.dialog.is_none())?;
        let cursor = self.prompt.as_ref()?.cursor(&choices);
        Some((choices, cursor))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::control::TextArea;
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::commands::dialog::{Answer, Check, Dialog};
    use llamatron_model::fields::field_edits::object_row;
    use llamatron_model::objects::setlist::DESCRIPTION;

    use crate::input::key::Key;
    use crate::navigation::focus::FieldId;
    use crate::open_dialog::OpenDialog;
    use crate::prompts::{Answered, CursorAfter, Reply};
    use crate::set_session::SetSession;

    /// The size of the box of several lines the tests ask in, in characters.
    const AREA: TextArea = TextArea { rows: 4, columns: 20 };

    /// A box of several lines, as the set's Notes are typed in, asked with a text typed into it.
    fn area_typed_in(session: &mut SetSession, typed: &str) {
        let row = object_row(session.document.setlist(), &(), DESCRIPTION.id()).expect("its row");
        let dialog = Dialog::of_field(&row);
        session.ask_in_box(FieldId::Name, dialog, Some(AREA));
        session.type_in_box(typed);
    }

    /// ESC leaves a box of several lines keeping what it holds, the cursor staying on its field; Tab leaves it as well,
    /// the cursor moving on to the next field (3502 A).
    #[test]
    fn esc_and_tab_leave_a_box_of_several_lines_keeping_its_text() {
        let typed = "one\ntwo";
        let leaving = [(None, CursorAfter::Stays), (Some(Key::Tab), CursorAfter::NextField)];
        for (key, cursor_after) in leaving {
            let mut session = SetSession::new(empty_set());
            area_typed_in(&mut session, typed);
            let reply = match key {
                Some(key) => session.press_in_dialog(key),
                None => session.go_back(),
            };
            let reply = reply.expect("the box is left with a reply");
            let Some(Answered::Field(_, Answer::Text(text), after)) = session.answer(reply) else {
                panic!("leaving the box answers its field");
            };
            assert_eq!((text.as_str(), after), (typed, cursor_after), "{key:?}");
            assert!(session.prompt().is_none(), "the box is closed");
        }
    }

    /// Tab on a box of one line leaves the box open, answering nothing.
    #[test]
    fn tab_on_a_box_of_one_line_answers_nothing() {
        let mut session = SetSession::new(empty_set());
        let dialog = Dialog::text_input(String::new(), String::new(), Check::Name);
        session.ask_in_box(FieldId::Name, dialog, None);
        assert_eq!(session.press_in_dialog(Key::Tab), None);
        assert!(session.prompt().is_some(), "the box stays open");
    }

    /// ESC on the prompt's dialog refuses the prompt; a dialog of its own opened refuses it too, and closes with ESC.
    #[test]
    fn esc_closes_the_dialog_shown_one_layer_at_a_time() {
        let mut session = SetSession::new(empty_set());
        let name = "bass";
        let dialog = Dialog::text_input(String::new(), name.into(), Check::Name);
        session.ask_in_box(FieldId::Name, dialog.clone(), None);
        session.go_back();
        assert!(session.prompt().is_none(), "ESC on the prompt's dialog refuses it");
        session.ask_in_box(FieldId::Name, dialog, None);
        session.open_dialog(OpenDialog::Notice(Dialog::notice("", Vec::new())));
        assert!(session.prompt().is_none(), "the notice stands in place of the prompt");
        assert!(session.notice().is_some(), "the notice is open");
        session.go_back();
        assert!(session.notice().is_none(), "ESC closes the notice");
    }

    /// The songs' dropdown answers with the place of the song the cursor chose, as the Song field's picker does.
    #[test]
    fn the_songs_dropdown_answers_with_the_place_of_the_song_chosen() {
        let mut session = SetSession::new(empty_set());
        session.ask_song();
        let (_, opened_on) = session.picker().expect("the songs' dropdown is open");
        session.press_in_dialog(Key::Down);
        let reply = session.press_in_dialog(Key::Enter).expect("ENTER chooses the row");
        let Some(Answered::Field(field, Answer::Number(row), _)) = session.answer(reply) else {
            panic!("the choice is handed back as the Song field's");
        };
        assert_eq!(field, FieldId::CurrentSong);
        assert_eq!(
            usize::try_from(row).ok(),
            Some(opened_on + 1),
            "the row below the current song"
        );
    }

    /// NO on a question refuses it; YES is the reply that answers it.
    #[test]
    fn a_question_is_answered_by_the_button_under_the_cursor() {
        let mut session = SetSession::new(empty_set());
        let question = Dialog::yes_no(String::new(), Vec::new());
        session.ask_in_box(FieldId::Name, question.clone(), None);
        session.press_in_dialog(Key::Right);
        assert_eq!(session.press_in_dialog(Key::Enter), None, "NO answers nothing");
        assert!(session.prompt().is_none(), "NO refuses the question");
        session.ask_in_box(FieldId::Name, question, None);
        assert_eq!(
            session.press_in_dialog(Key::Enter),
            Some(Reply::Yes),
            "the cursor starts on YES"
        );
    }
}
