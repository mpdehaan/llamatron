// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument written as data: its engine and type, and each of its parts with its rows as the Instrument page's own
//! tabs give them, how the part is drawn, and the points of each of its pictures.

use llamatron_core::data::Data;
use llamatron_core::editing::control::{ControlKind, Growth};
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::addresses::TrackRef;
use llamatron_model::fields::shown_numbers::whole_part;
use llamatron_model::fields::shown_rows::shown_row;
use llamatron_model::objects::choices::sound_engine::SOUND_ENGINE_NAMES;
use llamatron_model::objects::instrument::preset_choice::PresetChoice;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::SOUND_ENGINE;
use llamatron_model::objects::setlist::shown::named_in;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::page_tab::{PageBlock, PageColumn, PageRow, PageTab};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::{spec, tabs};
use llamatron_synthesis::instrument_spec::{MIXER, PAN, WAY_OUT_PICTURE_PLAN};
use llamatron_synthesis::pictures::{HeadedPicture, PictureAxis, PicturePlan};
use llamatron_synthesis::synth::matrix;
use llamatron_synthesis::synth::sound::drawn_part::{DrawnAt, DrawnPart};
use llamatron_synthesis::synth::sound::settings::VOLUME;
use llamatron_synthesis::synth::sound::{SynthSound, ENVELOPE_PARTS};

use crate::constants::pictures as keys;
use crate::text::{MSG_EMPTY_BLOCK_NOT_DRAWN, MSG_WAY_OUT_PART};

/// The tabs that show one part each, with the part.
const PART_TABS: [(TabName, &str); 3] = [
    (tabs::OSCILLATORS, spec::OSCILLATORS),
    (tabs::FILTER, SoundWords::FILTER),
    (tabs::AMP, spec::AMP),
];
/// The tabs that show a block for each item of a list, with the list.
const LIST_TABS: [(TabName, &str); 2] = [(tabs::FX, spec::EFFECTS), (tabs::MODULATORS, spec::LFOS)];

/// How many digits of a point's numbers are written.
const WRITTEN_DIGITS: usize = 5;

/// Rows that the page shows together, under their heading where they have one.
struct RowGroup {
    heading: Option<String>,
    rows: Vec<PageRow>,
}

/// A part to write: its name, the tab that shows it, its rows, and how it is drawn.
struct InstrumentPart {
    name: String,
    tab: String,
    groups: Vec<RowGroup>,
    drawing: PartDrawing,
}

/// How a part is drawn: as a part of the sound, or by a plan alone.
enum PartDrawing {
    Part(DrawnPart),
    Plan(PicturePlan),
}

/// An instrument's tabs, read from its set, and the sound that its pictures are worked out from.
pub(super) struct InstrumentWriter<'s> {
    scope: ReadScope<'s>,
    sound: SynthSound,
    at: DrawnAt,
}

impl RowGroup {
    fn new(heading: Option<String>, rows: Vec<PageRow>) -> RowGroup {
        RowGroup { heading, rows }
    }

    fn of_column(column: PageColumn) -> RowGroup {
        RowGroup::new(column.heading, column.rows)
    }
}

impl PartDrawing {
    fn plan(&self) -> PicturePlan {
        match self {
            PartDrawing::Part(part) => part.plan(),
            PartDrawing::Plan(plan) => *plan,
        }
    }

    /// Whether a setting moves one of the part's pictures.
    fn is_moved_by(&self, setting: SettingId) -> bool {
        matches!(self, PartDrawing::Part(part) if part.is_moved_by(setting))
    }

    /// An empty block, or a part of a sound.
    fn of_block(part: Option<DrawnPart>) -> PartDrawing {
        part.map_or(
            PartDrawing::Plan(PicturePlan::Nothing(MSG_EMPTY_BLOCK_NOT_DRAWN)),
            PartDrawing::Part,
        )
    }
}

/// The instrument of a track as data; none for a track that the song does not have.
pub(super) fn instrument_data(
    scope: ReadScope<'_>,
    track: TrackRef,
    preset: Option<&str>,
    at: DrawnAt,
) -> Option<Data> {
    let object = PageObject::Instrument(track);
    let instrument = scope.setlist().instrument(&object.instrument_key(scope)?)?;
    let engine = instrument.get(&SOUND_ENGINE);
    let sound = Sound::of(instrument).synth().clone();
    let kind = instrument
        .is_built_in()
        .then(|| sound.part_type(spec::OSCILLATORS));
    let shown_tabs = object.instrument_tabs(scope, &PresetChoice::default());
    let writer = InstrumentWriter { scope, sound, at };
    let way_out = way_out_part(&shown_tabs);
    let every_part = shown_tabs
        .into_iter()
        .flat_map(|tab| writer.parts_of(tab, engine.picture_plan()));
    let parts = every_part
        .chain(way_out)
        .map(|part| writer.part_data(&part))
        .collect();
    Some(Data::map_of(vec![
        (
            keys::INSTRUMENT,
            Data::text(&scope.song().track_name(track.id)),
        ),
        (
            keys::ENGINE,
            Data::text(&named_in(SOUND_ENGINE_NAMES, engine.word())),
        ),
        (keys::TYPE, text_or_null(kind.as_deref())),
        (keys::PRESET, text_or_null(preset)),
        (keys::RATE, Data::Float(at.rate)),
        (keys::TEMPO, Data::Float(at.tempo)),
        (keys::PARTS, Data::List(parts)),
    ]))
}

fn text_or_null(text: Option<&str>) -> Data {
    text.map_or(Data::Null, Data::text)
}

/// The instrument's way out: its Volume, its Pan and its submixer, wherever its tabs show them; none for an instrument
/// that shows none of them.
fn way_out_part(tabs: &[PageTab]) -> Option<InstrumentPart> {
    let is_way_out = |row: &&PageRow| {
        let settings = [VOLUME.id(), PAN.id(), MIXER.id()];
        matches!(row, PageRow::Setting { setting, .. } if settings.contains(setting))
    };
    let placed = tabs
        .iter()
        .flat_map(PageTab::placed_rows)
        .map(|placed| placed.row);
    let rows: Vec<PageRow> = placed.filter(is_way_out).cloned().collect();
    (!rows.is_empty()).then(|| InstrumentPart {
        name: MSG_WAY_OUT_PART.to_string(),
        tab: String::new(),
        groups: vec![RowGroup::new(None, rows)],
        drawing: PartDrawing::Plan(WAY_OUT_PICTURE_PLAN),
    })
}

impl InstrumentWriter<'_> {
    /// The parts that a tab shows: one, or one for each of its columns or its blocks; a tab of no part of the sound is
    /// the engine's own.
    fn parts_of(&self, tab: PageTab, engine: PicturePlan) -> Vec<InstrumentPart> {
        let label = tab.name.label();
        let in_table = |table: &[(TabName, &'static str)]| {
            table
                .iter()
                .find(|(name, _)| *name == tab.name)
                .map(|(_, part)| *part)
        };
        if let Some(list) = in_table(&LIST_TABS) {
            return self.list_parts(tab, list);
        }
        if tab.name == tabs::ENVELOPES {
            return self.envelope_parts(tab);
        }
        let drawing = match in_table(&PART_TABS).and_then(|part| self.sound.drawn_part(part)) {
            Some(part) => PartDrawing::Part(part),
            None if tab.name == tabs::MATRIX => PartDrawing::Plan(matrix::PICTURE_PLAN),
            None => PartDrawing::Plan(engine),
        };
        let mut parts = vec![InstrumentPart {
            name: label.clone(),
            tab: label.clone(),
            groups: tab_groups(&tab),
            drawing,
        }];
        let voices = tab.items.map_or_else(Vec::new, |items| items.items);
        parts.extend(voices.into_iter().enumerate().filter_map(|(place, voice)| {
            Some(InstrumentPart {
                name: voice.name,
                tab: label.clone(),
                groups: voice.columns.into_iter().map(RowGroup::of_column).collect(),
                drawing: PartDrawing::Part(self.sound.drawn_kit_voice(place + 1)?),
            })
        }));
        parts
    }

    /// A part for each block of a tab, under the block's own heading or else its first row's label.
    fn list_parts(&self, tab: PageTab, list: &str) -> Vec<InstrumentPart> {
        let label = tab.name.label();
        let part = |(place, block): (usize, PageBlock)| {
            let first_label = block.head.iter().find_map(|row| self.shown_label(row));
            let mut groups = vec![RowGroup::new(None, block.head)];
            groups.extend(block.columns.into_iter().map(RowGroup::of_column));
            groups.push(RowGroup::new(None, block.foot));
            InstrumentPart {
                name: block
                    .heading
                    .or(first_label)
                    .unwrap_or_else(|| label.clone()),
                tab: label.clone(),
                groups,
                drawing: PartDrawing::of_block(self.sound.drawn_item(list, place + 1)),
            }
        };
        tab.blocks.into_iter().enumerate().map(part).collect()
    }

    /// A part for each of the envelopes' columns.
    fn envelope_parts(&self, tab: PageTab) -> Vec<InstrumentPart> {
        let label = tab.name.label();
        let part = |(column, envelope): (PageColumn, &str)| InstrumentPart {
            name: column.heading.clone().unwrap_or_default(),
            tab: label.clone(),
            groups: vec![RowGroup::new(None, column.rows)],
            drawing: PartDrawing::of_block(self.sound.drawn_part(envelope)),
        };
        tab.columns
            .into_iter()
            .zip(ENVELOPE_PARTS)
            .map(part)
            .collect()
    }

    fn part_data(&self, part: &InstrumentPart) -> Data {
        let plan = part.drawing.plan();
        let (drawn, reason) = match plan {
            PicturePlan::Pictures(_) => (keys::PICTURES, None),
            PicturePlan::Values(reason) => (keys::VALUES, Some(reason)),
            PicturePlan::Nothing(reason) => (keys::NOTHING, Some(reason)),
        };
        let pictures = match &part.drawing {
            PartDrawing::Part(drawn) => drawn.pictures(self.at),
            PartDrawing::Plan(_) => Vec::new(),
        };
        let groups = part
            .groups
            .iter()
            .filter_map(|group| self.group_data(group, &part.drawing));
        Data::map_of(vec![
            (keys::NAME, Data::text(&part.name)),
            (keys::TAB, Data::text(&part.tab)),
            (keys::DRAWN, Data::text(drawn)),
            (keys::REASON, text_or_null(reason)),
            (keys::GROUPS, Data::List(groups.collect())),
            (
                keys::PICTURES,
                Data::List(pictures.iter().map(picture_data).collect()),
            ),
        ])
    }

    /// A group with the rows that show as the instrument is; none where none of them does.
    fn group_data(&self, group: &RowGroup, drawing: &PartDrawing) -> Option<Data> {
        let rows: Vec<Data> = group
            .rows
            .iter()
            .filter_map(|row| self.row_data(row, drawing))
            .collect();
        (!rows.is_empty()).then(|| {
            Data::map_of(vec![
                (keys::HEADING, text_or_null(group.heading.as_deref())),
                (keys::ROWS, Data::List(rows)),
            ])
        })
    }

    /// A row as the page shows it; none for a row that does not show.
    fn row_data(&self, row: &PageRow, drawing: &PartDrawing) -> Option<Data> {
        match row {
            PageRow::Setting { rows, setting } => {
                let resolved = rows
                    .row(self.scope, *setting)
                    .filter(|row| row.is_visible)?;
                let label = rows.labels(&resolved).shown;
                Some(self.setting_data(&label, &resolved, drawing.is_moved_by(*setting)))
            }
            PageRow::Fixed { label, text } => Some(Data::map_of(vec![
                (keys::LABEL, Data::text(label)),
                (keys::VALUE, Data::text(text)),
            ])),
            PageRow::Heading(heading) => {
                Some(Data::map_of(vec![(keys::HEADING, Data::text(heading))]))
            }
        }
    }

    /// The label that the page shows a setting's row with; none for a row that is no setting's.
    fn shown_label(&self, row: &PageRow) -> Option<String> {
        let PageRow::Setting { rows, setting } = row else {
            return None;
        };
        Some(rows.labels(&rows.row(self.scope, *setting)?).shown)
    }

    fn setting_data(&self, label: &str, row: &ResolvedRow, moves_picture: bool) -> Data {
        let whole = |number: i64| Data::Whole(number.into());
        let limits = |(low, high): (i64, i64)| Data::List(vec![whole(low), whole(high)]);
        let (place, range) = match row.choice_place() {
            Some((place, ends)) => (Some(place), Some(ends)),
            None => (whole_part(row.played()), row.range),
        };
        let choices = row
            .choices
            .iter()
            .flatten()
            .map(|choice| Data::text(&choice.label));
        let is_on = (row.control == ControlKind::Toggle).then(|| Data::Bool(row.is_on()));
        Data::map_of(vec![
            (keys::LABEL, Data::text(label)),
            (
                keys::VALUE,
                Data::text(&shown_row(row, self.scope.setlist()).text),
            ),
            (keys::IS_ON, is_on.unwrap_or(Data::Null)),
            (keys::IS_GAUGE, Data::Bool(row.gauge().is_some())),
            (keys::PLACE, place.map_or(Data::Null, whole)),
            (keys::LIMITS, range.map_or(Data::Null, limits)),
            (keys::CHOICES, Data::List(choices.collect())),
            (keys::MOVES_PICTURE, Data::Bool(moves_picture)),
        ])
    }
}

/// The rows of a tab in their groups: those over its columns, each column's, and each line of its table.
fn tab_groups(tab: &PageTab) -> Vec<RowGroup> {
    let mut groups = vec![RowGroup::new(None, tab.top.clone())];
    groups.extend(tab.columns.iter().cloned().map(RowGroup::of_column));
    let lines = tab.table.iter().flat_map(|table| &table.rows);
    groups.extend(lines.map(|line| {
        RowGroup::new(
            Some(line.label.clone()),
            line.cells.iter().flatten().cloned().collect(),
        )
    }));
    groups
}

fn picture_data(headed: &HeadedPicture) -> Data {
    let HeadedPicture {
        heading,
        source,
        picture,
    } = headed;
    let point = |(across, up): &(f64, f64)| Data::List(vec![number(*across), number(*up)]);
    let curves = picture.curves.iter().map(|curve| {
        Data::map_of(vec![
            (keys::LABEL, Data::text(&curve.label)),
            (keys::DRAWN_AS, Data::text(curve.marks.word())),
            (
                keys::POINTS,
                Data::List(curve.points.iter().map(point).collect()),
            ),
        ])
    });
    Data::map_of(vec![
        (keys::HEADING, Data::text(heading)),
        (keys::SOURCE, Data::text(source.word())),
        (keys::ACROSS, axis_data(&picture.across)),
        (keys::UP, axis_data(&picture.up)),
        (keys::CURVES, Data::List(curves.collect())),
    ])
}

fn axis_data(axis: &PictureAxis) -> Data {
    let growth = match axis.growth {
        Growth::Even => keys::EVEN,
        Growth::Logarithmic => keys::LOGARITHMIC,
    };
    Data::map_of(vec![
        (keys::HEADING, Data::text(axis.heading)),
        (keys::UNIT, Data::text(axis.unit.word())),
        (keys::LOW, number(axis.low)),
        (keys::HIGH, number(axis.high)),
        (keys::GROWTH, Data::text(growth)),
    ])
}

/// A number of a picture, to the few digits that a drawing can show.
fn number(value: f64) -> Data {
    let written = format!("{value:.0$e}", WRITTEN_DIGITS - 1);
    Data::Float(written.parse().unwrap_or(value))
}
