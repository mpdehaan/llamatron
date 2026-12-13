// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An envelope's drawing: a note's stages, read from the envelope's own code, laid out across a box so that every
//! stage shows, the shortest attack beside the longest release.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The share of the box's width a sustain takes, which lasts as long as the key is held.
const SUSTAIN_SHARE: f64 = 0.16;
/// The least share of the box's width a moving stage takes, however short beside the others.
const LEAST_STAGE_SHARE: f64 = 0.07;

/// What the key is doing through a stage: held while the level moves, held while it stays (the sustain), or let go.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiNotePart {
    Held,
    Sustained,
    Released,
}

/// One stage as the envelope's code reads it: its part, its length in seconds, and its levels at even times across
/// it, 0 silent and 1 full.
pub struct UiStageLevels {
    pub part: UiNotePart,
    pub seconds: f64,
    pub levels: Vec<f64>,
}

/// A drawn envelope: its stages from left to right, together filling the box.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiEnvelopeDrawing {
    pub stages: Vec<UiDrawnStage>,
}

/// A stage drawn: its part, and its points from left to right.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDrawnStage {
    pub part: UiNotePart,
    pub points: Vec<UiDrawnPoint>,
}

/// A point of a drawn envelope, as shares of its box: across from the left, and up from the bottom.
#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiDrawnPoint {
    pub x: f64,
    pub y: f64,
}

impl UiEnvelopeDrawing {
    /// A note's stages laid out across the box: each sustain a fixed share, each moving stage a share of the rest by its
    /// length but never less than the least, and the levels scaled so that the highest, or full, reaches the top.
    pub fn of(stages: &[UiStageLevels]) -> UiEnvelopeDrawing {
        let widths = stage_widths(stages);
        let levels = stages.iter().flat_map(|stage| &stage.levels);
        let top = levels.fold(1.0_f64, |top, level| top.max(*level));
        let mut left = 0.0;
        let mut drawn = Vec::new();
        for (stage, width) in stages.iter().zip(widths) {
            let last = stage.levels.len().saturating_sub(1).max(1) as f64;
            let point = |(step, level): (usize, &f64)| UiDrawnPoint {
                x: left + width * step as f64 / last,
                y: level.max(0.0) / top,
            };
            let points = stage.levels.iter().enumerate().map(point).collect();
            drawn.push(UiDrawnStage { part: stage.part, points });
            left += width;
        }
        UiEnvelopeDrawing { stages: drawn }
    }
}

/// Each stage's share of the box's width: the sustains theirs, then the moving stages the rest by their lengths, a
/// stage that would be narrower than the least given the least and the others the rest again, until none is.
fn stage_widths(stages: &[UiStageLevels]) -> Vec<f64> {
    let is_moving = |stage: &UiStageLevels| stage.part != UiNotePart::Sustained;
    let sustains = stages.iter().filter(|stage| !is_moving(stage)).count() as f64;
    let room = 1.0 - SUSTAIN_SHARE * sustains;
    let mut is_least = vec![false; stages.len()];
    loop {
        let free =
            stages.iter().zip(&is_least).filter(|(stage, least)| is_moving(stage) && !**least);
        let free_seconds: f64 = free.clone().map(|(stage, _)| stage.seconds).sum();
        let free_count = free.count() as f64;
        let leasts = is_least.iter().filter(|least| **least).count() as f64;
        let free_room = room - LEAST_STAGE_SHARE * leasts;
        let width = |(stage, least): (&UiStageLevels, &bool)| match (is_moving(stage), *least) {
            (false, _) => SUSTAIN_SHARE,
            (true, true) => LEAST_STAGE_SHARE,
            (true, false) if free_seconds > 0.0 => free_room * stage.seconds / free_seconds,
            (true, false) => free_room / free_count,
        };
        let widths: Vec<f64> = stages.iter().zip(&is_least).map(width).collect();
        let narrow: Vec<usize> = (0..stages.len())
            .filter(|place| is_moving(&stages[*place]) && !is_least[*place])
            .filter(|place| widths[*place] < LEAST_STAGE_SHARE)
            .collect();
        if narrow.is_empty() {
            return widths;
        }
        for place in narrow {
            is_least[place] = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVELS: usize = 8;
    /// The shortest attack and the longest release a setting allows, in seconds; two stages of one to three seconds,
    /// sharing the box by quarters; a level half again above full; and how near two shares are to be the same.
    const SHORTEST: f64 = 0.001;
    const LONGEST: f64 = 10.0;
    const ONE_SECOND: f64 = 1.0;
    const THREE_SECONDS: f64 = 3.0;
    const QUARTER: f64 = 0.25;
    const ABOVE_FULL: f64 = 1.5;
    const SAME: f64 = 1e-9;
    const RELEASE_PLACE: usize = 2;

    fn stage(part: UiNotePart, seconds: f64, from: f64, to: f64) -> UiStageLevels {
        let last = (LEVELS - 1) as f64;
        let levels = (0..LEVELS).map(|step| from + (to - from) * step as f64 / last).collect();
        UiStageLevels { part, seconds, levels }
    }

    fn widths(drawing: &UiEnvelopeDrawing) -> Vec<f64> {
        let width = |stage: &UiDrawnStage| {
            let xs: Vec<f64> = stage.points.iter().map(|point| point.x).collect();
            xs[xs.len() - 1] - xs[0]
        };
        drawing.stages.iter().map(width).collect()
    }

    /// A 1 ms attack beside a 10 s release still shows, at the least share, the release taking the rest; the stages
    /// fill the box from its left edge to its right.
    #[test]
    fn the_shortest_stage_shows_beside_the_longest() {
        let drawing = UiEnvelopeDrawing::of(&[
            stage(UiNotePart::Held, SHORTEST, 0.0, 1.0),
            stage(UiNotePart::Sustained, 0.0, 1.0, 1.0),
            stage(UiNotePart::Released, LONGEST, 1.0, 0.0),
        ]);
        let shares = widths(&drawing);
        assert!((shares[0] - LEAST_STAGE_SHARE).abs() < SAME, "{shares:?}");
        assert!((shares[1] - SUSTAIN_SHARE).abs() < SAME, "{shares:?}");
        assert!((shares.iter().sum::<f64>() - 1.0).abs() < SAME, "{shares:?}");
        let last = drawing.stages[RELEASE_PLACE].points[LEVELS - 1];
        assert_eq!(drawing.stages[0].points[0].x, 0.0);
        assert!((last.x - 1.0).abs() < SAME && last.y == 0.0, "{last:?}");
    }

    /// Stages of like length share the box by their lengths, and a level above full is scaled down to the top.
    #[test]
    fn stages_share_by_length_and_the_highest_level_reaches_the_top() {
        let drawing = UiEnvelopeDrawing::of(&[
            stage(UiNotePart::Held, ONE_SECOND, 0.0, ABOVE_FULL),
            stage(UiNotePart::Held, THREE_SECONDS, ABOVE_FULL, 0.0),
        ]);
        let shares = widths(&drawing);
        let is_quarter = (shares[0] - QUARTER).abs() < SAME;
        assert!(is_quarter && (shares[1] - (1.0 - QUARTER)).abs() < SAME, "{shares:?}");
        let highest = drawing.stages.iter().flat_map(|stage| &stage.points).map(|point| point.y);
        assert_eq!(highest.fold(0.0, f64::max), 1.0);
    }
}
