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
use llamatron_model::commands::dialog::{ChoiceTab, Dialog};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::constants::tabs::{ABOUT, HELP_KEYS};
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::objects::pattern::step_rows::WRITE_STEP;
use llamatron_model::pages::chord_lists::ChordList;

use crate::chord_dialog::home::ChordHome;
use crate::chord_dialog::open::ChordDialog;
use crate::input::key::Key;
use crate::keyswitch_dialog::{step_keyswitch_dialog, KeyswitchPicker};
use crate::keyswitch_map::{KeyswitchMap, MapColumn};
use crate::prompts::{CursorAfter, PromptState, Reply};
use crate::set_session::SetSession;
use crate::settings_dialog::SettingsDialog;

/// Help's tabs in their order.
pub const HELP_TABS: [TabName; 2] = [HELP_KEYS, ABOUT];

/// A dialog open of its own, over the prompt's: Help on a tab, a notice, a pattern's step dialog, the Chord dialog or
/// the Keyswitch dialog, an instrument's Keyswitch Map, or a dialog of an object's settings, such as Import MIDI.
#[derive(Clone, Debug, PartialEq)]
pub enum OpenDialog {
    Help(TabName),
    Notice(Dialog),
    Chord(Box<ChordDialog>),
    Keyswitch(KeyswitchPicker),
    KeyswitchMap(Box<KeyswitchMap>),
    Settings(Box<SettingsDialog>),
}

/// An answer button of a dialog: YES (or OK) and NO (or Cancel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerButton {
    Yes,
    No,
}

/// A place of the dialog shown under the pointer, as the view found it: a tab of its row of tabs, a row of a picker, a
/// row of a list of the Chord dialog or of its fly-out, a slot of the Keyswitch dialog, a slot's cell of the Keyswitch
/// Map clicked once or twice, a key of its note picker by its pitch class, a settings dialog's field by its setting
/// clicked once or twice, or elsewhere on a drawn dialog's drawing.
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
    Drawing,
}

/// The rows a picker of so many rows shows: those of the tab its cursor's row stands in, else every row.
pub fn shown_rows(tabs: &[ChoiceTab], cursor: usize, count: usize) -> Range<usize> {
    let tab = tabs.iter().find(|tab| tab.rows.contains(&cursor));
    tab.map_or(0..count, |tab| tab.rows.clone())
}

/// The tab a key shows in a dialog's row of tabs, from the tab at a place among so many: Left and PgUp the tab before,
/// Right and PgDn the tab after, stopping at either end, and Tab the tab after, after the last the first, as on a
/// pattern's page; none for any other key.
fn stepped_tab(key: Key, at: usize, count: usize) -> Option<usize> {
    let stepped = match key {
        Key::Left | Key::PageUp => at.checked_sub(1),
        Key::Right | Key::PageDown => Some(at + 1).filter(|after| *after < count),
        Key::Tab => (at + 1).checked_rem(count),
        _ => return None,
    };
    Some(stepped.unwrap_or(at))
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

    /// ESC: close the topmost thing, one layer at a time: a drag under way, put back; the Chord dialog's fly-out, the
    /// Keyswitch Map's note picker or name's box, a settings dialog's box, a dialog; a box of several lines left keeping
    /// what it holds, the reply that answers it handed back with the cursor staying on its field (3502 A); the prompt
    /// waiting, refused (a sound's trial on its picker stopped), then the page on top, never Arrange.
    pub fn go_back(&mut self) -> Option<Reply> {
        if self.is_dragging() {
            self.cancel_drag();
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
        } else {
            self.navigation.close_page();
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
    /// answer buttons' (`press_on_prompt`); nothing on a notice.
    fn press_on_dialog(&mut self, key: Key) -> Option<Reply> {
        if let Some(OpenDialog::Settings(dialog)) = self.dialog.as_mut() {
            let pressed = dialog.press(key, self.document.setlist());
            let answer = pressed.map_err(|refusal| self.show_refusal(refusal)).ok()??;
            return self.answer_with(answer);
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
            Some(OpenDialog::Notice(_) | OpenDialog::Settings(_)) => return None,
        };
        self.answer_with(answer)
    }

    /// A key on the prompt's dialog: on its picker, Up and Down move the cursor within the rows shown, stopping at
    /// either end, the tab keys show another tab, the cursor on its first row, and ENTER chooses the row under the
    /// cursor; on a question or a box, Left and Right put the cursor on YES and NO, and ENTER answers with it; Tab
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
        let state = self.prompt.as_mut()?;
        let cursor = state.cursor(&choices);
        if key == Key::Enter {
            return Some(Reply::Choice(choices.keys.get(cursor)?.clone()));
        }
        let tabs = state.dialog().choice_tabs();
        let shown = shown_rows(tabs, cursor, choices.choices.len());
        let at = tabs.iter().position(|tab| tab.rows == shown).unwrap_or_default();
        let moved = match key {
            Key::Up if cursor > shown.start => cursor - 1,
            Key::Down if cursor + 1 < shown.end => cursor + 1,
            _ => tabs.get(stepped_tab(key, at, tabs.len())?)?.rows.start,
        };
        state.move_cursor(moved);
        None
    }

    /// A click on the place of the dialog shown the view found under the pointer (`click_on_dialog`), a sound's trial
    /// stopped where the click leaves its sound.
    pub fn click_in_dialog(&mut self, spot: Option<DialogSpot>) -> Option<Reply> {
        let reply = self.click_on_dialog(spot);
        self.stop_sound_trial_left(reply)
    }

    /// A click on the place of the dialog shown the view found under the pointer: a tab shown, a picker's row chosen, a
    /// slot flipped, a chord list's row or the fly-out's taken as the Chord dialog takes it, a Keyswitch Map's cell
    /// stood on or opened, its note picker's key taken, or a settings dialog's field stood on or opened; a click
    /// elsewhere, none, closes the dialog as ESC does, as a click on the glass round it does (2559).
    fn click_on_dialog(&mut self, spot: Option<DialogSpot>) -> Option<Reply> {
        let Some(spot) = spot else {
            return self.go_back();
        };
        if let (
            Some(OpenDialog::Settings(dialog)),
            DialogSpot::Field(setting) | DialogSpot::OpenField(setting),
        ) = (self.dialog.as_mut(), spot)
        {
            let is_opening = matches!(spot, DialogSpot::OpenField(_));
            let clicked = dialog.click_field(setting, is_opening, self.document.setlist());
            if let Err(refusal) = clicked {
                self.show_refusal(refusal);
            }
            return None;
        }
        match (self.dialog.as_mut(), spot) {
            (None, DialogSpot::Tab(at)) => {
                let state = self.prompt.as_mut()?;
                let start = state.dialog().choice_tabs().get(at)?.rows.start;
                state.move_cursor(start);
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

    /// An answer given the dialog shown by its button or its key: YES or NO, or a picker's row under its cursor chosen;
    /// a sound's trial on the picker stopped.
    pub fn answer_dialog(&mut self, answer: DialogAnswer) -> Option<Reply> {
        let reply = match answer {
            DialogAnswer::Yes => self.answer_with(AnswerButton::Yes),
            DialogAnswer::No => self.answer_with(AnswerButton::No),
            DialogAnswer::Choose if self.dialog.is_none() => self.press_on_prompt(Key::Enter),
            DialogAnswer::Choose => None,
        };
        self.stop_sound_trial_left(reply)
    }

    /// The dialog shown answered with a button, which closes it: the Chord dialog keeps its chord or puts it back; YES
    /// on the Keyswitch dialog writes its slots to its step, OK on the Keyswitch Map its slots to its instrument, a
    /// settings dialog's first button changes the set as its object says; on the prompt's question or box YES is the
    /// reply and NO refuses it; a picker takes no such answer.
    fn answer_with(&mut self, button: AnswerButton) -> Option<Reply> {
        match self.dialog.take() {
            Some(OpenDialog::Settings(dialog)) if button == AnswerButton::Yes => {
                return self.answer_settings_dialog(&dialog);
            }
            Some(OpenDialog::Settings(_)) => {}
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
            Some(OpenDialog::Settings(dialog)) => dialog.type_text(text),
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

    use crate::input::key::Key;
    use crate::navigation::focus::FieldId;
    use crate::open_dialog::OpenDialog;
    use crate::prompts::{Answered, CursorAfter, Reply};
    use crate::set_session::SetSession;

    /// The size of the box of several lines the tests ask in, in characters.
    const AREA: TextArea = TextArea { rows: 4, columns: 20 };

    /// A box of several lines, as the set's Notes are typed in, asked with a text typed into it.
    fn area_typed_in(session: &mut SetSession, typed: &str) {
        let dialog = Dialog::text_input(String::new(), String::new(), Check::Text);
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
        let dialog = Dialog::text_input(String::new(), String::new(), Check::Text);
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
