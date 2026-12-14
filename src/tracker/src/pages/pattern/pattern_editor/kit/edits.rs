// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes the hits of a kit pattern, plays a voice, and opens the kit's instrument.

use llamatron_model::objects::instrument_owner::InstrumentOwner;
use llamatron_model::objects::instrument_previews::is_preview;
use llamatron_model::objects::kit_hits::KitHit;
use llamatron_session::document::listened_instrument::ListenInstrument;
use llamatron_session::playback::realtime::preview::PatternPreview;
use llamatron_strings::{errors, synths};

use crate::dialogs::{IntegerRange, MessageDialog, PromptDialog};
use crate::keybindings::InstrumentEditor as InstrumentEditorKeys;
use crate::keys::stepping::StepWay;
use crate::page_core::app::TrackSide;
use crate::pages::arrange::track_sides::{track_page, SideCursor};
use crate::pages::pattern::pattern_editor::PatternEditor;
use crate::pages::pattern::whole_pattern::change_pattern;
use crate::prelude::*;

impl PatternEditor {
    fn store_hit(&self, app: &mut App, hit: Option<KitHit>) {
        let sound = self.page(app).kit_row().sound;
        let step = self.page(app).cursor_step();
        change_pattern(app, &self.name, |pattern| {
            let stored = pattern.set_hit(sound, step, hit);
            stored.map_err(|problem| problem.error.into_message())
        });
    }

    pub(in crate::pages::pattern::pattern_editor) fn toggle_hit(&mut self, app: &mut App) {
        let hit = match self.page(app).hit() {
            Some(_) => None,
            None => {
                Some(KitHit { velocity: self.view.kit().velocity(), accent: false, chance: None })
            }
        };
        self.store_hit(app, hit);
    }

    pub(in crate::pages::pattern::pattern_editor) fn erase_hit(&self, app: &mut App) {
        self.store_hit(app, None);
    }

    pub(in crate::pages::pattern::pattern_editor) fn step_hit(
        &mut self,
        app: &mut App,
        step: StepWay,
    ) {
        let Some(hit) = self.page(app).hit() else { return };
        let lane = self.view.kit().stepped_lane();
        let (lowest, highest) = lane.range();
        let number = lane.number(hit) + step.offset() * lane.stride();
        let number = number.clamp(lowest, highest);
        let changed = lane.with_number(hit, number);
        self.view.kit_mut().keep_velocity(changed.velocity);
        self.store_hit(app, Some(changed));
    }

    pub(in crate::pages::pattern::pattern_editor) fn toggle_hit_accent(&self, app: &mut App) {
        let Some(hit) = self.page(app).hit() else { return };
        let accent = !hit.accent;
        self.store_hit(app, Some(KitHit { accent, ..hit }));
    }

    pub(in crate::pages::pattern::pattern_editor) fn clear_hit_chance(&self, app: &mut App) {
        let Some(hit) = self.page(app).hit() else { return };
        let chance = None;
        self.store_hit(app, Some(KitHit { chance, ..hit }));
    }

    pub(in crate::pages::pattern::pattern_editor) fn ask_lane_number(&self, app: &mut App) {
        let Some(hit) = self.page(app).hit() else { return };
        let lane = self.view.kit().lane();
        let name = self.name.clone();
        let sound = self.page(app).kit_row().sound;
        let step = self.page(app).cursor_step();
        let then = move |app: &mut App, text: &str| {
            let (lowest, highest) = lane.range();
            let Some(number) =
                IntegerRange::of_row(&lane.label(), lowest, highest).typed(app, text)
            else {
                return;
            };
            change_pattern(app, &name, |pattern| {
                let changed = lane.with_number(hit, number);
                let stored = pattern.set_hit(sound, step, Some(changed));
                stored.map_err(|problem| problem.error.into_message())
            });
        };
        let number = lane.number(hit).to_string();
        let prompt = PromptDialog::new(lane.title(), &number).then(then);
        app.show_dialog(Box::new(prompt));
    }

    pub(in crate::pages::pattern::pattern_editor) fn hear_voice(&self, app: &mut App) {
        let listened = self.listened();
        if let Some(refusal) = PatternPreview::refusal(&app.session.document, &listened) {
            app.refuse(&refusal);
            return;
        }
        let sound = self.page(app).kit_row().sound;
        let velocity = self.page(app).hit().map_or(self.view.kit().velocity(), |hit| hit.velocity);
        let started =
            app.session.preview.play_voice(&app.session.document, &listened, (sound, velocity));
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
        let ListenInstrument::Held(key) =
            app.session.document.listened_instrument(&self.name, opened)
        else {
            return None;
        };
        InstrumentOwner::of_key(&key).map(|held| held.track.to_string())
    }

    /// Whether the instrument has a page to open; a preview pattern was opened from it.
    pub(in crate::pages::pattern::pattern_editor) fn has_kit_track(&self, app: &App) -> bool {
        !is_preview(&self.name) && self.kit_track(app).is_some()
    }

    pub(in crate::pages::pattern::pattern_editor) fn open_kit_instrument(&self, app: &mut App) {
        let Some(track) = self.kit_track(app) else {
            return;
        };
        app.view.kit_voice = self.view.kit().voice();
        let tabs = &mut app.view.chosen_tabs;
        let tab = synths::MSG_OSCILLATORS_TAB.to_string();
        tabs.insert(InstrumentEditorKeys::CLASS.name.to_string(), tab);
        let page = track_page(app, &track, TrackSide::Instrument, SideCursor::InSide);
        app.show_page(page);
    }
}
