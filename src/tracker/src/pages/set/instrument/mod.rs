// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's page: its name, how loud it plays, its role, kind and engine, then its MIDI tab and its
//! built-in sound's tabs, and its buttons.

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
use llamatron_names::file_format::Section;
use llamatron_names::{page_names, spec};
use llamatron_strings::{labels, legends, messages, named, synths};

use self::wiring::Wiring;
use crate::dialogs::rename::ask_rename;
use crate::document::history::Renames;
use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::fields::field_page::{on_any_row, Form, FormKeyEntry, Node};
use crate::fields::tab_box::TabBox;
use crate::keybindings::{InstrumentEditor as Keys, KeyClass};
use crate::page_core::app::App;
use crate::page_core::page::{follow_name, item_crumb, named_exists, Identity, Named};
use crate::playback::instrument_sound::Sound;
use crate::screen::themes::{self, Color};

#[derive(Clone)]
pub struct InstrumentEditor {
    pub name: String,
}

/// Change the instrument of a name as one step to undo; nothing where the set holds no instrument of the name.
fn change_instrument(app: &mut App, name: &str, change: impl FnOnce(&mut Instrument)) {
    app.document.change_set(|setlist| {
        if let Some(instrument) = setlist.get_instrument_mut(name) {
            change(instrument);
        }
    });
}

/// The instrument the page shows, and its sound.
pub(super) struct InstrumentView<'a> {
    pub instrument: &'a Instrument,
    pub sound: &'a Sound,
}

impl InstrumentEditor {
    fn built(&self, app: &App) -> (Vec<Node>, Wiring) {
        let Some(instrument) = self.instrument(app) else {
            return (Vec::new(), Wiring::of(self));
        };
        let sound = Sound::of(instrument);
        let mut wiring = Wiring::of(self);
        let mut nodes = Vec::new();
        let settings_tab = self.settings_tab(instrument, &mut wiring);
        // The synth's own tabs follow the Engine tab only where LlamaSynth plays the instrument.
        let mut tabs = vec![
            settings_tab,
            self.engine_tab(
                app,
                &InstrumentView {
                    instrument,
                    sound: &sound,
                },
                &mut wiring,
            ),
        ];
        if Self::engine_of(instrument) == page_names::LLAMASYNTH {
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
        nodes.extend(
            self.buttons(app)
                .into_iter()
                .map(|field| Node::Field(Box::new(field))),
        );
        (nodes, wiring)
    }

    /// The page's buttons, each pressing what it says: the preview pattern, the keyswitch map, and listening.
    fn buttons(&self, app: &App) -> Vec<Field> {
        vec![
            Field::button(synths::MSG_PREVIEW_PATTERN_LABEL, "", legends::What::EDIT)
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
        match app.document.get_setlist().get_instrument(&self.name) {
            Some(instrument) => Some(instrument),
            _ => None,
        }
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
        let section = Section::INSTRUMENTS;
        follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        named_exists(app, Section::INSTRUMENTS, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::INSTRUMENTS.to_string(),
            item_crumb(self.name.as_str()),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::INSTRUMENTS).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (spec::WHAT, what.as_str().into()),
                (spec::NAME, self.name.as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::INSTRUMENTS)
    }
}

impl Form for InstrumentEditor {
    /// ENTER on the Name field and F2 ask for a new name, refusing an empty one or one already taken.
    fn rename(&self, app: &mut App) -> Option<()> {
        ask_rename(
            app,
            Section::INSTRUMENTS,
            &self.name,
            messages::MSG_RENAME_INSTRUMENT_PROMPT,
        );
        Some(())
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let (nodes, _) = self.built(app);
        nodes
    }

    fn key_entries(&self) -> &'static [FormKeyEntry<Self>] {
        OWN_KEYS
    }
}

/// The Instrument page's own keys: the keyswitch map, and the key that plays or stops the instrument.
static OWN_KEYS: &[FormKeyEntry<InstrumentEditor>] = &[
    FormKeyEntry {
        binding: &Keys::KEYSWITCH_MAP,
        when: on_any_row,
        action: |page, app, _| page.open_keyswitch_map(app),
    },
    FormKeyEntry {
        binding: &Keys::LISTEN,
        when: |page, app, _| !page.is_listening(app),
        action: |page, app, _| page.listen_or_stop(app),
    },
    FormKeyEntry {
        binding: &Keys::STOP_LISTENING,
        when: |page, app, _| page.is_listening(app),
        action: |page, app, _| page.listen_or_stop(app),
    },
];
