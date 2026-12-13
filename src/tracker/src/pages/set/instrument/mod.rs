// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits an instrument.

mod amp;
mod effects;
#[cfg(test)]
mod effects_tests;
mod engine;
#[cfg(test)]
mod engine_tests;
mod envelopes;
#[cfg(test)]
mod envelopes_tests;
mod filter;
#[cfg(test)]
mod filter_tests;
mod keyswitch_map;
mod kit;
#[cfg(test)]
mod kit_tests;
mod lfos;
#[cfg(test)]
mod lfos_tests;
mod listening;
mod matrix;
#[cfg(test)]
mod matrix_tests;
mod oscillators;
#[cfg(test)]
mod oscillators_tests;
mod reset;
#[cfg(test)]
mod reset_tests;
mod sound_ref;
#[cfg(test)]
mod tests;
mod values;
mod voice_part_settings;
pub(in crate::pages::set) mod wiring;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::{Instrument, SOUND, SOUND_ENGINE};
use llamatron_model::objects::instrument_owner::{instrument_label, InstrumentOwner};
use llamatron_model::objects::track_type::TrackType;
use llamatron_session::constants::spec;
use llamatron_session::document::addresses::InstrumentRef;
use llamatron_session::document::history::Renames;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::{messages, synths};
use llamatron_synthesis::synth::sound::SynthSound;

use self::voice_part_settings::plays_a_kit;
use self::wiring::Wiring;
use crate::dialogs::rename::NameQuestion;
use crate::fields::field::Field;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::field_page::{FieldPageContent, FormKeyEntry, Node, PageSides};
use crate::fields::settings_target::LayoutObjectTarget as _;
use crate::fields::tab_box::TabBox;
use crate::keybindings::{InstrumentEditor as Keys, KeyClass};
use crate::page_core::app::TrackSide;
use crate::page_core::page::{follow_name, HasKeyClass, Identity};
use crate::pages::arrange::track_sides::{open_side, track_sides, SideCursor};
use crate::prelude::*;
use crate::screen::themes::{self, Color};

#[derive(Clone)]
pub(crate) struct InstrumentEditor {
    pub(crate) name: String,
}

impl InstrumentEditor {
    fn target(&self) -> InstrumentRef {
        InstrumentRef { name: self.name.clone() }
    }

    /// The field of one of the instrument's own settings, drawn from its row.
    fn declared_field(&self, app: &App, setting: SettingId) -> Field {
        setting_field(setting, &TargetContext { app, target: &self.target() })
    }

    fn built(&self, app: &App) -> (Vec<Node>, Wiring) {
        let Some(instrument) = self.instrument(app) else {
            return (Vec::new(), Wiring::of(self));
        };
        let sound = Sound::of(instrument);
        let mut wiring = Wiring::of(self);
        wiring.is_kit = plays_a_kit(&sound);
        let mut nodes = Vec::new();
        let uses_another = instrument.other_track().is_some();
        let mut tabs = vec![self.settings_tab(app, instrument, &mut wiring)];
        let engine = instrument.get(&SOUND_ENGINE);
        if engine == SoundEngine::Synth {
            // The voice's parts after a gap from the instrument's settings, and its modulation after a gap from them.
            tabs.push(self.oscillators_tab(app, &sound, &mut wiring).after_gap());
            // A kit's hits play through one filter and Amp for the whole kit, with no envelopes.
            if !wiring.is_kit {
                tabs.push(self.envelopes_tab(app, &sound, &mut wiring));
            }
            tabs.extend([
                self.filter_tab(app, &sound, &mut wiring),
                self.amp_tab(app, &sound, &mut wiring),
                self.effects_tab(app, &sound, &mut wiring),
                self.lfos_tab(app, &sound, &mut wiring).after_gap(),
                self.matrix_tab(app, &sound, &mut wiring),
            ]);
        }
        // FluidSynth plays its sounds itself, so its instrument has only the sound it plays and its effects beside its
        // settings.
        if engine == SoundEngine::Fluidsynth {
            tabs.push(self.voice_tab(app));
            tabs.push(self.effects_tab(app, &sound, &mut wiring));
        }
        nodes.push(Node::TabBox(TabBox { label: labels::MSG_TABS_LABEL.to_string(), tabs }));
        if !uses_another {
            nodes.extend(self.buttons(app).into_iter().map(|field| Node::Field(Box::new(field))));
        }
        (nodes, wiring)
    }

    /// Whether the instrument has settings of its own to preview, map and listen to.
    fn has_a_sound(&self, app: &App) -> bool {
        self.instrument(app).is_some_and(|instrument| instrument.other_track().is_none())
    }

    fn buttons(&self, app: &App) -> Vec<Field> {
        vec![
            Field::button(
                synths::MSG_PREVIEW_PATTERN_LABEL,
                Keys::PREVIEW_PATTERN.name,
                Keys::PREVIEW_PATTERN.what,
            )
            .on_press(self.event(InstrumentEditor::open_preview)),
            Field::button(
                synths::MSG_KEYSWITCH_MAP_LABEL,
                Keys::KEYSWITCH_MAP.name,
                Keys::KEYSWITCH_MAP.what,
            )
            .on_press(self.event(InstrumentEditor::open_keyswitch_map)),
            self.listen_button(app).on_press(self.event(InstrumentEditor::listen_or_stop)),
        ]
    }

    fn instrument<'a>(&self, app: &'a App) -> Option<&'a Instrument> {
        self.target().instrument(&app.session.document)
    }

    /// Stores the instrument's built-in sound whole, as the sound's fields change it.
    fn write_sound(&self, app: &mut App, sound: &Data) {
        let sound = SynthSound::from_data(sound);
        self.target().change(app, |instrument| instrument.set(&SOUND, Some(sound)));
    }

    /// The type of the instrument's track.
    fn track_type(&self, app: &App) -> TrackType {
        let around = app.session.document.setlist().instrument_context(&self.name);
        around.map_or(TrackType::Normal, |around| around.song.track_type(around.track))
    }

    /// The instrument's track.
    fn label(&self) -> &str {
        instrument_label(&self.name)
    }
}

impl HasKeyClass for InstrumentEditor {
    fn name(&self) -> &'static str {
        "InstrumentEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for InstrumentEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        let Some(InstrumentOwner { song, track }) = InstrumentOwner::of_key(&self.name) else {
            return;
        };
        let mut song = song.to_string();
        let mut track = track.to_string();
        follow_name(&mut song, SetSectionWords::SONGS, renames);
        follow_name(&mut track, SetSectionWords::TRACKS, renames);
        let followed = InstrumentOwner { song: &song, track: &track };
        self.name = followed.key();
    }

    fn still_exists(&self, app: &App) -> bool {
        self.instrument(app).is_some()
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        let track = named(labels::MSG_TRACK_CRUMB, &[(spec::NAME, self.label().into())]);
        vec![labels::Crumb::ARRANGE.to_string(), track]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = labels::MSG_INSTRUMENT_CAPTION_WORD.to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[(spec::WHAT, what.as_str().into()), (spec::NAME, self.label().into())],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::INSTRUMENTS)
    }
}

impl FieldPageContent for InstrumentEditor {
    fn rename(&self, app: &mut App) -> Option<()> {
        let prompt = messages::MSG_RENAME_TRACK_PROMPT;
        NameQuestion::renaming_item(app, SetSectionWords::TRACKS, self.label(), prompt).ask(app);
        Some(())
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let (nodes, _) = self.built(app);
        nodes
    }

    fn key_entries(&self) -> &'static [FormKeyEntry<Self>] {
        OWN_KEYS
    }

    fn sides(&self, app: &App) -> Option<PageSides> {
        track_sides(app, self.label(), TrackSide::Instrument)
    }

    fn open_other_side(&self, app: &mut App) {
        open_side(app, self.label(), TrackSide::Track, SideCursor::OnSides);
    }
}

static OWN_KEYS: &[FormKeyEntry<InstrumentEditor>] = &[
    FormKeyEntry {
        binding: &Keys::PREVIEW_PATTERN,
        when: |page, app, _| page.has_a_sound(app),
        action: |page, app, _| page.open_preview(app),
    },
    FormKeyEntry {
        binding: &Keys::KEYSWITCH_MAP,
        when: |page, app, _| page.has_a_sound(app),
        action: |page, app, _| page.open_keyswitch_map(app),
    },
    FormKeyEntry {
        binding: &Keys::RESET,
        when: |_, _, row| row.is_some_and(Field::can_reset),
        action: |_, app, press| {
            if let Some(field) = press.row {
                field.reset(app);
            }
        },
    },
    FormKeyEntry {
        binding: &Keys::TRACK_SIDE,
        when: |page, app, _| page.sides(app).is_some(),
        action: |page, app, _| {
            open_side(app, page.label(), TrackSide::Track, SideCursor::InSide);
        },
    },
    FormKeyEntry {
        binding: &Keys::LISTEN,
        when: |page, app, _| page.has_a_sound(app) && !page.is_listening(app),
        action: |page, app, _| page.listen_or_stop(app),
    },
    FormKeyEntry {
        binding: &Keys::STOP_LISTENING,
        when: |page, app, _| page.is_listening(app),
        action: |page, app, _| page.listen_or_stop(app),
    },
];
