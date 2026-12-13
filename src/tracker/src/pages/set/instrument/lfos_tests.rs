// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Modulators tab.
use llamatron_core::data::Data;
use llamatron_session::document::shown_numbers::hertz_text;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::LFOS;
use llamatron_synthesis::synth::{modulators, speeds as lfo_speed};

use super::tests::{built_in_fish, engine_app, fish_key, map, sound_of};
use super::*;
use crate::prelude::*;

#[test]
fn an_lfo_rate_shows_its_hertz_and_key_shows_only_at_audio_rate() {
    let fields_of = |lfo: &[(&str, Data)]| {
        let app =
            engine_app(built_in_fish(sound_of(spec::BASIC, &[(LFOS, Data::List(vec![map(lfo)]))])));
        let editor = InstrumentEditor { name: fish_key() };
        let mut wiring = Wiring::of(&editor);
        let instrument =
            app.session.document.setlist().instrument(&fish_key()).expect("the instrument");
        let tab = editor.lfos_tab(&app, &Sound::of(instrument), &mut wiring);
        tab.columns[0].fields.clone()
    };
    let labeled = |fields: &[Field], label: &str| {
        fields
            .iter()
            .find(|field| field.label == named(label, &[(fill::NUMBER, 1.into())]))
            .cloned()
    };
    let percent: i64 = 74;
    let medium = fields_of(&[
        (spec::ON, Data::Bool(true)),
        (spec::SPEED, Data::text(spec::MEDIUM)),
        (spec::RATE_PERCENT, Data::Whole(percent.into())),
    ]);
    let rate = labeled(&medium, modulators::text::MSG_RATE).expect("a Rate");
    let shown = named(
        synths::MSG_LFO_RATE_SHOWN,
        &[
            (fill::PERCENT, percent.into()),
            (
                fill::HERTZ,
                hertz_text(lfo_speed::hertz(spec::MEDIUM, percent as f64)).as_str().into(),
            ),
        ],
    );
    assert!(rate.value().ends_with(&shown), "{}", rate.value());
    assert!(labeled(&medium, modulators::text::MSG_KEY).is_none(), "no Key below Very High");
    let twice = "2:1";
    let keyed = fields_of(&[
        (spec::ON, Data::Bool(true)),
        (spec::SPEED, Data::text(spec::VERY_HIGH)),
        (spec::KEY, Data::Bool(true)),
        (spec::RATIO, Data::text(twice)),
    ]);
    assert!(labeled(&keyed, modulators::text::MSG_KEY).is_some());
    let ratio = labeled(&keyed, modulators::text::MSG_RATIO).expect("a ratio in the Rate's place");
    assert_eq!(ratio.value(), twice);
}
