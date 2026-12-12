// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks how to import a MIDI file, showing what the import will make, and adds the imported song to the set.

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_importers::import::{ImportResult, MidiImport};
use llamatron_importers::import_choices::{ImportChoices, CHORDS, LONGEST_PATTERN, SONG_NAME};
use llamatron_importers::writing::default_scale_name;
use llamatron_model::objects::naming::copy_name;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_strings::text::importing;

use crate::dialogs::imported::ImportedDialog;
use crate::dialogs::{DialogAnswer, PromptDialog};
use crate::fields::dialog_fields::DialogFields;
use crate::fields::field::{Clearing, Field};
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{LayoutObjectTarget as _, LocalObject, LocalObjectTarget};
use crate::keybindings::{ImportDialog as Keys, KeyClass};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place, StepWay};
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, HasKeyClass, Keyed};
use crate::prelude::*;
use crate::screen::drawing::{wrapped, Styles};
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};

const IMPORT_BUTTON: usize = 0;
const MAX_NAMED_KEYS: usize = 2;

impl LocalObject for ImportChoices {
    fn setting_specs() -> &'static [SettingSpec<LocalObjectTarget<ImportChoices>>] {
        &SETTINGS
    }
}

static SETTINGS: [SettingSpec<LocalObjectTarget<ImportChoices>>; 2] = [
    SettingSpec { build_with: Some(chords_field), ..SettingSpec::hints(CHORDS.id()) },
    SettingSpec {
        none_label: Some(importing::MSG_IMPORT_AUTO),
        ..SettingSpec::hints(llamatron_model::objects::pattern::STEP_SIZE.id())
    },
];

/// Chords is a switch that says which way notes played together come in.
fn chords_field(_app: &App, target: &LocalObjectTarget<ImportChoices>) -> Field {
    let on = target.object().get(&CHORDS);
    let shown = if on { importing::MSG_IMPORT_AS_CHORDS } else { importing::MSG_IMPORT_AS_TRACKS };
    let mut field = Field::toggle_from(CHORDS.label(), on, shown).with_clear(Clearing::Reset);
    let target = target.clone();
    field.handlers.press = Some(Rc::new(move |app: &mut App| {
        target.change(app, |choices| choices.set(&CHORDS, Some(!on)));
    }));
    field
}

pub(crate) struct ImportDialog {
    import: Rc<MidiImport>,
    fields: DialogFields<ImportChoices>,
    row: usize,
    button: usize,
    cache: RefCell<Vec<(ImportChoices, Rc<ImportResult>)>>,
}

impl ImportDialog {
    pub(crate) fn new(app: &App, import: MidiImport, song_name: &str) -> ImportDialog {
        let taken: Vec<&str> = app.document.setlist().song_names();
        let name = if taken.contains(&song_name) {
            copy_name(song_name, &taken)
        } else {
            song_name.to_string()
        };
        ImportDialog {
            fields: DialogFields::holding(import.choices(&name)),
            import: Rc::new(import),
            row: 0,
            button: IMPORT_BUTTON,
            cache: RefCell::new(Vec::new()),
        }
    }

    fn imported(&self, app: &App) -> Rc<ImportResult> {
        let choices = self.fields.object();
        if let Some((_, imported)) = self.cache.borrow().iter().find(|(held, _)| *held == choices) {
            return imported.clone();
        }
        let imported = Rc::new(self.import.imported(app.document.setlist(), &choices));
        self.cache.borrow_mut().push((choices, imported.clone()));
        imported
    }

    fn found_text(&self) -> String {
        let found = self.import.found();
        let mut names: Vec<String> = Vec::new();
        for key in &found.keys {
            let name = default_scale_name(key);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let keys = if names.len() <= MAX_NAMED_KEYS {
            names.join(importing::MSG_IMPORT_KEYS_JOIN)
        } else {
            named(
                importing::MSG_IMPORT_MORE_KEYS,
                &[(fill::FIRST, names[0].as_str().into()), (fill::COUNT, (names.len() - 1).into())],
            )
        };
        let signature = found.time_signature.unwrap_or_else(|| "None".to_string());
        named(
            importing::MSG_IMPORT_FOUND,
            &[
                (fill::TRACKS, found.tracks.into()),
                (fill::BARS, found.bars.into()),
                (fill::TIME_SIGNATURE, signature.as_str().into()),
                (fill::TEMPO, found.tempo.as_written().as_str().into()),
                (fill::KEYS, keys.as_str().into()),
            ],
        )
    }

    fn makes_text(&self, imported: &ImportResult) -> String {
        if imported.long_patterns != 0 {
            return named(
                importing::MSG_IMPORT_MAKES_LONG,
                &[
                    (fill::TRACKS, imported.tracks.into()),
                    (fill::PATTERNS, imported.patterns.into()),
                    (fill::LONG, imported.long_patterns.into()),
                    (fill::LONGEST, self.fields.object().get(&LONGEST_PATTERN).into()),
                    (fill::SCENES, imported.scenes.into()),
                ],
            );
        }
        named(
            importing::MSG_IMPORT_MAKES,
            &[
                (fill::TRACKS, imported.tracks.into()),
                (fill::PATTERNS, imported.patterns.into()),
                (fill::SCENES, imported.scenes.into()),
            ],
        )
    }

    fn lines(&self, app: &App, width: usize) -> Vec<Text> {
        let dim = |text: &str| -> Vec<Text> {
            wrapped(text, width)
                .iter()
                .map(|line| Text::styled(&line.text(), Styles::DIM))
                .collect()
        };
        let mut lines = dim(&self.found_text());
        lines.push(Text::default());
        lines.extend(self.fields.lines(app, Some(self.row)));
        let imported = self.imported(app);
        lines.push(Text::default());
        lines.extend(wrapped(&self.makes_text(&imported), width));
        if imported.song.shared != 0 {
            lines.extend(dim(&named(
                importing::MSG_IMPORT_SHARED,
                &[(fill::COUNT, imported.song.shared.into())],
            )));
        }
        for warning in &imported.warnings {
            lines.extend(dim(warning));
        }
        lines.push(Text::default());
        let selected = self.on_buttons(app).then_some(self.button);
        lines.extend(ButtonRow::named(importing::MSG_IMPORT_BUTTONS, selected).boxed_lines());
        lines
    }

    fn import_now(&self, app: &mut App) {
        let imported = self.imported(app);
        app.go_back();
        if let Err(problem) = app.document.import_song(&imported.song) {
            app.refuse(&problem);
            return;
        }
        app.go_back();
        let message = named(
            importing::MSG_IMPORTED,
            &[
                (fill::NAME, imported.song.name.as_str().into()),
                (fill::TRACKS, imported.tracks.into()),
                (fill::PATTERNS, imported.patterns.into()),
                (fill::SCENES, imported.scenes.into()),
            ],
        );
        app.say(&message);
        app.show_dialog(Box::new(ImportedDialog::new(&imported)));
    }
}

impl HasKeyClass for ImportDialog {
    fn name(&self) -> &'static str {
        "ImportDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for ImportDialog {
    fn answered(&mut self, app: &mut App, answer: DialogAnswer) {
        let DialogAnswer::Typed(text) = answer else {
            return;
        };
        let name = text.trim().to_string();
        if !name.is_empty() {
            self.fields.change(app, |choices| choices.set(&SONG_NAME, Some(name)));
        }
    }

    /// The dialog's keys, `Bksp` saying what it does to the field under the cursor.
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let clearing = self.fields.clearing(app, self.row);
        let said = |item: KeyItem| match clearing.filter(|_| item.is(&Keys::CLEAR)) {
            Some(clearing) => item.saying(clearing.word()),
            None => item,
        };
        KEYS.keys(self, app).into_iter().map(said).collect()
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = KEYS.action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }
}

impl Dialog for ImportDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = self.keys(app);
        DialogFrame::titled(
            importing::MSG_IMPORT_TITLE,
            TitleKind::Confirm,
            &|inner| self.lines(app, inner),
            &keys,
        )
        .drawn(width)
    }
}

static KEYS: KeyTable<ImportDialog> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry { binding: &Keys::CANCEL, when: always, action: |_, app, _| app.go_back() },
        KeyEntry {
            binding: &Keys::SELECT,
            when: always,
            action: |dialog, app, press| dialog.select_row(app, press.key),
        },
        KeyEntry {
            binding: &Keys::RENAME,
            when: ImportDialog::on_song_name,
            action: |dialog, app, _| dialog.ask_song_name(app),
        },
        KeyEntry {
            binding: &Keys::LESS,
            when: |dialog, app| dialog.fields.can_step(app, dialog.row),
            action: |dialog, app, _| dialog.fields.step(app, dialog.row, StepWay::Back),
        },
        KeyEntry {
            binding: &Keys::MORE,
            when: |dialog, app| dialog.fields.can_step(app, dialog.row),
            action: |dialog, app, _| dialog.fields.step(app, dialog.row, StepWay::Forward),
        },
        KeyEntry {
            binding: &Keys::TOGGLE,
            when: |dialog, app| dialog.fields.can_toggle(app, dialog.row),
            action: |dialog, app, _| dialog.fields.toggle(app, dialog.row),
        },
        KeyEntry {
            binding: &Keys::CLEAR,
            when: |dialog, app| dialog.fields.clearing(app, dialog.row).is_some(),
            action: |dialog, app, _| dialog.fields.clear(app, dialog.row),
        },
        KeyEntry {
            binding: &Keys::CHOOSE_BUTTON,
            when: ImportDialog::on_buttons,
            action: |dialog, _, press| dialog.choose_button(press.key),
        },
        KeyEntry {
            binding: &Keys::PRESS,
            when: ImportDialog::on_buttons,
            action: |dialog, app, _| dialog.press_button(app),
        },
    ],
};

impl ImportDialog {
    fn on_song_name(&self, app: &App) -> bool {
        self.fields.setting_at(app, self.row) == Some(SONG_NAME.id())
    }

    /// The buttons stand on the row after the fields.
    fn on_buttons(&self, app: &App) -> bool {
        self.row == self.fields.fields(app).len()
    }

    fn select_row(&mut self, app: &App, key: &str) {
        let rows = self.fields.fields(app).len() + 1;
        self.row = stepped_place(self.row, rows, arrow_step(key));
    }

    fn ask_song_name(&self, app: &mut App) {
        let name = self.fields.object().get(&SONG_NAME);
        let prompt = PromptDialog::new(importing::MSG_IMPORT_SONG_PROMPT, &name)
            .at_most(MAX_NAME_LENGTH as usize);
        app.show_dialog(Box::new(prompt));
    }

    fn choose_button(&mut self, key: &str) {
        let buttons = importing::MSG_IMPORT_BUTTONS.len();
        self.button = stepped_place(self.button, buttons, arrow_step(key));
    }

    fn press_button(&mut self, app: &mut App) {
        if self.button == IMPORT_BUTTON {
            self.import_now(app);
        } else {
            app.go_back();
        }
    }
}
