// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs of a track's Instrument page: each setting that an instrument and its sound show is on one of them, once,
//! and nothing else is, whatever its Engine and the type of each of its parts.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings as _};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::addresses::addressed::{SettingRows as _, SharedRows};
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::addresses::sound_addresses::{
    plays_a_kit, SoundItemRef, SoundRef, VoicePartRef, VoicePlace,
};
use llamatron_model::addresses::{DeviceRef, InstrumentRef, PresetRef, TrackRef};
use llamatron_model::fields::shown_numbers::typed_number;
use llamatron_model::file::constants::file_format::InstrumentWords;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::preset_choice::{PRESET, TYPE};
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::{
    Instrument, COMPONENT_STATE, CONTROLLER_STATE, KEYSWITCHES, PLUGIN_CLASS, PREVIEW_WORDS, SOUND,
    SOUND_ENGINE,
};
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::page_tab::PageRow;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::effects::{self, EFFECT_BLOCKS};
use llamatron_synthesis::synth::matrix::settings::MatrixRoute;
use llamatron_synthesis::synth::matrix::MATRIX_SLOTS;
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::sound::block::{EffectBlock, BYPASS, EFFECT};
use llamatron_synthesis::synth::sound::list_item::SoundListItem;
use llamatron_synthesis::synth::sound::modulator_slot::{ModulatorSlot, MODULATOR};
use llamatron_synthesis::synth::sound::{
    part_type_setting, settings, SoundContext, SynthSound, ENVELOPE_PARTS, VOICE_PARTS,
};

use crate::list_operations::add_track;
use crate::operations::{one_song_set, GLOBAL, SONG};

/// How many drums a kit has.
const KIT_DRUMS: usize = 12;
/// The words of a sound's parts, whose rows are the parts' own.
const PARTS: [&str; 7] = [
    spec::OSCILLATORS,
    spec::ENVELOPES,
    SoundWords::FILTER,
    spec::AMP,
    spec::LFOS,
    spec::EFFECTS,
    spec::MATRIX,
];

/// The rows of an object that a page shows some of.
type RowsOf = (SharedRows, Vec<SettingId>);

/// Every setting that a layout places or stores, by its id.
fn ids<O: HasLayout<C>, C>() -> impl Iterator<Item = (SettingId, &'static str)> {
    O::layout().into_settings().into_iter().map(|setting| (setting.id(), setting.file_key()))
}

/// The instrument of a track of the tests' set, whose page the tests read.
struct ShownInstrument {
    set: Setlist,
    page: PageObject,
    key: String,
}

impl ShownInstrument {
    /// The instrument of a new track of a kind.
    fn on(kind: TrackType) -> Option<ShownInstrument> {
        let mut set = one_song_set()?;
        let track = add_track(&mut set, kind)?;
        let key = InstrumentOwner { song: SONG, track }.key();
        Some(ShownInstrument { set, page: PageObject::Instrument(TrackRef { id: track }), key })
    }

    fn scope(&self) -> Option<ReadScope<'_>> {
        ReadScope::new(&self.set, &GLOBAL, SONG)
    }

    /// Each value that a row offers chosen in turn, as a person chooses it, and the page checked under it; none where the
    /// row is not there.
    fn check_every_choice(&mut self, rows: &SharedRows, setting: SettingId) -> Option<()> {
        self.with_every_choice(rows, setting, ShownInstrument::check)
    }

    /// Each value that a row offers chosen in turn, as a person chooses it, and a check made under it; none where the row
    /// is not there.
    fn with_every_choice(
        &mut self,
        rows: &SharedRows,
        setting: SettingId,
        mut check: impl FnMut(&ShownInstrument, &str),
    ) -> Option<()> {
        let facts = rows.row(self.scope()?, setting)?;
        for value in facts.choice_values().unwrap_or_default() {
            // An engine that is not installed, or that has no track to use, is refused.
            if self.choose(rows, setting, &value) {
                check(self, &format!("{} {value}", facts.label));
            }
        }
        Some(())
    }

    /// Chooses a value on a row; false where it is refused.
    fn choose(&mut self, rows: &SharedRows, setting: SettingId, value: &str) -> bool {
        let mut global = GlobalSettings::new();
        let mut scope = EditScope::new(&mut self.set, &mut global, SONG.to_string());
        rows.write(&mut scope, setting, Some(Data::text(value))).is_ok()
    }

    /// The rows of a part that show what a person hears at their number, such as an LFO's Rate in hertz.
    fn heard_rows(&self, place: VoicePlace) -> Option<Vec<ResolvedRow>> {
        let (rows, settings) = self.part_rows(place)?;
        let scope = self.scope()?;
        let facts = settings.into_iter().filter_map(|setting| rows.row(scope, setting));
        let is_heard = |facts: &ResolvedRow| {
            facts.range.is_some_and(|(lowest, _)| facts.heard_at(lowest).is_some())
        };
        Some(facts.filter(is_heard).collect())
    }

    /// Every number of a part's rows that show what a person hears is shown apart from the one before it, and typed as it
    /// is shown it gives itself back; how many such rows there are.
    fn check_heard_numbers(&self, place: VoicePlace, case: &str) -> usize {
        let heard = self.heard_rows(place).unwrap_or_default();
        for facts in &heard {
            let Some((lowest, highest)) = facts.range else { continue };
            let shown: Vec<_> = (lowest..=highest).map(|at| typed_number(facts, at)).collect();
            let label = facts.label;
            let is_apart = shown.iter().zip(shown.iter().skip(1)).all(|(one, next)| one != next);
            assert!(is_apart, "{case}, {label}: {shown:?}");
            for (number, text) in (lowest..=highest).zip(&shown) {
                let typed = facts.typed(text);
                assert_eq!(typed, Ok(PlainValue::Whole(number)), "{case}, {label}: {text}");
            }
        }
        heard.len()
    }

    fn own_rows(&self) -> SharedRows {
        InstrumentRef { name: self.key.clone() }.shared()
    }

    fn sound_ref(&self) -> Option<SoundRef> {
        SoundRef::of(self.scope()?, &self.key)
    }

    fn sound(&self) -> Option<Sound> {
        self.set.instrument(&self.key).map(Sound::of)
    }

    /// The rows of an item of one of the sound's lists.
    fn item_rows<I>(&self, number: usize) -> Option<SharedRows>
    where
        I: SoundListItem + Clone + Send + Sync + 'static,
        I::Context: Send + Sync,
    {
        Some(SoundItemRef::<I>::new(self.sound_ref()?.owner(), number, &self.sound()?).shared())
    }

    /// Those of some rows that show now, each as its object's address and its setting.
    fn visible(&self, rows: Vec<RowsOf>) -> Option<Vec<String>> {
        let scope = self.scope()?;
        let mut visible = Vec::new();
        for (rows, settings) in rows {
            for setting in settings {
                let facts = rows.row(scope, setting);
                if facts.is_some_and(|facts| facts.is_visible) {
                    visible.push(format!("{:?} {setting:?}", rows.address()));
                }
            }
        }
        visible.sort();
        Some(visible)
    }

    /// The rows that the page's tabs show, those above the tabs counted once.
    fn on_page(&self) -> Option<Vec<String>> {
        let tabs = Page::of(&self.page).tabs(&self.page, self.scope()?);
        let above = tabs.first().map(|tab| tab.above_tabs.clone()).unwrap_or_default();
        let own = tabs.iter().flat_map(|tab| {
            tab.placed_rows().skip(tab.above_tabs.len()).map(|placed| placed.row.clone())
        });
        let placed = above.into_iter().chain(own).filter_map(|row| match row {
            PageRow::Setting { rows, setting } => Some((rows, vec![setting])),
            PageRow::Fixed { .. }
            | PageRow::Heading(_)
            | PageRow::Button { .. }
            | PageRow::InputLevel { .. } => None,
        });
        self.visible(placed.collect())
    }

    /// Every row that the instrument and its sound have for a page, by its Engine.
    fn declared(&self) -> Option<Vec<String>> {
        let engine = self.set.instrument(&self.key)?.get(&SOUND_ENGINE);
        // Its sound's rows are the sound's own; its keyswitches and its preview words have a button and a dialog each;
        // a plugin's class and saved state are the plugin's to give; what the track changed of its MIDI device shows in
        // the device's own rows.
        let is_a_devices = |id: &SettingId| id.name() == InstrumentWords::DEVICE_CHANGES;
        let elsewhere = [
            SOUND.id(),
            KEYSWITCHES.id(),
            PREVIEW_WORDS.id(),
            PLUGIN_CLASS.id(),
            COMPONENT_STATE.id(),
            CONTROLLER_STATE.id(),
        ];
        let own = ids::<Instrument, _>().map(|(id, _)| id);
        let own = own.filter(|id| !elsewhere.contains(id) && !is_a_devices(id));
        let mut rows = vec![(self.own_rows(), own.collect())];
        match engine {
            SoundEngine::Synth => rows.extend(self.synth_rows()?),
            SoundEngine::Fluidsynth | SoundEngine::Plugin => {
                rows.extend(self.effect_rows()?);
                rows.push((self.sound_ref()?.shared(), vec![settings::VOLUME.id()]));
            }
            SoundEngine::Midi => {
                let device = DeviceRef { instrument: self.key.clone() }.shared();
                rows.push((device, ids::<MidiDevice, _>().map(|(id, _)| id).collect()));
            }
            SoundEngine::Off | SoundEngine::OtherTrack => {}
        }
        self.visible(rows)
    }

    /// The rows of a built-in synth: its Type and Preset, its sound's own, and each part's.
    fn synth_rows(&self) -> Option<Vec<RowsOf>> {
        let preset = PresetRef { instrument: self.key.clone() }.shared();
        let mut rows = vec![(preset, vec![TYPE.id(), PRESET.id()])];
        rows.push((self.sound_ref()?.shared(), self.voice_settings()?));
        for place in self.voice_places()? {
            rows.push(self.part_rows(place)?);
        }
        for number in 1..=LFO_COUNT {
            rows.push((self.item_rows::<ModulatorSlot>(number)?, vec![MODULATOR.id()]));
            rows.push(self.part_rows(VoicePlace::Item { list: spec::LFOS, number })?);
        }
        let of_route: Vec<SettingId> = ids::<MatrixRoute, _>().map(|(id, _)| id).collect();
        for lane in 1..=usize::try_from(MATRIX_SLOTS).ok()? {
            rows.push((self.item_rows::<MatrixRoute>(lane)?, of_route.clone()));
        }
        rows.extend(self.effect_rows()?);
        Some(rows)
    }

    /// The sound's own settings, and the type of each part of the voice; a kit has no envelopes, and its Type is above the
    /// tabs alone.
    fn voice_settings(&self) -> Option<Vec<SettingId>> {
        let has_envelopes = self.sound()?.synth().has_envelopes();
        let of_envelopes = [settings::DISCONNECT_AMP.id(), settings::DISCONNECT_FILTER.id()];
        let own = ids::<SynthSound, SoundContext>().filter(|(_, word)| !PARTS.contains(word));
        let own = own.map(|(id, _)| id).filter(|id| has_envelopes || !of_envelopes.contains(id));
        let types = self.voice_parts()?.into_iter().filter_map(part_type_setting);
        Some(own.chain(types).collect())
    }

    /// The parts of the voice that have a tab each: a kit has drums in place of its oscillators and envelopes.
    fn voice_parts(&self) -> Option<Vec<&'static str>> {
        let is_kit = plays_a_kit(&self.sound()?);
        let is_replaced = |part: &str| part == spec::OSCILLATORS || ENVELOPE_PARTS.contains(&part);
        Some(VOICE_PARTS.into_iter().filter(|part| !(is_kit && is_replaced(part))).collect())
    }

    /// Where each part of the voice is, a kit's drums among them.
    fn voice_places(&self) -> Option<Vec<VoicePlace>> {
        let mut places: Vec<_> = self.voice_parts()?.into_iter().map(VoicePlace::Part).collect();
        if plays_a_kit(&self.sound()?) {
            places.extend((1..=KIT_DRUMS).map(|number| VoicePlace::KitVoice { number }));
        }
        Some(places)
    }

    /// The rows that a part's type has.
    fn part_rows(&self, place: VoicePlace) -> Option<RowsOf> {
        let part = VoicePartRef { owner: self.sound_ref()?.owner(), place };
        let columns = part.columns(self.scope()?);
        let settings = columns.iter().flat_map(|column| &column.rows).map(|row| row.id).collect();
        Some((part.shared(), settings))
    }

    /// The rows of the effect blocks: what chooses each effect, and, where there is one, its Bypass and its settings.
    fn effect_rows(&self) -> Option<Vec<RowsOf>> {
        let mut rows = Vec::new();
        for number in 1..=EFFECT_BLOCKS {
            let mut of_block = vec![EFFECT.id()];
            let effect = self.sound()?.synth().list_item::<EffectBlock>(number).get(&EFFECT);
            if effects::entry(&effect).is_some() {
                of_block.push(BYPASS.id());
            }
            rows.push((self.item_rows::<EffectBlock>(number)?, of_block));
            rows.push(self.part_rows(VoicePlace::Item { list: spec::EFFECTS, number })?);
        }
        Some(rows)
    }

    /// How many types a kit's oscillators offer. The page has no row for the kit's own Type while there is one, since Type
    /// above the tabs names it and nothing else can be chosen; a second kit needs a place for that row.
    fn kit_types(&self) -> Option<usize> {
        let setting = part_type_setting(spec::OSCILLATORS)?;
        let facts = self.sound_ref()?.shared().row(self.scope()?, setting)?;
        facts.choice_values().map(|types| types.len())
    }

    /// The page shows what the instrument and its sound have, no row missing, extra or shown twice.
    fn check(&self, case: &str) {
        let shown = self.on_page().unwrap_or_default();
        let declared = self.declared().unwrap_or_default();
        assert!(!shown.is_empty() && !declared.is_empty(), "{case}: the set has the instrument");
        let missing: Vec<&String> = declared.iter().filter(|row| !shown.contains(row)).collect();
        assert_eq!(missing, Vec::<&String>::new(), "{case}: on no tab");
        let extra: Vec<&String> = shown.iter().filter(|row| !declared.contains(row)).collect();
        assert_eq!(extra, Vec::<&String>::new(), "{case}: nothing has them");
        assert_eq!(shown.len(), declared.len(), "{case}: a row is shown twice");
    }
}

#[test]
fn there_is_one_kit_so_that_its_page_has_no_row_for_its_type() {
    let kit = ShownInstrument::on(TrackType::Kit).expect("a kit track");
    assert_eq!(kit.kit_types(), Some(1));
}

/// The Rate of an LFO and of an oscillator that runs as one, in hertz at each Speed, and an envelope's times read from a
/// chip's table, in milliseconds: each type of each part, under each of its choices.
#[test]
fn a_number_shown_as_what_is_heard_gives_its_own_step_back_when_it_is_typed() {
    let mut shown = ShownInstrument::on(TrackType::Normal).expect("a track of the kind");
    let sound = shown.sound_ref().expect("the sound").shared();
    let modulator = shown.item_rows::<ModulatorSlot>(1).expect("Mod 1");
    let type_of = |part| part_type_setting(part).expect("the part's Type");
    for (place, types, setting) in [
        (VoicePlace::Item { list: spec::LFOS, number: 1 }, &modulator, MODULATOR.id()),
        (VoicePlace::Part(spec::OSCILLATORS), &sound, type_of(spec::OSCILLATORS)),
        (VoicePlace::Part(spec::ENV1), &sound, type_of(spec::ENV1)),
    ] {
        let mut checked = 0;
        let facts = types.row(shown.scope().expect("the set"), setting).expect("its Type");
        for name in facts.choice_values().expect("its types") {
            assert!(shown.choose(types, setting, &name), "{name}");
            checked += shown.check_heard_numbers(place, &name);
            let (rows, settings) = shown.part_rows(place).expect("the part's rows");
            for of_part in settings {
                shown.with_every_choice(&rows, of_part, |shown, case| {
                    checked += shown.check_heard_numbers(place, case);
                });
            }
        }
        assert!(checked > 0, "{place:?} shows what is heard");
    }
}

#[test]
fn every_row_of_an_instrument_is_on_its_page_once() {
    for kind in [TrackType::Normal, TrackType::Drum, TrackType::Kit] {
        let mut shown = ShownInstrument::on(kind).expect("a track of the kind");
        shown.check_every_choice(&shown.own_rows(), SOUND_ENGINE.id()).expect("Engine");
        let mut shown = ShownInstrument::on(kind).expect("a track of the kind");
        shown.check("as it starts");
        let sound = shown.sound_ref().expect("the sound").shared();
        for setting in VOICE_PARTS.into_iter().filter_map(part_type_setting) {
            shown.check_every_choice(&sound, setting).expect("a part's Type");
        }
        let modulator = shown.item_rows::<ModulatorSlot>(1).expect("Mod 1");
        shown.check_every_choice(&modulator, MODULATOR.id()).expect("Mod 1's Type");
        let effect = shown.item_rows::<EffectBlock>(1).expect("FX 1");
        shown.check_every_choice(&effect, EFFECT.id()).expect("FX 1's Type");
    }
}
