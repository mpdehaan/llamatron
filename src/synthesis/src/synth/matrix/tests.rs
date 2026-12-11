// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix's tests.

use super::*;
use crate::constants::spec;
use crate::synth::testing::settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits;

/// A Unipolar route moves its destination from 0 to the amount, a Bipolar one from minus it to plus it: an LFO at its
/// lowest moves a Unipolar route's pitch not at all.
#[test]
fn a_unipolar_route_moves_from_nothing_to_its_amount() {
    let half_amount = 50;
    let route = |polarity: &str| {
        ModMatrix::compiled(&[Data::Map(vec![
            (spec::SOURCE.into(), spec::LFO1.into()),
            (spec::DESTINATION.into(), spec::PITCH.into()),
            (spec::AMOUNT.into(), Data::whole(half_amount)),
            (spec::POLARITY.into(), polarity.into()),
        ])])
    };
    let mut sources = SourceValues::default();
    sources.lfos[0] = -1.0;
    let tolerance = 1e-12;
    assert!(route(spec::UNIPOLAR).moved(&sources).pitch.abs() < tolerance);
    assert!(route(spec::BIPOLAR).moved(&sources).pitch < 0.0);
    sources.lfos[0] = 1.0;
    assert!(
        (route(spec::UNIPOLAR).moved(&sources).pitch - route(spec::BIPOLAR).moved(&sources).pitch)
            .abs()
            < tolerance
    );
}

#[test]
fn every_route_setting_keeps_what_is_set_leaves_its_start_out_and_refuses_past_its_limits() {
    settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
        spec::MATRIX,
        &editor(),
    );
}
