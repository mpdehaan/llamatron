// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks how to import a MIDI file, showing what the import will make, and adds the imported song to the set.

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_importers::import::{ImportChoices, Imported, MidiImport, LONGEST_PATTERN_CHOICES};
use llamatron_importers::writing::default_scale_name;
use llamatron_math::Rational;
use llamatron_model::objects::naming::copy_name;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::fill;
use llamatron_strings::texts::importing;
use llamatron_strings::{marks, named};

use crate::dialogs::imported::ImportedDialog;
use crate::dialogs::{Answer, PromptDialog};
use crate::keybindings::{ImportDialog as Keys, KeyClass};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_step, stepped_place, Step};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::drawing::{wrapped, Style};
use crate::screen::text::{cell_width, Text};
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::controls::setting::{Settable, SettingLine, LABEL_GAP};
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};

const SONG_NAME: usize = 0;
const LONGEST: usize = 1;
const UNIQUE_NAMES: usize = 2;
const CHORDS: usize = 3;
const CONTROLS: usize = 4;
const STEP_SIZE: usize = 5;
const BUTTONS: usize = 6;
const LABELS: [&str; 6] = [
    importing::MSG_IMPORT_SONG_NAME,
    importing::MSG_IMPORT_LONGEST,
    importing::MSG_IMPORT_UNIQUE_NAMES,
    importing::MSG_IMPORT_CHORDS,
    importing::MSG_IMPORT_CONTROLS,
    importing::MSG_IMPORT_STEP_SIZE,
];
const IMPORT_BUTTON: usize = 0;
const MAX_NAMED_KEYS: usize = 2;
const STEP_SIZES: [(i128, i128); 4] = [(1, 32), (1, 16), (1, 8), (1, 4)];

fn step_sizes() -> Vec<Option<Rational>> {
    std::iter::once(None)
        .chain(
            STEP_SIZES
                .iter()
                .map(|(numerator, denominator)| Some(Rational::new(*numerator, *denominator))),
        )
        .collect()
}

fn fraction_text(value: Rational) -> String {
    if value.denominator() == 1 {
        value.numerator().to_string()
    } else {
        format!("{}/{}", value.numerator(), value.denominator())
    }
}

pub struct ImportDialog {
    import: Rc<MidiImport>,
    choices: ImportChoices,
    row: usize,
    button: usize,
    cache: RefCell<Vec<(ImportChoices, Rc<Imported>)>>,
}

impl ImportDialog {
    pub fn new(app: &App, import: MidiImport, song_name: &str) -> ImportDialog {
        let taken: Vec<&str> = app.document.setlist().song_names();
        let name = if taken.contains(&song_name) {
            copy_name(song_name, &taken)
        } else {
            song_name.to_string()
        };
        ImportDialog {
            import: Rc::new(import),
            choices: ImportChoices::named(&name),
            row: SONG_NAME,
            button: IMPORT_BUTTON,
            cache: RefCell::new(Vec::new()),
        }
    }

    fn imported(&self, app: &App) -> Rc<Imported> {
        if let Some((_, imported)) = self
            .cache
            .borrow()
            .iter()
            .find(|(choices, _)| *choices == self.choices)
        {
            return imported.clone();
        }
        let imported = Rc::new(self.import.imported(app.document.setlist(), &self.choices));
        self.cache
            .borrow_mut()
            .push((self.choices.clone(), imported.clone()));
        imported
    }

    fn step(&mut self, step: Step) {
        if self.row == LONGEST {
            let place = LONGEST_PATTERN_CHOICES
                .iter()
                .position(|steps| *steps == self.choices.longest_pattern)
                .unwrap_or(0);
            let moved = stepped_place(place, LONGEST_PATTERN_CHOICES.len(), step);
            self.choices.longest_pattern = LONGEST_PATTERN_CHOICES[moved];
        } else {
            let sizes = step_sizes();
            let place = sizes
                .iter()
                .position(|size| *size == self.choices.step_size)
                .unwrap_or(0);
            let moved = stepped_place(place, sizes.len(), step);
            self.choices.step_size = sizes[moved];
        }
    }

    fn toggle(&mut self) {
        match self.row {
            UNIQUE_NAMES => self.choices.unique_names = !self.choices.unique_names,
            CONTROLS => self.choices.controls = !self.choices.controls,
            _ => self.choices.chords = !self.choices.chords,
        }
    }

    fn values(&self, app: &App) -> Vec<String> {
        let imported = self.imported(app);
        let choices = &self.choices;
        let toggle = |on: bool| {
            if on {
                marks::MSG_TOGGLE_ON.to_string()
            } else {
                String::new()
            }
        };
        let chords = if choices.chords {
            importing::MSG_IMPORT_AS_CHORDS
        } else {
            importing::MSG_IMPORT_AS_TRACKS
        };
        let step = match choices.step_size {
            None => named(
                importing::MSG_IMPORT_AUTO_STEP,
                &[(
                    fill::SIZE,
                    fraction_text(imported.step_size).as_str().into(),
                )],
            ),
            Some(size) => fraction_text(size),
        };
        vec![
            imported.song.name.clone(),
            named(
                importing::MSG_IMPORT_STEPS,
                &[(fill::COUNT, choices.longest_pattern.into())],
            ),
            toggle(choices.unique_names),
            chords.to_string(),
            toggle(choices.controls),
            step,
        ]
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
                &[
                    (fill::FIRST, names[0].as_str().into()),
                    (fill::COUNT, (names.len() - 1).into()),
                ],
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

    fn makes_text(&self, imported: &Imported) -> String {
        if imported.long_patterns != 0 {
            return named(
                importing::MSG_IMPORT_MAKES_LONG,
                &[
                    (fill::TRACKS, imported.tracks.into()),
                    (fill::PATTERNS, imported.patterns.into()),
                    (fill::LONG, imported.long_patterns.into()),
                    (fill::LONGEST, self.choices.longest_pattern.into()),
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
                .map(|line| Text::styled(&line.text(), Style::DIM))
                .collect()
        };
        let mut lines = dim(&self.found_text());
        lines.push(Text::default());
        let label_width = LABELS
            .iter()
            .map(|label| cell_width(label))
            .max()
            .unwrap_or(0)
            + LABEL_GAP;
        for (row, (label, value)) in LABELS.iter().zip(self.values(app)).enumerate() {
            let setting = SettingLine {
                label: label.to_string(),
                label_width,
                value,
                has_cursor: row == self.row,
                chooses: false,
                settable: Settable::Yes,
            };
            lines.push(setting.line());
        }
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
        let selected = if self.row == BUTTONS {
            Some(self.button)
        } else {
            None
        };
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

impl Named for ImportDialog {
    fn name(&self) -> &'static str {
        "ImportDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for ImportDialog {
    fn answered(&mut self, _app: &mut App, answer: Answer) {
        if let Answer::Typed(text) = answer {
            if !text.trim().is_empty() {
                self.choices.song_name = text.trim().to_string();
            }
        }
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        KEYS.keys(self, app)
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
        KeyEntry {
            binding: &Keys::CANCEL,
            when: always,
            action: |_, app, _| app.go_back(),
        },
        KeyEntry {
            binding: &Keys::SELECT,
            when: always,
            action: |dialog, _, press| dialog.select_row(press.key),
        },
        KeyEntry {
            binding: &Keys::RENAME,
            when: |dialog, _| dialog.row == SONG_NAME,
            action: |dialog, app, _| dialog.ask_song_name(app),
        },
        KeyEntry {
            binding: &Keys::LESS,
            when: ImportDialog::on_a_number,
            action: |dialog, _, _| dialog.step(Step::Back),
        },
        KeyEntry {
            binding: &Keys::MORE,
            when: ImportDialog::on_a_number,
            action: |dialog, _, _| dialog.step(Step::Forward),
        },
        KeyEntry {
            binding: &Keys::TOGGLE,
            when: ImportDialog::on_a_toggle,
            action: |dialog, _, _| dialog.toggle(),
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
    fn on_a_number(&self, _app: &App) -> bool {
        matches!(self.row, LONGEST | STEP_SIZE)
    }

    fn on_a_toggle(&self, _app: &App) -> bool {
        matches!(self.row, UNIQUE_NAMES | CHORDS | CONTROLS)
    }

    fn on_buttons(&self, app: &App) -> bool {
        self.row != SONG_NAME && !self.on_a_number(app) && !self.on_a_toggle(app)
    }

    fn select_row(&mut self, key: &str) {
        let rows = BUTTONS + 1;
        self.row = stepped_place(self.row, rows, arrow_step(key));
    }

    fn ask_song_name(&self, app: &mut App) {
        let mut prompt =
            PromptDialog::new(importing::MSG_IMPORT_SONG_PROMPT, &self.choices.song_name);
        prompt.max_length = Some(MAX_NAME_LENGTH as usize);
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
