// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Listening to a part of a song a person is making before it is in the set, such as a section of the song wizard's: the
//! song is made as Apply makes it, in a set of its own beside the one open, and the scene of the part chosen loops until
//! it is stopped, something else plays, or its page closes.

use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_model::commands::pending_object::SharedPending;

use crate::playing::{loop_scene, Started};
use crate::set_session::SetSession;

impl SetSession {
    /// The document what plays is realized from: the song being made while a part of it is listened to, else the set.
    pub fn playing_document(&self) -> &Document {
        self.heard_song.as_deref().unwrap_or(&self.document)
    }

    /// The object the page fills in and the scene of the song it makes that the item chosen is; none where it is none.
    fn part_to_hear(&self) -> Option<(SharedPending, usize)> {
        let shown = self.page().shown_item(self.document.scope())?;
        let scene = shown.object.item_scene(&shown.item)?;
        Some((shown.object, scene))
    }

    /// Whether the page shows a part of a song being made to listen to.
    pub(crate) fn has_part_to_hear(&self) -> bool {
        self.part_to_hear().is_some()
    }

    /// Loop the part of the song being made that is chosen, in place of what plays; refused where the song cannot be
    /// made or nothing can play it; nothing where the page shows no part of one.
    pub(crate) fn listen_to_part(&mut self) -> Started {
        let (object, scene) = self.part_to_hear()?;
        let made = match self.song_made(&object) {
            Ok(made) => made,
            Err(refusal) => return Some(Err(refusal)),
        };
        let started = loop_scene(&mut self.playback, &made, scene);
        self.heard_song = Some(Box::new(made));
        started
    }

    /// The set as answering an object would leave it, its new song current, in a document of its own.
    fn song_made(&self, object: &SharedPending) -> Result<Document, Refused> {
        let mut made = self.document.copy_with_set(self.document.setlist().clone());
        made.change_whole_set(|edited, _| object.answer(edited))?;
        Ok(made)
    }

    /// Stop the part of a song being made that is listened to, its song let go; nothing where none is.
    pub(crate) fn stop_heard_song(&mut self) {
        if self.heard_song.take().is_some() {
            self.playback.stop();
        }
    }

    /// Plan what plays ahead between inputs, hearing the edits made meanwhile, and act on what the plugins said; what to
    /// say, if anything. A part of a song being made stops once the page it is made on is no longer shown. Nothing plays
    /// here while an export records the song.
    pub fn tick_playback(&mut self) -> Option<String> {
        if self.is_recording_song() {
            return None;
        }
        if self.heard_song.is_some() && !self.has_part_to_hear() {
            self.stop_heard_song();
        }
        let playing = self.heard_song.as_deref().unwrap_or(&self.document);
        let said = self.playback.tick(playing);
        self.follow_plugin_news();
        self.follow_measurement();
        said
    }
}
