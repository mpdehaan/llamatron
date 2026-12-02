// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's keys, a table for each of its modes: the grid, picking a detail in a cell, Scene View and a visualizer.
//! Each key says where it is offered and what it does, so that what the legend shows and what the page answers are one
//! list.

use llamatron_names::file_format;
use llamatron_names::file_format::TrackSetting;
use llamatron_strings::messages;

use super::playing::play_from_scene;
use super::ArrangePage;
use crate::fields::field_page::FieldPage;
use crate::keybindings::ArrangePage as Keys;
use crate::keys::stepping::{arrow_direction, arrow_step, stepped_place};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyTable};
use crate::pages::arrange::details::{Target, ADD_CHAIN};
use crate::pages::arrange::scene_page::ScenePage;
use crate::pages::arrange::scene_view::SceneView;

/// The keys of the grid of tracks and scenes.
pub(super) static GRID: KeyTable<ArrangePage> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::BACK,
            when: always,
            action: |page, app, _| page.back(app),
        },
        KeyEntry {
            binding: &Keys::MOVE,
            when: always,
            action: |page, app, press| page.move_cursor(app, arrow_direction(press.key)),
        },
        KeyEntry {
            binding: &Keys::PLAY_SONG,
            when: ArrangePage::starts_song_here,
            action: |_, app, _| play_from_scene(app, 0),
        },
        KeyEntry {
            binding: &Keys::PLAY_SCENE,
            when: ArrangePage::starts_scene_here,
            action: |page, app, _| play_from_scene(app, page.scene_index()),
        },
        KeyEntry {
            binding: &Keys::STOP_PLAYING,
            when: ArrangePage::stops_playing_here,
            action: |_, app, _| stop_playing(app),
        },
        KeyEntry {
            binding: &Keys::PLAY_CLIP,
            when: ArrangePage::starts_clip_here,
            action: |page, app, _| page.play_clip(app),
        },
        KeyEntry {
            binding: &Keys::STOP_CLIP,
            when: ArrangePage::stops_clip_here,
            action: |page, app, _| page.stop_clip(app),
        },
        KeyEntry {
            binding: &Keys::TRACK_SETTINGS,
            when: ArrangePage::on_track_name,
            action: |page, app, _| page.open_track_settings(app),
        },
        KeyEntry {
            binding: &Keys::COPY_TRACK,
            when: ArrangePage::on_track_name,
            action: |page, app, _| page.copy_track(app),
        },
        KeyEntry {
            binding: &Keys::INSERT_TRACK,
            when: ArrangePage::on_track_heading,
            action: |page, app, _| page.insert_track(app),
        },
        KeyEntry {
            binding: &Keys::CUT_TRACK,
            when: ArrangePage::on_track_name,
            action: |page, app, _| page.start_cut(app, super::CutTarget::Track),
        },
        KeyEntry {
            binding: &Keys::DELETE_TRACK,
            when: ArrangePage::on_track_name,
            action: |page, app, _| page.delete_track(app),
        },
        KeyEntry {
            binding: &Keys::MUTE_TRACK,
            when: |page, app| page.track_flag_here(app, TrackSetting::MUTE) == Some(false),
            action: |page, app, _| page.toggle_column_mute(app),
        },
        KeyEntry {
            binding: &Keys::UNMUTE_TRACK,
            when: |page, app| page.track_flag_here(app, TrackSetting::MUTE) == Some(true),
            action: |page, app, _| page.toggle_column_mute(app),
        },
        KeyEntry {
            binding: &Keys::SOLO_TRACK,
            when: |page, app| page.track_flag_here(app, TrackSetting::SOLO) == Some(false),
            action: |page, app, _| page.toggle_column_solo(app),
        },
        KeyEntry {
            binding: &Keys::UNSOLO_TRACK,
            when: |page, app| page.track_flag_here(app, TrackSetting::SOLO) == Some(true),
            action: |page, app, _| page.toggle_column_solo(app),
        },
        KeyEntry {
            binding: &Keys::SCENE_SETTINGS,
            when: |page, _| page.on_scene_name(),
            action: |page, app, _| page.open_scene_settings(app),
        },
        KeyEntry {
            binding: &Keys::SCENE_VIEW,
            when: |page, _| page.on_scene_name(),
            action: |page, app, _| page.open_scene_view(app),
        },
        KeyEntry {
            binding: &Keys::CUT_SCENE,
            when: |page, _| page.on_scene_name(),
            action: |page, app, _| page.start_cut(app, super::CutTarget::Scene),
        },
        KeyEntry {
            binding: &Keys::COPY_SCENE,
            when: |page, _| page.on_scene_name(),
            action: |page, app, _| page.copy_scene(app),
        },
        KeyEntry {
            binding: &Keys::DELETE_SCENE,
            when: |page, _| page.on_scene_name(),
            action: |page, app, _| page.delete_scene(app),
        },
        KeyEntry {
            binding: &Keys::INSERT_SCENE,
            when: |page, _| !page.on_header(),
            action: |page, app, _| page.insert_scene(app),
        },
        KeyEntry {
            binding: &Keys::ADD_CLIP,
            when: ArrangePage::on_empty_cell,
            action: |page, app, _| page.add_clip(app),
        },
        KeyEntry {
            binding: &Keys::BLANK_PATTERN,
            when: ArrangePage::on_empty_cell,
            action: |page, app, _| page.blank_pattern_here(app),
        },
        KeyEntry {
            binding: &Keys::EDIT_CLIP,
            when: ArrangePage::on_clip,
            action: |page, app, _| page.open_clip_settings(app),
        },
        KeyEntry {
            binding: &Keys::OPEN_PATTERN,
            when: ArrangePage::on_clip,
            action: |page, app, _| page.open_clip_pattern(app),
        },
        KeyEntry {
            binding: &Keys::CUT_CLIP,
            when: ArrangePage::on_clip,
            action: |page, app, _| page.start_cut(app, super::CutTarget::Clip),
        },
        KeyEntry {
            binding: &Keys::COPY_CLIP,
            when: ArrangePage::on_clip,
            action: |page, app, _| page.copy_clip(app),
        },
        KeyEntry {
            binding: &Keys::DELETE_CLIP,
            when: ArrangePage::on_clip,
            action: |page, app, _| page.delete_clip(app),
        },
        KeyEntry {
            binding: &Keys::PASTE,
            when: ArrangePage::pastes_here,
            action: |page, app, _| page.paste(app),
        },
        KeyEntry {
            binding: &Keys::INTO_DETAILS,
            when: |page, app| page.cursor_cell(app).is_some(),
            action: |page, app, _| page.start_picking(app),
        },
        KeyEntry {
            binding: &Keys::SHOW_DETAILS,
            when: |_, app| !ArrangePage::shows_details(app),
            action: |page, app, _| page.switch_details(app),
        },
        KeyEntry {
            binding: &Keys::HIDE_DETAILS,
            when: |_, app| ArrangePage::shows_details(app),
            action: |page, app, _| page.switch_details(app),
        },
        KeyEntry {
            binding: &Keys::VISUALIZER,
            when: |_, app| ArrangePage::real_time_on(app),
            action: |page, app, _| page.next_visualizer(app),
        },
        KeyEntry {
            binding: &Keys::FRACTURE,
            when: always,
            action: |_, app, _| super::edits::ask_fracture(app),
        },
    ],
};

/// The keys while Tab has locked into a cell to pick one of its details.
pub(super) static PICKING: KeyTable<ArrangePage> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::ESCAPE_CELL,
            when: always,
            action: |page, _, _| page.stop_picking(),
        },
        KeyEntry {
            binding: &Keys::OUT_OF_DETAILS,
            when: always,
            action: |page, _, _| page.stop_picking(),
        },
        KeyEntry {
            binding: &Keys::PICK_DETAIL,
            when: |page, app| !page.pickable(app).is_empty(),
            action: |page, app, press| page.pick_detail(app, press.key),
        },
        KeyEntry {
            binding: &Keys::OPEN_DETAIL,
            when: |page, app| page.picked_kind(app).is_some_and(|kind| kind != ADD_CHAIN),
            action: |page, app, _| page.open_picked(app),
        },
        KeyEntry {
            binding: &Keys::ADD_CHAIN,
            when: |page, app| page.picked_kind(app) == Some(ADD_CHAIN),
            action: |page, app, _| page.add_cell_chain(app),
        },
        KeyEntry {
            binding: &Keys::REMOVE_CHAIN,
            when: |page, app| page.picked_kind(app) == Some(file_format::Section::CHAINS),
            action: |page, app, _| page.remove_picked_chain(app),
        },
        KeyEntry {
            binding: &Keys::CLOSE_DETAILS,
            when: always,
            action: |page, app, _| page.close_details(app),
        },
    ],
};

/// The keys while a visualizer shows over the clips.
pub(super) static VISUALIZER: KeyTable<ArrangePage> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::TO_CLIPS,
            when: always,
            action: |page, _, _| page.hide_visualizer(),
        },
        KeyEntry {
            binding: &Keys::STEP_VISUALIZER,
            when: always,
            action: |page, app, press| page.step_visualizer(app, press.item.step_of(press.key)),
        },
        KeyEntry {
            binding: &Keys::VISUALIZER,
            when: always,
            action: |page, app, _| page.next_visualizer(app),
        },
    ],
};

/// Stop everything playing, saying so.
fn stop_playing(app: &mut App) {
    app.transport.stop_all();
    app.say(messages::MSG_STOPPED);
}

/// Where each key is offered, by what the cursor is on.
impl ArrangePage {
    /// The keys of the mode Arrange is in.
    pub(super) fn key_table(&self, app: &App) -> &'static KeyTable<ArrangePage> {
        if self.shows_visualizer() {
            &VISUALIZER
        } else if self.picking(app) {
            &PICKING
        } else {
            &GRID
        }
    }

    /// On a track's name or the + after the tracks, the row of track names past the corner.
    fn on_track_heading(&self, _app: &App) -> bool {
        self.on_header() && !self.on_corner()
    }

    /// On a track's name.
    fn on_track_name(&self, app: &App) -> bool {
        self.on_track_heading(app) && !self.on_track_plus(app)
    }

    /// On a cell of a track's column below the names, the clip it holds, if any.
    fn cell_holds_clip(&self, app: &App) -> Option<bool> {
        if self.on_header() || self.on_scene_name() {
            return None;
        }
        let track = self.cursor_track(app)?;
        Some(Self::clip(app, self.row as usize, &track).is_some())
    }

    fn on_clip(&self, app: &App) -> bool {
        self.cell_holds_clip(app) == Some(true)
    }

    fn on_empty_cell(&self, app: &App) -> bool {
        self.cell_holds_clip(app) == Some(false)
    }

    /// On the corner while nothing plays.
    fn starts_song_here(&self, app: &App) -> bool {
        self.on_corner() && !app.transport.is_playing()
    }

    /// Whether the scene of the cursor's row plays.
    fn scene_plays(&self, app: &App) -> bool {
        app.transport.playing_scenes().contains(&self.scene_index())
    }

    /// On a scene's name, where the song plays in real time, while that scene does not play.
    fn starts_scene_here(&self, app: &App) -> bool {
        self.on_scene_name() && Self::real_time_on(app) && !self.scene_plays(app)
    }

    /// On the corner while anything plays, or on the name of a scene that plays in real time.
    fn stops_playing_here(&self, app: &App) -> bool {
        let on_playing_corner = self.on_corner() && app.transport.is_playing();
        let on_playing_scene =
            self.on_scene_name() && Self::real_time_on(app) && self.scene_plays(app);
        on_playing_corner || on_playing_scene
    }

    /// Whether the clip under the cursor plays, where the song plays in real time and the cursor is on a clip.
    fn clip_plays_here(&self, app: &App) -> Option<bool> {
        if !self.on_clip(app) || !Self::real_time_on(app) {
            return None;
        }
        let track = self.cursor_track(app)?;
        Some(app.transport.is_clip_playing(self.scene_index(), &track))
    }

    fn starts_clip_here(&self, app: &App) -> bool {
        self.clip_plays_here(app) == Some(false)
    }

    fn stops_clip_here(&self, app: &App) -> bool {
        self.clip_plays_here(app) == Some(true)
    }

    /// Whether the track of the cursor's column is muted or soloed, where its mute and solo are offered: on its name
    /// and anywhere below it.
    fn track_flag_here(&self, app: &App, flag: &str) -> Option<bool> {
        if self.on_header() && !self.on_track_name(app) {
            return None;
        }
        let track = self.column_track(app)?;
        Some(Self::track_flag(app, &track, flag))
    }

    /// Where something was cut, or a clip copied and the cursor is on a track's column.
    fn pastes_here(&self, _app: &App) -> bool {
        if self.on_header() {
            return !self.on_corner() && (self.cut.is_some() || self.copied.is_some());
        }
        let clip_pastes = self.copied.is_some() && !self.on_scene_name();
        clip_pastes || self.cut.is_some()
    }

    /// The kind of the detail picked, where one is.
    fn picked_kind(&self, app: &App) -> Option<&'static str> {
        if self.pickable(app).is_empty() {
            return None;
        }
        self.picked_target(app).map(|target| target.kind)
    }
}

/// What each key does, where no other part of Arrange does it already.
impl ArrangePage {
    /// ESC: lets go of what was cut, nothing moved, or leaves the page.
    fn back(&mut self, app: &mut App) {
        if self.cut.take().is_some() {
            app.say(messages::MSG_CUT_LET_GO);
            return;
        }
        app.go_back();
    }

    /// P: the cut thing moved here, or the copied clip pasted.
    fn paste(&mut self, app: &mut App) {
        if self.cut.is_some() {
            self.paste_cut(app);
        } else {
            self.paste_clip(app);
        }
    }

    fn toggle_column_mute(&self, app: &mut App) {
        if let Some(track) = self.column_track(app) {
            self.toggle_mute(app, &track);
        }
    }

    fn toggle_column_solo(&self, app: &mut App) {
        if let Some(track) = self.column_track(app) {
            self.toggle_solo(app, &track);
        }
    }

    fn open_scene_settings(&self, app: &mut App) {
        let page = ScenePage {
            index: self.scene_index(),
        };
        app.show_page(Box::new(FieldPage::new(page)));
    }

    fn open_scene_view(&mut self, app: &mut App) {
        let scene = self.scene_index();
        self.inset = Some(SceneView::new(app, scene));
    }

    /// The details view hidden, and the cell let go.
    fn close_details(&mut self, app: &mut App) {
        self.stop_picking();
        app.session.shows_arrange_details = false;
    }

    /// The next or the previous detail of the cell picked.
    fn pick_detail(&mut self, app: &App, key: &str) {
        let count = self.pickable(app).len();
        let picked = self.picked.unwrap_or(0);
        self.picked = Some(stepped_place(picked, count, arrow_step(key)));
    }

    fn open_picked(&mut self, app: &mut App) {
        if let Some(target) = self.picked_target(app) {
            self.open_target(app, target);
        }
    }

    fn remove_picked_chain(&mut self, app: &mut App) {
        if let Some(Target {
            place: Some(place), ..
        }) = self.picked_target(app)
        {
            self.remove_cell_chain(app, place);
        }
    }

    fn hide_visualizer(&self) {
        *self.visualizer.borrow_mut() = None;
    }
}
