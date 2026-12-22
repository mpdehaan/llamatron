// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chip voice's phase and the second oscillator's that rings or syncs it, moved through a sample from one edge to the
//! next, each edge met at its own moment.

use crate::dsp::HALF;

/// The two phases, each a share of its cycle.
#[derive(Clone, Copy, Default)]
pub(crate) struct Phases {
    pub(crate) own: f64,
    pub(crate) second: f64,
}

/// How far each phase moves a sample, and where the voice's own starts again as the second's cycle ends, where the
/// second syncs it.
#[derive(Clone, Copy)]
pub(crate) struct Paces {
    pub(crate) own: f64,
    pub(crate) second: f64,
    pub(crate) synced_to: Option<f64>,
}

/// What a voice's phase has met.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PhaseEdge {
    /// The edge of its own that it was told of.
    Own,
    /// The start or the middle of the second oscillator's cycle.
    Second,
}

impl Phases {
    /// Move to the first edge met in the share of the sample left, taking the time it took from that share: the voice's
    /// own at a phase given, or the second oscillator's. None, and the sample's end, where no edge comes before it, and
    /// where a pace that is not a number leaves no edge to meet.
    #[inline]
    pub(crate) fn move_to_edge(
        &mut self,
        paces: Paces,
        own_edge: f64,
        left: &mut f64,
    ) -> Option<PhaseEdge> {
        let second_edge = if self.second < HALF { HALF } else { 1.0 };
        let to_own = (own_edge - self.own) / paces.own;
        let to_second = (second_edge - self.second) / paces.second;
        let to_edge = to_own.min(to_second);
        let is_met = to_edge <= *left;
        let moved = if is_met { to_edge.max(0.0) } else { *left };
        self.own += moved * paces.own;
        self.second += moved * paces.second;
        *left -= moved;
        if !is_met {
            return None;
        }
        if to_own < to_second {
            self.own = if own_edge < 1.0 { own_edge } else { 0.0 };
            return Some(PhaseEdge::Own);
        }
        self.second = if second_edge < 1.0 { HALF } else { 0.0 };
        if self.second == 0.0 {
            self.own = paces.synced_to.unwrap_or(self.own);
        }
        Some(PhaseEdge::Second)
    }

    /// Whether the second oscillator is in the half of its cycle that turns a rung wave over.
    #[inline]
    pub(crate) fn turns_over(&self) -> bool {
        self.second >= HALF
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pitch that is not a number ends the sample with no edge met, in place of a panic or a loop without end.
    #[test]
    fn a_pace_that_is_not_a_number_meets_no_edge() {
        let paces = Paces { own: f64::NAN, second: f64::NAN, synced_to: Some(0.0) };
        let mut left = 1.0;
        let met = Phases::default().move_to_edge(paces, 1.0, &mut left);
        assert!(met.is_none() && left == 0.0);
    }
}
