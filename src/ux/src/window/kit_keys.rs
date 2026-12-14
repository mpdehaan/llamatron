// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit's grid by keys, on a kit pattern's Kit tab, as the tracker's kit grid takes them. On the voices, Space and
//! ENTER put a hit of the last velocity stepped to on the cursor's step or take it away, `Bksp` takes it away, and `[`
//! and `]` step its velocity; on the lanes, `[` and `]` step the lane's number, ENTER asks it in a box, Space and ENTER
//! flip Accent, and `Bksp` clears Chance. H plays the cursor's voice and I opens the instrument that plays the pattern on its
//! Instrument side, both the pattern page's actions. Each change is one step of the set's history; a refusal is lit in the
//! status.

use llamatron_session::pattern_page::kit::edits::KitAct;
use llamatron_session::pattern_page::kit::lane::KitLane;
use llamatron_session::pattern_page::kit::KitFocus;
use llamatron_session::playback::realtime::preview::PatternToHear;
use llamatron_strings::text::labels::MSG_INSTRUMENT_SIDE;

use crate::keys::constants::{BACKSPACE, ENTER, LEFT_BRACKET, RIGHT_BRACKET, SPACE};
use crate::looks::bespoke::pattern::{shown_pattern, UiPatternTab, UiShownPattern};
use crate::subwindows::confirmation::UiConfirmation;
use crate::window::page_address::UiPageAddress;
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

/// What a key does on a kit's grid where the cursor's part and lane are.
enum UiKitKey {
    Act(KitAct),
    AskNumber,
}

/// What a key does on a kit's grid, by the part the cursor is in and its lane there; none for a key it takes no act from.
fn kit_key_of(part: KitFocus, lane: KitLane, key: &str) -> Option<UiKitKey> {
    Some(match (part, lane, key) {
        (_, _, LEFT_BRACKET) => UiKitKey::Act(KitAct::Less),
        (_, _, RIGHT_BRACKET) => UiKitKey::Act(KitAct::More),
        (KitFocus::Voices, _, SPACE | ENTER) => UiKitKey::Act(KitAct::Hit),
        (KitFocus::Voices, _, BACKSPACE) => UiKitKey::Act(KitAct::Erase),
        (KitFocus::Lanes, KitLane::Accent, SPACE | ENTER) => UiKitKey::Act(KitAct::Accent),
        (KitFocus::Lanes, KitLane::Chance, BACKSPACE) => UiKitKey::Act(KitAct::ClearChance),
        (KitFocus::Lanes, KitLane::Velocity | KitLane::Chance, ENTER) => UiKitKey::AskNumber,
        _ => return None,
    })
}

impl UiWindow {
    /// A key on a kit's grid; false for a key the grid takes nothing from.
    pub(crate) fn press_on_kit(&mut self, shown: &UiShownPattern, key: &str) -> bool {
        let kit = shown.view.kit();
        let Some(kit_key) = kit_key_of(kit.part(), kit.lane(), key) else { return false };
        match kit_key {
            UiKitKey::Act(act) => self.act_on_kit(shown, act),
            UiKitKey::AskNumber => self.ask_lane_number(shown),
        }
        true
    }

    /// An act on the hit under the cursor, one undo step; a velocity stepped is the next hit's.
    fn act_on_kit(&mut self, shown: &UiShownPattern, act: KitAct) {
        let Some(edit) = shown.page(&self.session.document).kit_edit(act) else { return };
        if let (KitAct::Less | KitAct::More, Some(hit)) = (act, edit.hit) {
            self.trail.top_mut().pattern.kit_mut().keep_velocity(hit.velocity);
        }
        let made = self.session.document.make_kit_edit(&shown.name, &edit);
        self.finish_pattern_edit(made);
    }

    /// ENTER on a lane's number: the number asked in a box holding it.
    fn ask_lane_number(&mut self, shown: &UiShownPattern) {
        let Some(hit) = shown.page(&self.session.document).hit() else { return };
        let lane = shown.view.kit().lane();
        let asked = UiQuestion::LaneNumber(shown.name.clone());
        let confirmation = UiConfirmation::of_question(asked, lane.title(), Vec::new());
        self.confirm(confirmation.with_text(lane.number(hit).to_string()));
    }

    /// The number typed into the cursor's lane, written to its hit.
    pub(crate) fn type_lane_number(&mut self, text: &str) {
        let Some(shown) = shown_pattern(&self.session.document, self.trail.top()) else { return };
        let made = match shown.page(&self.session.document).kit_edit_typed(text) {
            Ok(Some(edit)) => self.session.document.make_kit_edit(&shown.name, &edit),
            Ok(None) => return,
            Err(refusal) => Err(refusal),
        };
        self.finish_pattern_edit(made);
    }

    /// H: the cursor's voice played once at its hit's velocity, or the last stepped to.
    pub(crate) fn hear_voice(&mut self) {
        let Some(shown) = shown_pattern(&self.session.document, self.trail.top()) else { return };
        let page = shown.page(&self.session.document);
        let sound = page.kit_row().sound;
        let velocity = page.hit().map_or(shown.view.kit().velocity(), |hit| hit.velocity);
        let listened = PatternToHear { pattern: shown.name.clone(), opened_track: None };
        let heard = self.session.hear_voice(&listened, (sound, velocity)).map(|()| String::new());
        let said = self.listened(heard);
        self.say_started(said);
    }

    /// Whether a kit's grid is shown whose instrument a track plays it through, which I opens.
    pub(crate) fn has_kit_instrument(&self) -> bool {
        let shown = shown_pattern(&self.session.document, self.trail.top());
        shown.is_some_and(|shown| {
            shown.tab == UiPatternTab::Kit
                && shown.page(&self.session.document).kit_track().is_some()
        })
    }

    /// I: the track whose instrument plays the pattern opened on its Instrument side.
    pub(crate) fn open_kit_instrument(&mut self) {
        let shown = shown_pattern(&self.session.document, self.trail.top());
        let Some(track) = shown.and_then(|shown| shown.page(&self.session.document).kit_track())
        else {
            return;
        };
        if self.open(UiPageAddress::Track { track }) {
            self.trail.top_mut().tab = Some(MSG_INSTRUMENT_SIDE.to_string());
        }
    }
}
