// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every object that lists its settings, across the crates: the model's objects, every generator kind, the song
//! wizard's choices, an import's choices, and a sound's own settings, its effect blocks,
//! mixers, modulator slots and Mod Matrix routes. Each layout's tabs place only settings it lists, so that no setting a page means to show is lost
//! from it unseen. Each crate's own walk holds what its objects keep; this one holds what spans the crates.

use std::any::type_name;

use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::setting::SettingId;
use llamatron_importers::import_choices::ImportChoices;
use llamatron_model::objects::clip::settings::ClipContext;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::groove::Groove;
use llamatron_model::objects::instrument::named_keyswitch::NamedKeyswitch;
use llamatron_model::objects::instrument::settings::InstrumentContext;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::{Pattern, PatternContext};
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::scene::settings::SceneContext;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::settings::SongContext;
use llamatron_model::objects::song::{Draw, Song};
use llamatron_model::objects::track::settings::TrackContext;
use llamatron_model::objects::track::Track;
use llamatron_song_writing::choices::composition::Composition;
use llamatron_song_writing::choices::drummer::DrummerChoices;
use llamatron_song_writing::choices::member::MemberChoices;
use llamatron_song_writing::choices::section::ChosenSection;
use llamatron_song_writing::choices::{WizardChoices, WizardChoicesContext};
use llamatron_synthesis::mixers::MixerChannel;
use llamatron_synthesis::synth::matrix::route_context::RouteContext;
use llamatron_synthesis::synth::matrix::settings::MatrixRoute;
use llamatron_synthesis::synth::sound::block::EffectBlock;
use llamatron_synthesis::synth::sound::modulator_slot::ModulatorSlot;
use llamatron_synthesis::synth::sound::{SoundContext, SynthSound};

/// Each setting a layout's tab places that the layout does not list, named with the tab.
fn unlisted_placings<O: HasSettings, C>(object: &str, layout: ObjectLayout<O, C>) -> Vec<String> {
    let mut unlisted = Vec::new();
    let tabs = layout.tab_placements();
    let listed: Vec<SettingId> = layout.into_settings().iter().map(ObjectSetting::id).collect();
    for tab in tabs {
        let columns = tab.columns.iter().flat_map(|(_, settings)| settings);
        for setting in tab.top.iter().chain(columns) {
            if !listed.contains(setting) {
                unlisted.push(format!(
                    "{object}'s {} tab places {}",
                    tab.name.label(),
                    setting.name()
                ));
            }
        }
    }
    unlisted
}

/// Each setting a type's layout places but does not list.
fn unlisted_in<O: HasLayout<C>, C>() -> Vec<String> {
    unlisted_placings(type_name::<O>(), O::layout())
}

/// Each setting every generator kind's layout places but does not list.
fn unlisted_in_generators() -> Vec<String> {
    let mut unlisted = Vec::new();
    for entry in GENERATOR_REGISTRY {
        let layout = GeneratorSettings::of_kind(entry.name).and_then(|settings| settings.layout());
        if let Some(layout) = layout {
            unlisted.extend(unlisted_placings(entry.name, layout));
        }
    }
    unlisted
}

/// Every object's tabs place only settings its layout lists.
#[test]
fn every_tab_places_only_settings_its_object_lists() {
    let unlisted = [
        unlisted_in::<Setlist, ()>(),
        unlisted_in::<Song, SongContext<'static>>(),
        unlisted_in::<Draw, ()>(),
        unlisted_in::<Track, TrackContext<'static>>(),
        unlisted_in::<Scene, SceneContext<'static>>(),
        unlisted_in::<ClipSlot, ClipContext<'static>>(),
        unlisted_in::<Pattern, PatternContext<'static>>(),
        unlisted_in::<Instrument, InstrumentContext<'static>>(),
        unlisted_in::<NamedScale, ()>(),
        unlisted_in::<Groove, ()>(),
        unlisted_in::<NamedKeyswitch, ()>(),
        unlisted_in_generators(),
        unlisted_in::<WizardChoices, WizardChoicesContext<'static>>(),
        unlisted_in::<Composition, WizardChoicesContext<'static>>(),
        unlisted_in::<DrummerChoices, WizardChoicesContext<'static>>(),
        unlisted_in::<MemberChoices, WizardChoicesContext<'static>>(),
        unlisted_in::<ChosenSection, WizardChoicesContext<'static>>(),
        unlisted_in::<ImportChoices, ()>(),
        unlisted_in::<SynthSound, SoundContext>(),
        unlisted_in::<EffectBlock, ()>(),
        unlisted_in::<MixerChannel, ()>(),
        unlisted_in::<ModulatorSlot, ()>(),
        unlisted_in::<MatrixRoute, RouteContext>(),
    ]
    .concat();
    assert!(unlisted.is_empty(), "{unlisted:#?}");
}
