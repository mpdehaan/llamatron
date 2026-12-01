// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Draws page: a section for each draw of the song, AD to HD,
//! with how it moves through its slots, how many it has, the values a slot may hold, whether a condition draws again, and
//! the strip of its slots.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{DrawSetting, DRAW_DIRECTIONS, DRAW_NAMES};
use llamatron_model::schema::tables::limits::{
    MAX_DRAW_SLOTS, MAX_DRAW_VALUE, MIN_DRAW_SLOTS, MIN_DRAW_VALUE,
};
use llamatron_names::fill;
use llamatron_strings::{labels, legends, messages, named};

use crate::forms::handlers::Change;
use crate::forms::nodes::{ChoiceField, Drawn, Field, NumberField};
use crate::keybindings::{Binding, DrawsPage as Keys, KeyClass};
use crate::pages::field_page::{Form, Node, OwnOffer};
use crate::ui::app::App;
use crate::ui::page::Identity;
use crate::ui::themes::{self, Color};

const DEFAULT_SLOT_COUNT: usize = 8;
/// How many ids each draw's fields have to themselves.
const IDS_PER_DRAW: usize = 100;
const DIRECTION: usize = 1;
const SLOTS: usize = 2;
const VALUE_MIN: usize = 3;
const VALUE_MAX: usize = 4;
const CONDITIONS_REDRAW: usize = 5;
const STRIP: usize = 6;
const FIRST_SLOT: usize = 10;

pub struct DrawsPage;

/// A change to a draw's settings, as the pairs of its data.
type DrawChange = Box<dyn FnOnce(&mut Vec<(Data, Data)>)>;

/// A draw's fields: the draw, where their ids start, and the values its slots take.
struct DrawFields<'a> {
    draw: &'a str,
    base: usize,
    lowest: i64,
    highest: i64,
}

/// A draw's slots as the cells of its strip: each a number within the draw's values, blank where the slot holds none,
/// typed with a prompt naming the draw and the slot.
fn slot_cells(strip: &DrawFields<'_>, slots: &[Option<i64>]) -> Vec<Field> {
    let mut cells = Vec::new();
    for (slot, value) in slots.iter().enumerate() {
        cells.push(slot_cell(strip, slot, *value));
    }
    cells
}

/// One slot of a draw's strip, typed, stepped or cleared.
fn slot_cell(strip: &DrawFields<'_>, slot: usize, value: Option<i64>) -> Field {
    let DrawFields {
        draw,
        base,
        lowest,
        highest,
    } = *strip;
    let shown = value.is_none().then(String::new);
    let changed = draw.to_string();
    let cleared = draw.to_string();
    Field::number(NumberField {
        id: base + FIRST_SLOT + slot,
        label: labels::MSG_DRAW_STRIP_LABEL,
        number: value,
        lowest: Some(lowest),
        highest: Some(highest),
        start: lowest.max(0.min(highest)),
        shown,
    })
    .with_clear(legends::What::CLEAR)
    .titled(&named(
        messages::MSG_DRAW_SLOT_PROMPT,
        &[
            (fill::NAME, draw.into()),
            (fill::PLACE, (slot + 1).into()),
            (fill::LOWEST, lowest.into()),
            (fill::HIGHEST, highest.into()),
        ],
    ))
    .on_change(move |app, change| change_slot(app, &changed, slot, change))
    .on_clear(move |app| write_slot(app, &cleared, slot, Data::Null))
}

/// Change a draw of the current song, refusing with why where it could not be changed.
fn change_draw(app: &mut App, draw: &str, change: DrawChange) {
    let song = app.document.get_current_song_name().to_string();
    let mut refusal = None;
    app.document.change_set(|setlist| {
        if let Some(song) = setlist.get_song_mut(&song) {
            refusal = song.change_draw(draw, change).err();
        }
    });
    if let Some(refusal) = refusal {
        app.refuse(&refusal);
    }
}

/// A setting among a draw's pairs set, or taken out with None.
fn set_pair(pairs: &mut Vec<(Data, Data)>, setting: &str, value: Option<Data>) {
    pairs.retain(|(found, _)| found.as_str() != Some(setting));
    if let Some(value) = value {
        pairs.push((Data::text(setting), value));
    }
}

/// A draw's slots among its pairs, the default count of empty ones where it names none.
fn slots_of(pairs: &[(Data, Data)]) -> Vec<Data> {
    pairs
        .iter()
        .find(|(found, _)| found.as_str() == Some(DrawSetting::SLOTS))
        .and_then(|(_, slots)| slots.as_list().map(<[Data]>::to_vec))
        .unwrap_or_else(|| vec![Data::Null; DEFAULT_SLOT_COUNT])
}

/// A draw's slots made a count long, the new ones empty.
fn resize_slots(pairs: &mut Vec<(Data, Data)>, count: usize) {
    let mut slots = slots_of(pairs);
    slots.resize(count, Data::Null);
    set_pair(pairs, DrawSetting::SLOTS, Some(Data::List(slots)));
}

/// One of a draw's slots given a value, where the draw has that slot.
fn set_slot(pairs: &mut Vec<(Data, Data)>, slot: usize, value: Data) {
    let mut slots = slots_of(pairs);
    if let Some(found) = slots.get_mut(slot) {
        *found = value;
    }
    set_pair(pairs, DrawSetting::SLOTS, Some(Data::List(slots)));
}

/// One setting of a draw written, or taken out with None.
fn write_setting(app: &mut App, draw: &str, setting: &'static str, value: Option<Data>) {
    change_draw(
        app,
        draw,
        Box::new(move |pairs| set_pair(pairs, setting, value)),
    );
}

fn write_slot(app: &mut App, draw: &str, slot: usize, value: Data) {
    change_draw(
        app,
        draw,
        Box::new(move |pairs| set_slot(pairs, slot, value)),
    );
}

/// The Direction chosen, the first direction leaving it out.
fn change_direction(app: &mut App, draw: &str, change: &Change) {
    if let Change::Chosen(chosen) = change {
        let value = (chosen != DRAW_DIRECTIONS[0]).then(|| Data::text(chosen));
        write_setting(app, draw, DrawSetting::DIRECTION, value);
    }
}

/// The count of Slots typed or stepped.
fn change_slot_count(app: &mut App, draw: &str, change: &Change) {
    if let Change::Number(count) = change {
        let count = *count as usize;
        change_draw(app, draw, Box::new(move |pairs| resize_slots(pairs, count)));
    }
}

/// The lowest or the highest value a draw's slots take.
#[derive(Clone, Copy)]
enum Bound {
    Lowest,
    Highest,
}

impl Bound {
    /// The setting the bound is written as.
    fn setting(self) -> &'static str {
        match self {
            Bound::Lowest => DrawSetting::VALUE_MIN,
            Bound::Highest => DrawSetting::VALUE_MAX,
        }
    }

    /// The value the bound has where the draw names none.
    fn default_value(self) -> i64 {
        match self {
            Bound::Lowest => MIN_DRAW_VALUE,
            Bound::Highest => MAX_DRAW_VALUE,
        }
    }
}

/// A bound typed or stepped, its default leaving it out.
fn change_bound(app: &mut App, draw: &str, bound: Bound, change: &Change) {
    if let Change::Number(number) = change {
        let value = (*number != bound.default_value()).then_some(Data::whole(*number));
        write_setting(app, draw, bound.setting(), value);
    }
}

/// A slot typed or stepped.
fn change_slot(app: &mut App, draw: &str, slot: usize, change: &Change) {
    if let Change::Number(number) = change {
        write_slot(app, draw, slot, Data::whole(*number));
    }
}

/// What a draw's fields show, read from the current song, each setting's default where the draw names none.
struct DrawShown {
    direction: String,
    slots: Vec<Option<i64>>,
    lowest: i64,
    highest: i64,
    redraws: bool,
}

/// What a draw of the current song shows.
fn draw_shown(app: &App, name: &str) -> DrawShown {
    let song = app.document.song();
    let draw = song
        .draws()
        .iter()
        .find(|(found, _)| found == name)
        .map(|(_, draw)| draw);
    let written = |setting: &str| {
        draw.and_then(|draw| draw.get_written(setting))
            .filter(|value| !value.is_null())
    };
    let slots = match written(DrawSetting::SLOTS).and_then(Data::as_list) {
        Some(slots) => slots.iter().map(Data::as_i64).collect(),
        None => vec![None; DEFAULT_SLOT_COUNT],
    };
    DrawShown {
        direction: written(DrawSetting::DIRECTION)
            .and_then(Data::as_str)
            .unwrap_or(DRAW_DIRECTIONS[0])
            .to_string(),
        slots,
        lowest: written(DrawSetting::VALUE_MIN)
            .and_then(Data::as_i64)
            .unwrap_or(MIN_DRAW_VALUE),
        highest: written(DrawSetting::VALUE_MAX)
            .and_then(Data::as_i64)
            .unwrap_or(MAX_DRAW_VALUE),
        redraws: matches!(
            written(DrawSetting::CONDITIONS_REDRAW),
            Some(Data::Bool(true))
        ),
    }
}

/// The draw's Direction, one of the directions.
fn direction_field(fields: &DrawFields<'_>, direction: &str) -> Field {
    let draw = fields.draw.to_string();
    Field::choice(ChoiceField {
        id: fields.base + DIRECTION,
        label: labels::MSG_DRAW_DIRECTION_LABEL,
        choices: DRAW_DIRECTIONS
            .iter()
            .map(|each| each.to_string())
            .collect(),
        current: direction,
        ..ChoiceField::default()
    })
    .on_change(move |app, change| change_direction(app, &draw, change))
}

/// How many Slots the draw has.
fn slot_count_field(fields: &DrawFields<'_>, count: usize) -> Field {
    let draw = fields.draw.to_string();
    Field::number(NumberField {
        id: fields.base + SLOTS,
        label: labels::MSG_DRAW_SLOTS_LABEL,
        number: Some(count as i64),
        lowest: Some(MIN_DRAW_SLOTS),
        highest: Some(MAX_DRAW_SLOTS),
        ..NumberField::default()
    })
    .on_change(move |app, change| change_slot_count(app, &draw, change))
}

/// The lowest or the highest value the draw's slots take, Bksp bringing back its default.
fn bound_field(fields: &DrawFields<'_>, bound: Bound, value: i64) -> Field {
    let (id, label) = match bound {
        Bound::Lowest => (VALUE_MIN, labels::MSG_DRAW_VALUE_MIN_LABEL),
        Bound::Highest => (VALUE_MAX, labels::MSG_DRAW_VALUE_MAX_LABEL),
    };
    let changed = fields.draw.to_string();
    let cleared = fields.draw.to_string();
    Field::number(NumberField {
        id: fields.base + id,
        label,
        number: Some(value),
        lowest: Some(MIN_DRAW_VALUE),
        highest: Some(MAX_DRAW_VALUE),
        ..NumberField::default()
    })
    .with_clear(&bound.default_value().to_string())
    .on_change(move |app, change| change_bound(app, &changed, bound, change))
    .on_clear(move |app| write_setting(app, &cleared, bound.setting(), None))
}

/// Whether the draw's conditions draw again, turned on or off.
fn redraw_field(fields: &DrawFields<'_>, redraws: bool) -> Field {
    let draw = fields.draw.to_string();
    let turned = (!redraws).then_some(Data::Bool(true));
    Field::toggle(
        fields.base + CONDITIONS_REDRAW,
        labels::MSG_DRAW_CONDITIONS_REDRAW_LABEL,
        redraws,
    )
    .on_press(move |app| write_setting(app, &draw, DrawSetting::CONDITIONS_REDRAW, turned.clone()))
}

impl DrawsPage {
    /// A draw's fields: its Direction, Slots, lowest and highest values, whether conditions redraw, and its strip of
    /// slots, each with what its events do.
    fn draw_fields(app: &App, place: usize, name: &str) -> Vec<Field> {
        let shown = draw_shown(app, name);
        let fields = DrawFields {
            draw: name,
            base: IDS_PER_DRAW * (place + 1),
            lowest: shown.lowest,
            highest: shown.highest,
        };
        let cells = slot_cells(&fields, &shown.slots);
        let mut strip =
            Field::cells(fields.base + STRIP, labels::MSG_DRAW_STRIP_LABEL, cells).stepped();
        // The slot this draw last took its value from lights while the song plays.
        let lit = app
            .transport
            .draw_places()
            .and_then(|places| places.get(place).copied().flatten());
        strip.drawn = Drawn::Strip { lit };
        vec![
            direction_field(&fields, &shown.direction),
            slot_count_field(&fields, shown.slots.len()),
            bound_field(&fields, Bound::Lowest, shown.lowest),
            bound_field(&fields, Bound::Highest, shown.highest),
            redraw_field(&fields, shown.redraws),
            strip,
        ]
    }

    /// Whether a draw's file holds anything of it.
    fn is_set(app: &App, name: &str) -> bool {
        let song = app.document.song();
        song.draws().iter().any(|(found, draw)| {
            found == name
                && draw
                    .to_data()
                    .as_map()
                    .is_some_and(|pairs| !pairs.is_empty())
        })
    }
}

impl Identity for DrawsPage {
    fn name(&self) -> &'static str {
        "DrawsPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::DRAWS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::DRAWS)
    }
}

impl Form for DrawsPage {
    fn form(&self, app: &App) -> Vec<Node> {
        let mut nodes = Vec::new();
        for (place, name) in DRAW_NAMES.iter().enumerate() {
            let is_set = Self::is_set(app, name);
            let heading = Field::heading(IDS_PER_DRAW * (place + 1), name, is_set);
            nodes.push(Node::Field(Box::new(heading)));
            nodes.extend(
                Self::draw_fields(app, place, name)
                    .into_iter()
                    .map(|field| Node::Field(Box::new(field))),
            );
        }
        nodes
    }

    fn headings_apart(&self) -> bool {
        true
    }

    fn slot_keys(&self) -> Option<(&'static Binding, &'static Binding)> {
        Some((&Keys::SLOT_LESS, &Keys::SLOT_MORE))
    }

    /// A slot of the strip types with Space as with ENTER, Space having nothing else to do there.
    fn types_with_space(&self, field: &Field) -> bool {
        field.id % IDS_PER_DRAW >= FIRST_SLOT
    }

    fn offers(&self) -> &'static [OwnOffer<Self>] {
        OWN_KEYS
    }
}

/// The Draws page's own key: on a strip with slots, a digit types into the slot under the cursor, which the slot's field
/// answers itself as it answers ENTER; the key is listed so that the legend says so.
static OWN_KEYS: &[OwnOffer<DrawsPage>] = &[OwnOffer {
    binding: &Keys::TYPE_SLOT,
    on: |_, _, row| row.is_some_and(is_a_strip_of_slots),
    act: |_, _, _| {},
}];

/// Whether a row is a strip with slots to type into.
fn is_a_strip_of_slots(row: &Field) -> bool {
    matches!(row.drawn, Drawn::Strip { .. }) && !row.cells.is_empty()
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;

    use super::*;
    use crate::keybindings::FieldPage as FieldKeys;
    use crate::pages::field_page::FieldPage;
    use crate::testing::screen_reader::Screen;
    use crate::ui::app::Tracker;
    use crate::ui::keys::first_key;

    /// On a slot of the strip, Space opens the typing prompt as ENTER does.
    #[test]
    fn space_types_into_a_slot_as_enter_does() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/one_draw_stepping.yml");
        let text = std::fs::read_to_string(path).expect("the scenario's set is there");
        let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        tracker.app.show_page(Box::new(FieldPage::new(DrawsPage)));
        tracker.settle();
        let on_strip = |tracker: &Tracker| Screen::of(tracker).offers(&Keys::TYPE_SLOT);
        let most_presses = 60;
        for _ in 0..most_presses {
            if on_strip(&tracker) {
                break;
            }
            // A closed section's heading is opened, as a person opens it to reach its fields.
            let closed_heading = format!("{}+", crate::ui::drawing::SELECTED_MARK);
            let screen = Screen::of(&tracker);
            let heading = screen
                .cursor_row()
                .is_some_and(|row| row.starts_with(&closed_heading));
            tracker.press(if heading {
                first_key(&FieldKeys::ENTER)
            } else {
                llamatron_names::keys::DOWN
            });
        }
        assert!(on_strip(&tracker), "the cursor reaches the strip");
        let pages = tracker.depth();
        tracker.press(llamatron_names::keys::SPACE);
        assert_eq!(tracker.depth(), pages + 1, "Space opens the prompt");
    }
}
