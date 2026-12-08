// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's keys, with a table for each of its modes.

use llamatron_names::file_format;
use llamatron_strings::messages;

use super::edits::AfterNewPattern;
use super::playing::{loop_song, play_from_scene};
use super::ArrangePage;
use crate::fields::field_page::FieldPage;
use crate::keybindings::ArrangePage as Keys;
use crate::keys::stepping::{arrow_direction, arrow_step, stepped_place};
use crate::page_core::app::App;
use crate::page_core::key_table::{always, KeyEntry, KeyTable};
use crate::pages::arrange::details::{Target, ADD_CHAIN};
use crate::pages::arrange::scene_page::ScenePage;
use crate::pages::arrange::scene_view::SceneView;
use crate::pages::set::song_page::SongPage;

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
            when: ArrangePage::can_start_song,
            action: |_, app, _| play_from_scene(app, 0),
        },
        KeyEntry {
            binding: &Keys::PLAY_SCENE,
            when: ArrangePage::can_start_scene,
            action: |page, app, _| play_from_scene(app, page.scene_index()),
        },
        KeyEntry {
            binding: &Keys::STOP_PLAYING,
            when: ArrangePage::can_stop_playing,
            action: |_, app, _| stop_playing(app),
        },
        KeyEntry {
            binding: &Keys::PLAY_CLIP,
            when: ArrangePage::can_start_clip,
            action: |page, app, _| page.play_clip(app),
        },
        KeyEntry {
            binding: &Keys::STOP_CLIP,
            when: ArrangePage::can_stop_clip,
            action: |page, app, _| page.stop_clip(app),
        },
        KeyEntry {
            binding: &Keys::LOOP_SONG,
            when: ArrangePage::can_loop_song,
            action: |_, app, _| loop_song(app),
        },
        KeyEntry {
            binding: &Keys::LOOP_SCENE,
            when: ArrangePage::can_loop_scene,
            action: |page, app, _| page.loop_scene(app),
        },
        KeyEntry {
            binding: &Keys::LOOP_CLIP,
            when: ArrangePage::can_loop_clip,
            action: |page, app, _| page.loop_clip(app),
        },
        KeyEntry {
            binding: &Keys::SONG_SETTINGS,
            when: |page, _| page.on_corner(),
            action: |_, app, _| app.show_page(Box::new(FieldPage::new(SongPage))),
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
            when: ArrangePage::on_track_name,
            action: |page, app, _| page.insert_track(app),
        },
        KeyEntry {
            binding: &Keys::ADD_TRACK,
            when: ArrangePage::on_track_plus,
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
            when: |page, app| {
                page.track_flag_under_cursor(app, ArrangePage::is_muted) == Some(false)
            },
            action: |page, app, _| page.toggle_column_mute(app),
        },
        KeyEntry {
            binding: &Keys::UNMUTE_TRACK,
            when: |page, app| {
                page.track_flag_under_cursor(app, ArrangePage::is_muted) == Some(true)
            },
            action: |page, app, _| page.toggle_column_mute(app),
        },
        KeyEntry {
            binding: &Keys::SOLO_TRACK,
            when: |page, app| {
                page.track_flag_under_cursor(app, ArrangePage::is_soloed) == Some(false)
            },
            action: |page, app, _| page.toggle_column_solo(app),
        },
        KeyEntry {
            binding: &Keys::UNSOLO_TRACK,
            when: |page, app| {
                page.track_flag_under_cursor(app, ArrangePage::is_soloed) == Some(true)
            },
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
            action: |page, app, _| page.add_clip(app, AfterNewPattern::ItsEditor),
        },
        KeyEntry {
            binding: &Keys::ADD_PATTERN,
            when: ArrangePage::on_empty_cell,
            action: |page, app, _| page.add_clip(app, AfterNewPattern::Arrange),
        },
        KeyEntry {
            binding: &Keys::BLANK_PATTERN,
            when: ArrangePage::on_empty_cell,
            action: |page, app, _| page.add_blank_pattern(app),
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
            when: ArrangePage::can_paste,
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
            action: |page, app, _| page.toggle_details(app),
        },
        KeyEntry {
            binding: &Keys::HIDE_DETAILS,
            when: |_, app| ArrangePage::shows_details(app),
            action: |page, app, _| page.toggle_details(app),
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

fn stop_playing(app: &mut App) {
    app.transport.stop_all();
    app.say(messages::MSG_STOPPED);
}

impl ArrangePage {
    pub(super) fn key_table(&self, app: &App) -> &'static KeyTable<ArrangePage> {
        if self.shows_visualizer() {
            &VISUALIZER
        } else if self.is_picking(app) {
            &PICKING
        } else {
            &GRID
        }
    }

    fn on_track_name(&self, app: &App) -> bool {
        self.on_header() && !self.on_corner() && !self.on_track_plus(app)
    }

    fn cell_has_clip(&self, app: &App) -> Option<bool> {
        if self.on_scene_name() {
            return None;
        }
        self.cursor.scene()?;
        self.cursor_track(app)?;
        Some(self.cursor_clip(app).is_some())
    }

    fn on_clip(&self, app: &App) -> bool {
        self.cell_has_clip(app) == Some(true)
    }

    fn on_empty_cell(&self, app: &App) -> bool {
        self.cell_has_clip(app) == Some(false)
    }

    fn can_start_song(&self, app: &App) -> bool {
        self.on_corner() && (!app.transport.is_playing() || Self::is_looping(app))
    }

    /// Whether a clip or a scene loops on its own, which Space ends by playing as usual.
    fn is_looping(app: &App) -> bool {
        app.transport.is_previewing()
    }

    fn can_loop_song(&self, app: &App) -> bool {
        self.on_corner() && Self::real_time_on(app)
    }

    fn can_loop_scene(&self, app: &App) -> bool {
        self.on_scene_name() && Self::real_time_on(app)
    }

    fn can_loop_clip(&self, app: &App) -> bool {
        self.is_clip_under_cursor_playing(app).is_some()
    }

    fn is_scene_playing(&self, app: &App) -> bool {
        app.transport.playing_scenes().contains(&self.scene_index())
    }

    fn can_start_scene(&self, app: &App) -> bool {
        let free = !self.is_scene_playing(app) || Self::is_looping(app);
        self.on_scene_name() && Self::real_time_on(app) && free
    }

    fn can_stop_playing(&self, app: &App) -> bool {
        let on_playing_corner = self.on_corner() && app.transport.is_playing();
        let on_playing_scene =
            self.on_scene_name() && Self::real_time_on(app) && self.is_scene_playing(app);
        (on_playing_corner || on_playing_scene) && !Self::is_looping(app)
    }

    fn is_clip_under_cursor_playing(&self, app: &App) -> Option<bool> {
        if !self.on_clip(app) || !Self::real_time_on(app) {
            return None;
        }
        let track = self.cursor_track(app)?;
        Some(app.transport.is_clip_playing(self.scene_index(), &track))
    }

    fn can_start_clip(&self, app: &App) -> bool {
        match self.is_clip_under_cursor_playing(app) {
            Some(playing) => !playing || Self::is_looping(app),
            None => false,
        }
    }

    fn can_stop_clip(&self, app: &App) -> bool {
        self.is_clip_under_cursor_playing(app) == Some(true) && !Self::is_looping(app)
    }

    fn track_flag_under_cursor(&self, app: &App, flag: fn(&App, &str) -> bool) -> Option<bool> {
        if self.on_header() && !self.on_track_name(app) {
            return None;
        }
        let track = self.column_track(app)?;
        Some(flag(app, &track))
    }

    fn can_paste(&self, _app: &App) -> bool {
        if self.on_header() {
            return !self.on_corner() && (self.cut.is_some() || self.copied.is_some());
        }
        let clip_pastes = self.copied.is_some() && !self.on_scene_name();
        clip_pastes || self.cut.is_some()
    }

    fn picked_kind(&self, app: &App) -> Option<&'static str> {
        if self.pickable(app).is_empty() {
            return None;
        }
        self.picked_target(app).map(|target| target.kind)
    }
}

impl ArrangePage {
    fn back(&mut self, app: &mut App) {
        if self.cut.take().is_some() {
            app.say(messages::MSG_CUT_LET_GO);
            return;
        }
        app.go_back();
    }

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

    fn close_details(&mut self, app: &mut App) {
        self.stop_picking();
        app.session.shows_arrange_details = false;
    }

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
