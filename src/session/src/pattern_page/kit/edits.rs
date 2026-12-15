// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a key does on a kit's grid, for every front end: the hit of the voice and the step under the cursor put or
//! taken away, its number in the lane the cursor steps stepped or typed, its accent flipped, and its chance cleared.

use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::typed::WholeRange;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::listened_instrument::{
    listened_instrument, ListenInstrument,
};
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::pattern::kit_hits::KitHit;
use llamatron_strings::errors;

use crate::document::Document;
use crate::pattern_page::PatternPage;

/// What a key does to the hit under a kit's grid's cursor: put one or take it away, take it away, step its number in
/// the lane down or up, flip its accent, or clear its chance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KitAct {
    Hit,
    Erase,
    Less,
    More,
    Accent,
    ClearChance,
}

/// A change of a kit's grid: the voice's sound and the step it is at, and the hit it leaves there, none taken away.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KitEdit {
    pub at: (i64, usize),
    pub hit: Option<KitHit>,
}

impl PatternPage<'_> {
    /// The change an act makes of the hit under the cursor; none where it changes nothing, such as a step of a hit that
    /// is not there.
    pub fn kit_edit(&self, act: KitAct) -> Option<KitEdit> {
        let kit = &self.view.kit;
        let hit = match (act, self.hit()) {
            (KitAct::Hit, Some(_)) | (KitAct::Erase, _) => None,
            (KitAct::Hit, None) => {
                Some(KitHit { velocity: kit.velocity(), accent: false, chance: None })
            }
            (KitAct::Less | KitAct::More, Some(hit)) => {
                let lane = kit.stepped_lane();
                let (lowest, highest) = lane.range();
                let by = if act == KitAct::Less { -1 } else { 1 };
                let number = (lane.number(hit) + by * lane.stride()).clamp(lowest, highest);
                Some(lane.with_number(hit, number))
            }
            (KitAct::Accent, Some(hit)) => Some(KitHit { accent: !hit.accent, ..hit }),
            (KitAct::ClearChance, Some(hit)) => Some(KitHit { chance: None, ..hit }),
            (KitAct::Less | KitAct::More | KitAct::Accent | KitAct::ClearChance, None) => {
                return None
            }
        };
        Some(KitEdit { at: self.kit_place(), hit })
    }

    /// The change a number typed into the cursor's lane makes; none where no hit is there, refused where the text is no
    /// number of the lane's range.
    pub fn kit_edit_typed(&self, text: &str) -> Result<Option<KitEdit>, Refused> {
        let Some(hit) = self.hit() else { return Ok(None) };
        let lane = self.view.kit.lane();
        let (lowest, highest) = lane.range();
        let range = WholeRange { lowest, highest, refusal: errors::ERR_ROW_OUT_OF_RANGE };
        let hit = Some(lane.with_number(hit, range.whole(text, &lane.label())?));
        Ok(Some(KitEdit { at: self.kit_place(), hit }))
    }

    /// The sound of the voice under the cursor, and its step.
    fn kit_place(&self) -> (i64, usize) {
        (self.kit_row().sound, self.cursor_step())
    }
}

impl PatternPage<'_> {
    /// The track whose instrument plays the pattern, where the current song has one.
    pub fn kit_track(&self) -> Option<TrackId> {
        let ListenInstrument::Held(key) =
            listened_instrument(self.document.scope(), self.name, self.opened_track)
        else {
            return None;
        };
        InstrumentOwner::of_key(&key).map(|held| held.track)
    }
}

impl Document {
    /// A change of a kit pattern's grid made, as one change of the pattern.
    pub fn make_kit_edit(&mut self, name: &str, edit: &KitEdit) -> Result<(), Refused> {
        let (sound, step) = edit.at;
        self.change_pattern(name, |pattern| {
            pattern.set_hit(sound, step, edit.hit).map_err(Refused::from)
        })
    }
}
