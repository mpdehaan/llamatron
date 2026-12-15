// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a track's Instrument side changes beyond its settings: a kit's voice renamed, and Reset part putting back the
//! part of the sound under the cursor as its type starts, after asking.

use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::sound_addresses::{voice_name, SoundOwner};
use llamatron_model::addresses::sound_resets::{ResetTarget, SoundReset, RESET_PART};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_session::document::sound_tabs::SoundPage;

use crate::description::details::UiFieldEdit;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::page_address::UiPageAddress;
use crate::window::UiWindow;

impl UiWindow {
    /// The instrument of the track whose page is shown, by its key; none on any other page.
    fn shown_instrument(&self) -> Option<String> {
        let &UiPageAddress::Track { track } = self.page_address() else {
            return None;
        };
        let song = self.session.document.current_song_name();
        Some(InstrumentOwner { song, track }.key())
    }

    /// Rename a voice of the kit of the track whose page is shown, by its number from 1, as typed, or give it back its
    /// slot's name where nothing is typed; the cursor on its name follows it.
    pub(crate) fn rename_voice(&mut self, number: usize, typed: &str) -> Result<(), Refused> {
        let Some(key) = self.shown_instrument() else {
            return Ok(());
        };
        let owner = SoundOwner::Instrument(key);
        let document = &mut self.session.document;
        document
            .change_set_in(|edited| owner.rename_voice_in(edited, number, typed))
            .map_err(Refused::said)?;
        self.follow_voice_name(number);
        Ok(())
    }

    /// Put the cursor on a voice's name as the kit now calls it, where the cursor is on a field.
    pub(in crate::window) fn follow_voice_name(&mut self, number: usize) {
        let Some(key) = self.shown_instrument() else {
            return;
        };
        let page = SoundPage::of_instrument(&self.session.document, &key);
        let renamed = page.and_then(|page| voice_name(page.sound(), number));
        if let (Some(renamed), Some(UiCursorPlace::Field(name))) =
            (renamed, self.trail.top_mut().cursor.as_mut())
        {
            name.label = renamed;
        }
    }

    /// What Reset part puts back from the field under the cursor: the part of the sound it belongs to, a kit's voice
    /// from its name; none on a field of no part, such as the instrument's own settings.
    pub(crate) fn reset_under_cursor(&self) -> Option<SoundReset> {
        let (_, field) = self.field_under_cursor()?;
        let reset = match field.edit? {
            UiFieldEdit::Setting { rows, setting } => rows.sound_reset(setting)?,
            UiFieldEdit::KitVoice { number } => SoundReset {
                owner: SoundOwner::Instrument(self.shown_instrument()?),
                target: ResetTarget::Voice(number),
            },
            UiFieldEdit::Switch { .. }
            | UiFieldEdit::Name
            | UiFieldEdit::CurrentSong
            | UiFieldEdit::Size => return None,
        };
        reset.offered(self.session.document.scope())
    }

    /// Put back the part under the cursor as its type starts, after asking.
    pub(crate) fn ask_reset_part(&mut self) {
        if let Some(reset) = self.reset_under_cursor() {
            self.run_operation(&RESET_PART, Request::new(Target::Reset(reset)));
        }
    }
}
