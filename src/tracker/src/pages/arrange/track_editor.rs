// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's page: its name, then its settings in tabs:
//! Settings, with its routing and its notes, its MIDI CC lanes, a tab for each generator built into it, and its other
//! generators.

use llamatron_model::file::data::Data;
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
use crate::forms::nodes::{Edit, Field, NumberField};
use crate::keybindings::{KeyClass, TrackEditor as Keys};
use crate::pages::arrange::arrange_tabs::{self, built_in_kinds, tab_label_of, BUILT_IN_IDS};
use crate::pages::field_page::{Form, Node};
use crate::pages::generators::generator_list_page::GeneratorListPage;
use crate::pages::generators::generator_list_page::Holder;
use crate::pages::list_page::ListPage;
use crate::pages::set::grooves_page::groove_names;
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

/// The ids of the Settings tab's fields, in the order the tab makes them, and the first of the MIDI CC lanes'; the Kind
/// line between Instrument and Mute only shows, and takes no key.
const INSTRUMENT: usize = FIRST_OWN + 1;
const MUTE: usize = FIRST_OWN + 3;
const GROOVE: usize = FIRST_OWN + 4;
const TRANSPOSE: usize = FIRST_OWN + 5;
const LOWEST_OCTAVE: usize = FIRST_OWN + 6;
const HIGHEST_OCTAVE: usize = FIRST_OWN + 7;
const DEFAULT_VELOCITY: usize = FIRST_OWN + 8;
const ACCENT: usize = FIRST_OWN + 9;
const VELOCITY: usize = FIRST_OWN + 10;
const FIRST_CC: usize = FIRST_OWN + 100;

impl TrackEditor {
    /// Write one of the track's settings, or take it out of the file with None.
    fn write(&self, app: &mut App, setting: &str, value: Option<Data>) {
        let (song_name, track) = (
            app.document.get_current_song_name().to_string(),
            self.name.clone(),
        );
        app.document.change_set(|setlist| {
            if let Some(song) = setlist.get_song_mut(&song_name) {
                song.set_track_written(&track, setting, value);
            }
        });
    }

    /// Store what a key did to one of the track's fields, its built-in generators' among them; false where the field writes
    /// nothing so.
    fn write_edit(&self, app: &mut App, id: usize, edit: &Edit) -> bool {
        let Some(track) = self.track(app) else {
            return false;
        };
        let written_whole = |name: &str| track.get_written(name).and_then(Data::as_i64);
        if (BUILT_IN_IDS..FIRST_OWN).contains(&id) {
            let built_ins = track.get_written(TrackSetting::BUILT_IN);
            let Some(value) = arrange_tabs::built_ins_after(app, built_ins, id, edit) else {
                return false;
            };
            self.write(app, TrackSetting::BUILT_IN, value);
            return true;
        }
        let number = match edit {
            Edit::Number(number) => Some(*number),
            _ => None,
        };
        match (id, edit) {
            (MUTE, Edit::Toggle(on)) => {
                self.write(app, TrackSetting::MUTE, on.then_some(Data::Bool(true)));
            }
            // A track's instrument is changed, never taken away: its picker offers only the instruments of its kind.
            (INSTRUMENT, Edit::Enter) => {
                ask_instrument(app, track.is_drum(), track.get_instrument_name().as_deref());
            }
            (INSTRUMENT, Edit::Choice(chosen)) => {
                self.write(app, TrackSetting::INSTRUMENT, Some(Data::text(chosen)));
            }
            (GROOVE, Edit::Enter) => {
                let current = track
                    .get_written(TrackSetting::GROOVE)
                    .filter(|value| !value.is_null())
                    .cloned();
                arrange_tabs::ask_groove(
                    app,
                    messages::MSG_TRACK_GROOVE_TITLE,
                    marks::MSG_SCENE_OR_SONG_GROOVE_SHOWN,
                    current.as_ref(),
                );
            }
            (GROOVE, Edit::Choice(chosen)) => self.write(
                app,
                TrackSetting::GROOVE,
                arrange_tabs::groove_answer(chosen),
            ),
            (GROOVE, Edit::Adjust(offset)) => {
                let current = track
                    .get_written(TrackSetting::GROOVE)
                    .filter(|value| !value.is_null());
                let chosen = stepped_groove(app, current, *offset);
                self.write(app, TrackSetting::GROOVE, chosen);
            }
            (GROOVE, Edit::Clear) => self.write(app, TrackSetting::GROOVE, None),
            (TRANSPOSE, Edit::Number(transpose)) => self.write(
                app,
                TrackSetting::TRANSPOSE,
                (*transpose != 0).then_some(Data::whole(*transpose)),
            ),
            (TRANSPOSE, Edit::Clear) => self.write(app, TrackSetting::TRANSPOSE, None),
            (LOWEST_OCTAVE | HIGHEST_OCTAVE, _) => {
                let lowest = written_whole(TrackSetting::LOWEST_OCTAVE).unwrap_or(MIN_OCTAVE);
                let highest = written_whole(TrackSetting::HIGHEST_OCTAVE).unwrap_or(MAX_OCTAVE);
                let octaves = OctaveEdit {
                    id,
                    edit,
                    lowest,
                    highest,
                };
                self.edit_octave(app, &octaves);
            }
            (DEFAULT_VELOCITY | ACCENT | VELOCITY, _) => {
                let setting = match id {
                    DEFAULT_VELOCITY => TrackSetting::DEFAULT_VELOCITY,
                    ACCENT => TrackSetting::ACCENT,
                    _ => TrackSetting::VELOCITY,
                };
                match edit {
                    Edit::Clear => self.write(app, setting, None),
                    _ => self.write(app, setting, number.map(Data::whole)),
                }
            }
            (cc, _) if (FIRST_CC..FIRST_CC + CC_LANES).contains(&cc) => {
                let value =
                    cc_lanes_after(track.get_written(TrackSetting::CC), cc - FIRST_CC, number);
                self.write(app, TrackSetting::CC, value);
            }
            _ => return false,
        }
        true
    }

    /// What a key does to the lowest or highest octave: ENTER asks for it as the set's octave labels show it; a number
    /// typed or a step moves it within the octaves and on its side of the other end; Bksp gives back its default, the
    /// end of the octaves it stands at.
    fn edit_octave(&self, app: &mut App, octaves: &OctaveEdit<'_>) {
        let OctaveEdit {
            id,
            edit,
            lowest,
            highest,
        } = *octaves;
        let lowest_end = id == LOWEST_OCTAVE;
        let (current, default) = if lowest_end {
            (lowest, MIN_OCTAVE)
        } else {
            (highest, MAX_OCTAVE)
        };
        let offset = match edit {
            Edit::Enter => {
                app.asking = Some(asked_octave(app, id, (lowest, highest)));
                return;
            }
            Edit::Number(shown) => shown - shown_octave(app.document.get_setlist(), current),
            Edit::Adjust(offset) => *offset,
            Edit::Clear => default - current,
            _ => return,
        };
        let (setting, value) = octave_bound_after(lowest_end, (lowest, highest), offset);
        self.write(app, setting, value);
    }

    /// Do an edit of one of the track's built-in generators' fields that more than a write answers, saying whether it
    /// was one: an octave asked for, typed or stepped, or a row editor opened.
    fn edit_built_in(&self, app: &mut App, id: usize, edit: &Edit) -> bool {
        let built_ins = self
            .track(app)
            .and_then(|track| track.get_written(TrackSetting::BUILT_IN))
            .cloned();
        let field = arrange_tabs::BuiltInField {
            holder: Holder::Track(self.name.clone()),
            id,
            opener_crumbs: self.crumbs(app),
        };
        arrange_tabs::edit_built_in(app, built_ins.as_ref(), field, edit)
    }

    /// The track the editor edits, or None where it is gone.
    fn track<'a>(&self, app: &'a App) -> Option<&'a Track> {
        app.document.song().get_track(&self.name)
    }

    fn settings_tab(&self, app: &App, track: &Track) -> Tab {
        let routing = routing_fields(app, track, FIRST_OWN + 1);
        let notes = note_fields(app, track, FIRST_OWN + 1 + routing.len());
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
                Field::number(NumberField {
                    id: FIRST_OWN + CC_FIELDS_FROM + lane,
                    label: &named(labels::MSG_CC_LABEL, &[(fill::NUMBER, (lane + 1).into())]),
                    number,
                    lowest: Some(MIN_CC_NUMBER),
                    highest: Some(MAX_CC_NUMBER),
                    shown: Some(shown),
                    ..NumberField::default()
                })
                .with_clear(marks::MSG_NONE_SHOWN)
            })
            .collect();
        Tab::new(labels::MSG_CC_LANES_TAB, vec![TabColumn::new(None, fields)])
    }

    /// A built-in generator's tab, with what it says of the clips whose own built-in of its kind overrides it.
    fn built_in_tab(&self, app: &App, track: &Track, kind: &'static str) -> Option<Tab> {
        let place = built_in_kinds()
            .iter()
            .position(|each| *each == kind)
            .unwrap_or(0);
        let mut tab = arrange_tabs::built_in_tab(
            app,
            track.get_written(TrackSetting::BUILT_IN),
            kind,
            BUILT_IN_IDS * (place + 1),
        )?;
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

    fn generators_tab(&self, app: &App, track: &Track) -> Tab {
        arrange_tabs::generators_tab(app, track.get_written(TrackSetting::CHAINS))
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
            tabs.extend(self.built_in_tab(app, track, kind));
        }
        tabs.push(self.generators_tab(app, track));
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

    fn apply(&mut self, app: &mut App, id: usize, edit: Edit) {
        if arrange_tabs::is_built_in(id) && self.edit_built_in(app, id, &edit) {
            return;
        }
        // ENTER opens a picker or a prompt only on the fields the page asks for itself; elsewhere it opens a page.
        let asks = matches!(id, INSTRUMENT | GROOVE | LOWEST_OCTAVE | HIGHEST_OCTAVE);
        if (edit != Edit::Enter || asks) && self.write_edit(app, id, &edit) {
            return;
        }
        if edit == Edit::Enter && id == arrange_tabs::GENERATORS {
            app.show_page(Box::new(ListPage::new(GeneratorListPage {
                holder: Holder::Track(self.name.clone()),
                opener_crumbs: self.crumbs(app),
            })));
        }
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
fn routing_fields(app: &App, track: &Track, first_id: usize) -> Vec<Field> {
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
        Field::custom(next(), labels::MSG_INSTRUMENT_LABEL, &instrument)
            .with_enter(legends::What::CHOOSE),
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
        Field::toggle(next(), labels::MSG_MUTE_LABEL, mute),
        Field::custom(next(), labels::MSG_GROOVE_LABEL, &groove)
            .with_adjust()
            .with_enter(legends::What::CHOOSE)
            .with_clear(groove_cleared),
    ]
}

/// The track's notes column: Transpose, its octave range, Default velocity, Accent and Velocity, ids from the first given.
fn note_fields(app: &App, track: &Track, first_id: usize) -> Vec<Field> {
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
    let transpose = transpose_field(next(), track, drum);
    let lowest = track
        .get_written(TrackSetting::LOWEST_OCTAVE)
        .and_then(Data::as_i64)
        .unwrap_or(MIN_OCTAVE);
    let highest = track
        .get_written(TrackSetting::HIGHEST_OCTAVE)
        .and_then(Data::as_i64)
        .unwrap_or(MAX_OCTAVE);
    let octave = |id: usize, label: &str, octave: i64, default: i64| {
        Field::custom(id, label, &shown_octave(setlist, octave).to_string())
            .with_adjust()
            .with_enter(legends::What::EDIT)
            .with_clear(&shown_octave(setlist, default).to_string())
    };
    let accent = song.accent_of(track, setlist);
    let percent = track
        .get_written(TrackSetting::VELOCITY)
        .and_then(Data::as_i64)
        .unwrap_or(UNCHANGED_PERCENT);
    vec![
        transpose,
        octave(next(), labels::MSG_LOWEST_OCTAVE_LABEL, lowest, MIN_OCTAVE),
        octave(
            next(),
            labels::MSG_HIGHEST_OCTAVE_LABEL,
            highest,
            MAX_OCTAVE,
        ),
        default_velocity_field(app, track, next()),
        Field::number(NumberField {
            id: next(),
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
        )),
        Field::number(NumberField {
            id: next(),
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
        )),
    ]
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

/// Ask which instrument a track plays, among the instruments of its kind, drum or not.
fn ask_instrument(app: &mut App, drum: bool, current: Option<&str>) {
    let role = if drum {
        file_format::InstrumentRole::PERCUSSION
    } else {
        file_format::InstrumentRole::NORMAL
    };
    let instruments = crate::settings::sorted_names(&instruments_of_role(app, role));
    arrange_tabs::ask_name(app, labels::MSG_INSTRUMENT_LABEL, instruments, current);
}

/// The groove a step of `[` or `]` gives from the one written: from above first, then off, then the set's grooves by
/// name, stopping at both ends.
fn stepped_groove(app: &App, current: Option<&Data>, offset: i64) -> Option<Data> {
    let names = crate::settings::sorted_names(&groove_names(app));
    let mut choices = vec![None, Some(Data::Bool(false))];
    choices.extend(names.into_iter().map(|name| Some(Data::Text(name))));
    let place = choices
        .iter()
        .position(|choice| choice.as_ref() == current)
        .unwrap_or(0) as i64;
    choices[(place + offset).clamp(0, choices.len() as i64 - 1) as usize].clone()
}

/// A key's edit of the lowest or highest octave, by the field's id, with both octaves as they stand.
#[derive(Clone, Copy)]
struct OctaveEdit<'a> {
    id: usize,
    edit: &'a Edit,
    lowest: i64,
    highest: i64,
}

/// The prompt for the lowest or highest octave, given both as they stand: its value and its range as the set's octave
/// labels show them, the range running from the end of the octaves to the other end of the track's.
fn asked_octave(app: &App, id: usize, (lowest, highest): (i64, i64)) -> Edit {
    let setlist = app.document.get_setlist();
    let shown = |octave| shown_octave(setlist, octave);
    if id == LOWEST_OCTAVE {
        return Edit::AskNumber {
            title: labels::MSG_LOWEST_OCTAVE_LABEL.to_string(),
            value: shown(lowest),
            lowest: Some(shown(MIN_OCTAVE)),
            highest: Some(shown(highest)),
        };
    }
    Edit::AskNumber {
        title: labels::MSG_HIGHEST_OCTAVE_LABEL.to_string(),
        value: shown(highest),
        lowest: Some(shown(lowest)),
        highest: Some(shown(MAX_OCTAVE)),
    }
}

/// The track's lowest or highest octave after a step, kept within the octaves and on its side of the other end, and
/// left out of the file at the end of the octaves it stands at by default.
fn octave_bound_after(
    lowest_end: bool,
    (lowest, highest): (i64, i64),
    offset: i64,
) -> (&'static str, Option<Data>) {
    if lowest_end {
        let moved = (lowest + offset)
            .clamp(MIN_OCTAVE, MAX_OCTAVE)
            .clamp(MIN_OCTAVE, highest);
        let value = (moved != MIN_OCTAVE).then_some(Data::whole(moved));
        return (TrackSetting::LOWEST_OCTAVE, value);
    }
    let moved = (highest + offset)
        .clamp(MIN_OCTAVE, MAX_OCTAVE)
        .clamp(lowest, MAX_OCTAVE);
    let value = (moved != MAX_OCTAVE).then_some(Data::whole(moved));
    (TrackSetting::HIGHEST_OCTAVE, value)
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

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;
    use llamatron_names::keys;

    use super::*;
    use crate::keybindings::{FieldPage as FieldKeys, PromptDialog as PromptKeys};
    use crate::pages::field_page::FieldPage;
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
                .top()
                .place_kind(&tracker.app)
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
