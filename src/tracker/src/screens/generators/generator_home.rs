// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the generator a row editor edits lives: a named generator of the set, or one built into a track or a clip,
//! which has no name. The offsets, step row and guitar bar editors read and store their settings, and name themselves
//! in their crumbs and title, through it.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{ClipSlotSetting, Section, TrackSetting};
use llamatron_names::fill;
use llamatron_strings::{labels, named};

use crate::screens::arrange::arrange_page::scene_name;
use crate::screens::arrange::arrange_tabs::with_built_in;
use crate::screens::generators::generator_list_page::Holder;
use crate::settings::named_in;
use crate::ui::app::App;

/// Where a generator lives.
#[derive(Clone)]
pub enum GeneratorHome {
    /// A generator of the set, by its section and name.
    Named { section: &'static str, name: String },
    /// A generator built into a track or a clip, by its kind, with the crumbs of the page that opened its editor.
    BuiltIn {
        holder: Holder,
        kind: &'static str,
        opener_crumbs: Vec<String>,
    },
}

impl GeneratorHome {
    /// One of the generator's settings as written, where it is.
    pub fn setting(&self, app: &App, setting: &str) -> Option<Data> {
        match self {
            GeneratorHome::Named { section, name } => {
                let settings = app.document.get_setlist().get_generator(section, name)?;
                settings.get_written(setting).cloned()
            }
            GeneratorHome::BuiltIn { holder, kind, .. } => {
                let built_ins = built_ins_of(app, holder)?;
                built_ins.get(kind)?.get(setting).cloned()
            }
        }
    }

    /// Write one of the generator's settings, or take it out of the file with None, as one edit of the set.
    pub fn set_setting(&self, app: &mut App, setting: &str, value: Option<Data>) {
        self.set_settings(app, vec![(setting, value)]);
    }

    /// Write several of the generator's settings, each taken out of the file with None, as one edit of the set.
    pub fn set_settings(&self, app: &mut App, written: Vec<(&str, Option<Data>)>) {
        match self {
            GeneratorHome::Named { section, name } => {
                app.document.change_set(|setlist| {
                    let Some(settings) = setlist.get_generator_mut(section, name) else {
                        return;
                    };
                    for (setting, value) in written {
                        settings.set_written(setting, value);
                    }
                });
            }
            GeneratorHome::BuiltIn { holder, kind, .. } => {
                let mut built_ins = built_ins_of(app, holder);
                for (setting, value) in written {
                    built_ins = with_built_in(built_ins.as_ref(), kind, setting, value);
                }
                store_built_ins(app, holder, built_ins);
            }
        }
    }

    /// Whether what holds the generator is still there.
    pub fn still_exists(&self, app: &App) -> bool {
        match self {
            GeneratorHome::Named { section, name } => {
                crate::ui::page::named_exists(app, section, name)
            }
            GeneratorHome::BuiltIn { holder, .. } => holder_exists(app, holder),
        }
    }

    /// Follow a rename of the generator, or of the track that holds it.
    pub fn follow_renames(&mut self, renames: &crate::history::Renames) {
        match self {
            GeneratorHome::Named { section, name } => {
                crate::ui::page::follow_name(name, section, renames);
            }
            GeneratorHome::BuiltIn {
                holder: Holder::Track(track) | Holder::Clip(_, track),
                ..
            } => crate::ui::page::follow_name(track, Section::TRACKS, renames),
            GeneratorHome::BuiltIn { .. } => {}
        }
    }

    /// The editor's crumbs: the generator's own, or those of the page that opened it, then the editor's.
    pub fn crumbs(&self, editor: &str) -> Vec<String> {
        let mut crumbs = match self {
            GeneratorHome::Named { name, .. } => vec![
                labels::Crumb::GENERATORS.to_string(),
                named(
                    labels::MSG_ITEM_CRUMB,
                    &[(fill::NAME, name.as_str().into())],
                ),
            ],
            GeneratorHome::BuiltIn { opener_crumbs, .. } => opener_crumbs.clone(),
        };
        crumbs.push(editor.to_string());
        crumbs
    }

    /// The editor's title, by the word for the generator's kind: "EDITING ARPEGGIATOR: name" for a named generator,
    /// "EDITING TRACK (name) ARPEGGIATOR" for one built into a track, which has no name.
    pub fn caption(&self, app: &App, what: &str) -> String {
        let what = what.to_uppercase();
        match self {
            GeneratorHome::Named { name, .. } => named(
                labels::MSG_EDITING_CAPTION,
                &[
                    (fill::WHAT, what.as_str().into()),
                    (fill::NAME, name.as_str().into()),
                ],
            ),
            GeneratorHome::BuiltIn { holder, .. } => {
                let shown = holder_shown(app, holder);
                named(
                    labels::MSG_EDITING_BUILT_IN_CAPTION,
                    &[
                        (fill::KIND, shown.word.to_uppercase().as_str().into()),
                        (fill::NAME, shown.name.as_str().into()),
                        (fill::WHAT, what.as_str().into()),
                    ],
                )
            }
        }
    }
}

/// A track's or a clip's built-in generators as written; a scene holds none.
fn built_ins_of(app: &App, holder: &Holder) -> Option<Data> {
    let song = app.document.song();
    match holder {
        Holder::Track(name) => song
            .get_track(name)?
            .get_written(TrackSetting::BUILT_IN)
            .cloned(),
        Holder::Clip(index, track) => song
            .scenes()
            .get(*index)?
            .get_clip_slot(track)?
            .get_written(ClipSlotSetting::BUILT_IN)
            .cloned(),
        Holder::Scene(_) => None,
    }
}

/// Write a track's or a clip's built-in generators, or take them out of the file with None, as one edit of the set.
fn store_built_ins(app: &mut App, holder: &Holder, value: Option<Data>) {
    let song_name = app.document.get_current_song_name().to_string();
    app.document.change_set(|setlist| {
        let Some(song) = setlist.get_song_mut(&song_name) else {
            return;
        };
        match holder {
            Holder::Track(name) => song.set_track_written(name, TrackSetting::BUILT_IN, value),
            Holder::Clip(index, track) => {
                song.set_clip_written(*index, track, ClipSlotSetting::BUILT_IN, value);
            }
            Holder::Scene(_) => {}
        }
    });
}

/// Whether a track, or a clip, is still in the current song.
fn holder_exists(app: &App, holder: &Holder) -> bool {
    let song = app.document.song();
    match holder {
        Holder::Track(name) => song.get_track(name).is_some(),
        Holder::Clip(index, track) => song
            .scenes()
            .get(*index)
            .is_some_and(|scene| scene.get_clip_slot(track).is_some()),
        Holder::Scene(index) => song.scenes().get(*index).is_some(),
    }
}

/// What holds a built-in generator as a title names it: the word for its kind, and its name in parentheses.
struct HolderShown {
    word: String,
    name: String,
}

/// What holds a built-in generator as a title names it, a clip by its scene's and its track's names.
fn holder_shown(app: &App, holder: &Holder) -> HolderShown {
    let song = app.document.song();
    match holder {
        Holder::Track(name) => HolderShown {
            word: named_in(labels::MSG_CAPTION_WORDS, Section::TRACKS),
            name: named(
                labels::MSG_TRACK_CAPTION_NAME,
                &[(fill::NAME, name.as_str().into())],
            ),
        },
        Holder::Clip(index, track) => {
            let scene = song.scenes().get(*index);
            let scene = scene.map(|scene| scene_name(scene, *index));
            let scene = scene.unwrap_or_default();
            HolderShown {
                word: labels::MSG_CLIP_CAPTION_WORD.to_string(),
                name: named(
                    labels::MSG_CLIP_CAPTION_NAME,
                    &[
                        (fill::SCENE, scene.as_str().into()),
                        (fill::TRACK, track.as_str().into()),
                    ],
                ),
            }
        }
        Holder::Scene(_) => HolderShown {
            word: labels::MSG_SCENE_CAPTION_WORD.to_string(),
            name: String::new(),
        },
    }
}
