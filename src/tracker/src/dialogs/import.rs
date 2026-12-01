// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The import dialog and the dialog after an import.
//!
//! The import dialog says what a MIDI file holds, dim, then the import's choices as fields, what the import would make and
//! its warnings, and Import and CANCEL. Up and Down move between the fields and the row of buttons; on a field [ and ] step
//! its value, Space or ENTER flips a toggle and ENTER renames the song; on the buttons Left and Right choose and ENTER
//! presses. Each change works the import out again, so that what it says is always for the choices shown; nothing is added
//! to the set until Import, which adds the song as one edit, makes it current, goes back to the main screen and says what
//! was made in a dialog with one OK button.

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_importers::import::{ImportChoices, Imported, MidiImport, LONGEST_PATTERN_CHOICES};
use llamatron_importers::writing::default_scale_name;
use llamatron_math::Rational;
use llamatron_names::fill;
use llamatron_strings::texts::importing;
use llamatron_strings::{marks, named};

use crate::dialogs::{Answer, PromptDialog};
use crate::keybindings::{ImportDialog as Keys, ImportedDialog as DoneKeys, KeyClass};
use crate::ui::app::App;
use crate::ui::drawing::{wrapped, Style};
use crate::ui::keys::KeyItem;
use crate::ui::offers::{always, Offer, Offers};
use crate::ui::page::{Dialog, Keyed};
use crate::ui::stepping::{arrow_step, stepped_place, Step};
use crate::ui::text::cell_width;
use crate::ui::text::Text;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::controls::setting::Settable;
use crate::widgets::controls::setting::SettingLine;
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::dialog::DialogFrame;

/// The rows the cursor moves over: the fields in the order drawn, then the buttons.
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
/// The buttons, in the order drawn.
const IMPORT_BUTTON: usize = 0;
/// How many keys the found line names before it counts the rest.
const KEYS_NAMED: usize = 2;
/// The step sizes the Step size field steps through, as numerators and denominators, after auto.
const STEP_SIZES: [(i128, i128); 4] = [(1, 32), (1, 16), (1, 8), (1, 4)];

/// The step sizes the Step size field offers, auto (None) first.
fn step_sizes() -> Vec<Option<Rational>> {
    std::iter::once(None)
        .chain(
            STEP_SIZES
                .iter()
                .map(|(numerator, denominator)| Some(Rational::new(*numerator, *denominator))),
        )
        .collect()
}

/// An exact length as a file holds it: a whole number, or text like 1/16.
fn fraction_text(value: Rational) -> String {
    if value.denominator() == 1 {
        value.numerator().to_string()
    } else {
        format!("{}/{}", value.numerator(), value.denominator())
    }
}

/// Asks how to import one MIDI file, and adds what the import made to the set on Import.
pub struct ImportDialog {
    import: Rc<MidiImport>,
    choices: ImportChoices,
    row: usize,
    button: usize,
    /// What the import makes for each set of choices tried, worked out once each.
    cached: RefCell<Vec<(ImportChoices, Rc<Imported>)>>,
}

impl ImportDialog {
    /// The dialog on a file read for importing, the song named after the file, or a copy's name where the set has that song.
    pub fn new(app: &App, import: MidiImport, song_name: &str) -> ImportDialog {
        let taken: Vec<&str> = app.document.get_setlist().song_names();
        let name = if taken.contains(&song_name) {
            llamatron_model::objects::naming::copy_name(song_name, &taken)
        } else {
            song_name.to_string()
        };
        ImportDialog {
            import: Rc::new(import),
            choices: ImportChoices::named(&name),
            row: SONG_NAME,
            button: IMPORT_BUTTON,
            cached: RefCell::new(Vec::new()),
        }
    }

    /// What the import makes with the choices as they are now, worked out once for each set of choices.
    fn made(&self, app: &App) -> Rc<Imported> {
        if let Some((_, made)) = self
            .cached
            .borrow()
            .iter()
            .find(|(choices, _)| *choices == self.choices)
        {
            return made.clone();
        }
        let made = Rc::new(
            self.import
                .imported(app.document.get_setlist(), &self.choices),
        );
        self.cached
            .borrow_mut()
            .push((self.choices.clone(), made.clone()));
        made
    }

    /// Step the Longest pattern or the Step size field through its choices, stopping at either end.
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

    /// Flip the toggle under the cursor.
    fn toggle(&mut self) {
        match self.row {
            UNIQUE_NAMES => self.choices.unique_names = !self.choices.unique_names,
            CONTROLS => self.choices.controls = !self.choices.controls,
            _ => self.choices.chords = !self.choices.chords,
        }
    }

    /// Each field's value as shown.
    fn values(&self, app: &App) -> Vec<String> {
        let made = self.made(app);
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
                &[(fill::SIZE, fraction_text(made.step_size).as_str().into())],
            ),
            Some(size) => fraction_text(size),
        };
        vec![
            made.song.name.clone(),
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

    /// The line of what the file holds, each key named once, in the order first heard.
    fn found_text(&self) -> String {
        let found = self.import.found();
        let mut names: Vec<String> = Vec::new();
        for key in &found.keys {
            let name = default_scale_name(key);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let keys = if names.len() <= KEYS_NAMED {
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

    /// The line of what the import makes.
    fn makes_text(&self, made: &Imported) -> String {
        if made.long_patterns != 0 {
            return named(
                importing::MSG_IMPORT_MAKES_LONG,
                &[
                    (fill::TRACKS, made.tracks.into()),
                    (fill::PATTERNS, made.patterns.into()),
                    (fill::LONG, made.long_patterns.into()),
                    (fill::LONGEST, self.choices.longest_pattern.into()),
                    (fill::SCENES, made.scenes.into()),
                ],
            );
        }
        named(
            importing::MSG_IMPORT_MAKES,
            &[
                (fill::TRACKS, made.tracks.into()),
                (fill::PATTERNS, made.patterns.into()),
                (fill::SCENES, made.scenes.into()),
            ],
        )
    }

    /// What the file holds, dim, the choices, what the import makes and its warnings, and the Import and CANCEL buttons.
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
                here: row == self.row,
                chooses: false,
                settable: Settable::Yes,
            };
            lines.push(setting.line());
        }
        let made = self.made(app);
        lines.push(Text::default());
        lines.extend(wrapped(&self.makes_text(&made), width));
        if made.song.shared != 0 {
            lines.extend(dim(&named(
                importing::MSG_IMPORT_SHARED,
                &[(fill::COUNT, made.song.shared.into())],
            )));
        }
        for warning in &made.warnings {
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

    /// Add what the import made to the set, make the song current, go back to the main screen, and say what was made and
    /// what had to change, on the status line and in a dialog with one OK button.
    fn import_now(&self, app: &mut App) {
        let made = self.made(app);
        app.go_back();
        if let Err(problem) = app.document.import_song(&made.song) {
            app.refuse(&problem);
            return;
        }
        app.go_back();
        let said = named(
            importing::MSG_IMPORTED,
            &[
                (fill::NAME, made.song.name.as_str().into()),
                (fill::TRACKS, made.tracks.into()),
                (fill::PATTERNS, made.patterns.into()),
                (fill::SCENES, made.scenes.into()),
            ],
        );
        app.say(&said);
        app.show_dialog(Box::new(ImportedDialog::new(&made)));
    }
}

impl Keyed for ImportDialog {
    fn name(&self) -> &'static str {
        "ImportDialog"
    }

    fn answered(&mut self, _app: &mut App, answer: Answer) {
        // The song's name, typed; an empty answer keeps the old one.
        if let Answer::Typed(text) = answer {
            if !text.trim().is_empty() {
                self.choices.song_name = text.trim().to_string();
            }
        }
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        KEYS.keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = KEYS.act_of(item) {
            act(self, app, item, key);
        }
    }
}

impl Dialog for ImportDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = self.keys(app);
        DialogFrame::titled(
            importing::MSG_IMPORT_TITLE,
            Asks::ToConfirm,
            &|inner| self.lines(app, inner),
            &keys,
        )
        .drawn(width)
    }
}

/// The dialog after an import: what the song was imported as and holds, and every warning, with one OK button.
pub struct ImportedDialog {
    messages: Vec<String>,
    warnings: Vec<String>,
}

impl ImportedDialog {
    /// The dialog saying what an import made.
    pub fn new(made: &Imported) -> ImportedDialog {
        let mut messages = vec![named(
            importing::MSG_IMPORTED_SONG,
            &[
                (fill::NAME, made.song.name.as_str().into()),
                (fill::TRACKS, made.tracks.into()),
                (fill::PATTERNS, made.patterns.into()),
                (fill::SCENES, made.scenes.into()),
            ],
        )];
        if !made.warnings.is_empty() {
            messages.push(importing::MSG_IMPORTED_WARNINGS.to_string());
        }
        ImportedDialog {
            messages,
            warnings: made.warnings.clone(),
        }
    }
}

impl Keyed for ImportedDialog {
    fn name(&self) -> &'static str {
        "ImportedDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &DoneKeys::CLASS
    }

    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        vec![KeyItem::of(&DoneKeys::CLASS, &DoneKeys::CLOSE)]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, _key: &str) {
        if item.is(&DoneKeys::CLOSE) {
            app.go_back();
        }
    }
}

impl Dialog for ImportedDialog {
    fn box_lines(&self, _app: &App, width: usize) -> Vec<Text> {
        let lines = |inner: usize| {
            let mut lines: Vec<Text> = self
                .messages
                .iter()
                .flat_map(|message| wrapped(message, inner))
                .collect();
            for warning in &self.warnings {
                lines.push(Text::default());
                lines.extend(wrapped(warning, inner));
            }
            lines.push(Text::default());
            let button = ButtonRow::named(&[importing::MSG_IMPORTED_BUTTON], Some(0));
            lines.extend(button.boxed_lines());
            lines
        };
        DialogFrame::titled(importing::MSG_IMPORTED_TITLE, Asks::ToConfirm, &lines, &[])
            .drawn(width)
    }
}

/// The dialog's keys: ESC and Up and Down on every row; ENTER on the song's name to rename it; `[` and `]` on the
/// longest note and the step size; Space on a true-or-false choice; Left and Right and ENTER on the buttons.
static KEYS: Offers<ImportDialog> = Offers {
    class: &Keys::CLASS,
    table: &[
        Offer {
            binding: &Keys::CANCEL,
            when: always,
            act: |_, app, _, _| app.go_back(),
        },
        Offer {
            binding: &Keys::SELECT,
            when: always,
            act: |dialog, _, _, key| dialog.select_row(key),
        },
        Offer {
            binding: &Keys::RENAME,
            when: |dialog, _| dialog.row == SONG_NAME,
            act: |dialog, app, _, _| dialog.ask_song_name(app),
        },
        Offer {
            binding: &Keys::LESS,
            when: ImportDialog::on_a_number,
            act: |dialog, _, _, _| dialog.step(Step::Back),
        },
        Offer {
            binding: &Keys::MORE,
            when: ImportDialog::on_a_number,
            act: |dialog, _, _, _| dialog.step(Step::Forward),
        },
        Offer {
            binding: &Keys::TOGGLE,
            when: ImportDialog::on_a_toggle,
            act: |dialog, _, _, _| dialog.toggle(),
        },
        Offer {
            binding: &Keys::CHOOSE_BUTTON,
            when: ImportDialog::on_buttons,
            act: |dialog, _, _, key| dialog.choose_button(key),
        },
        Offer {
            binding: &Keys::PRESS,
            when: ImportDialog::on_buttons,
            act: |dialog, app, _, _| dialog.press_button(app),
        },
    ],
};

impl ImportDialog {
    /// Whether the cursor is on a number stepped with `[` and `]`: the longest note or the step size.
    fn on_a_number(&self, _app: &App) -> bool {
        matches!(self.row, LONGEST | STEP_SIZE)
    }

    /// Whether the cursor is on a true-or-false choice.
    fn on_a_toggle(&self, _app: &App) -> bool {
        matches!(self.row, UNIQUE_NAMES | CHORDS | CONTROLS)
    }

    /// Whether the cursor is on the row of buttons, under every setting.
    fn on_buttons(&self, app: &App) -> bool {
        self.row != SONG_NAME && !self.on_a_number(app) && !self.on_a_toggle(app)
    }

    /// The row above or below: the settings, then the row of buttons.
    fn select_row(&mut self, key: &str) {
        let rows = BUTTONS + 1;
        self.row = stepped_place(self.row, rows, arrow_step(key));
    }

    /// ENTER on the song's name: a prompt for it, whose answer the dialog takes.
    fn ask_song_name(&self, app: &mut App) {
        let mut prompt =
            PromptDialog::new(importing::MSG_IMPORT_SONG_PROMPT, &self.choices.song_name);
        prompt.max_length = Some(llamatron_model::schema::tables::limits::MAX_NAME_LENGTH as usize);
        app.show_dialog(Box::new(prompt));
    }

    /// The button beside the one chosen.
    fn choose_button(&mut self, key: &str) {
        let buttons = importing::MSG_IMPORT_BUTTONS.len();
        self.button = stepped_place(self.button, buttons, arrow_step(key));
    }

    /// ENTER on the buttons: IMPORT imports, CANCEL closes the dialog.
    fn press_button(&mut self, app: &mut App) {
        if self.button == IMPORT_BUTTON {
            self.import_now(app);
        } else {
            app.go_back();
        }
    }
}
