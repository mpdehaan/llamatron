// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A VST3 plugin as a person meets it, a synth on a track's Plugin tab or an effect in an FX slot of a track or a
//! mixer: a plugin picked on a Plugin field, the set changed only once it has loaded in that role, as one undo step
//! (3951 A, 3984); the plugin's own window opened by Open, the Plugin tab's or the one in the effect's slot (4194); and
//! a change made in that window saved in the set
//! with no undo step, so that Undo and Redo never change a plugin's own settings, the set then having unsaved changes
//! (3989 B, 3955 A).

use std::sync::Arc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::addresses::rows_address::RowsAddress;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::constants::tabs;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{Instrument, SavedPluginState, PLUGIN, SOUND_ENGINE};
use llamatron_model::objects::plugin_effects::{plugin_effect_of_key, PluginEffectPlace};
use llamatron_model::objects::setlist::Setlist;
use llamatron_playback::plugins::{PluginNews, PluginPlace};
use llamatron_strings::{fill, messages, named};

use crate::navigation::focus::{FieldId, Focus};
use crate::set_session::SetSession;

/// The plugin a place of a set has chosen, by its name, on a song.
fn chosen_plugin(setlist: &Setlist, song: &str, place: &PluginPlace) -> Option<String> {
    match place {
        PluginPlace::Instrument(key) => setlist.instrument(key).and_then(Instrument::played_plugin),
        PluginPlace::Effect(key) => plugin_effect_of_key(setlist, song, key)?.plugin(setlist, song),
    }
}

/// Make a plugin that has loaded the one its place plays through, by its name and its class, in a set on a song.
fn use_loaded_plugin(
    setlist: &mut Setlist,
    song: &str,
    place: &PluginPlace,
    (name, class): (&str, &str),
) -> Result<(), Refused> {
    match place {
        PluginPlace::Instrument(key) => {
            let use_plugin = |instrument: &mut Instrument| instrument.use_plugin(name, class);
            Ok(setlist.change_instrument(key, use_plugin)?)
        }
        PluginPlace::Effect(key) => match plugin_effect_of_key(setlist, song, key) {
            Some(effect) => Ok(effect.use_plugin(setlist, song, (name, class))?),
            None => Ok(()),
        },
    }
}

/// Save a plugin's state on its place in a set, where it plays that plugin.
fn save_plugin_state(
    setlist: &mut Setlist,
    song: &str,
    place: &PluginPlace,
    state: &SavedPluginState,
) {
    match place {
        PluginPlace::Instrument(key) => {
            let save = |instrument: &mut Instrument| {
                instrument.save_plugin_state(state);
                Ok(())
            };
            // The saving refuses nothing.
            let _ = setlist.change_instrument(key, save);
        }
        PluginPlace::Effect(key) => {
            if let Some(effect) = plugin_effect_of_key(setlist, song, key) {
                effect.save_plugin_state(setlist, song, state);
            }
        }
    }
}

impl SetSession {
    /// The plugin's place a field picks the plugin of: the Plugin field of an instrument, or of a plugin effect's
    /// block; none for any other field.
    pub fn plugin_field_key(&self, rows: &RowsAddress, setting: SettingId) -> Option<PluginPlace> {
        if setting != PLUGIN.id() {
            return None;
        }
        if let RowsAddress::Instrument(instrument) = rows {
            return Some(PluginPlace::Instrument(instrument.name.clone()));
        }
        let effect = PluginEffectPlace::of_rows(rows)?;
        Some(PluginPlace::Effect(effect.key(self.document.current_song_name())))
    }

    /// Whether a field is the Plugin field of a place whose plugin is loading.
    pub fn is_field_loading(&self, rows: &RowsAddress, setting: SettingId) -> bool {
        let place = self.plugin_field_key(rows, setting);
        place.is_some_and(|place| self.playback.is_plugin_loading(place.key()))
    }

    /// Change the Plugin field of a plugin's place as a person's edit of the field does: an edit to another plugin
    /// picks it, the set waiting for its load; any other, such as the field cleared, is made at once as one undo step;
    /// refused, nothing changed, where the edit is refused.
    pub fn edit_plugin_field(
        &mut self,
        place: &PluginPlace,
        change: impl Fn(&mut EditScope<'_>) -> Result<(), Refused>,
    ) -> Result<(), Refused> {
        let picked = self.document.check_change(|edited, _| {
            change(edited)?;
            Ok::<_, Refused>(chosen_plugin(edited.setlist, &edited.song, place))
        })?;
        let song = self.document.current_song_name();
        let playing = chosen_plugin(self.document.setlist(), song, place);
        match picked {
            Some(name) if Some(&name) != playing.as_ref() => {
                self.pick_plugin(place, &name);
                Ok(())
            }
            _ => self.edit(|edited, _| change(edited)),
        }
    }

    /// Pick a plugin, by its name, for a plugin's place: its process starts, and the set waits for it to load; what
    /// cannot start is told on the status line.
    fn pick_plugin(&mut self, place: &PluginPlace, name: &str) {
        if let Some(said) = self.playback.pick_plugin(place, name) {
            self.tell(said);
        }
    }

    /// Act on what the plugins said since last asked: a pick that loaded made as one undo step; a plugin's new state
    /// saved in the set and every step of its undo history.
    pub(crate) fn follow_plugin_news(&mut self) {
        for news in self.playback.take_plugin_news() {
            match news {
                PluginNews::Picked { place, name, class } => {
                    let done = self.edit(|edited, _| {
                        let song = edited.song.clone();
                        use_loaded_plugin(edited.setlist, &song, &place, (&name, &class))
                    });
                    if let Err(refusal) = done {
                        self.show_refusal(refusal);
                    }
                }
                PluginNews::State { place, name, state } => {
                    // One block each, shared by the set and every step of its history (3957 A).
                    let state = SavedPluginState {
                        plugin: name,
                        component: Arc::from(state.component),
                        controller: Arc::from(state.controller),
                    };
                    let song = self.document.current_song_name().to_string();
                    self.document.change_in_every_step(|setlist| {
                        save_plugin_state(setlist, &song, &place, &state);
                    });
                }
                PluginNews::Said(text) => self.tell(text),
            }
        }
    }

    /// The plugin's place that Open acts on with the page's cursor on a place: on a button among a plugin effect's
    /// rows, that effect's; else on the Plugin tab of the Instrument page of a track whose own instrument's engine is
    /// Plugin, that instrument's; none elsewhere.
    fn plugin_place_at(&self, cursor: Option<&Focus>) -> Option<PluginPlace> {
        if let Some(Focus::Field(FieldId::Button { rows, .. })) = cursor {
            return self.effect_plugin_place(rows);
        }
        let visit = self.navigation.trail().top();
        let track = self.instrument_page_track()?;
        let instrument = self.page_instrument()?;
        let on_plugin_tab = visit.shown_tab(self.document.scope()) == Some(tabs::PLUGIN);
        let plays = on_plugin_tab && instrument.get(&SOUND_ENGINE) == SoundEngine::Plugin;
        let song = self.document.current_song_name();
        plays.then(|| PluginPlace::Instrument(InstrumentOwner { song, track }.key()))
    }

    /// The place of the plugin effect whose block some rows are of; none where they are of no plugin effect's.
    fn effect_plugin_place(&self, rows: &RowsAddress) -> Option<PluginPlace> {
        let song = self.document.current_song_name();
        let effect = PluginEffectPlace::of_rows(rows)?;
        effect.settings(self.document.setlist(), song)?;
        Some(PluginPlace::Effect(effect.key(song)))
    }

    /// Whether Open acts with the page's cursor on a place: on a plugin effect's Open, or on the Plugin tab of a plugin
    /// instrument, a plugin picked or not.
    pub fn plays_plugin_at(&self, cursor: Option<&Focus>) -> bool {
        self.plugin_place_at(cursor).is_some()
    }

    /// Whether the plugin Open acts on with the page's cursor on a place has loaded, so that its window can open.
    pub fn is_plugin_loaded_at(&self, cursor: Option<&Focus>) -> bool {
        let place = self.plugin_place_at(cursor);
        place.is_some_and(|place| self.playback.is_plugin_loaded(place.key()))
    }

    /// Open the own window of the plugin Open acts on where the cursor is, titled with the name of its track or mixer
    /// and the plugin's; nothing where none has loaded.
    pub fn open_plugin_window(&mut self) {
        let cursor = self.navigation.trail().top().cursor.as_ref();
        let Some(place) = self.plugin_place_at(cursor) else { return };
        let song = self.document.current_song_name();
        let name = chosen_plugin(self.document.setlist(), song, &place).unwrap_or_default();
        let owner = place.owner_label(&self.document);
        let title = named(
            messages::MSG_PLUGIN_WINDOW_TITLE,
            &[(fill::TRACK, owner.as_str().into()), (fill::NAME, name.as_str().into())],
        );
        if !self.playback.open_plugin_window(place.key(), &title) {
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
