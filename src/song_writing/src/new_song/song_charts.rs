// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The charts a new song's fields are read from, written once for each change of its choices: the song as chosen, and
//! the songs its subgenre would write where a person had left a choice to it, which such a field shows.

use std::sync::Arc;

use llamatron_core::editing::described::HasSettings as _;

use crate::chart::Chart;
use crate::choices::{TraitsRow, WizardChoices, WizardChoicesContext, KEY, SCALE, TEMPO};
use crate::new_song::parts::SongPart;
use crate::traits::given::RhythmPlayer;

/// The chart of the song as chosen; that with its key and tempo left to the subgenre; that with its scale left to it;
/// and that with its tunes' melody method and structures left to it.
#[derive(Clone)]
pub(super) struct SongCharts {
    chosen: Arc<Chart>,
    drawn_key: Arc<Chart>,
    drawn_scale: Arc<Chart>,
    drawn_composition: Arc<Chart>,
}

/// How the choices a person made in one place are left to the subgenre.
type Leave = fn(&mut WizardChoices);

/// The chart of some choices with those a person made in one place left to the subgenre; the chart as chosen where
/// the person made none there.
fn drawn_chart(choices: &WizardChoices, chosen: &Arc<Chart>, leave: Option<Leave>) -> Arc<Chart> {
    let Some(leave) = leave else { return Arc::clone(chosen) };
    let mut left = choices.clone();
    leave(&mut left);
    Arc::new(Chart::write(&left))
}

fn leave_key(choices: &mut WizardChoices) {
    choices.unset(&KEY);
    choices.unset(&TEMPO);
}

impl SongCharts {
    /// The charts of some choices, a choice a person left to the subgenre read from the chart as chosen.
    pub(super) fn new(choices: &WizardChoices) -> SongCharts {
        let chosen = Arc::new(Chart::write(choices));
        let has_key = choices.own(&KEY).is_some() || choices.own(&TEMPO).is_some();
        let has_scale = choices.own(&SCALE).is_some();
        let has_composition = choices.composition().has_choices();
        let drawn = |is_chosen: bool, leave: Leave| {
            drawn_chart(choices, &chosen, is_chosen.then_some(leave))
        };
        SongCharts {
            drawn_key: drawn(has_key, leave_key),
            drawn_scale: drawn(has_scale, |left| left.unset(&SCALE)),
            drawn_composition: drawn(has_composition, |left| {
                left.composition_mut().leave_choices_to_the_subgenre();
            }),
            chosen,
        }
    }

    /// The song as chosen.
    pub(super) fn chosen(&self) -> &Chart {
        &self.chosen
    }

    /// Where the choices of a part of the song stand.
    pub(super) fn context(&self, part: SongPart) -> WizardChoicesContext<'_> {
        let place = match part {
            SongPart::Player(place) | SongPart::Traits(RhythmPlayer::Member(place), _) => place,
            _ => 0,
        };
        let row = match part {
            SongPart::Traits(playing, row) => {
                self.chosen.played_row(playing, row).map(|played| TraitsRow { playing, played })
            }
            _ => None,
        };
        let node = match part {
            SongPart::Tune(node) => Some(node),
            _ => None,
        };
        WizardChoicesContext {
            chart: &self.chosen,
            drawn_key: &self.drawn_key,
            drawn_scale: &self.drawn_scale,
            drawn_composition: &self.drawn_composition,
            place,
            node,
            row,
        }
    }
}
