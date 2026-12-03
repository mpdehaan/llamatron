// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits an instrument.

mod amp;
mod controls;
mod effects;
mod engine;
mod envelopes;
mod fields;
mod filter;
mod gm_sounds;
mod keyswitch_map;
mod lfos;
mod listening;
mod matrix;
mod oscillators;
mod pickers;
mod plays;
mod settings_tab;
mod slots;
#[cfg(test)]
mod tests;
mod values;
mod wiring;
mod writing;

use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::instrument_keys::{instrument_label, HoldingTrack};
use llamatron_names::file_format::Section;
use llamatron_names::{page_names, spec};
use llamatron_strings::{labels, messages, named, synths};

use self::wiring::Wiring;
use crate::dialogs::rename::ask_rename;
use crate::document::history::Renames;
use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::fields::field_page::{Form, FormKeyEntry, Node, Sides};
use crate::fields::settings_target::InstrumentRef;
use crate::fields::tab_box::TabBox;
use crate::keybindings::{InstrumentEditor as Keys, KeyClass};
use crate::page_core::app::{App, TrackSide};
use crate::page_core::page::{follow_name, item_crumb, Identity, Named};
use crate::pages::arrange::track_sides::{open_side, track_sides, SideCursor};
use crate::playback::instrument_sound::Sound;
use crate::screen::themes::{self, Color};

#[derive(Clone)]
pub struct InstrumentEditor {
    pub name: String,
}

pub(super) struct InstrumentView<'a> {
    pub instrument: &'a Instrument,
    pub sound: &'a Sound,
}

impl InstrumentEditor {
    fn target(&self) -> InstrumentRef {
        InstrumentRef {
            name: self.name.clone(),
        }
    }

    fn built(&self, app: &App) -> (Vec<Node>, Wiring) {
        let Some(instrument) = self.instrument(app) else {
            return (Vec::new(), Wiring::of(self));
        };
        let stored = Sound::of(instrument);
        let role = self.role(app, instrument, &stored);
        let sound = stored.for_role(&role);
        let mut wiring = Wiring::of(self);
        let mut nodes = Vec::new();
        let uses_another = instrument.other_track().is_some();
        let mut tabs = Vec::new();
        if !uses_another {
            tabs.push(self.settings_tab(instrument, &mut wiring));
        }
        tabs.push(self.engine_tab(
            app,
            &InstrumentView {
                instrument,
                sound: &sound,
            },
            &mut wiring,
        ));
        if Self::engine_of(instrument) == page_names::BUILT_IN_SYNTH {
            tabs.extend([
                Self::oscillators_tab(&sound, &mut wiring),
                Self::envelopes_tab(&sound, &mut wiring),
                Self::lfos_tab(&sound, &mut wiring),
                Self::filter_tab(&sound, &mut wiring),
                Self::amp_tab(&sound, &mut wiring),
                Self::effects_tab(&sound, &mut wiring),
                Self::matrix_tab(&sound, &mut wiring),
            ]);
        }
        nodes.push(Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs,
        }));
        if !uses_another {
            nodes.extend(
                self.buttons(app)
                    .into_iter()
                    .map(|field| Node::Field(Box::new(field))),
            );
        }
        (nodes, wiring)
    }

    /// Whether the instrument has settings of its own to preview, map and listen to.
    fn has_a_sound(&self, app: &App) -> bool {
        self.instrument(app)
            .is_some_and(|instrument| instrument.other_track().is_none())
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
            self.listen_button(app)
                .on_press(self.event(InstrumentEditor::listen_or_stop)),
        ]
    }

    fn instrument<'a>(&self, app: &'a App) -> Option<&'a Instrument> {
        app.document.setlist().instrument(&self.name)
    }

    /// What the page calls the instrument: the track that holds it, or its name.
    fn label(&self) -> &str {
        instrument_label(&self.name)
    }

    fn is_held_by_a_track(&self) -> bool {
        HoldingTrack::of_key(&self.name).is_some()
    }
}

impl Named for InstrumentEditor {
    fn name(&self) -> &'static str {
        "InstrumentEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for InstrumentEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        let Some(HoldingTrack { song, track }) = HoldingTrack::of_key(&self.name) else {
            follow_name(&mut self.name, Section::INSTRUMENTS, renames);
            return;
        };
        let mut song = song.to_string();
        let mut track = track.to_string();
        follow_name(&mut song, Section::SONGS, renames);
        follow_name(&mut track, Section::TRACKS, renames);
        let followed = HoldingTrack {
            song: &song,
            track: &track,
        };
        self.name = followed.key();
    }

    fn still_exists(&self, app: &App) -> bool {
        self.instrument(app).is_some()
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        if !self.is_held_by_a_track() {
            return vec![
                labels::Crumb::INSTRUMENTS.to_string(),
                item_crumb(self.label()),
            ];
        }
        let track = named(
            labels::MSG_TRACK_CRUMB,
            &[(spec::NAME, self.label().into())],
        );
        vec![labels::Crumb::ARRANGE.to_string(), track]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::INSTRUMENTS).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (spec::WHAT, what.as_str().into()),
                (spec::NAME, self.label().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::INSTRUMENTS)
    }
}

impl Form for InstrumentEditor {
    fn rename(&self, app: &mut App) -> Option<()> {
        let (section, prompt) = if self.is_held_by_a_track() {
            (Section::TRACKS, messages::MSG_RENAME_TRACK_PROMPT)
        } else {
            (Section::INSTRUMENTS, messages::MSG_RENAME_INSTRUMENT_PROMPT)
        };
        ask_rename(app, section, self.label(), prompt);
        Some(())
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let (nodes, _) = self.built(app);
        nodes
    }

    fn key_entries(&self) -> &'static [FormKeyEntry<Self>] {
        OWN_KEYS
    }

    fn sides(&self, app: &App) -> Option<Sides> {
        HoldingTrack::of_key(&self.name)?;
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
