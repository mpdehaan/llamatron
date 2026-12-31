// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument written as data: its engine and type, and each of its parts with its rows as the tab of its tile on a
//! track's page gives them, how the part is drawn, and the points of each of its pictures.

use std::collections::BTreeMap;

use llamatron_core::data::Data;
use llamatron_core::editing::control::{ControlKind, Growth};
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_drawing::part_picture_request::synth_parts;
use llamatron_math::Rational;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::addresses::TrackRef;
use llamatron_model::fields::shown_numbers::whole_part;
use llamatron_model::fields::shown_rows::shown_row;
use llamatron_model::objects::choices::sound_engine::SOUND_ENGINE_NAMES;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::SOUND_ENGINE;
use llamatron_model::objects::setlist::shown::named_in;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::page_tab::{PageColumn, PageRow, PageTab};
use llamatron_model::pages::part_tiles::{MATRIX_PART, OUTPUT_PART};
use llamatron_strings::labels::MSG_NAME_LABEL;
use llamatron_strings::synths::MSG_ENGINE_LABEL;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::instrument_spec::OUTPUT_PICTURE_PLAN;
use llamatron_synthesis::pictures::figure::{BlockShade, Figure};
use llamatron_synthesis::pictures::{DrawnAt, HeadedPicture, PictureAxis, PicturePlan};
use llamatron_synthesis::synth::matrix;
use llamatron_synthesis::synth::sound::drawn_part::DrawnPart;

use crate::constants::pictures as keys;
use crate::text::MSG_EMPTY_BLOCK_NOT_DRAWN;

/// How many digits of a point's numbers are written.
const WRITTEN_DIGITS: usize = 5;

/// Rows that the page shows together, under their heading where they have one.
struct RowGroup {
    heading: Option<String>,
    rows: Vec<PageRow>,
}

/// A part to write: its name, its rows, and how it is drawn.
struct InstrumentPart<'w> {
    name: String,
    groups: Vec<RowGroup>,
    drawing: WrittenDrawing<'w>,
}

/// How a part is drawn: as the parts of the sound that its tile shows, such as the oscillators with their glide, or by
/// a plan alone.
enum WrittenDrawing<'w> {
    Parts(&'w [DrawnPart]),
    Plan(PicturePlan),
}

/// Reads an instrument's tabs from its set, with the parts of its sound as they are drawn, by their keys.
pub(super) struct InstrumentWriter<'s> {
    scope: ReadScope<'s>,
    engine: PicturePlan,
    drawn: BTreeMap<String, Vec<DrawnPart>>,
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

impl WrittenDrawing<'_> {
    fn plan(&self) -> PicturePlan {
        match self {
            WrittenDrawing::Parts(parts) => parts[0].plan(),
            WrittenDrawing::Plan(plan) => *plan,
        }
    }

    fn pictures(&self, at: DrawnAt) -> Vec<HeadedPicture> {
        match self {
            WrittenDrawing::Parts(parts) => {
                parts.iter().flat_map(|part| part.pictures(at)).collect()
            }
            WrittenDrawing::Plan(_) => Vec::new(),
        }
    }

    fn figure(&self) -> Option<Figure> {
        match self {
            WrittenDrawing::Parts(parts) => parts[0].figure(),
            WrittenDrawing::Plan(_) => None,
        }
    }

    /// Whether a setting moves one of the part's pictures.
    fn is_moved_by(&self, setting: SettingId) -> bool {
        matches!(self, WrittenDrawing::Parts(parts) if parts.iter().any(|part| part.is_moved_by(setting)))
    }
}

/// The instrument of a track as data; none for a track that the song does not have.
pub(super) fn instrument_data(
    scope: ReadScope<'_>,
    track: TrackRef,
    preset: Option<&str>,
    at: DrawnAt,
) -> Option<Data> {
    let object = PageObject::track(track.id);
    let song = scope.song_name();
    let owner = InstrumentOwner {
        song,
        track: track.id,
    };
    let instrument = scope.setlist().instrument(&owner.key())?;
    let engine = instrument.get(&SOUND_ENGINE);
    let sound = Sound::of(instrument).synth().clone();
    let kind = instrument
        .is_built_in()
        .then(|| sound.part_type(spec::OSCILLATORS));
    let mut drawn: BTreeMap<String, Vec<DrawnPart>> = BTreeMap::new();
    for (place, part) in synth_parts(&sound) {
        drawn.entry(place.key()).or_default().push(part);
    }
    let writer = InstrumentWriter {
        scope,
        engine: engine.picture_plan(),
        drawn,
        at,
    };
    let shown_tabs = Page::of(&object).tabs(&object, scope);
    let above_tiles = shown_tabs.first().map(|tab| writer.part_above_tiles(tab));
    let parts = above_tiles
        .into_iter()
        .chain(shown_tabs.iter().map(|tab| writer.part_of(tab)))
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

impl InstrumentWriter<'_> {
    /// The rows above the tiles, which a tab repeats: the engine's own.
    fn part_above_tiles(&self, tab: &PageTab) -> InstrumentPart<'_> {
        InstrumentPart {
            name: MSG_ENGINE_LABEL.to_string(),
            groups: vec![RowGroup::new(None, tab.above_tabs.clone())],
            drawing: WrittenDrawing::Plan(self.engine),
        }
    }

    /// The part that a tab shows.
    fn part_of(&self, tab: &PageTab) -> InstrumentPart<'_> {
        InstrumentPart {
            name: tab.shown_title(),
            groups: tab_groups(tab),
            drawing: self.drawing_of(tab),
        }
    }

    /// How the part of a tab's tile is drawn: a part of the sound, an empty block, the Mod Matrix or the output; the
    /// engine's own way where the tab's tile is of no part, or it has none.
    fn drawing_of(&self, tab: &PageTab) -> WrittenDrawing<'_> {
        let key = tab.tile.as_ref().and_then(|tile| tile.part.as_deref());
        if let Some(parts) = key.and_then(|key| self.drawn.get(key)) {
            return WrittenDrawing::Parts(parts);
        }
        WrittenDrawing::Plan(match key {
            Some(MATRIX_PART) => matrix::PICTURE_PLAN,
            Some(OUTPUT_PART) => OUTPUT_PICTURE_PLAN,
            Some(_) => PicturePlan::Nothing(MSG_EMPTY_BLOCK_NOT_DRAWN),
            None => self.engine,
        })
    }

    fn part_data(&self, part: &InstrumentPart<'_>) -> Data {
        let plan = part.drawing.plan();
        let (drawn, reason) = match plan {
            PicturePlan::Pictures(_) => (keys::PICTURES, None),
            PicturePlan::Figure(_) => (keys::FIGURE, None),
            PicturePlan::Flows => (keys::FLOWS, None),
            PicturePlan::Spectrum => (keys::SPECTRUM, None),
            PicturePlan::Values(reason) => (keys::VALUES, Some(reason)),
            PicturePlan::Nothing(reason) => (keys::NOTHING, Some(reason)),
        };
        let pictures = part.drawing.pictures(self.at);
        let figure = part.drawing.figure();
        let groups = part
            .groups
            .iter()
            .filter_map(|group| self.group_data(group, &part.drawing));
        Data::map_of(vec![
            (keys::NAME, Data::text(&part.name)),
            (keys::DRAWN, Data::text(drawn)),
            (keys::REASON, text_or_null(reason)),
            (keys::GROUPS, Data::List(groups.collect())),
            (
                keys::PICTURES,
                Data::List(pictures.iter().map(picture_data).collect()),
            ),
            (
                keys::FIGURE,
                figure.as_ref().map_or(Data::Null, figure_data),
            ),
        ])
    }

    /// A group with the rows that show as the instrument is; none where none of them does.
    fn group_data(&self, group: &RowGroup, drawing: &WrittenDrawing<'_>) -> Option<Data> {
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
    fn row_data(&self, row: &PageRow, drawing: &WrittenDrawing<'_>) -> Option<Data> {
        match row {
            PageRow::Setting { rows, setting } => {
                let resolved = rows
                    .row(self.scope, *setting)
                    .filter(|row| row.is_visible)?;
                let label = rows.labels(&resolved).shown;
                Some(self.setting_data(&label, &resolved, drawing.is_moved_by(*setting)))
            }
            PageRow::Name(name) => Some(Data::map_of(vec![
                (keys::LABEL, Data::text(MSG_NAME_LABEL)),
                (keys::VALUE, Data::text(name)),
            ])),
            PageRow::Fixed { label, text } => Some(Data::map_of(vec![
                (keys::LABEL, Data::text(label)),
                (keys::VALUE, Data::text(text)),
            ])),
            PageRow::Heading(heading) => {
                Some(Data::map_of(vec![(keys::HEADING, Data::text(heading))]))
            }
            PageRow::Button { command, .. } => {
                let title = command
                    .definition()
                    .map_or("", |definition| definition.text);
                Some(Data::map_of(vec![(keys::BUTTON, Data::text(title))]))
            }
            // The level moves with the sound.
            PageRow::InputLevel { .. } => None,
        }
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
            (keys::VALUE, Data::text(&shown_row(row).text.whole())),
            (keys::IS_ON, is_on.unwrap_or(Data::Null)),
            (keys::IS_GAUGE, Data::Bool(row.gauge().is_some())),
            (keys::PLACE, place.map_or(Data::Null, whole)),
            (keys::LIMITS, range.map_or(Data::Null, limits)),
            (keys::CHOICES, Data::List(choices.collect())),
            (keys::MOVES_PICTURE, Data::Bool(moves_picture)),
        ])
    }
}

/// A figure's rows of blocks from the top, each block's shade a digit from 0, the ground, to 3, the darkest.
fn figure_data(figure: &Figure) -> Data {
    let row = |shades: &Vec<BlockShade>| {
        let digits: String = shades
            .iter()
            .map(|shade| (*shade as u8).to_string())
            .collect();
        Data::text(&digits)
    };
    Data::List(figure.blocks.iter().map(row).collect())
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
        ..
    } = headed;
    let point = |(across, up): &(f64, f64)| Data::List(vec![number(*across), number(*up)]);
    let curves = picture.curves.iter().map(|curve| {
        Data::map_of(vec![
            (keys::LABEL, Data::text(curve.label)),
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
    Data::Float(Rational::parse(&written).map_or(value, |number| number.to_float()))
}
