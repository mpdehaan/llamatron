// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog: one chord's quality, inversion, tensions and borrowed scale as
//! lists side by side, with the notes doubled an octave away between the inversion and the tensions where a pattern's step
//! is chosen, and what the chord comes to said under them as the choice moves, its name in the scale it is drawn from and
//! its exact notes. Up and Down move in a list, Left, Right and Tab go from list to list, Space turns the tension under the
//! cursor on or off, ENTER answers and ESC cancels, changing nothing. The scale list holds categories of scale types: Space
//! or ENTER on a category opens its flyout, drawn over the dialog a little down and to the right, where Up and Down move,
//! ENTER picks one and closes it, and ESC or Left closes it with nothing changed; after a pick the cursor goes on to the
//! qualities, so that the next ENTER takes the chord.

use llamatron_model::schema::tables::file_format::TENSIONS;
use llamatron_names::fill;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, marks, messages, named};

use crate::keybindings::{ChordDialog as Keys, KeyClass};
use crate::tables::choices::SCALE_CATEGORIES;
use crate::ui::app::App;
use crate::ui::drawing::{
    cursor_mark, cursor_text, fit, marked_row, Style, PICKED_MARK, SELECTED_MARK,
};
use crate::ui::keys::KeyItem;
use crate::ui::offers::{always, Offer, Offers};
use crate::ui::page::{Dialog, Keyed};
use crate::ui::stepping::{arrow_direction, stepped_place, Direction};
use crate::ui::text::cell_width;
use crate::ui::text::Text;
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::dialog::DialogFrame;
use crate::widgets::panels::dialog::Heading;
use crate::widgets::panels::dialog::DIALOG_MARGIN;
use crate::widgets::panels::dialog::FLYOUT_SHIFT;
use crate::widgets::panels::legend::Legend;
use crate::widgets::viewport::Window;

/// The dialog's lists, root, quality, tensions, inversion and bass; its title's lines; and the lines its lists' headings
/// and gaps take around the shown rows.
const LISTS: usize = 5;
const TITLE_LINES: usize = 2;
const LINES_AROUND_LISTS: usize = 4;

/// The lists, left to right.
pub const QUALITY_LIST: usize = 0;
pub const INVERSION_LIST: usize = 1;
pub const DOUBLE_LIST: usize = 2;
pub const TENSION_LIST: usize = 3;
pub const SCALE_LIST: usize = 4;
/// How wide each list is drawn, by the list, and the gap between two.
const LIST_WIDTHS: [usize; 5] = [23, 8, 8, 8, 21];
const LIST_GAP: usize = 1;
/// The room for the sentences under the lists, so that the dialog keeps its height as the choice moves.
const SENTENCE_LINES: usize = 3;
/// The keyboard under the sentences: its lines, the blank line over it, and the box's top and bottom edges.
const KEYBOARD_LINES: usize = 3;
const KEYBOARD_GAP: usize = 1;
const DIALOG_BORDERS: usize = 2;
/// A width no legend reaches, for measuring one laid out on a single line.
const WIDEST: usize = 1000;
/// The fewest cells worth showing of a category's name beside the scale type borrowed.
const SHORTEST_CATEGORY_NAME: usize = 4;
/// The row of the scale list that borrows no scale, above the categories.
const NOT_BORROWED_ROW: usize = 0;
/// How many rows of a list show at once: enough for every category and for the longest flyout.
const SHOWN: usize = 10;

/// What the Chord dialog answers with: a chord symbol or None for a single note, an inversion or None for root position,
/// the tensions lowest first or None, a scale type borrowed or None, and what a pattern's step doubles or None.
#[derive(Clone, Debug, PartialEq)]
pub struct ChordChoice {
    pub quality: Option<String>,
    pub inversion: Option<i64>,
    pub tensions: Option<Vec<String>>,
    pub kind: Option<String>,
    pub doubling: Option<String>,
}

/// What the dialog says of a choice, and what draws a keyboard of it where the scale is known for certain.
pub type SaidOf = dyn Fn(&App, &ChordChoice) -> Vec<String>;
pub type KeyboardOf = dyn Fn(&App, &ChordChoice) -> Option<Vec<Text>>;
/// What takes a choice: the answer, or each choice as it moves.
pub type ChoiceTaken = dyn Fn(&mut App, &ChordChoice);

/// What the dialog offers, and what it does with the choice.
pub struct ChordOffer {
    pub title: String,
    pub qualities: Vec<Option<String>>,
    pub quality_names: Vec<String>,
    pub inversions: Vec<Option<i64>>,
    /// The values of a pattern's step's Double row, None first, or no list at all.
    pub doublings: Option<Vec<Option<String>>>,
    pub current: ChordChoice,
    pub opens_on: usize,
    pub said: Box<SaidOf>,
    pub keyboard: Option<Box<KeyboardOf>>,
    /// What shows the chord on the page underneath as the choice moves, and puts back the one it opened on on a cancel.
    pub moved: Option<Box<ChoiceTaken>>,
    pub then: Box<ChoiceTaken>,
}

/// Answers with a ChordChoice, or nothing when canceled.
pub struct ChordDialog {
    offer: ChordOffer,
    doublings: Vec<Option<String>>,
    parts: Vec<usize>,
    picked: Vec<String>,
    kind: Option<String>,
    part: usize,
    places: [usize; LISTS],
    /// The category whose flyout is open, by its row, and the cursor's place in it.
    flyout: Option<usize>,
    flyout_place: usize,
    /// The choice the page underneath was last shown, and whether a move has been shown yet.
    shown: ChordChoice,
    moved_once: bool,
}

/// The scale list's row a scale type is found under: the first category holding it, or the row that borrows none.
fn row_of_kind(kind: Option<&str>) -> usize {
    let Some(kind) = kind else {
        return NOT_BORROWED_ROW;
    };
    SCALE_CATEGORIES
        .iter()
        .position(|(_, kinds)| kinds.contains(&kind))
        .map_or(NOT_BORROWED_ROW, |row| row + 1)
}

/// A scale type's name in words, such as Harmonic Minor.
fn kind_words(kind: &str) -> String {
    crate::music::chord_text::in_title_case(&as_words(kind))
}

/// Lines made up to a height with blank ones.
fn filled(mut lines: Vec<Text>, height: usize) -> Vec<Text> {
    while lines.len() < height {
        lines.push(Text::default());
    }
    lines
}

impl ChordDialog {
    pub fn new(offer: ChordOffer) -> ChordDialog {
        let doublings = offer.doublings.clone().unwrap_or_else(|| vec![None]);
        let mut parts = vec![QUALITY_LIST, INVERSION_LIST];
        if offer.doublings.is_some() {
            parts.push(DOUBLE_LIST);
        }
        parts.extend([TENSION_LIST, SCALE_LIST]);
        let current = offer.current.clone();
        let place_of = |found: Option<usize>| found.unwrap_or(0);
        let places = [
            place_of(
                offer
                    .qualities
                    .iter()
                    .position(|quality| *quality == current.quality),
            ),
            place_of(
                offer
                    .inversions
                    .iter()
                    .position(|inversion| *inversion == current.inversion),
            ),
            place_of(
                doublings
                    .iter()
                    .position(|doubling| *doubling == current.doubling),
            ),
            0,
            row_of_kind(current.kind.as_deref()),
        ];
        let part = offer.opens_on;
        ChordDialog {
            doublings,
            parts,
            picked: current.tensions.clone().unwrap_or_default(),
            kind: current.kind.clone(),
            part,
            places,
            flyout: None,
            flyout_place: 0,
            shown: current,
            moved_once: false,
            offer,
        }
    }

    fn kinds_of_row(row: usize) -> &'static [&'static str] {
        SCALE_CATEGORIES[row - 1].1
    }

    /// The scale type the sentences speak of: the one under the flyout's cursor while a flyout is open, and otherwise the
    /// one borrowed.
    fn shown_kind(&self) -> Option<String> {
        match self.flyout {
            Some(row) => Some(Self::kinds_of_row(row)[self.flyout_place].to_string()),
            None => self.kind.clone(),
        }
    }

    pub fn choice(&self) -> ChordChoice {
        let tensions: Vec<String> = TENSIONS
            .iter()
            .map(|(tension, _)| tension.to_string())
            .filter(|tension| self.picked.contains(tension))
            .collect();
        ChordChoice {
            quality: self.offer.qualities[self.places[QUALITY_LIST]].clone(),
            inversion: self.offer.inversions[self.places[INVERSION_LIST]],
            tensions: (!tensions.is_empty()).then_some(tensions),
            kind: self.shown_kind(),
            doubling: self.doublings[self.places[DOUBLE_LIST]].clone(),
        }
    }

    /// How many rows a list has.
    fn count(&self, part: usize) -> usize {
        match part {
            QUALITY_LIST => self.offer.qualities.len(),
            INVERSION_LIST => self.offer.inversions.len(),
            DOUBLE_LIST => self.doublings.len(),
            TENSION_LIST => TENSIONS.len(),
            _ => SCALE_CATEGORIES.len() + 1,
        }
    }

    /// An arrow: Left and Right to the list beside, Up and Down within the list.
    fn move_cursor(&mut self, direction: Direction) {
        if direction.is_vertical() {
            let count = self.count(self.part);
            self.places[self.part] = stepped_place(self.places[self.part], count, direction.step());
            return;
        }
        let place = self
            .parts
            .iter()
            .position(|part| *part == self.part)
            .unwrap_or(0);
        self.part = self.parts[stepped_place(place, self.parts.len(), direction.step())];
    }

    /// ESC: the dialog closed, the page underneath showing the chord it had again, a choice put back being no undo step.
    fn cancel(&self, app: &mut App) {
        app.go_back();
        if !self.moved_once {
            return;
        }
        if let Some(moved) = &self.offer.moved {
            app.document.continue_edit();
            moved(app, &self.offer.current);
        }
    }

    /// ENTER: the dialog closed and the chord chosen handed to the page underneath, one undo step with the moves before.
    fn choose(&mut self, app: &mut App) {
        app.go_back();
        if self.moved_once {
            app.document.continue_edit();
        }
        let choice = self.choice();
        (self.offer.then)(app, &choice);
    }

    /// Tab: the next list, the last going round to the first.
    fn next_list(&mut self) {
        let place = self
            .parts
            .iter()
            .position(|part| *part == self.part)
            .unwrap_or(0);
        self.part = self.parts[(place + 1) % self.parts.len()];
    }

    /// The tension under the cursor picked where it was not, and dropped where it was.
    fn flip_tension(&mut self) {
        let tension = TENSIONS[self.places[TENSION_LIST]].0.to_string();
        match self.picked.iter().position(|each| *each == tension) {
            Some(found) => {
                self.picked.remove(found);
            }
            None => self.picked.push(tension),
        }
    }

    /// ENTER on a row of scales to borrow from: the row that borrows nothing clears the borrowing, any other opens its
    /// flyout on the scale type chosen.
    fn open_scale_row(&mut self) {
        let row = self.places[SCALE_LIST];
        if row == NOT_BORROWED_ROW {
            self.kind = None;
            self.part = QUALITY_LIST;
            return;
        }
        let kinds = Self::kinds_of_row(row);
        self.flyout = Some(row);
        self.flyout_place = self
            .kind
            .as_deref()
            .and_then(|kind| kinds.iter().position(|each| *each == kind))
            .unwrap_or(0);
    }

    /// Tell the page underneath when the choice has moved, each move after the first continuing the same undo step.
    fn show_if_moved(&mut self, app: &mut App) {
        let now = self.choice();
        if now == self.shown {
            return;
        }
        if let Some(moved) = &self.offer.moved {
            if self.moved_once {
                app.document.continue_edit();
            }
            moved(app, &now);
            self.moved_once = true;
        }
        self.shown = now;
    }

    /// A row of the scale list: the row that borrows none, or a category drawn as a button, with the scale type borrowed
    /// after the name of the one that holds it.
    fn scale_row_text(&self, row: usize) -> String {
        if row == NOT_BORROWED_ROW {
            return messages::MSG_SCALE_NOT_BORROWED.to_string();
        }
        let (name, kinds) = SCALE_CATEGORIES[row - 1];
        if let Some(kind) = self
            .kind
            .as_deref()
            .filter(|kind| kinds.contains(kind) && row == row_of_kind(Some(kind)))
        {
            let chosen = kind_words(kind);
            let bare = named(
                marks::MSG_FLYOUT_CHOSEN,
                &[
                    (fill::NAME, "".into()),
                    (fill::CHOSEN, chosen.as_str().into()),
                ],
            );
            let room = LIST_WIDTHS[SCALE_LIST]
                .saturating_sub(cell_width(cursor_mark(false)) + cell_width(&bare));
            if room < SHORTEST_CATEGORY_NAME {
                return named(
                    marks::MSG_FLYOUT_CHOSEN_ALONE,
                    &[(fill::CHOSEN, chosen.as_str().into())],
                );
            }
            return named(
                marks::MSG_FLYOUT_CHOSEN,
                &[
                    (fill::NAME, fit(name, room).trim_end().into()),
                    (fill::CHOSEN, chosen.as_str().into()),
                ],
            );
        }
        named(marks::MSG_FLYOUT_CLOSED, &[(fill::NAME, name.into())])
    }

    fn row_text(&self, part: usize, place: usize) -> String {
        match part {
            QUALITY_LIST => self.offer.quality_names[place].clone(),
            INVERSION_LIST => self.offer.inversions[place]
                .map_or(marks::MSG_NONE_SHOWN.to_string(), |inversion| {
                    inversion.to_string()
                }),
            DOUBLE_LIST => self.doublings[place].as_deref().map_or(
                marks::MSG_NONE_SHOWN.to_string(),
                |doubling| {
                    labels::MSG_DOUBLINGS
                        .iter()
                        .find(|(each, _)| *each == doubling)
                        .map_or(doubling.to_string(), |(_, said)| said.to_string())
                },
            ),
            TENSION_LIST => {
                let tension = TENSIONS[place].0;
                let mark = if self.picked.iter().any(|each| each == tension) {
                    marks::MSG_TOGGLE_ON
                } else {
                    marks::MSG_FIELD_TOGGLE_OFF
                };
                format!("{mark} {tension}")
            }
            _ => self.scale_row_text(place),
        }
    }

    /// A list's rows as drawn: SHOWN of them around its chosen one, and blank ones under them so that the lists line up.
    fn list_lines(&self, part: usize) -> Vec<Text> {
        let count = self.count(part);
        let chosen = self.places[part];
        let width = LIST_WIDTHS[part];
        let mut lines: Vec<Text> = Window::centered_on(count, chosen, SHOWN)
            .map(|place| self.list_row(part, place))
            .collect();
        while lines.len() < SHOWN {
            lines.push(Text::plain(&" ".repeat(width)));
        }
        lines
    }

    /// One row of a list: its chosen one in the cursor's color, marked by the cursor where the cursor is in this list and
    /// by the chosen mark where it is in another, so that the cursor's mark shows once and every list's choice shows.
    fn list_row(&self, part: usize, place: usize) -> Text {
        let width = LIST_WIDTHS[part];
        let text = self.row_text(part, place);
        if place != self.places[part] {
            let away = false;
            return marked_row(away, &text, width, Style::PLAIN);
        }
        let (mark, style) = if part == self.part {
            (SELECTED_MARK, Style::CURSOR_HERE)
        } else {
            (PICKED_MARK, Style::CURSOR)
        };
        let mut line = Text::default();
        line.append(mark, Style::CURSOR);
        line.append(&fit(&text, width.saturating_sub(cell_width(mark))), style);
        line
    }

    /// The headings over the lists, each after the room a cursor's mark takes, the chosen list's bold and the others dim.
    fn heading_line(&self) -> Text {
        let mut line = Text::default();
        for (place, part) in self.parts.iter().enumerate() {
            let heading = match *part {
                QUALITY_LIST => labels::Column::SELECT_QUALITY,
                INVERSION_LIST => labels::Column::INVERSION,
                DOUBLE_LIST => labels::Column::DOUBLE,
                TENSION_LIST => labels::Column::TENSIONS,
                _ => labels::Column::BORROW_SCALE,
            };
            let text = fit(
                &format!("{}{heading}", " ".repeat(cell_width(cursor_mark(false)))),
                LIST_WIDTHS[*part],
            );
            line.append(
                &text,
                if *part == self.part {
                    Style::BOLD
                } else {
                    Style::DIM
                },
            );
            if place < self.parts.len() - 1 {
                line.append(&" ".repeat(LIST_GAP), Style::PLAIN);
            }
        }
        line
    }

    /// What is said of the choice, as SENTENCE_LINES lines.
    fn sentence_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let said: Vec<Text> = (self.offer.said)(app, &self.choice())
            .iter()
            .take(SENTENCE_LINES)
            .map(|text| Text::plain(fit(text, width).trim_end()))
            .collect();
        filled(said, SENTENCE_LINES)
    }

    /// The keys of the cursor's list, in as many lines as the list with the most keys takes.
    fn legend_lines(&self, width: usize) -> Vec<Text> {
        let most = self
            .parts
            .iter()
            .map(|part| {
                Legend {
                    keys: &self.list_keys(*part),
                }
                .lines(width)
                .len()
            })
            .max()
            .unwrap_or(0);
        filled(
            Legend {
                keys: &self.list_keys(self.part),
            }
            .lines(width),
            most,
        )
    }

    /// The width at which every list's keys fit on one line, so that the dialog is one size on every list.
    fn wanted_width(&self) -> usize {
        self.parts
            .iter()
            .map(|part| {
                Legend {
                    keys: &self.list_keys(*part),
                }
                .lines(WIDEST)
                .first()
                .map_or(0, Text::cell_len)
            })
            .max()
            .unwrap_or(0)
            + DIALOG_MARGIN
    }

    /// Whether the console is tall enough for the dialog with the keyboard under its sentences.
    fn has_room_for_keyboard(&self, app: &App, width: usize) -> bool {
        let without = TITLE_LINES
            + 1
            + SHOWN
            + 1
            + SENTENCE_LINES
            + 1
            + self.legend_lines(width).len()
            + DIALOG_BORDERS;
        app.screen.height >= without + KEYBOARD_GAP + KEYBOARD_LINES
    }

    /// What is said of the choice and then, where the scale is known for certain and the console has the room, the
    /// keyboard one blank line under the last sentence, the lines left over under it so that the dialog keeps its height.
    fn sentences_and_keyboard(&self, app: &App, width: usize) -> Vec<Text> {
        let keyboard = match &self.offer.keyboard {
            Some(keyboard) if self.has_room_for_keyboard(app, width) => {
                keyboard(app, &self.choice())
            }
            _ => None,
        };
        let Some(keyboard) = keyboard else {
            return self.sentence_lines(app, width);
        };
        let said: Vec<Text> = (self.offer.said)(app, &self.choice())
            .iter()
            .take(SENTENCE_LINES)
            .map(|text| Text::plain(fit(text, width).trim_end()))
            .collect();
        let left = SENTENCE_LINES - said.len();
        let mut lines = said;
        lines.extend((0..KEYBOARD_GAP).map(|_| Text::default()));
        lines.extend(keyboard);
        lines.extend((0..left).map(|_| Text::default()));
        lines
    }

    fn lines(&self, app: &App, width: usize) -> Vec<Text> {
        let columns: Vec<Vec<Text>> = self
            .parts
            .iter()
            .map(|part| self.list_lines(*part))
            .collect();
        let mut lines = vec![self.heading_line()];
        for row in 0..SHOWN {
            let mut line = Text::default();
            for (place, column) in columns.iter().enumerate() {
                line.append_text(&column[row]);
                if place < columns.len() - 1 {
                    line.append(&" ".repeat(LIST_GAP), Style::PLAIN);
                }
            }
            lines.push(line);
        }
        lines.push(Text::default());
        lines.extend(self.sentences_and_keyboard(app, width));
        lines
    }

    /// The open flyout's lines: its category as the heading, its scale types with the cursor's marked, what the chord
    /// comes to, and its own keys.
    fn flyout_lines(&self, app: &App, width: usize) -> Option<Vec<Text>> {
        let row = self.flyout?;
        let (name, kinds) = SCALE_CATEGORIES[row - 1];
        let mut lines = vec![
            Text::styled(
                &named(marks::MSG_FLYOUT_TITLE, &[(fill::NAME, name.into())]),
                Style::BOLD,
            ),
            Text::default(),
        ];
        for (place, kind) in kinds.iter().enumerate() {
            let here = place == self.flyout_place;
            let mut line = cursor_text(here);
            line.append(
                &kind_words(kind),
                if here { Style::BOLD } else { Style::PLAIN },
            );
            lines.push(line);
        }
        // The scale types take the room the lists take underneath, so that the sentences and the keys sit where the dialog's do.
        let mut lines = filled(lines, SHOWN + LINES_AROUND_LISTS);
        lines.extend(self.sentence_lines(app, width));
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

impl Keyed for ChordDialog {
    fn name(&self) -> &'static str {
        "ChordDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if self.flyout.is_some() {
            return FLYOUT.keys(self, app);
        }
        self.list_keys(self.part)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = self.offers().act_of(item) {
            act(self, app, item, key);
        }
    }
}

impl Dialog for ChordDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        // The dialog's own legend stands under its lists, so it is one of its lines rather than its keys.
        let lines = |inner: usize| {
            let mut held = self.lines(app, inner);
            held.push(Text::default());
            held.extend(self.legend_lines(inner));
            held
        };
        let dialog = DialogFrame {
            heading: Heading::Title {
                text: &self.offer.title,
                asks: Asks::ToConfirm,
            },
            lines: &lines,
            keys: &[],
            wanted_width: self.wanted_width(),
        };
        dialog.with_flyout(width, &|inner| self.flyout_lines(app, inner))
    }

    fn shift(&self) -> usize {
        if self.flyout.is_some() {
            FLYOUT_SHIFT
        } else {
            0
        }
    }
}

/// The keys of the lists: ESC, the arrows, Tab to the next list, ENTER to choose, Space on a tension, and ENTER on a
/// scale's row to open its flyout; which list offers each is `offered_on_list`.
static LIST_KEYS: Offers<ChordDialog> = Offers {
    class: &Keys::CLASS,
    table: &[
        Offer {
            binding: &Keys::CANCEL,
            when: always,
            act: |dialog, app, _, _| dialog.cancel(app),
        },
        Offer {
            binding: &Keys::MOVE,
            when: always,
            act: |dialog, app, _, key| dialog.move_and_show(app, key),
        },
        Offer {
            binding: &Keys::NEXT_LIST,
            when: always,
            act: |dialog, app, _, _| dialog.next_list_and_show(app),
        },
        Offer {
            binding: &Keys::OPEN,
            when: always,
            act: |dialog, app, _, _| dialog.open_and_show(app),
        },
        Offer {
            binding: &Keys::FLIP,
            when: always,
            act: |dialog, app, _, _| dialog.flip_and_show(app),
        },
        Offer {
            binding: &Keys::CHOOSE,
            when: always,
            act: |dialog, app, _, _| dialog.choose(app),
        },
    ],
};

/// The keys while a scale row's flyout is open: ESC or Left to close it, Up and Down among its kinds, ENTER to choose.
static FLYOUT: Offers<ChordDialog> = Offers {
    class: &Keys::CLASS,
    table: &[
        Offer {
            binding: &Keys::CLOSE_FLYOUT,
            when: always,
            act: |dialog, app, _, _| dialog.close_flyout(app),
        },
        Offer {
            binding: &Keys::MOVE,
            when: always,
            act: |dialog, app, _, key| dialog.move_in_flyout(app, key),
        },
        Offer {
            binding: &Keys::CHOOSE,
            when: always,
            act: |dialog, app, _, _| dialog.choose_in_flyout(app),
        },
    ],
};

/// Whether a list offers a key: ENTER opens a scale's row and chooses on every other list, and Space switches only a
/// tension.
fn offered_on_list(item: &KeyItem, part: usize) -> bool {
    if item.is(&Keys::OPEN) {
        return part == SCALE_LIST;
    }
    if item.is(&Keys::FLIP) {
        return part == TENSION_LIST;
    }
    if item.is(&Keys::CHOOSE) {
        return part != SCALE_LIST;
    }
    true
}

impl ChordDialog {
    /// The keys of what the dialog shows: an open flyout, or its lists.
    fn offers(&self) -> &'static Offers<ChordDialog> {
        if self.flyout.is_some() {
            &FLYOUT
        } else {
            &LIST_KEYS
        }
    }

    /// The keys a list offers, for the list the cursor is on and for sizing the legend to the list with the most.
    fn list_keys(&self, part: usize) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for offer in LIST_KEYS.table {
            let item = KeyItem::of(LIST_KEYS.class, offer.binding);
            if offered_on_list(&item, part) {
                keys.push(item);
            }
        }
        keys
    }

    fn move_and_show(&mut self, app: &mut App, key: &str) {
        self.move_cursor(arrow_direction(key));
        self.show_if_moved(app);
    }

    fn next_list_and_show(&mut self, app: &mut App) {
        self.next_list();
        self.show_if_moved(app);
    }

    fn open_and_show(&mut self, app: &mut App) {
        self.open_scale_row();
        self.show_if_moved(app);
    }

    fn flip_and_show(&mut self, app: &mut App) {
        self.flip_tension();
        self.show_if_moved(app);
    }

    /// The flyout closed, the choice as it was.
    fn close_flyout(&mut self, app: &mut App) {
        self.flyout = None;
        self.show_if_moved(app);
    }

    /// Up and Down among the flyout's kinds; Left closes it.
    fn move_in_flyout(&mut self, app: &mut App, key: &str) {
        let Some(row) = self.flyout else {
            return;
        };
        let direction = arrow_direction(key);
        if direction == Direction::Left {
            self.flyout = None;
        } else if direction.is_vertical() {
            let count = Self::kinds_of_row(row).len();
            self.flyout_place = stepped_place(self.flyout_place, count, direction.step());
        }
        self.show_if_moved(app);
    }

    /// ENTER in the flyout: its kind chosen, and the cursor on the qualities.
    fn choose_in_flyout(&mut self, app: &mut App) {
        let Some(row) = self.flyout else {
            return;
        };
        self.kind = Some(Self::kinds_of_row(row)[self.flyout_place].to_string());
        self.flyout = None;
        self.part = QUALITY_LIST;
        self.show_if_moved(app);
    }
}
