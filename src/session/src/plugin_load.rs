// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A VST3 plugin as a person meets it, a synth on a track's Plugin tab or an effect in an FX slot of a track or a
//! mixer: a plugin picked on a Plugin field, the set changed only once it has loaded in that role, as one undo step
//! (3951 A, 3984); the plugin's own window opened once a pick has loaded (4978 A) and by Open, the Plugin tab's or the
//! one in the effect's slot (4194); and
//! a change made in that window saved in the set
//! with no undo step, so that Undo and Redo never change a plugin's own settings, the set then having unsaved changes
//! (3989 B, 3955 A).

use std::sync::Arc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::addresses::effect_moves::EFFECT_BLOCKS;
use llamatron_model::addresses::rows_address::RowsAddress;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::constants::tabs;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{SavedPluginState, PLUGIN, SOUND_ENGINE};
use llamatron_model::objects::plugin_effects::PluginEffectPlace;
use llamatron_model::objects::plugin_places::PluginPlace;
use llamatron_model::pages::sound_tabs::part_tabs::FX;
use llamatron_playback::plugins::PluginNews;
use llamatron_strings::{fill, messages, named};

use crate::navigation::focus::{FieldId, Focus};
use crate::set_session::SetSession;

impl SetSession {
    /// The plugin's place a field picks the plugin of: the Plugin field of an instrument, or of a plugin effect's
    /// block; none for any other field.
    pub fn plugin_field_place(
        &self,
        rows: &RowsAddress,
        setting: SettingId,
    ) -> Option<PluginPlace> {
        if setting != PLUGIN.id() {
            return None;
        }
        if let RowsAddress::Instrument(instrument) = rows {
            return PluginPlace::from_instrument_key(self.document.setlist(), &instrument.name);
        }
        self.effect_plugin_place(rows)
    }

    /// The name of the plugin that is loading for the Plugin field that a field is; none for any other field.
    pub fn plugin_loading_on_field(
        &self,
        rows: &RowsAddress,
        setting: SettingId,
    ) -> Option<String> {
        self.playback.loading_plugin(self.plugin_field_place(rows, setting)?)
    }

    /// The name of the plugin that is loading for a tab of the instrument whose page is shown: its Plugin tab, or that
    /// of an effect slot; none for any other tab.
    pub fn plugin_loading_on_tab(&self, tab: TabName) -> Option<String> {
        let track = self.instrument_page_track()?;
        if tab == tabs::PLUGIN {
            let song = self.document.song().id();
            return self.playback.loading_plugin(PluginPlace::Synth { song, track });
        }
        let slot = (0..EFFECT_BLOCKS).find(|slot| FX.at(*slot) == tab)?;
        let song = self.document.current_song_name();
        let owner = SoundOwner::Instrument(InstrumentOwner { song, track }.key());
        let effect = PluginEffectPlace { owner, number: slot + 1 };
        self.playback.loading_plugin(effect.plugin_place(self.document.setlist(), song)?)
    }

    /// Change the Plugin field of a plugin's place as a person's edit of the field does: an edit to another plugin
    /// picks it, the set waiting for its load; any other, such as the field cleared, is made at once as one undo step
    /// and ends the load of a plugin picked there; refused, nothing changed, where the edit is refused.
    pub fn edit_plugin_field(
        &mut self,
        place: PluginPlace,
        change: impl Fn(&mut EditScope<'_>) -> Result<(), Refused>,
    ) -> Result<(), Refused> {
        let picked = self.document.check_change(|edited, _| {
            change(edited)?;
            Ok::<_, Refused>(place.plugin(edited.setlist))
        })?;
        let playing = place.plugin(self.document.setlist());
        match picked {
            Some(name) if Some(&name) != playing.as_ref() => {
                self.pick_plugin(place, &name);
                Ok(())
            }
            _ => {
                self.playback.cancel_plugin_pick(place);
                self.edit(|edited, _| change(edited))
            }
        }
    }

    /// Pick a plugin, by its name, for a plugin's place: its process starts, and the set waits for it to load; what
    /// cannot start is told on the status line.
    fn pick_plugin(&mut self, place: PluginPlace, name: &str) {
        if let Some(said) = self.playback.pick_plugin(place, name) {
            self.tell(said);
        }
    }

    /// Act on what the plugins said since last asked: a pick that loaded made as one undo step, the plugin's own window
    /// then opened as Open does; a plugin's new state saved in the set and every step of its undo history.
    pub(crate) fn follow_plugin_news(&mut self) {
        for news in self.playback.take_plugin_news() {
            match news {
                PluginNews::Picked { place, name, class } => {
                    let done = self
                        .edit(|edited, _| Ok(place.use_plugin(edited.setlist, (&name, &class))?));
                    match done {
                        Ok(()) => self.open_window_of(place),
                        Err(refusal) => self.show_refusal(refusal),
                    }
                }
                PluginNews::State { place, name, state } => {
                    // One block each, shared by the set and every step of its history (3957 A).
                    let state = SavedPluginState {
                        plugin: name,
                        component: Arc::from(state.component),
                        controller: Arc::from(state.controller),
                    };
                    self.document
                        .change_in_every_step(|setlist| place.save_plugin_state(setlist, &state));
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
        let track = self.instrument_page_track()?;
        let plays_plugin = self.page_instrument()?.get(&SOUND_ENGINE) == SoundEngine::Plugin;
        (plays_plugin && self.is_on_plugin_tab())
            .then(|| PluginPlace::Synth { song: self.document.song().id(), track })
    }

    /// Whether the page shown is on its Plugin tab.
    fn is_on_plugin_tab(&self) -> bool {
        let visit = self.navigation.trail().top();
        visit.shown_tab(self.document.scope()) == Some(tabs::PLUGIN)
    }

    /// The place of the plugin effect whose block some rows are of; none where they are of no plugin effect's.
    fn effect_plugin_place(&self, rows: &RowsAddress) -> Option<PluginPlace> {
        let song = self.document.current_song_name();
        PluginEffectPlace::of_rows(rows)?.plugin_place(self.document.setlist(), song)
    }

    /// Whether Open acts with the page's cursor on a place: on a plugin effect's Open, or on the Plugin tab of a plugin
    /// instrument, a plugin picked or not.
    pub fn plays_plugin_at(&self, cursor: Option<&Focus>) -> bool {
        self.plugin_place_at(cursor).is_some()
    }

    /// Whether the plugin Open acts on with the page's cursor on a place has loaded, so that its window can open.
    pub fn is_plugin_loaded_at(&self, cursor: Option<&Focus>) -> bool {
        let place = self.plugin_place_at(cursor);
        place.is_some_and(|place| self.playback.is_plugin_loaded(place))
    }

    /// Whether a plugin is loading for the place Open acts on with the page's cursor on a place.
    pub fn is_plugin_loading_at(&self, cursor: Option<&Focus>) -> bool {
        let place = self.plugin_place_at(cursor);
        place.is_some_and(|place| self.playback.loading_plugin(place).is_some())
    }

    /// Open the own window of the plugin Open acts on where the cursor is; nothing where it acts on none.
    pub fn open_plugin_window(&mut self) {
        let cursor = self.navigation.trail().top().cursor.as_ref();
        if let Some(place) = self.plugin_place_at(cursor) {
            self.open_window_of(place);
        }
    }

    /// Open the own window of the plugin of a place, in front of the others, titled with the name of its track or mixer
    /// and the plugin's; told on the status line where it has not loaded.
    fn open_window_of(&mut self, place: PluginPlace) {
        let name = place.plugin(self.document.setlist()).unwrap_or_default();
        let owner = place.owner_label(self.document.setlist());
        let title = named(
            messages::MSG_PLUGIN_WINDOW_TITLE,
            &[(fill::TRACK, owner.as_str().into()), (fill::NAME, name.as_str().into())],
        );
        if !self.playback.open_plugin_window(place, &title) {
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
        let place = PluginPlace::Synth { song: song.id(), track: owner };
        self.playback.loading_plugin(place).is_some()
    }
}
