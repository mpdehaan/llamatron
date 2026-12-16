// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit's grid's commands, on a kit pattern's Kit tab (what a key does on a
//! cell is the session's): the velocity a hit is stepped to kept for stepping a hit at the Default velocity, a lane's
//! number asked in a box and
//! typed into its hit. H plays the cursor's voice and I opens the instrument that plays the pattern on its Instrument
//! side, both the pattern page's actions. Each change is the model's operation, one step of the set's history; a
//! refusal is shown as every refusal is.

use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::constants::tabs::{self, INSTRUMENT_SIDE};
use llamatron_model::objects::pattern::hit_edits::TYPE_HIT_NUMBER;
use llamatron_model::objects::pattern::kit_hits::HitVelocity;
use llamatron_playback::realtime::preview::PatternToHear;
use llamatron_session::commands::host::CommandHost as _;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::pattern_page::questions::PageQuestion;

use crate::looks::bespoke::pattern::UiShownPattern;
use crate::window::UiWindow;

impl UiWindow {
    /// The velocity of the hit under the cursor, just stepped, is the one a hit at the Default velocity steps from next.
    pub(crate) fn keep_stepped_velocity(&mut self) {
        let Some(shown) = self.shown_pattern() else { return };
        let velocity = shown.page(&self.session.document).hit().map(|hit| hit.velocity);
        if let Some(HitVelocity::Own(velocity)) = velocity {
            self.session.navigation.trail_mut().top_mut().pattern.keep_velocity(velocity);
        }
    }

    /// A hit just put on the kit's voice under the cursor: that voice's hits shown in the lanes from now on; nothing
    /// where the hit there was taken away.
    pub(crate) fn note_put_voice(&mut self) {
        let Some(shown) = self.shown_pattern() else { return };
        if shown.page(&self.session.document).hit().is_some() {
            self.session.navigation.trail_mut().top_mut().pattern.note_put_voice();
        }
    }

    /// ENTER on a lane's number: the number asked in a box holding it.
    pub(crate) fn ask_lane_number(&mut self, shown: &UiShownPattern) {
        if let Some(prompt) = shown.page(&self.session.document).lane_prompt() {
            self.ask_on_page(PageQuestion::Lane, prompt);
        }
    }

    /// The number typed into the cursor's lane, written to its hit.
    pub(crate) fn type_lane_number(&mut self, text: &str) {
        let Some(shown) = self.shown_pattern() else { return };
        let target = Target::Hit(shown.page(&self.session.document).kit_place());
        let answers = vec![Answer::Text(text.to_string())];
        self.answer_on_cell(&TYPE_HIT_NUMBER, Request { target, answers });
    }

    /// H: the cursor's voice played once at its hit's own velocity, or the last stepped to.
    pub(crate) fn hear_voice(&mut self) {
        let Some(shown) = self.shown_pattern() else { return };
        let page = shown.page(&self.session.document);
        let sound = page.kit_row().sound;
        let stepped = shown.view.velocity();
        let velocity = page.hit().map_or(stepped, |hit| hit.velocity.or_default(stepped));
        let listened = PatternToHear { pattern: shown.name.clone(), opened_track: None };
        let session = &mut self.session;
        let heard = session.playback.hear_voice(&session.document, &listened, (sound, velocity));
        let heard = heard.map(|()| String::new());
        self.say_started(Some(heard));
    }

    /// Whether a kit's grid is shown whose instrument a track plays it through, which I opens.
    pub(crate) fn has_kit_instrument(&self) -> bool {
        let shown = self.shown_pattern();
        shown.is_some_and(|shown| {
            shown.tab == tabs::KIT && shown.page(&self.session.document).kit_track().is_some()
        })
    }

    /// I: the track whose instrument plays the pattern opened on its Instrument side.
    pub(crate) fn open_kit_instrument(&mut self) {
        let shown = self.shown_pattern();
        let Some(track) = shown.and_then(|shown| shown.page(&self.session.document).kit_track())
        else {
            return;
        };
        if self.open(PageAddress::Track { track }) {
            self.session.navigation.trail_mut().top_mut().tab = Some(INSTRUMENT_SIDE);
        }
    }
}
