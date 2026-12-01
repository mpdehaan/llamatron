// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's keys, a table for each of its modes: the grid, picking a detail in a cell, Scene View and a visualizer.
//! Each key says where it is offered and what it does, so that what the legend shows and what the page answers are one
//! list.

use llamatron_model::schema::tables::file_format::TrackSetting;
use llamatron_names::file_format;

use super::play_from_scene;
use super::ArrangePage;
use crate::keybindings::ArrangePage as Keys;
use crate::pages::arrange::details::{Target, ADD_CHAIN};
use crate::ui::app::App;
use crate::ui::offers::{always, Offer, Offers};
use crate::ui::stepping::arrow_direction;

/// The keys of the grid of tracks and scenes.
pub(super) static GRID: Offers<ArrangePage> = Offers {
    class: &Keys::CLASS,
    table: &[
        Offer {
            binding: &Keys::BACK,
            when: always,
            act: |page, app, _, _| page.back(app),
        },
        Offer {
            binding: &Keys::MOVE,
            when: always,
            act: |page, app, _, key| page.move_cursor(app, arrow_direction(key)),
        },
        Offer {
            binding: &Keys::PLAY_SONG,
            when: ArrangePage::starts_song_here,
            act: |_, app, _, _| play_from_scene(app, 0),
        },
        Offer {
            binding: &Keys::PLAY_SCENE,
            when: ArrangePage::starts_scene_here,
            act: |page, app, _, _| play_from_scene(app, page.scene_index()),
        },
        Offer {
            binding: &Keys::STOP_PLAYING,
            when: ArrangePage::stops_playing_here,
            act: |_, app, _, _| stop_playing(app),
        },
        Offer {
            binding: &Keys::PLAY_CLIP,
            when: ArrangePage::starts_clip_here,
            act: |page, app, _, _| page.play_clip(app),
        },
        Offer {
            binding: &Keys::STOP_CLIP,
            when: ArrangePage::stops_clip_here,
            act: |page, app, _, _| page.stop_clip(app),
        },
        Offer {
            binding: &Keys::TRACK_SETTINGS,
            when: ArrangePage::on_track_name,
            act: |page, app, _, _| page.open_track_settings(app),
        },
        Offer {
            binding: &Keys::COPY_TRACK,
            when: ArrangePage::on_track_name,
            act: |page, app, _, _| page.copy_track(app),
        },
        Offer {
            binding: &Keys::INSERT_TRACK,
            when: ArrangePage::on_track_heading,
            act: |page, app, _, _| page.insert_track(app),
        },
        Offer {
            binding: &Keys::CUT_TRACK,
            when: ArrangePage::on_track_name,
            act: |page, app, _, _| page.start_cut(app, super::Moving::Track),
        },
        Offer {
            binding: &Keys::DELETE_TRACK,
            when: ArrangePage::on_track_name,
            act: |page, app, _, _| page.delete_track(app),
        },
        Offer {
            binding: &Keys::MUTE_TRACK,
            when: |page, app| page.track_flag_here(app, TrackSetting::MUTE) == Some(false),
            act: |page, app, _, _| page.toggle_column_mute(app),
        },
        Offer {
            binding: &Keys::UNMUTE_TRACK,
            when: |page, app| page.track_flag_here(app, TrackSetting::MUTE) == Some(true),
            act: |page, app, _, _| page.toggle_column_mute(app),
        },
        Offer {
            binding: &Keys::SOLO_TRACK,
            when: |page, app| page.track_flag_here(app, TrackSetting::SOLO) == Some(false),
            act: |page, app, _, _| page.toggle_column_solo(app),
        },
        Offer {
            binding: &Keys::UNSOLO_TRACK,
            when: |page, app| page.track_flag_here(app, TrackSetting::SOLO) == Some(true),
            act: |page, app, _, _| page.toggle_column_solo(app),
        },
        Offer {
            binding: &Keys::SCENE_SETTINGS,
            when: |page, _| page.on_scene_name(),
            act: |page, app, _, _| page.open_scene_settings(app),
        },
        Offer {
            binding: &Keys::SCENE_VIEW,
            when: |page, _| page.on_scene_name(),
            act: |page, app, _, _| page.open_scene_view(app),
        },
        Offer {
            binding: &Keys::CUT_SCENE,
            when: |page, _| page.on_scene_name(),
            act: |page, app, _, _| page.start_cut(app, super::Moving::Scene),
        },
        Offer {
            binding: &Keys::COPY_SCENE,
            when: |page, _| page.on_scene_name(),
            act: |page, app, _, _| page.copy_scene(app),
        },
        Offer {
            binding: &Keys::DELETE_SCENE,
            when: |page, _| page.on_scene_name(),
            act: |page, app, _, _| page.delete_scene(app),
        },
        Offer {
            binding: &Keys::INSERT_SCENE,
            when: |page, _| !page.on_header(),
            act: |page, app, _, _| page.insert_scene(app),
        },
        Offer {
            binding: &Keys::ADD_CLIP,
            when: ArrangePage::on_empty_cell,
            act: |page, app, _, _| page.add_clip(app),
        },
        Offer {
            binding: &Keys::BLANK_PATTERN,
            when: ArrangePage::on_empty_cell,
            act: |page, app, _, _| page.blank_pattern_here(app),
        },
        Offer {
            binding: &Keys::EDIT_CLIP,
            when: ArrangePage::on_clip,
            act: |page, app, _, _| page.open_clip_settings(app),
        },
        Offer {
            binding: &Keys::OPEN_PATTERN,
            when: ArrangePage::on_clip,
            act: |page, app, _, _| page.open_clip_pattern(app),
        },
        Offer {
            binding: &Keys::CUT_CLIP,
            when: ArrangePage::on_clip,
            act: |page, app, _, _| page.start_cut(app, super::Moving::Clip),
        },
        Offer {
            binding: &Keys::COPY_CLIP,
            when: ArrangePage::on_clip,
            act: |page, app, _, _| page.copy_clip(app),
        },
        Offer {
            binding: &Keys::DELETE_CLIP,
            when: ArrangePage::on_clip,
            act: |page, app, _, _| page.delete_clip(app),
        },
        Offer {
            binding: &Keys::PASTE,
            when: ArrangePage::pastes_here,
            act: |page, app, _, _| page.paste(app),
        },
        Offer {
            binding: &Keys::INTO_DETAILS,
            when: |page, app| page.cursor_cell(app).is_some(),
            act: |page, app, _, _| page.start_picking(app),
        },
        Offer {
            binding: &Keys::SHOW_DETAILS,
            when: |_, app| !ArrangePage::shows_details(app),
            act: |page, app, _, _| page.switch_details(app),
        },
        Offer {
            binding: &Keys::HIDE_DETAILS,
            when: |_, app| ArrangePage::shows_details(app),
            act: |page, app, _, _| page.switch_details(app),
        },
        Offer {
            binding: &Keys::VISUALIZER,
            when: |_, app| ArrangePage::real_time_on(app),
            act: |page, app, _, _| page.next_visualizer(app),
        },
        Offer {
            binding: &Keys::FRACTURE,
            when: always,
            act: |_, app, _, _| super::edits::ask_fracture(app),
        },
    ],
};

/// The keys while Tab has locked into a cell to pick one of its details.
pub(super) static PICKING: Offers<ArrangePage> = Offers {
    class: &Keys::CLASS,
    table: &[
        Offer {
            binding: &Keys::ESCAPE_CELL,
            when: always,
            act: |page, _, _, _| page.stop_picking(),
        },
        Offer {
            binding: &Keys::OUT_OF_DETAILS,
            when: always,
            act: |page, _, _, _| page.stop_picking(),
        },
        Offer {
            binding: &Keys::PICK_DETAIL,
            when: |page, app| !page.pickable(app).is_empty(),
            act: |page, app, _, key| page.pick_detail(app, key),
        },
        Offer {
            binding: &Keys::OPEN_DETAIL,
            when: |page, app| page.picked_kind(app).is_some_and(|kind| kind != ADD_CHAIN),
            act: |page, app, _, _| page.open_picked(app),
        },
        Offer {
            binding: &Keys::ADD_CHAIN,
            when: |page, app| page.picked_kind(app) == Some(ADD_CHAIN),
            act: |page, app, _, _| page.add_cell_chain(app),
        },
        Offer {
            binding: &Keys::REMOVE_CHAIN,
            when: |page, app| page.picked_kind(app) == Some(file_format::Section::CHAINS),
            act: |page, app, _, _| page.remove_picked_chain(app),
        },
        Offer {
            binding: &Keys::CLOSE_DETAILS,
            when: always,
            act: |page, app, _, _| page.close_details(app),
        },
    ],
};

/// The keys while Scene View is open over the grid.
pub(super) static SCENE_VIEW: Offers<ArrangePage> = Offers {
    class: &Keys::CLASS,
    table: &[
        Offer {
            binding: &Keys::ESCAPE_INSET,
            when: always,
            act: |page, _, _, _| page.inset = None,
        },
        Offer {
            binding: &Keys::INSET_MOVE,
            when: always,
            act: |page, app, _, key| page.move_in_scene_view(app, key),
        },
        Offer {
            binding: &Keys::INSET_BARS,
            when: always,
            act: |page, app, item, key| page.jump_scene_view_bar(app, item.step_of(key)),
        },
        Offer {
            binding: &Keys::TO_PLAYED,
            when: |page, _| page.scene_view_shows_written() == Some(true),
            act: |page, app, _, _| page.switch_scene_view(app),
        },
        Offer {
            binding: &Keys::TO_WRITTEN,
            when: |page, _| page.scene_view_shows_written() == Some(false),
            act: |page, app, _, _| page.switch_scene_view(app),
        },
        Offer {
            binding: &Keys::INSET_ZOOM,
            when: always,
            act: |page, _, item, key| page.zoom_scene_view(item.step_of(key)),
        },
        Offer {
            binding: &Keys::INSET_SCROLL,
            when: always,
            act: |page, _, item, key| page.scroll_scene_view(item.step_of(key)),
        },
    ],
};

/// The keys while a visualizer shows over the clips.
pub(super) static VISUALIZER: Offers<ArrangePage> = Offers {
    class: &Keys::CLASS,
    table: &[
        Offer {
            binding: &Keys::TO_CLIPS,
            when: always,
            act: |page, _, _, _| page.hide_visualizer(),
        },
        Offer {
            binding: &Keys::STEP_VISUALIZER,
            when: always,
            act: |page, app, item, key| page.step_visualizer(app, item.step_of(key)),
        },
        Offer {
            binding: &Keys::VISUALIZER,
            when: always,
            act: |page, app, _, _| page.next_visualizer(app),
        },
    ],
};

/// Stop everything playing, saying so.
fn stop_playing(app: &mut App) {
    app.transport.stop_all();
    app.say(llamatron_strings::messages::MSG_STOPPED);
}

/// Where each key is offered, by what the cursor is on.
impl ArrangePage {
    /// The keys of the mode Arrange is in.
    pub(super) fn offers(&self, app: &App) -> &'static Offers<ArrangePage> {
        if self.shows_visualizer() {
            &VISUALIZER
        } else if self.inset.is_some() {
            &SCENE_VIEW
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
        Some(Self::clip(app, self.row.get() as usize, &track).is_some())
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

    /// Whether Scene View shows the written clips rather than the played ones, where it is open.
    fn scene_view_shows_written(&self) -> Option<bool> {
        self.inset.as_ref().map(|inset| inset.is_written())
    }
}

/// What each key does, where no other part of Arrange does it already.
impl ArrangePage {
    /// ESC: lets go of what was cut, nothing moved, or leaves the page.
    fn back(&mut self, app: &mut App) {
        if self.cut.take().is_some() {
            app.say(llamatron_strings::messages::MSG_CUT_LET_GO);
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
        let page = crate::pages::arrange::scene_page::ScenePage {
            index: self.scene_index(),
        };
        app.show_page(Box::new(crate::pages::field_page::FieldPage::new(page)));
    }

    fn open_scene_view(&mut self, app: &mut App) {
        let scene = self.scene_index();
        self.inset = Some(crate::pages::arrange::scene_view::SceneView::new(
            app, scene,
        ));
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
        self.picked = Some(crate::ui::stepping::stepped_place(
            picked,
            count,
            crate::ui::stepping::arrow_step(key),
        ));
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

    fn move_in_scene_view(&mut self, app: &App, key: &str) {
        if let Some(inset) = &mut self.inset {
            inset.move_cursor(app, key);
        }
    }

    fn jump_scene_view_bar(&mut self, app: &App, step: crate::ui::stepping::Step) {
        if let Some(inset) = &mut self.inset {
            inset.jump_bar(app, step);
        }
    }

    fn switch_scene_view(&mut self, app: &App) {
        if let Some(inset) = &mut self.inset {
            inset.switch(app);
        }
    }

    fn zoom_scene_view(&mut self, step: crate::ui::stepping::Step) {
        if let Some(inset) = &mut self.inset {
            inset.zoom_by(step);
        }
    }

    fn scroll_scene_view(&mut self, step: crate::ui::stepping::Step) {
        if let Some(inset) = &mut self.inset {
            inset.scroll_sidebar(step);
        }
    }
}
