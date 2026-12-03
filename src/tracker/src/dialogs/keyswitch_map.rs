// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's Keyswitch Map: ten slots, numbered from 0, each with a name
//! and the note that switches it. Up and Down move through the slots and down to the OK and CANCEL buttons. On a slot, N
//! names it, Bksp empties it, and ENTER opens the note picker, drawn over the map two cells down and to the right as every
//! flyout is: one octave of keys, with the octave picked apart from the key. The picker opens on the slot's note, or, for a
//! slot with none, a half step above the map's highest note, or on the lowest C for an empty map. Nothing changes in the
//! set until OK.

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::fill;
use llamatron_names::midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{labels, marks, messages, named};

use crate::dialogs::{Answer, PromptDialog};
use crate::document::settings::shown_octave;
use crate::keybindings::{KeyClass, KeyswitchMapDialog as Keys};
use crate::keys::shown::{in_order, KeyItem};
use crate::keys::stepping::{arrow_direction, arrow_step, stepped_place, Direction};
use crate::music::keyswitches::{Keyswitch, KEYSWITCH_NOTE_WIDTH};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::drawing::{Align, Style};
use crate::screen::text::Text;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::grids::keyboard::{one_octave_rows, KeyboardView};
use crate::widgets::map::Map;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind, FLYOUT_SHIFT};
use crate::widgets::panels::legend::Legend;
use crate::widgets::panels::table::{Table, TableCell, TableColumn, TableCursor, TableRow};
use crate::widgets::Widget;

/// The place of the row of buttons, under the last slot, and the buttons' places in MSG_OK_CANCEL_BUTTONS.
const SLOT_COUNT: usize = 10;
/// The row of buttons, under the last slot.
const BUTTONS_PLACE: usize = SLOT_COUNT;
const OK: usize = 0;
/// Where the cursor is along a slot's row: on the name, where ENTER renames, or on the note, where ENTER picks it.
const NAME_CELL: usize = 0;
const NOTE_CELL: usize = 1;
/// The slots' two columns: the name, taking the room left, and the note, chosen from a picker.
const COLUMNS: [TableColumn<'static>; 2] = [
    TableColumn {
        heading: labels::Column::NAME,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::NOTE,
        width: Some(KEYSWITCH_NOTE_WIDTH),
        align: Align::Left,
        picks: true,
    },
];

/// What takes the ten slots, in order, on OK.
pub type SlotsMapped = dyn Fn(&mut App, Vec<Keyswitch>);

/// Answers with the ten slots on OK, or nothing when canceled.
pub struct KeyswitchMapDialog {
    title: String,
    /// The slots as they are being changed, shared with the prompt that names one.
    keyswitches: Rc<RefCell<Vec<Keyswitch>>>,
    cursor: usize,
    cell: usize,
    button: usize,
    /// The note the picker is on while it is open, and None while it is closed.
    picking: Option<i64>,
    then: Box<SlotsMapped>,
}

/// A note moved along the keys by an arrow, within the octave shown, since the octave is picked apart from the key.
fn note_along(note: i64, key: &str) -> i64 {
    let within = note.rem_euclid(HALF_STEPS_PER_OCTAVE);
    let keys_shown = HALF_STEPS_PER_OCTAVE as usize;
    let moved = stepped_place(within as usize, keys_shown, arrow_step(key)) as i64;
    (note - within + moved).min(MAX_MIDI_NUMBER)
}

/// A note an octave higher for Up and lower for Down, staying put where that leaves the MIDI range.
fn octave_moved(note: i64, key: &str) -> i64 {
    let octave = match arrow_direction(key) {
        Direction::Up => HALF_STEPS_PER_OCTAVE,
        _ => -HALF_STEPS_PER_OCTAVE,
    };
    let moved = note + octave;
    if (MIN_MIDI_NUMBER..=MAX_MIDI_NUMBER).contains(&moved) {
        moved
    } else {
        note
    }
}

/// The note the picker opens on for a slot with none: a half step above the map's highest note, or the lowest C for an
/// empty map.
fn first_note_offered(keyswitches: &[Keyswitch]) -> i64 {
    match keyswitches
        .iter()
        .filter_map(|keyswitch| keyswitch.note)
        .max()
    {
        Some(highest) => (highest + 1).min(MAX_MIDI_NUMBER),
        None => MIN_MIDI_NUMBER,
    }
}

impl KeyswitchMapDialog {
    pub fn new(
        title: &str,
        keyswitches: Vec<Keyswitch>,
        then: Box<SlotsMapped>,
    ) -> KeyswitchMapDialog {
        KeyswitchMapDialog {
            title: title.to_string(),
            keyswitches: Rc::new(RefCell::new(keyswitches)),
            cursor: 0,
            cell: NAME_CELL,
            button: OK,
            picking: None,
            then,
        }
    }

    fn on_buttons(&self) -> bool {
        self.cursor == BUTTONS_PLACE
    }

    fn current(&self) -> Keyswitch {
        self.keyswitches.borrow()[self.cursor].clone()
    }

    /// Open the note picker on the slot's note, or on the first note offered where it has none.
    fn open_picker(&mut self) {
        let note = self.current().note;
        self.picking = Some(note.unwrap_or_else(|| first_note_offered(&self.keyswitches.borrow())));
    }

    /// Press the button under the cursor: the map closes, and OK hands back its keyswitches.
    fn press_button(&self, app: &mut App) {
        app.go_back();
        if self.button == OK {
            let keyswitches = self.keyswitches.borrow().clone();
            (self.then)(app, keyswitches);
        }
    }

    /// Ask for the slot's name over the map, an empty answer leaving the slot without one.
    fn rename(&self, app: &mut App) {
        let place = self.cursor;
        let title = named(
            messages::MSG_KEYSWITCH_NAME_PROMPT,
            &[(fill::SLOT, place.into())],
        );
        let mut prompt = PromptDialog::new(&title, &self.current().name.unwrap_or_default());
        prompt.max_length = Some(MAX_NAME_LENGTH as usize);
        let keyswitches = self.keyswitches.clone();
        let prompt = prompt.then(Box::new(move |_: &mut App, answer: &Answer| {
            if let Answer::Typed(text) = answer {
                let text = text.trim();
                keyswitches.borrow_mut()[place].name = (!text.is_empty()).then(|| text.to_string());
            }
        }));
        app.show_dialog(Box::new(prompt));
    }

    /// A note as the map writes it, (none) for none.
    fn note_text(app: &App, note: Option<i64>) -> String {
        note.map_or(marks::MSG_NONE_SHOWN.to_string(), |note| {
            crate::music::keyswitches::note_text(app, note)
        })
    }

    /// One slot's row: its number, then its name and its note, each dim where it has none.
    fn slot_row(&self, app: &App, slot: usize) -> TableRow {
        let keyswitch = self.keyswitches.borrow()[slot].clone();
        let shown_name = keyswitch
            .name
            .clone()
            .unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
        let note_text = Self::note_text(app, keyswitch.note);
        let note = named(
            marks::MSG_KEYSWITCH_NOTE_CELL,
            &[(fill::NOTE, note_text.as_str().into())],
        );
        let dim_where = |missing: bool| if missing { Style::DIM } else { Style::PLAIN };
        TableRow {
            lead: named(marks::MSG_KEYSWITCH_MAP_ROW, &[(fill::SLOT, slot.into())]),
            lead_style: Style::PLAIN,
            cells: vec![
                TableCell {
                    text: shown_name,
                    style: dim_where(keyswitch.name.is_none()),
                },
                TableCell {
                    text: note,
                    style: dim_where(keyswitch.note.is_none()),
                },
            ],
        }
    }

    /// The slots as a table, the cursor on the name or the note of its slot.
    fn table(&self, app: &App) -> Table<'static> {
        Table {
            columns: &COLUMNS,
            rows: (0..SLOT_COUNT)
                .map(|slot| self.slot_row(app, slot))
                .collect(),
            cursor: TableCursor::Cell(Some((self.cursor, self.cell))),
        }
    }

    fn lines(&self, app: &App, width: usize) -> Vec<Text> {
        let table = self.table(app);
        let mut lines = vec![table.heading_line(width)];
        lines.extend(table.lines(width));
        lines.push(Text::default());
        let selected = self.on_buttons().then_some(self.button);
        lines.extend(ButtonRow::named(labels::MSG_OK_CANCEL_BUTTONS, selected).boxed_lines());
        lines
    }

    /// The note picker's lines while it is open: the slot, one octave of keys with the key picked filled and named, the
    /// note and its octave, and the picker's keys.
    fn flyout_lines(&self, app: &App, width: usize) -> Option<Vec<Text>> {
        let picking = self.picking?;
        let keyswitch = self.current();
        let title = match &keyswitch.name {
            None => named(
                messages::MSG_KEYSWITCH_NOTE_TITLE,
                &[(fill::SLOT, self.cursor.into())],
            ),
            Some(name) => named(
                messages::MSG_KEYSWITCH_NOTE_NAMED_TITLE,
                &[
                    (fill::SLOT, self.cursor.into()),
                    (fill::NAME, name.as_str().into()),
                ],
            ),
        };
        let octave = shown_octave(
            app.document.setlist(),
            picking.div_euclid(HALF_STEPS_PER_OCTAVE),
        );
        let mut lines = vec![Text::styled(&title, Style::BOLD), Text::default()];
        let keyboard = KeyboardView {
            rows: one_octave_rows(picking.rem_euclid(HALF_STEPS_PER_OCTAVE)),
        };
        lines.extend(keyboard.draw(width, &mut Map::default()));
        lines.push(Text::default());
        lines.push(Text::plain(&named(
            messages::MSG_KEYSWITCH_PICKED_NOTE,
            &[(
                fill::NOTE,
                Self::note_text(app, Some(picking)).as_str().into(),
            )],
        )));
        lines.push(Text::plain(&named(
            messages::MSG_KEYSWITCH_PICKED_OCTAVE,
            &[(fill::OCTAVE, octave.into())],
        )));
        lines.push(Text::default());
        lines.extend(
            Legend {
                keys: &self.keys(app),
            }
            .lines(width),
        );
        Some(lines)
    }
}

impl Named for KeyswitchMapDialog {
    fn name(&self) -> &'static str {
        "KeyswitchMapDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for KeyswitchMapDialog {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        self.key_table().keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = self.key_table().action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }
}

impl Dialog for KeyswitchMapDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        let title = self.title.clone();
        let lines = |inner: usize| self.lines(app, inner);
        let dialog = DialogFrame::titled(&title, TitleKind::Confirm, &lines, &keys);
        dialog.with_flyout(width, &|inner| self.flyout_lines(app, inner))
    }

    fn shift(&self) -> usize {
        if self.picking.is_some() {
            FLYOUT_SHIFT
        } else {
            0
        }
    }
}

/// The keys of the rows: ESC and Up and Down everywhere; on a keyswitch, Left or Right to the other cell, `N` to name it,
/// ENTER to pick its note and Bksp to clear it; on the buttons, Left and Right along them and ENTER.
static ROWS: KeyTable<KeyswitchMapDialog> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::CANCEL,
            when: always,
            action: |_, app, _| app.go_back(),
        },
        KeyEntry {
            binding: &Keys::MOVE,
            when: always,
            action: |dialog, _, press| dialog.move_cursor(press.key),
        },
        KeyEntry {
            binding: &Keys::ALONG_BUTTONS,
            when: |dialog, _| dialog.on_buttons(),
            action: |dialog, _, press| dialog.along_buttons(press.key),
        },
        KeyEntry {
            binding: &Keys::PRESS,
            when: |dialog, _| dialog.on_buttons(),
            action: |dialog, app, _| dialog.press_button(app),
        },
        KeyEntry {
            binding: &Keys::TO_NOTE,
            when: |dialog, _| !dialog.on_buttons() && dialog.cell == NAME_CELL,
            action: |dialog, _, _| dialog.cell = NOTE_CELL,
        },
        KeyEntry {
            binding: &Keys::TO_NAME,
            when: |dialog, _| !dialog.on_buttons() && dialog.cell != NAME_CELL,
            action: |dialog, _, _| dialog.cell = NAME_CELL,
        },
        KeyEntry {
            binding: &Keys::RENAME,
            when: |dialog, _| !dialog.on_buttons(),
            action: |dialog, app, _| dialog.rename(app),
        },
        KeyEntry {
            binding: &Keys::NOTE,
            when: |dialog, _| !dialog.on_buttons(),
            action: |dialog, _, _| dialog.open_picker(),
        },
        KeyEntry {
            binding: &Keys::CLEAR,
            when: |dialog, _| !dialog.on_buttons(),
            action: |dialog, _, _| dialog.clear_slot(),
        },
    ],
};

/// The keys while the note picker is open: ESC closes it, the arrows move the note and its octave, ENTER takes it.
static PICKER: KeyTable<KeyswitchMapDialog> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::CLOSE_PICKER,
            when: always,
            action: |dialog, _, _| dialog.picking = None,
        },
        KeyEntry {
            binding: &Keys::PICK_NOTE,
            when: always,
            action: |dialog, _, press| dialog.pick_note(press.key),
        },
        KeyEntry {
            binding: &Keys::PICK_OCTAVE,
            when: always,
            action: |dialog, _, press| dialog.pick_octave(press.key),
        },
        KeyEntry {
            binding: &Keys::TAKE_NOTE,
            when: always,
            action: |dialog, _, _| dialog.take_note(),
        },
    ],
};

impl KeyswitchMapDialog {
    /// The keys of what the dialog shows: an open note picker, or its rows.
    fn key_table(&self) -> &'static KeyTable<KeyswitchMapDialog> {
        if self.picking.is_some() {
            &PICKER
        } else {
            &ROWS
        }
    }

    /// The row above or below: the keyswitches, then the row of buttons.
    fn move_cursor(&mut self, key: &str) {
        let rows = BUTTONS_PLACE + 1;
        self.cursor = stepped_place(self.cursor, rows, arrow_step(key));
    }

    /// The button beside the one chosen.
    fn along_buttons(&mut self, key: &str) {
        let buttons = labels::MSG_OK_CANCEL_BUTTONS.len();
        self.button = stepped_place(self.button, buttons, arrow_step(key));
    }

    /// Bksp: the keyswitch under the cursor emptied.
    fn clear_slot(&mut self) {
        self.keyswitches.borrow_mut()[self.cursor] = Keyswitch::default();
    }

    /// Left or Right in the picker: the note beside.
    fn pick_note(&mut self, key: &str) {
        if let Some(note) = self.picking {
            self.picking = Some(note_along(note, key));
        }
    }

    /// Up or Down in the picker: the note an octave away.
    fn pick_octave(&mut self, key: &str) {
        if let Some(note) = self.picking {
            self.picking = Some(octave_moved(note, key));
        }
    }

    /// ENTER in the picker: its note given to the keyswitch under the cursor, and the picker closed.
    fn take_note(&mut self) {
        let Some(note) = self.picking else {
            return;
        };
        self.keyswitches.borrow_mut()[self.cursor].note = Some(note);
        self.picking = None;
    }
}
