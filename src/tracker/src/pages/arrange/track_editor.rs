// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's page: its name, then its settings in tabs:
//! Settings, with its routing and its notes, its MIDI CC lanes, a tab for each generator built into it, and its other
//! generators.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Track;
use llamatron_model::schema::tables::defaults::DEFAULT_TRACK_ACCENT;
use llamatron_model::schema::tables::file_format::{
    SceneSetting, Section, SongSetting, TrackSetting, CC_ROWS,
};
use llamatron_model::schema::tables::limits::{
    MAX_OCTAVE, MAX_TRANSPOSE, MAX_VELOCITY_PERCENT, MIN_OCTAVE, MIN_VELOCITY_PERCENT,
};
use llamatron_names::midi::{MAX_CC_NUMBER, MAX_VELOCITY, MIN_CC_NUMBER, MIN_VELOCITY};

use crate::dialogs::rename::ask_rename;
use crate::forms::handlers::Change;
use crate::forms::nodes::{Edit, Field, NumberField};
use crate::keybindings::{KeyClass, TrackEditor as Keys};
use crate::pages::arrange::arrange_tabs::{self, built_in_kinds, tab_label_of, BUILT_IN_IDS};
use crate::pages::arrange::holder::Holder;
use crate::pages::field_page::{Form, Node};
use crate::pages::generators::generator_home::GeneratorHome;
use crate::settings::{named_in, shown_octave};
use crate::ui::app::App;
use crate::ui::drawing::Style;
use crate::ui::page::Identity;
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::widgets::controls::from_above::{Above, FromAbove};
use crate::widgets::panels::tab_box::{Tab, TabBox, TabColumn};

const MOST_TRACK_ACCENT: i64 = 127;
const CC_FIELDS_FROM: usize = 100;
const MOST_CLIPS_LISTED: usize = 3;
use llamatron_model::schema::tables::limits::CC_LANES;
use llamatron_names::units::UNCHANGED_PERCENT;
#[cfg(test)]
use llamatron_names::words;
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, legends, marks, messages, named};

const NAME: usize = 0;
/// The fields' ids, past the built-in tabs' own.
const FIRST_OWN: usize = 10_000;

pub struct TrackEditor {
    pub name: String,
}

impl TrackEditor {
    /// The track the editor edits, or None where it is gone.
    fn track<'a>(&self, app: &'a App) -> Option<&'a Track> {
        app.document.song().get_track(&self.name)
    }

    fn settings_tab(&self, app: &App, track: &Track) -> Tab {
        let routing = routing_fields(app, track, &self.name, FIRST_OWN + 1);
        let notes = note_fields(app, track, &self.name, FIRST_OWN + 1 + routing.len());
        Tab::new(
            labels::MSG_SETTINGS_TAB,
            vec![
                TabColumn::new(Some(labels::MSG_ROUTING_HEADING), routing),
                TabColumn::new(Some(labels::MSG_NOTES_HEADING), notes),
            ],
        )
    }

    fn cc_tab(&self, track: &Track) -> Tab {
        let lanes = track
            .get_written(TrackSetting::CC)
            .and_then(Data::as_list)
            .map(<[Data]>::to_vec)
            .unwrap_or_default();
        let fields = (0..CC_ROWS.len())
            .map(|lane| {
                let number = lanes.get(lane).and_then(Data::as_i64);
                let shown = number.map_or(marks::MSG_NONE_SHOWN.to_string(), |number| {
                    number.to_string()
                });
                let field = Field::number(NumberField {
                    id: FIRST_OWN + CC_FIELDS_FROM + lane,
                    label: &named(labels::MSG_CC_LABEL, &[(fill::NUMBER, (lane + 1).into())]),
                    number,
                    lowest: Some(MIN_CC_NUMBER),
                    highest: Some(MAX_CC_NUMBER),
                    shown: Some(shown),
                    ..NumberField::default()
                })
                .with_clear(marks::MSG_NONE_SHOWN);
                cc_handled(field, &self.name, lane)
            })
            .collect();
        Tab::new(labels::MSG_CC_LANES_TAB, vec![TabColumn::new(None, fields)])
    }

    /// A built-in generator's tab, with what it says of the clips whose own built-in of its kind overrides it.
    fn built_in_tab(&self, app: &App, kind: &'static str) -> Option<Tab> {
        let place = built_in_kinds()
            .iter()
            .position(|each| *each == kind)
            .unwrap_or(0);
        let home = GeneratorHome::BuiltIn {
            holder: Holder::Track(self.name.clone()),
            kind,
            opener_crumbs: self.crumbs(app),
        };
        let mut tab = arrange_tabs::built_in_tab(app, &home, kind, BUILT_IN_IDS * (place + 1))?;
        let word = tab_label_of(kind).to_lowercase();
        let song = app.document.song();
        let mut overriding = Vec::new();
        for (index, scene) in song.scenes().iter().enumerate() {
            let Some(clip) = scene.get_clip_slot(&self.name) else {
                continue;
            };
            let on = clip
                .get_written(TrackSetting::BUILT_IN)
                .and_then(|built_ins| built_ins.get(kind))
                .and_then(|settings| settings.get(file_format::GENERATOR_ENABLED))
                .is_some_and(|value| value.is_true());
            if on {
                let name = scene.get_name().unwrap_or_else(|| {
                    named(
                        llamatron_strings::names::MSG_NEW_SCENE_NAME,
                        &[(fill::NUMBER, (index + 1).into())],
                    )
                });
                overriding.push(named(
                    messages::MSG_BUILT_IN_OVERRIDING_CLIP,
                    &[
                        (fill::SCENE, name.as_str().into()),
                        (fill::TRACK, self.name.as_str().into()),
                    ],
                ));
            }
        }
        if !overriding.is_empty() {
            let template = if overriding.len() == 1 {
                messages::MSG_BUILT_IN_OVERRIDDEN_ONCE
            } else {
                messages::MSG_BUILT_IN_OVERRIDDEN
            };
            let clips = overriding
                .iter()
                .take(MOST_CLIPS_LISTED)
                .cloned()
                .collect::<Vec<_>>()
                .join(messages::MSG_LIST_JOIN);
            tab.remarks = vec![named(
                template,
                &[
                    (fill::WORD, word.as_str().into()),
                    (fill::COUNT, overriding.len().into()),
                    (fill::CLIPS, clips.as_str().into()),
                ],
            )];
        }
        Some(tab)
    }
}

impl Identity for TrackEditor {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = Section::TRACKS;
        crate::ui::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        crate::ui::page::named_exists(app, Section::TRACKS, &self.name)
    }

    fn name(&self) -> &'static str {
        "TrackEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::ARRANGE.to_string(),
            named(
                labels::MSG_TRACK_CRUMB,
                &[(fill::NAME, self.name.as_str().into())],
            ),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::TRACKS).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, self.name.as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::FROM_ARRANGE)
    }
}

impl Form for TrackEditor {
    /// ENTER on the Name field and F2 ask for a new name, refusing an empty one or one already taken.
    fn rename(&self, app: &mut App) -> Option<()> {
        ask_rename(
            app,
            Section::TRACKS,
            &self.name,
            messages::MSG_RENAME_TRACK_PROMPT,
        );
        Some(())
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let Some(track) = self.track(app) else {
            return Vec::new();
        };
        let mut tabs = vec![self.settings_tab(app, track), self.cc_tab(track)];
        for kind in built_in_kinds() {
            tabs.extend(self.built_in_tab(app, kind));
        }
        let holder = Holder::Track(self.name.clone());
        tabs.push(arrange_tabs::generators_tab(app, &holder, self.crumbs(app)));
        vec![
            Node::Field(Box::new(Field::name(NAME, &self.name))),
            Node::TabBox(TabBox {
                label: labels::MSG_TABS_LABEL.to_string(),
                tabs,
            }),
        ]
    }

    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        vec![Text::styled(messages::MSG_TRANSPOSE_NOTE, Style::DIM)]
    }
}

/// The names of the set's instruments of a role, in the set's order.
fn instruments_of_role(app: &App, role: &str) -> Vec<String> {
    use llamatron_model::objects::setlist::Item;
    let setlist = app.document.get_setlist();
    let mut names = Vec::new();
    for (name, item) in setlist.items(Section::INSTRUMENTS) {
        let Item::Instrument(instrument) = item else {
            continue;
        };
        let held = instrument
            .get_written(file_format::InstrumentSetting::ROLE)
            .and_then(Data::as_str)
            .unwrap_or(file_format::InstrumentRole::NORMAL);
        if held == role {
            names.push(name.clone());
        }
    }
    names
}

/// The track's routing column: its instrument, its kind, which never changes, Mute and its groove, ids from the first
/// given.
fn routing_fields(app: &App, track: &Track, name: &str, first_id: usize) -> Vec<Field> {
    let song = app.document.song();
    let mut id = first_id - 1;
    let mut next = || {
        id += 1;
        id
    };
    let instrument = track
        .get_instrument_name()
        .unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
    let drum = matches!(
        track.get_written(TrackSetting::DRUM),
        Some(Data::Bool(true))
    );
    let mute = matches!(
        track.get_written(TrackSetting::MUTE),
        Some(Data::Bool(true))
    );
    let groove = match track.get_written(TrackSetting::GROOVE) {
        None | Some(Data::Null) => {
            let scenes_choose = song.scenes().iter().any(|scene| {
                scene
                    .get_written(SceneSetting::GROOVE)
                    .is_some_and(|value| !value.is_null())
            });
            if scenes_choose {
                marks::MSG_SCENE_OR_SONG_GROOVE_SHOWN.to_string()
            } else {
                let song_groove = song
                    .get_written(SongSetting::GROOVE)
                    .and_then(Data::as_str)
                    .unwrap_or(file_format::MatrixSource::NONE);
                FromAbove {
                    value: song_groove,
                    above: Above::Song,
                }
                .shown()
            }
        }
        Some(Data::Bool(false)) => marks::MSG_GROOVE_OFF_SHOWN.to_string(),
        Some(value) => value.as_str().unwrap_or("").to_string(),
    };
    let muted = name.to_string();
    let groove_cleared = if song.scenes().iter().any(|scene| {
        scene
            .get_written(SceneSetting::GROOVE)
            .is_some_and(|value| !value.is_null())
    }) {
        legends::MSG_FROM_SCENE_OR_SONG_WHAT
    } else {
        legends::MSG_FROM_SONG_WHAT
    };
    vec![
        instrument_handled(
            Field::custom(next(), labels::MSG_INSTRUMENT_LABEL, &instrument)
                .with_enter(legends::What::CHOOSE),
            name,
            track,
        ),
        // A track is a drum track or a melodic one from when it is made, and never changes.
        Field::custom(
            next(),
            labels::MSG_KIND_LABEL,
            if drum {
                labels::MSG_DRUM_TRACK_KIND
            } else {
                labels::MSG_MELODIC_TRACK_KIND
            },
        ),
        Field::toggle(next(), labels::MSG_MUTE_LABEL, mute)
            .on_press(move |app| switch_mute(app, &muted, mute)),
        groove_handled(
            Field::custom(next(), labels::MSG_GROOVE_LABEL, &groove)
                .with_adjust()
                .with_enter(legends::What::CHOOSE)
                .with_clear(groove_cleared),
            name,
        ),
    ]
}

/// The track's notes column: Transpose, its octave range, Default velocity, Accent and Velocity, ids from the first given.
fn note_fields(app: &App, track: &Track, name: &str, first_id: usize) -> Vec<Field> {
    let song = app.document.song();
    let setlist = app.document.get_setlist();
    let drum = matches!(
        track.get_written(TrackSetting::DRUM),
        Some(Data::Bool(true))
    );
    let mut id = first_id - 1;
    let mut next = || {
        id += 1;
        id
    };
    let mut transpose = transpose_field(next(), track, drum);
    if !drum {
        transpose = transpose_handled(transpose, name);
    }
    let ends = octave_ends(track);
    let accent = song.accent_of(track, setlist);
    let percent = track
        .get_written(TrackSetting::VELOCITY)
        .and_then(Data::as_i64)
        .unwrap_or(UNCHANGED_PERCENT);
    vec![
        transpose,
        octave_handled(
            octave_field(setlist, next(), OctaveSide::Lowest, ends),
            name,
            OctaveSide::Lowest,
        ),
        octave_handled(
            octave_field(setlist, next(), OctaveSide::Highest, ends),
            name,
            OctaveSide::Highest,
        ),
        whole_handled(
            default_velocity_field(app, track, next()),
            name,
            TrackSetting::DEFAULT_VELOCITY,
        ),
        whole_handled(accent_field(next(), accent), name, TrackSetting::ACCENT),
        whole_handled(
            velocity_field(next(), percent),
            name,
            TrackSetting::VELOCITY,
        ),
    ]
}

/// The track's Accent, how much louder an accented note plays.
fn accent_field(id: usize, accent: i64) -> Field {
    Field::number(NumberField {
        id,
        label: labels::MSG_ACCENT_LABEL,
        number: Some(accent),
        lowest: Some(0),
        highest: Some(MOST_TRACK_ACCENT),
        shown: Some(named(
            marks::MSG_ACCENT_SHOWN,
            &[(fill::ACCENT, accent.into())],
        )),
        ..NumberField::default()
    })
    .with_clear(&named(
        marks::MSG_ACCENT_SHOWN,
        &[(fill::ACCENT, DEFAULT_TRACK_ACCENT.into())],
    ))
}

/// The track's Velocity, a percent its notes' velocities are scaled by.
fn velocity_field(id: usize, percent: i64) -> Field {
    Field::number(NumberField {
        id,
        label: labels::MSG_VELOCITY_PERCENT_LABEL,
        number: Some(percent),
        lowest: Some(MIN_VELOCITY_PERCENT),
        highest: Some(MAX_VELOCITY_PERCENT),
        start: UNCHANGED_PERCENT,
        shown: Some(named(
            marks::MSG_PERCENT_SHOWN,
            &[(fill::PERCENT, percent.into())],
        )),
    })
    .with_clear(&named(
        marks::MSG_PERCENT_SHOWN,
        &[(fill::PERCENT, UNCHANGED_PERCENT.into())],
    ))
}

/// A track's Default velocity under an id: its own, or its instrument's where it sets none, shown as from the
/// instrument, which Bksp gives back; a track with no instrument falls back to the highest velocity.
fn default_velocity_field(app: &App, track: &Track, id: usize) -> Field {
    let song = app.document.song();
    let setlist = app.document.get_setlist();
    let velocity_above = song.default_velocity_of(track, setlist);
    let has_instrument = song.instrument_of(track, setlist).is_some();
    let velocity_shown = if track.get_default_velocity().is_some() {
        None
    } else if has_instrument {
        let instrument_velocity = velocity_above.to_string();
        let from_instrument = FromAbove {
            value: &instrument_velocity,
            above: Above::Instrument,
        };
        Some(from_instrument.shown())
    } else {
        Some(velocity_above.to_string())
    };
    let velocity_cleared = if has_instrument {
        legends::MSG_FROM_INSTRUMENT_WHAT.to_string()
    } else {
        MAX_VELOCITY.to_string()
    };
    Field::number(NumberField {
        id,
        label: labels::MSG_DEFAULT_VELOCITY_LABEL,
        number: Some(velocity_above),
        lowest: Some(MIN_VELOCITY),
        highest: Some(MAX_VELOCITY),
        start: velocity_above,
        shown: velocity_shown,
    })
    .with_clear(&velocity_cleared)
}

/// A track's Transpose: half steps up or down, shown with their sign; a drum track's notes are drums and do not move.
fn transpose_field(id: usize, track: &Track, drum: bool) -> Field {
    if drum {
        Field::custom(id, labels::MSG_TRANSPOSE_LABEL, marks::MSG_DRUM_TRACK_SHOWN)
    } else {
        let number = track
            .get_written(TrackSetting::TRANSPOSE)
            .and_then(Data::as_i64)
            .unwrap_or(0);
        let shown = if number == 0 {
            "0".to_string()
        } else {
            format!("{number:+}")
        };
        Field::number(NumberField {
            id,
            label: labels::MSG_TRANSPOSE_LABEL,
            number: Some(number),
            lowest: Some(-MAX_TRANSPOSE),
            highest: Some(MAX_TRANSPOSE),
            shown: Some(shown),
            ..NumberField::default()
        })
        .with_clear("0")
    }
}

/// The picker of the instrument a track plays, among the instruments of its role, opening on the current one.
fn instrument_asked(app: &App, role: &str, current: Option<&str>) -> Edit {
    let instruments = crate::settings::sorted_names(&instruments_of_role(app, role));
    arrange_tabs::name_asked(labels::MSG_INSTRUMENT_LABEL, instruments, current)
}

/// The role of the instruments a track can play: drum instruments for a drum track, the others for the rest.
fn instrument_role(track: &Track) -> &'static str {
    if track.is_drum() {
        file_format::InstrumentRole::PERCUSSION
    } else {
        file_format::InstrumentRole::NORMAL
    }
}

/// The track's CC numbers with one lane's number typed or cleared, left out of the file where every lane is blank.
fn cc_lanes_after(written: Option<&Data>, lane: usize, number: Option<i64>) -> Option<Data> {
    let mut lanes: Vec<Data> = written
        .and_then(Data::as_list)
        .map(<[Data]>::to_vec)
        .unwrap_or_default();
    lanes.resize(CC_LANES, Data::Null);
    lanes[lane] = number.map_or(Data::Null, Data::whole);
    lanes
        .iter()
        .any(|lane| !lane.is_null())
        .then_some(Data::List(lanes))
}

/// Write a setting of a track by its name, or take it out of the file with None.
fn write_track(app: &mut App, track: &str, setting: &str, value: Option<Data>) {
    Holder::Track(track.to_string()).write(app, setting, value);
}

/// A setting of a track by its name, as written, a null as none.
fn track_written(app: &App, track: &str, setting: &str) -> Option<Data> {
    Holder::Track(track.to_string())
        .written(app.document.song(), setting)
        .filter(|value| !value.is_null())
        .cloned()
}

/// The Instrument chosen.
fn change_instrument(app: &mut App, track: &str, change: &Change) {
    if let Change::Chosen(chosen) = change {
        write_track(
            app,
            track,
            TrackSetting::INSTRUMENT,
            Some(Data::text(chosen)),
        );
    }
}

/// Mute switched, written only while on.
fn switch_mute(app: &mut App, track: &str, muted: bool) {
    let value = (!muted).then_some(Data::Bool(true));
    write_track(app, track, TrackSetting::MUTE, value);
}

/// ENTER on the Groove: a picker of the grooves, the scene's or the song's first and off after it.
fn track_groove_asked(app: &App, track: &str) -> Edit {
    let current = track_written(app, track, TrackSetting::GROOVE);
    arrange_tabs::groove_asked(
        app,
        messages::MSG_TRACK_GROOVE_TITLE,
        marks::MSG_SCENE_OR_SONG_GROOVE_SHOWN,
        current.as_ref(),
    )
}

/// The Groove chosen in its picker or stepped through it: from above, off, then the set's grooves.
fn change_track_groove(app: &mut App, track: &str, change: &Change) {
    if let Change::Chosen(chosen) = change {
        let value = arrange_tabs::groove_answer(chosen);
        write_track(app, track, TrackSetting::GROOVE, value);
    }
}

/// Transpose typed or stepped, none taking it out.
fn change_transpose(app: &mut App, track: &str, change: &Change) {
    if let Change::Number(transpose) = change {
        let value = (*transpose != 0).then_some(Data::whole(*transpose));
        write_track(app, track, TrackSetting::TRANSPOSE, value);
    }
}

/// A whole number of the track typed or stepped, written as it is.
fn change_whole(app: &mut App, track: &str, setting: &'static str, change: &Change) {
    if let Change::Number(number) = change {
        write_track(app, track, setting, Some(Data::whole(*number)));
    }
}

/// The lowest or the highest end of a track's octaves.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OctaveSide {
    Lowest,
    Highest,
}

impl OctaveSide {
    /// The setting the end is written to.
    fn setting(self) -> &'static str {
        match self {
            OctaveSide::Lowest => TrackSetting::LOWEST_OCTAVE,
            OctaveSide::Highest => TrackSetting::HIGHEST_OCTAVE,
        }
    }

    fn label(self) -> &'static str {
        match self {
            OctaveSide::Lowest => labels::MSG_LOWEST_OCTAVE_LABEL,
            OctaveSide::Highest => labels::MSG_HIGHEST_OCTAVE_LABEL,
        }
    }

    /// The end of the octaves the end stands at unless set, which is left out of the file.
    fn default(self) -> i64 {
        match self {
            OctaveSide::Lowest => MIN_OCTAVE,
            OctaveSide::Highest => MAX_OCTAVE,
        }
    }

    /// The end as it stands, of the track's two ends.
    fn of(self, (lowest, highest): (i64, i64)) -> i64 {
        match self {
            OctaveSide::Lowest => lowest,
            OctaveSide::Highest => highest,
        }
    }

    /// The octaves the end may take, given both ends: from the end of the octaves it stands at to the other end.
    fn range(self, (lowest, highest): (i64, i64)) -> (i64, i64) {
        match self {
            OctaveSide::Lowest => (MIN_OCTAVE, highest),
            OctaveSide::Highest => (lowest, MAX_OCTAVE),
        }
    }
}

/// The track's lowest and highest octaves, each the end of the octaves where none is written.
fn octave_ends(track: &Track) -> (i64, i64) {
    let written = |end: OctaveSide| {
        let value = track.get_written(end.setting());
        value.and_then(Data::as_i64).unwrap_or(end.default())
    };
    (written(OctaveSide::Lowest), written(OctaveSide::Highest))
}

/// An end of the track's octaves as a number in the set's octave labels, stepped and typed within its range there, and
/// Bksp giving back the end of the octaves it stands at.
fn octave_field(setlist: &Setlist, id: usize, side: OctaveSide, ends: (i64, i64)) -> Field {
    let shown = |octave| shown_octave(setlist, octave);
    let (lowest, highest) = side.range(ends);
    let default = shown(side.default());
    Field::number(NumberField {
        id,
        label: side.label(),
        number: Some(shown(side.of(ends))),
        lowest: Some(shown(lowest)),
        highest: Some(shown(highest)),
        start: default,
        shown: None,
    })
    .with_enter(legends::What::EDIT)
    .with_clear(&default.to_string())
}

/// An end of the track's octaves typed or stepped, as the set's octave labels show it, written unless it is the end of
/// the octaves it stands at.
fn change_track_octave(app: &mut App, track: &str, side: OctaveSide, change: &Change) {
    let Change::Number(shown) = change else {
        return;
    };
    let octave = shown - shown_octave(app.document.get_setlist(), 0);
    let value = (octave != side.default()).then_some(Data::whole(octave));
    write_track(app, track, side.setting(), value);
}

/// An end of the track's octaves with handlers writing it and giving back its default with Bksp.
fn octave_handled(field: Field, track: &str, side: OctaveSide) -> Field {
    let changed = track.to_string();
    let cleared = track.to_string();
    field
        .on_change(move |app, change| change_track_octave(app, &changed, side, change))
        .on_clear(move |app| write_track(app, &cleared, side.setting(), None))
}

/// A whole-number field of the track with handlers writing its setting and taking it out with Bksp.
fn whole_handled(field: Field, track: &str, setting: &'static str) -> Field {
    let changed = track.to_string();
    let cleared = track.to_string();
    field
        .on_change(move |app, change| change_whole(app, &changed, setting, change))
        .on_clear(move |app| write_track(app, &cleared, setting, None))
}

/// A MIDI CC lane's number typed, stepped or cleared, the lanes left out of the file where every one is blank.
fn write_cc_lane(app: &mut App, track: &str, lane: usize, number: Option<i64>) {
    let written = track_written(app, track, TrackSetting::CC);
    let value = cc_lanes_after(written.as_ref(), lane, number);
    write_track(app, track, TrackSetting::CC, value);
}

/// The Instrument with its picker of the instruments of the track's kind and a handler writing its choice; an
/// instrument is changed, never taken away.
fn instrument_handled(field: Field, name: &str, track: &Track) -> Field {
    let role = instrument_role(track);
    let current = track.get_instrument_name();
    let changed = name.to_string();
    field
        .asks(move |app| instrument_asked(app, role, current.as_deref()))
        .on_change(move |app, change| change_instrument(app, &changed, change))
}

/// The Groove with handlers opening its picker, writing its choice or step, and taking it out with Bksp.
fn groove_handled(field: Field, track: &str) -> Field {
    let opened = track.to_string();
    let changed = track.to_string();
    let cleared = track.to_string();
    field
        .asks_and_steps(move |app| track_groove_asked(app, &opened))
        .on_change(move |app, change| change_track_groove(app, &changed, change))
        .on_clear(move |app| write_track(app, &cleared, TrackSetting::GROOVE, None))
}

/// Transpose with handlers writing it and taking it out with Bksp.
fn transpose_handled(field: Field, track: &str) -> Field {
    let changed = track.to_string();
    let cleared = track.to_string();
    field
        .on_change(move |app, change| change_transpose(app, &changed, change))
        .on_clear(move |app| write_track(app, &cleared, TrackSetting::TRANSPOSE, None))
}

/// A MIDI CC lane with handlers writing its number and blanking it with Bksp.
fn cc_handled(field: Field, track: &str, lane: usize) -> Field {
    let changed = track.to_string();
    let cleared = track.to_string();
    field
        .on_change(move |app, change| change_cc_lane(app, &changed, lane, change))
        .on_clear(move |app| write_cc_lane(app, &cleared, lane, None))
}

/// A MIDI CC lane's number typed or stepped.
fn change_cc_lane(app: &mut App, track: &str, lane: usize, change: &Change) {
    if let Change::Number(number) = change {
        write_cc_lane(app, track, lane, Some(*number));
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;
    use llamatron_names::keys;

    use super::*;
    use crate::keybindings::{FieldPage as FieldKeys, PromptDialog as PromptKeys};
    use crate::pages::field_page::FieldPage;
    use crate::pages::set::grooves_page::groove_names;
    use crate::testing::screen_reader::Screen;
    use crate::testing::screen_reader::{
        move_cursor_to, move_down_to, move_right_to, press_until_shown,
    };
    use crate::ui::app::Tracker;
    use crate::ui::keys::first_key;

    /// A song of two tracks, bass and lead, and one scene.
    const TWO_TRACK_SET: &str =
        include_str!("../../../../../src/tracker/tests/data/two_track_set.yml");

    /// The tracker on the track editor of the bass track.
    fn on_the_bass_track() -> Tracker {
        let setlist = Setlist::read_text(TWO_TRACK_SET).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        tracker.app.show_page(Box::new(FieldPage::new(TrackEditor {
            name: file_format::Row::BASS.to_string(),
        })));
        tracker.settle();
        tracker
    }

    /// On the track page, `[` and `]` step the Groove through its picker's choices: from above, off, then the set's
    /// grooves by name, stopping at the first.
    #[test]
    fn groove_steps_through_from_above_off_and_the_grooves() {
        let mut tracker = on_the_bass_track();
        let label = labels::MSG_GROOVE_LABEL;
        let groove = |tracker: &Tracker| {
            track_written(&tracker.app, file_format::Row::BASS, TrackSetting::GROOVE)
        };
        let shows = |tracker: &Tracker, value: &str| {
            let shown = Screen::of(tracker).value_at_cursor(label);
            shown.is_some_and(|shown| shown.starts_with(value))
        };
        let first_groove = crate::settings::sorted_names(&groove_names(&tracker.app))[0].clone();
        assert!(move_cursor_to(&mut tracker, &[label]));
        tracker.press(first_key(&FieldKeys::LESS));
        assert_eq!(groove(&tracker), None, "from above is the first choice");
        tracker.press(first_key(&FieldKeys::MORE));
        assert_eq!(groove(&tracker), Some(Data::Bool(false)));
        assert!(shows(&tracker, marks::MSG_GROOVE_OFF_SHOWN));
        tracker.press(first_key(&FieldKeys::MORE));
        assert_eq!(groove(&tracker), Some(Data::text(&first_groove)));
        assert!(shows(&tracker, &first_groove));
        tracker.press(first_key(&FieldKeys::LESS));
        tracker.press(first_key(&FieldKeys::LESS));
        assert_eq!(groove(&tracker), None);
    }

    /// Type a new name into the rename prompt over the old one, and press ENTER.
    fn type_name(tracker: &mut Tracker, old: &str, new: &str) {
        for _ in old.chars() {
            tracker.press(first_key(&PromptKeys::ERASE));
        }
        for character in new.chars() {
            tracker.press(&character.to_string());
        }
        tracker.press(first_key(&PromptKeys::DONE));
    }

    /// The offsets the bass track's built-in arpeggiator holds, as written.
    fn bass_arp_offsets(tracker: &Tracker) -> Option<Data> {
        let song = tracker.app.document.song();
        let track = song.get_track(file_format::Row::BASS)?;
        let built_ins = track.get_written(TrackSetting::BUILT_IN)?;
        built_ins.get(words::ARP)?.get(words::OFFSETS).cloned()
    }

    /// On the track page's Arp tab, ENTER on Offsets opens the offsets editor over the track's own arpeggiator, titled
    /// by the track, and `]` there raises the first step's offset on the track.
    #[test]
    fn enter_on_a_built_in_arps_offsets_edits_the_tracks_own_arpeggiator() {
        let mut tracker = on_the_bass_track();
        let label = labels::MSG_OFFSETS_LABEL;
        // The Arp tab is the one showing its Octave jump; its box is cut to the page, Offsets below its last row.
        assert!(move_cursor_to(&mut tracker, &[labels::MSG_KIND_LABEL]));
        let arp_tab = labels::MSG_OCTAVE_JUMP_LABEL;
        assert!(press_until_shown(&mut tracker, keys::PAGEDOWN, arp_tab));
        assert!(move_down_to(&mut tracker, label));
        tracker.press(first_key(&FieldKeys::ENTER));
        let owner = named(
            labels::MSG_TRACK_CAPTION_NAME,
            &[(fill::NAME, file_format::Row::BASS.into())],
        );
        let title = named(
            labels::MSG_EDITING_BUILT_IN_CAPTION,
            &[
                (
                    fill::KIND,
                    file_format::FileLayout::TRACK.to_uppercase().into(),
                ),
                (fill::NAME, owner.as_str().into()),
                (fill::WHAT, words::ARPEGGIATOR.to_uppercase().into()),
            ],
        );
        assert!(Screen::of(&tracker).shows(&title), "{title}");
        let unmoved = Data::whole(0);
        let first = |tracker: &Tracker| {
            let offsets = bass_arp_offsets(tracker)?;
            offsets.as_list()?.first().cloned()
        };
        assert_eq!(first(&tracker), Some(unmoved));
        tracker.press(first_key(&crate::keybindings::OffsetsEditor::MORE));
        assert_eq!(first(&tracker), Some(Data::whole(1)));
    }

    /// On the track editor's Lowest octave, ENTER asks for the octave and the octave typed is the field's value; Bksp
    /// gives back the lowest octave.
    #[test]
    fn enter_on_lowest_octave_asks_for_it_and_bksp_gives_back_the_lowest() {
        let mut tracker = on_the_bass_track();
        let label = labels::MSG_LOWEST_OCTAVE_LABEL;
        assert!(move_cursor_to(&mut tracker, &[labels::MSG_KIND_LABEL]));
        assert!(move_right_to(&mut tracker, label));
        let value = |tracker: &Tracker| Screen::of(tracker).value_at_cursor(label);
        let before = value(&tracker).expect("the cursor is on Lowest octave");
        tracker.press(first_key(&FieldKeys::ENTER));
        assert_eq!(Screen::of(&tracker).dialog_title().as_deref(), Some(label));
        let typed = "1";
        type_name(&mut tracker, &before, typed);
        assert_eq!(value(&tracker).as_deref(), Some(typed));
        tracker.press(first_key(&FieldKeys::CLEAR));
        assert_eq!(value(&tracker), Some(before));
    }

    /// On the track editor, `[` and `]` step an end of the octaves and stop at the end of the octaves and at the other
    /// end: Highest octave stays at the top, steps down one, and Lowest octave steps up no further than it.
    #[test]
    fn octave_ends_step_and_stop_at_the_octaves_and_each_other() {
        let mut tracker = on_the_bass_track();
        let end = |tracker: &Tracker, side: OctaveSide| {
            let written = track_written(&tracker.app, file_format::Row::BASS, side.setting());
            written.and_then(|value| value.as_i64())
        };
        assert!(move_cursor_to(&mut tracker, &[labels::MSG_KIND_LABEL]));
        assert!(move_right_to(&mut tracker, labels::MSG_LOWEST_OCTAVE_LABEL));
        assert!(move_down_to(&mut tracker, labels::MSG_HIGHEST_OCTAVE_LABEL));
        tracker.press(first_key(&FieldKeys::MORE));
        assert_eq!(
            end(&tracker, OctaveSide::Highest),
            None,
            "the top is its default"
        );
        tracker.press(first_key(&FieldKeys::LESS));
        let highest = MAX_OCTAVE - 1;
        assert_eq!(end(&tracker, OctaveSide::Highest), Some(highest));
        // Lowest octave stands just above Highest octave, in the same column.
        tracker.press(keys::UP);
        assert!(Screen::of(&tracker).cursor_on(labels::MSG_LOWEST_OCTAVE_LABEL));
        for _ in MIN_OCTAVE..=MAX_OCTAVE {
            tracker.press(first_key(&FieldKeys::MORE));
        }
        assert_eq!(end(&tracker, OctaveSide::Lowest), Some(highest));
    }

    fn track_names(tracker: &Tracker) -> Vec<String> {
        tracker
            .app
            .document
            .song()
            .tracks()
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// The track editor renames its track: F2 refuses a name another track has, and ENTER on the Name field asks for a
    /// new name and renames the track, the page following it.
    #[test]
    fn the_track_editor_renames_its_track() {
        let mut tracker = on_the_bass_track();
        tracker.press(keys::F2);
        type_name(&mut tracker, file_format::Row::BASS, words::LEAD);
        assert_eq!(
            track_names(&tracker),
            vec![file_format::Row::BASS, words::LEAD],
            "a taken name is refused"
        );
        assert!(
            tracker
                .screen_drawn()
                .map
                .place()
                .ends_with(labels::MSG_NAME_LABEL),
            "the cursor on Name"
        );
        tracker.press(first_key(&FieldKeys::ENTER));
        assert_eq!(tracker.top().name(), "PromptDialog");
        type_name(&mut tracker, file_format::Row::BASS, SongSetting::GROOVE);
        assert_eq!(
            track_names(&tracker),
            vec![SongSetting::GROOVE, words::LEAD]
        );
        assert!(
            tracker
                .top_page()
                .map(|page| page.crumbs(&tracker.app))
                .unwrap_or_default()
                .iter()
                .any(|crumb| crumb.contains(SongSetting::GROOVE)),
            "the page follows the rename"
        );
    }
}
