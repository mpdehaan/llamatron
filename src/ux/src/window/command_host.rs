// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window as the session's command dispatcher performs a command through it: what the cursor is on, read from what
//! the window describes, an operation's prompts and result shown, and each action that reads where the cursor stands
//! or a dialog the window holds, until the cursor's place (C4) and the dialogs (C5) are the session's.

use llamatron_model::commands::action::{DialogAnswer, EditRequest, Modal, Move, TargetKind};
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::ProgramRequest;
use llamatron_model::commands::pending_object::NAME_PENDING;
use llamatron_model::objects::fracturing::FracturedClips;
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_session::clipboard::arranged;
use llamatron_session::commands::dispatcher::{BACK_ONE, ON_ONE};
use llamatron_session::commands::host::CommandHost;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::FieldId;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::trail::ARRANGE_PLACE;
use llamatron_session::set_session::SetSession;

use crate::description::window::UiScroll;
use crate::window::arrange_clipboard::UiEdit;
use crate::window::engine_request::UiEngineRequest;
use crate::window::field_edit::UiFieldInput;
use crate::window::glass::UiTypeSizeStep;
use crate::window::UiWindow;

impl CommandHost for UiWindow {
    fn session(&mut self) -> &mut SetSession {
        &mut self.session
    }

    /// What the cursor is on, as the window describes it; the set's file, the song, the kinds of export and the pending
    /// object of the page shown are the session's own, never asked here.
    fn target(&self, kind: TargetKind) -> Option<Target> {
        let is_playing = self.session.playback.transport().is_playing();
        match kind {
            TargetKind::SetFile | TargetKind::Song | TargetKind::Exports | TargetKind::Pending => {
                None
            }
            TargetKind::Arranged => {
                let place = self.arrange_place().as_ref().and_then(arranged)?;
                Some(Target::Arranged { place, is_playing })
            }
            TargetKind::ArrangedClips => match self.clips_under_cursor()? {
                FracturedClips::Song => Some(Target::Song),
                FracturedClips::At(place) => Some(Target::Arranged { place, is_playing }),
            },
            TargetKind::ArrangedTrack => {
                let place = ArrangePlace::Track(self.cursor_track()?);
                Some(Target::Arranged { place, is_playing })
            }
            TargetKind::NewScene => Some(Target::NewScene { after: self.scene_under_cursor() }),
            TargetKind::NewTrack => self.new_track_place(),
            TargetKind::ArrangeHeader => Some(self.listed_target(self.cursor_item()?)),
            TargetKind::ListRow => Some(self.listed_target(self.listed_item()?)),
            TargetKind::GroupHeading => Some(Target::Group(self.group_under_cursor()?)),
            TargetKind::PartUnderCursor => self.reset_under_cursor().map(Target::Reset),
            TargetKind::ShownInstrument => {
                self.session.sounding_instrument().map(Target::Instrument)
            }
        }
    }

    fn run_operation(&mut self, operation: &'static Operation, request: Request) {
        UiWindow::run_operation(self, operation, request);
    }

    fn navigate(&mut self, to: Move, by: isize) {
        match to {
            Move::Back => self.go_back(),
            Move::CarriedRow => self.session.carry_row(by),
            Move::ToArrange => self.session.return_to_page(ARRANGE_PLACE),
            Move::Jump => self.jump(),
            Move::SetPage => self.open_or_close_set_settings(),
            Move::SongPage => self.open_song_settings(),
            Move::Mode(mode) => self.choose_mode(mode),
            Move::ModeUnderCursor => self.choose_icon(self.mode_cursor()),
            Move::PreviousMode => self.step_mode(BACK_ONE),
            Move::NextMode => self.step_mode(ON_ONE),
            Move::Section => {
                self.open_or_close_section();
            }
            Move::Tab => self.show_tab_beside(by),
            Move::Scroll => self.scroll = Some(UiScroll::toward(by)),
            Move::FirstStep => self.go_to_first_step(),
            Move::Home => self.go_home(),
        }
    }

    fn open_page(&mut self, address: PageAddress) {
        self.open_with_keys(address);
    }

    /// Carry out what only the program can do: the box's look switched off (only a cosmetic simulation); the system's
    /// chooser asked for a set file, a MIDI file to import, where to save a copy or the folder an export of a kind goes
    /// to; the glass's color and type size stepped; the set written to its file or as a copy, or marked saved where
    /// its file holds it; quitting, at once or once the set is saved; a song turned to; a new set started; a set file opened; an export
    /// written.
    fn carry_out(&mut self, request: ProgramRequest) {
        match request {
            ProgramRequest::PowerOff => self.power_off(),
            ProgramRequest::ChooseSetFile
            | ProgramRequest::ChooseMidiFile
            | ProgramRequest::ChooseSavePath
            | ProgramRequest::Export(_) => {
                if let Some(choice) = self.session.choose_file(&request) {
                    self.asked.push(UiEngineRequest::ChooseFile(choice));
                }
            }
            ProgramRequest::NextGlassColor => self.step_glass_color(),
            ProgramRequest::LargerType => self.step_type_size(UiTypeSizeStep::Larger),
            ProgramRequest::SmallerType => self.step_type_size(UiTypeSizeStep::Smaller),
            ProgramRequest::Write => self.write_in_place(),
            ProgramRequest::WriteCopy(path) => self.write_copy(&path),
            ProgramRequest::MarkSaved => {
                self.session.document.mark_saved_if_file_matches();
            }
            ProgramRequest::Quit => self.asked.push(UiEngineRequest::Quit),
            ProgramRequest::SaveThenQuit => {
                self.session.quit_once_saved();
                self.save();
            }
            ProgramRequest::TurnToSong(name) => self.turn_to_song(&name),
            ProgramRequest::NewSet => self.start_new_set(),
            ProgramRequest::Open(path) => self.open_set_now(&path),
            ProgramRequest::WriteExport { key, folder } => self.write_export(key, &folder),
        }
    }

    fn open_modal(&mut self, modal: Modal) {
        match modal {
            Modal::Help(tab) => self.open_or_close_help(tab),
            Modal::Songs => self.session.ask_song(),
            Modal::KeyswitchMap => self.session.open_keyswitch_map(),
            Modal::NewDevice => self.session.open_new_device(),
            Modal::EditDevice => self.session.open_shown_device(),
        }
    }

    /// An edit of what the cursor is on: Copy copies a list's row where it offers it, else what Arrange's cursor is
    /// on; Delete deletes what Arrange's cursor is on where the keys are on the page, else the list's row or the item
    /// the page stands for; Rename names what the page's pending object makes, else what its Name field names. Undo and
    /// Redo are the session's own, which never reach the window.
    fn edit_under_cursor(&mut self, edit: EditRequest) {
        match edit {
            EditRequest::Cut => self.edit_on_page(UiEdit::Cut),
            EditRequest::Copy if self.can_copy() => self.copy_row(),
            EditRequest::Copy => self.edit_on_page(UiEdit::Copy),
            EditRequest::Paste => self.edit_on_page(UiEdit::Paste),
            EditRequest::Delete if self.can_edit_on_page(UiEdit::Delete) => {
                self.edit_on_page(UiEdit::Delete);
            }
            EditRequest::Delete => self.delete_row(),
            EditRequest::Toggle => {
                if let Some(name) = self.toggle_under_cursor() {
                    self.edit_field(name, UiFieldInput::Flip);
                }
            }
            EditRequest::Mute => self.switch_mute(),
            EditRequest::Add => self.add_here(),
            EditRequest::PickUpRow => self.session.pick_up_row(),
            EditRequest::DropRow => self.drop_row(),
            EditRequest::Rename => match self.pending_name() {
                Some(name) => self.run_operation(&NAME_PENDING, Request::new(Target::Edited(name))),
                None => self.edit_field(FieldId::Name, UiFieldInput::Prompt),
            },
        }
    }

    fn press_under_cursor(&mut self, key: Key) {
        self.press_on_page(key);
    }

    fn answer_dialog(&mut self, answer: DialogAnswer) {
        if let Some(reply) = self.session.answer_dialog(answer) {
            self.answer_prompt(reply);
        }
    }
}
