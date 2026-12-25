// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A VST3 synth on a track's instrument as a person meets it: a plugin picked on the Plugin field, the set changed only
//! once it has loaded as a synth, as one undo step (3951 A, 3984); the plugin's own window opened by Open on the
//! Instrument page; and a change made in that window saved in the set with no undo step, so that Undo and Redo never
//! change a plugin's own settings, the set then having unsaved changes (3989 B, 3955 A).

use std::sync::Arc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::addresses::rows_address::RowsAddress;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{Instrument, PLUGIN, SOUND_ENGINE};
use llamatron_model::objects::setlist::Setlist;
use llamatron_playback::plugins::PluginNews;
use llamatron_strings::{fill, messages, named};

use crate::set_session::SetSession;

/// Save a plugin's state, its two blocks, on the instrument of a track's key in a set, where it plays that plugin by
/// its name.
fn save_plugin_state(
    setlist: &mut Setlist,
    key: &str,
    name: &str,
    (component, controller): &(Arc<[u8]>, Arc<[u8]>),
) {
    let save = |instrument: &mut Instrument| {
        instrument.save_plugin_state(name, component, controller);
        Ok(())
    };
    // The saving refuses nothing.
    let _ = setlist.change_instrument(key, save);
}

impl SetSession {
    /// The key of the instrument a field picks the plugin of: the Plugin field of an instrument; none for any other
    /// field.
    pub fn plugin_field_key(&self, rows: &RowsAddress, setting: SettingId) -> Option<String> {
        match rows {
            RowsAddress::Instrument(instrument) if setting == PLUGIN.id() => {
                Some(instrument.name.clone())
            }
            _ => None,
        }
    }

    /// Whether a field is the Plugin field of an instrument whose plugin is loading.
    pub fn is_field_loading(&self, rows: &RowsAddress, setting: SettingId) -> bool {
        let key = self.plugin_field_key(rows, setting);
        key.is_some_and(|key| self.playback.is_plugin_loading(&key))
    }

    /// Change the Plugin field of the instrument of a track's key as a person's edit of the field does: an edit to
    /// another plugin picks it, the set waiting for its load; any other, such as the field cleared, is made at once as
    /// one undo step; refused, nothing changed, where the edit is refused.
    pub fn edit_plugin_field(
        &mut self,
        key: &str,
        change: impl Fn(&mut EditScope<'_>) -> Result<(), Refused>,
    ) -> Result<(), Refused> {
        let picked = self.document.check_change(|edited, _| {
            change(edited)?;
            Ok::<_, Refused>(edited.setlist.instrument(key).and_then(Instrument::played_plugin))
        })?;
        let playing = self.document.setlist().instrument(key).and_then(Instrument::played_plugin);
        match picked {
            Some(name) if Some(&name) != playing.as_ref() => {
                self.pick_plugin(key, &name);
                Ok(())
            }
            _ => self.edit(|edited, _| change(edited)),
        }
    }

    /// Pick a plugin, by its name, for the instrument of a track's key: its process starts, and the set waits for it to
    /// load; what cannot start is told on the status line.
    fn pick_plugin(&mut self, key: &str, name: &str) {
        if let Some(said) = self.playback.pick_plugin(key, name) {
            self.tell(said);
        }
    }

    /// Act on what the plugins said since last asked: a pick that loaded made as one undo step; a plugin's new state
    /// saved in the set and every step of its undo history.
    pub(crate) fn follow_plugin_news(&mut self) {
        for news in self.playback.take_plugin_news() {
            match news {
                PluginNews::Picked { key, name, class } => {
                    let done = self.edit(|edited, _| {
                        let use_plugin =
                            |instrument: &mut Instrument| instrument.use_plugin(&name, &class);
                        Ok(edited.setlist.change_instrument(&key, use_plugin)?)
                    });
                    if let Err(refusal) = done {
                        self.show_refusal(refusal);
                    }
                }
                PluginNews::State { key, name, state } => {
                    // One block each, shared by the set and every step of its history (3957 A).
                    let blocks = (Arc::from(state.component), Arc::from(state.controller));
                    self.document.change_in_every_step(|setlist| {
                        save_plugin_state(setlist, &key, &name, &blocks);
                    });
                }
                PluginNews::Said(text) => self.tell(text),
            }
        }
    }

    /// The key of the instrument of its own that the track of the Instrument page shown plays, where it plays a plugin;
    /// none on any other page.
    fn page_plugin_key(&self) -> Option<String> {
        let track = self.instrument_page_track()?;
        let instrument = self.document.song().track(track)?.own_instrument();
        instrument.played_plugin()?;
        let song = self.document.current_song_name();
        Some(InstrumentOwner { song, track }.key())
    }

    /// Whether the Instrument page shown is of a track whose own instrument's engine is Plugin, a plugin picked or not.
    pub fn plays_plugin(&self) -> bool {
        self.page_instrument()
            .is_some_and(|instrument| instrument.get(&SOUND_ENGINE) == SoundEngine::Plugin)
    }

    /// Whether the plugin of the Instrument page shown has loaded, so that its window can open.
    pub fn is_page_plugin_loaded(&self) -> bool {
        self.page_plugin_key().is_some_and(|key| self.playback.is_plugin_loaded(&key))
    }

    /// Open the own window of the plugin of the Instrument page shown, titled with the track's name and the plugin's;
    /// nothing where none has loaded.
    pub fn open_plugin_window(&mut self) {
        let (Some(key), Some(track)) = (self.page_plugin_key(), self.instrument_page_track())
        else {
            return;
        };
        let song = self.document.song();
        let played = song.track(track).and_then(|track| track.own_instrument().played_plugin());
        let name = played.unwrap_or_default();
        let track_name = song.track_name(track);
        let title = named(
            messages::MSG_PLUGIN_WINDOW_TITLE,
            &[(fill::TRACK, track_name.as_str().into()), (fill::NAME, name.as_str().into())],
        );
        if !self.playback.open_plugin_window(&key, &title) {
            self.tell(named(
                messages::MSG_PLUGIN_NOT_LOADED,
                &[(fill::NAME, name.as_str().into())],
            ));
        }
    }

    /// Whether the plugin of a track's instrument, where the track plays one, is loading, for its light.
    pub fn is_track_plugin_loading(&self, track: TrackId) -> bool {
        let song = self.document.song();
        let Some(owner) = song.instrument_owner(track) else { return false };
        let key = InstrumentOwner { song: self.document.current_song_name(), track: owner }.key();
        self.playback.is_plugin_loading(&key)
    }
}
