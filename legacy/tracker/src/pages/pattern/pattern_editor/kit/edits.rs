// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes the hits of a kit pattern, plays a voice, and opens the kit's instrument.

use llamatron_model::objects::instrument_previews::is_preview;
use llamatron_session::pattern_page::kit::edits::KitAct;
use llamatron_session::pattern_page::PatternPage;
use llamatron_session::playback::launches::ListenRefusal;
use llamatron_strings::{errors, synths};

use crate::dialogs::{MessageDialog, PromptDialog};
use crate::keybindings::InstrumentEditor as InstrumentEditorKeys;
use crate::keys::stepping::StepWay;
use crate::page_core::app::TrackSide;
use crate::pages::arrange::track_sides::{track_page, SideCursor};
use crate::pages::pattern::pattern_editor::PatternEditor;
use crate::prelude::*;

impl PatternEditor {
    /// An act on the hit under the cursor, made through the session; a stepped velocity is the next hit's.
    fn kit_act(&mut self, app: &mut App, act: KitAct) {
        let Some(edit) = self.page(app).kit_edit(act) else { return };
        if let (KitAct::Less | KitAct::More, Some(hit)) = (act, edit.hit) {
            self.view.kit_mut().keep_velocity(hit.velocity);
        }
        if let Err(refusal) = app.session.document.make_kit_edit(&self.name, &edit) {
            app.refuse(&refusal);
        }
    }

    pub(in crate::pages::pattern::pattern_editor) fn toggle_hit(&mut self, app: &mut App) {
        self.kit_act(app, KitAct::Hit);
    }

    pub(in crate::pages::pattern::pattern_editor) fn erase_hit(&mut self, app: &mut App) {
        self.kit_act(app, KitAct::Erase);
    }

    pub(in crate::pages::pattern::pattern_editor) fn step_hit(
        &mut self,
        app: &mut App,
        step: StepWay,
    ) {
        let act = match step {
            StepWay::Back => KitAct::Less,
            StepWay::Forward => KitAct::More,
        };
        self.kit_act(app, act);
    }

    pub(in crate::pages::pattern::pattern_editor) fn toggle_hit_accent(&mut self, app: &mut App) {
        self.kit_act(app, KitAct::Accent);
    }

    pub(in crate::pages::pattern::pattern_editor) fn clear_hit_chance(&mut self, app: &mut App) {
        self.kit_act(app, KitAct::ClearChance);
    }

    pub(in crate::pages::pattern::pattern_editor) fn ask_lane_number(&self, app: &mut App) {
        let Some(hit) = self.page(app).hit() else { return };
        let lane = self.view.kit().lane();
        let (name, view) = (self.name.clone(), self.view.clone());
        let then = move |app: &mut App, text: &str| {
            let page = PatternPage {
                document: &app.session.document,
                name: &name,
                opened_track: None,
                view: &view,
            };
            let made = match page.kit_edit_typed(text) {
                Ok(Some(edit)) => app.session.document.make_kit_edit(&name, &edit),
                Ok(None) => Ok(()),
                Err(refusal) => Err(refusal),
            };
            if let Err(refusal) = made {
                app.refuse(&refusal);
            }
        };
        let number = lane.number(hit).to_string();
        let prompt = PromptDialog::new(lane.title(), &number).then(then);
        app.show_dialog(Box::new(prompt));
    }

    pub(in crate::pages::pattern::pattern_editor) fn hear_voice(&self, app: &mut App) {
        let sound = self.page(app).kit_row().sound;
        let velocity = self.page(app).hit().map_or(self.view.kit().velocity(), |hit| hit.velocity);
        match app.session.hear_voice(&self.listened(), (sound, velocity)) {
            Ok(()) => {}
            Err(ListenRefusal::Refused(refusal)) => app.refuse(&refusal),
            Err(ListenRefusal::CannotPlay(problem)) => app.show_dialog(Box::new(
                MessageDialog::new(errors::ERR_CANT_PLAY_TITLE, vec![problem]),
            )),
        }
    }

    /// Whether the instrument has a page to open; a preview pattern was opened from it.
    pub(in crate::pages::pattern::pattern_editor) fn has_kit_track(&self, app: &App) -> bool {
        !is_preview(&self.name) && self.page(app).kit_track().is_some()
    }

    pub(in crate::pages::pattern::pattern_editor) fn open_kit_instrument(&self, app: &mut App) {
        let Some(track) = self.page(app).kit_track() else {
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
