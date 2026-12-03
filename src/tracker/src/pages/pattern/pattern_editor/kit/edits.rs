// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes the hits of a kit pattern, plays a voice, and opens the kit's instrument.

use llamatron_model::objects::instrument_keys::HoldingTrack;
use llamatron_model::objects::instrument_previews::is_preview;
use llamatron_model::objects::kit_hits::KitHit;
use llamatron_names::fill;
use llamatron_strings::{errors, named, synths};

use super::lane::Lane;
use crate::dialogs::{typed_integer, Answer, MessageDialog, PromptDialog};
use crate::document::listened_instrument::ListenedInstrument;
use crate::keybindings::InstrumentEditor as InstrumentEditorKeys;
use crate::keys::stepping::Step;
use crate::page_core::app::{App, TrackSide};
use crate::pages::arrange::track_sides::{track_page, SideCursor};
use crate::pages::pattern::pattern_editor::PatternEditor;
use crate::pages::pattern::whole_pattern::change_pattern;
use crate::playback::realtime::preview::PatternPreview;

/// How much `[` and `]` change a hit's velocity on the grid, where a velocity is one of three blocks.
const GRID_VELOCITY_STEP: i64 = 10;
const LANE_STEP: i64 = 1;

impl PatternEditor {
    fn store_hit(&self, app: &mut App, hit: Option<KitHit>) {
        let sound = self.kit_row(app).sound;
        let step = self.cursor_step(app);
        change_pattern(app, &self.name, |pattern| {
            let stored = pattern.set_hit(sound, step, hit);
            stored.map_err(|problem| problem.message)
        });
    }

    pub(in crate::pages::pattern::pattern_editor) fn toggle_hit(&mut self, app: &mut App) {
        let hit = match self.hit(app) {
            Some(_) => None,
            None => Some(KitHit {
                velocity: self.kit.velocity,
                accent: false,
                chance: None,
            }),
        };
        self.store_hit(app, hit);
    }

    pub(in crate::pages::pattern::pattern_editor) fn erase_hit(&self, app: &mut App) {
        self.store_hit(app, None);
    }

    pub(in crate::pages::pattern::pattern_editor) fn step_hit_velocity(
        &mut self,
        app: &mut App,
        step: Step,
    ) {
        self.step_hit(app, Lane::Velocity, step.offset() * GRID_VELOCITY_STEP);
    }

    pub(in crate::pages::pattern::pattern_editor) fn step_lane(
        &mut self,
        app: &mut App,
        step: Step,
    ) {
        self.step_hit(app, self.kit.lane, step.offset() * LANE_STEP);
    }

    fn step_hit(&mut self, app: &mut App, lane: Lane, change: i64) {
        let Some(hit) = self.hit(app) else { return };
        let (lowest, highest) = lane.range();
        let number = (lane.number(hit) + change).clamp(lowest, highest);
        let changed = lane.with_number(hit, number);
        self.kit.velocity = changed.velocity;
        self.store_hit(app, Some(changed));
    }

    pub(in crate::pages::pattern::pattern_editor) fn toggle_hit_accent(&self, app: &mut App) {
        let Some(hit) = self.hit(app) else { return };
        let accent = !hit.accent;
        self.store_hit(app, Some(KitHit { accent, ..hit }));
    }

    pub(in crate::pages::pattern::pattern_editor) fn clear_hit_chance(&self, app: &mut App) {
        let Some(hit) = self.hit(app) else { return };
        let chance = None;
        self.store_hit(app, Some(KitHit { chance, ..hit }));
    }

    pub(in crate::pages::pattern::pattern_editor) fn ask_lane_number(&self, app: &mut App) {
        let Some(hit) = self.hit(app) else { return };
        let lane = self.kit.lane;
        let name = self.name.clone();
        let sound = self.kit_row(app).sound;
        let step = self.cursor_step(app);
        let then = move |app: &mut App, answer: &Answer| {
            let Answer::Typed(text) = answer else {
                return;
            };
            let Some(number) = typed_integer(app, text) else {
                return;
            };
            let (lowest, highest) = lane.range();
            if !(lowest..=highest).contains(&number) {
                let words = [
                    (fill::ROW, lane.label().as_str().into()),
                    (fill::LOW, lowest.into()),
                    (fill::HIGH, highest.into()),
                ];
                app.refuse(&named(errors::ERR_ROW_OUT_OF_RANGE, &words));
                return;
            }
            change_pattern(app, &name, |pattern| {
                let changed = lane.with_number(hit, number);
                let stored = pattern.set_hit(sound, step, Some(changed));
                stored.map_err(|problem| problem.message)
            });
        };
        let number = lane.number(hit).to_string();
        let prompt = PromptDialog::new(lane.title(), &number).then(Box::new(then));
        app.show_dialog(Box::new(prompt));
    }

    pub(in crate::pages::pattern::pattern_editor) fn hear_voice(&self, app: &mut App) {
        let listened = self.listened();
        if let Some(refusal) = PatternPreview::refusal(&app.document, &listened) {
            app.refuse(&refusal);
            return;
        }
        let sound = self.kit_row(app).sound;
        let velocity = self.hit(app).map_or(self.kit.velocity, |hit| hit.velocity);
        let started = app
            .preview
            .play_voice(&app.document, &listened, (sound, velocity));
        if let Err(problem) = started {
            app.show_dialog(Box::new(MessageDialog::new(
                errors::ERR_CANT_PLAY_TITLE,
                vec![problem],
            )));
        }
    }

    /// The track whose instrument plays the pattern, if the current song has one.
    fn kit_track(&self, app: &App) -> Option<String> {
        let opened = self.opened_track.as_deref();
        let ListenedInstrument::Held(key) = app.document.listened_instrument(&self.name, opened)
        else {
            return None;
        };
        HoldingTrack::of_key(&key).map(|held| held.track.to_string())
    }

    /// Whether the instrument has a page to open; a preview pattern was opened from it.
    pub(in crate::pages::pattern::pattern_editor) fn has_kit_track(&self, app: &App) -> bool {
        !is_preview(&self.name) && self.kit_track(app).is_some()
    }

    pub(in crate::pages::pattern::pattern_editor) fn open_kit_instrument(&self, app: &mut App) {
        let Some(track) = self.kit_track(app) else {
            return;
        };
        app.session.kit_voice = self.kit.voice;
        let tabs = &mut app.session.chosen_tabs;
        let tab = synths::MSG_OSCILLATORS_TAB.to_string();
        tabs.insert(InstrumentEditorKeys::CLASS.name.to_string(), tab);
        let page = track_page(app, &track, TrackSide::Instrument, SideCursor::InSide);
        app.show_page(page);
    }
}
