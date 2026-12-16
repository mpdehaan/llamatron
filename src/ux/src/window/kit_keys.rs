// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit's grid by keys, on a kit pattern's Kit tab, as the tracker's kit grid takes them. On the voices, Space and
//! ENTER put a hit of the last velocity stepped to on the cursor's step or take it away, `Bksp` takes it away, and `[`
//! and `]` step its velocity; on the lanes, `[` and `]` step the lane's number, ENTER asks it in a box, Space and ENTER
//! flip Accent, and `Bksp` clears Chance. H plays the cursor's voice and I opens the instrument that plays the pattern on its
//! Instrument side, both the pattern page's actions. Each change is the model's operation, one step of the set's
//! history; a refusal is shown as every refusal is.

use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::prompt::Answer;
use llamatron_model::constants::tabs::{self, INSTRUMENT_SIDE};
use llamatron_model::objects::pattern::hit_edits::{
    CLEAR_CHANCE, ERASE_HIT, FLIP_ACCENT, LOWER_HIT, PUT_OR_TAKE_HIT, RAISE_HIT, TYPE_HIT_NUMBER,
};
use llamatron_model::objects::pattern::kit_lanes::KitLane;
use llamatron_playback::realtime::preview::PatternToHear;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::pattern_page::kit::KitFocus;
use llamatron_session::pattern_page::questions::PageQuestion;

use crate::looks::bespoke::pattern::UiShownPattern;
use crate::window::UiWindow;

/// What a key does on a kit's grid where the cursor's part and lane are: an edit of the hit, one stepping its number,
/// whose velocity the next hit put in starts at, or the lane's number asked.
enum UiKitKey {
    Edit(&'static Operation),
    Step(&'static Operation),
    AskNumber,
}

/// What a key does on a kit's grid, by the part the cursor is in and its lane there; none for a key it takes no act from.
fn kit_key_of(part: KitFocus, lane: KitLane, key: Key) -> Option<UiKitKey> {
    Some(match (part, lane, key) {
        (_, _, Key::Character('[')) => UiKitKey::Step(&LOWER_HIT),
        (_, _, Key::Character(']')) => UiKitKey::Step(&RAISE_HIT),
        (KitFocus::Voices, _, Key::Space | Key::Enter) => UiKitKey::Edit(&PUT_OR_TAKE_HIT),
        (KitFocus::Voices, _, Key::Backspace) => UiKitKey::Edit(&ERASE_HIT),
        (KitFocus::Lanes, KitLane::Accent, Key::Space | Key::Enter) => UiKitKey::Edit(&FLIP_ACCENT),
        (KitFocus::Lanes, KitLane::Chance, Key::Backspace) => UiKitKey::Edit(&CLEAR_CHANCE),
        (KitFocus::Lanes, KitLane::Velocity | KitLane::Chance, Key::Enter) => UiKitKey::AskNumber,
        _ => return None,
    })
}

impl UiWindow {
    /// A key on a kit's grid, its edit the model's operation on the hit under the cursor, one undo step; false for a
    /// key the grid takes nothing from.
    pub(crate) fn press_on_kit(&mut self, shown: &UiShownPattern, key: Key) -> bool {
        let kit = shown.view.kit();
        let Some(kit_key) = kit_key_of(kit.part(), kit.lane(), key) else { return false };
        let target = Target::Hit(shown.page(&self.session.document).kit_place());
        match kit_key {
            UiKitKey::Edit(operation) => {
                self.run_on_cell(operation, target);
            }
            UiKitKey::Step(operation) => {
                self.run_on_cell(operation, target);
                self.keep_stepped_velocity();
            }
            UiKitKey::AskNumber => self.ask_lane_number(shown),
        }
        true
    }

    /// The velocity of the hit under the cursor, just stepped, is the next hit's.
    fn keep_stepped_velocity(&mut self) {
        let Some(shown) = self.shown_pattern() else { return };
        if let Some(hit) = shown.page(&self.session.document).hit() {
            self.session
                .navigation
                .trail_mut()
                .top_mut()
                .pattern
                .kit_mut()
                .keep_velocity(hit.velocity);
        }
    }

    /// ENTER on a lane's number: the number asked in a box holding it.
    fn ask_lane_number(&mut self, shown: &UiShownPattern) {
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

    /// H: the cursor's voice played once at its hit's velocity, or the last stepped to.
    pub(crate) fn hear_voice(&mut self) {
        let Some(shown) = self.shown_pattern() else { return };
        let page = shown.page(&self.session.document);
        let sound = page.kit_row().sound;
        let velocity = page.hit().map_or(shown.view.kit().velocity(), |hit| hit.velocity);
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
