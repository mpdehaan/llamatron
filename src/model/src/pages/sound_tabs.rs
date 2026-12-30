// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs of a sound's page as the set has it now, one for each part of the sound, each with its tile: an instrument's,
//! or a mixer's effect blocks and its Output; each row read and changed through the object it is of.

use std::cell::LazyCell;

use llamatron_core::editing::block::TabBlock;
use llamatron_core::editing::column::ColumnHeading;
use llamatron_core::editing::described::{HasLayout as _, HasSettings as _};
use llamatron_core::editing::edited::{ObjectRow, VisibleColumn};
use llamatron_core::editing::listing::NamedObject;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, named, shown, synths};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, AMP, EFFECTS, LFOS, OSCILLATORS};
use llamatron_synthesis::constants::systems::HAS_EXTERNAL_MIDI;
pub use llamatron_synthesis::constants::tabs as part_tabs;
use llamatron_synthesis::effects::plugin::PluginEffectSettings;
use llamatron_synthesis::effects::{self, EFFECT_BLOCKS};
use llamatron_synthesis::instrument_spec::MIXER;
use llamatron_synthesis::mixers::{MixerPlace, CHARACTER, MUTE, VOLUME};
use llamatron_synthesis::synth::amp;
use llamatron_synthesis::synth::matrix::MATRIX_SLOTS;
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::oscillators::drum_voice::shown_model_of;
use llamatron_synthesis::synth::oscillators::kit::{KitVoiceSettings, LEVEL};
use llamatron_synthesis::synth::sound::block::{EffectBlock, EFFECT};
use llamatron_synthesis::synth::sound::modulator_slot::ModulatorSlot;
use llamatron_synthesis::synth::sound::settings::{
    FILTER_SHARING, GLIDE, GLIDES, GLIDE_SHAPE, VOICES,
};
use llamatron_synthesis::synth::sound::uses::envelope_connection;
use llamatron_synthesis::synth::sound::{part_type_setting, ENVELOPE_PARTS};
use llamatron_synthesis::synth::text::MSG_PART_NAMES;

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::scope::ReadScope;
use crate::addresses::sound_addresses::{
    kit_of, plays_a_kit, SoundItemRef, SoundOwner, SoundRef, VoicePartRef, VoicePlace,
};
use crate::addresses::{DeviceRef, GeneratorOwner, InstrumentRef, PresetRef, TrackRef};
use crate::commands::bars::{Bar, LATENCY_BUTTONS, MIDI_DEVICE_BUTTONS, PLUGIN_BUTTONS};
use crate::constants::tabs::{FLUIDSYNTH, MIDI, OTHER_TRACK, PLUGIN};
use crate::fields::shown_rows::shown_row;
use crate::objects::choices::sound_engine::SoundEngine;
use crate::objects::generators::registry::{GeneratorEntry, GENERATOR_REGISTRY};
use crate::objects::instrument::preset_choice::{PRESET, TYPE};
use crate::objects::instrument::sound::Sound;
use crate::objects::instrument::{
    Instrument, DEVICE, GM_SOUND, PLUGIN as PLUGIN_SETTING, SOUND_ENGINE,
};
use crate::objects::midi_devices::MidiDevice;
use crate::objects::setlist::shown::named_in;
use crate::pages::matrix_table::{connected_routes, matrix_table};
use crate::pages::page_tab::{PageColumn, PageRow, PageTab, TabTile, TilePlace};
use crate::pages::part_tiles::{self, OscillatorRoom};
use crate::pages::tab_builder::TabBuilder;

/// How many of a submixer's instruments its Plays names before it counts the rest.
const PLAYS_NAMED: usize = 3;

/// What makes the sound of an engine whose sound is made outside the built-in synth, as its Instrument page shows it:
/// the tab of it, whose tile is titled with the engine's name, where that tile is, the setting that names it, the columns
/// of its settings, and the buttons at their foot, where it has any.
struct OutsideSource {
    tab: TabName,
    place: TilePlace,
    named_by: SettingId,
    columns: fn(&SoundTabs<'_>, &SharedRows) -> Vec<PageColumn>,
    buttons: Option<&'static Bar>,
}

/// FluidSynth's sound, named by its General MIDI sound.
const SAMPLED_SOURCE: OutsideSource = OutsideSource {
    tab: FLUIDSYNTH,
    place: part_tiles::VOICE,
    named_by: GM_SOUND.id(),
    columns: |_, rows| instrument_tab(rows, FLUIDSYNTH).columns,
    buttons: None,
};

/// A plugin, named by the plugin, with Open at the foot of its settings.
const PLUGIN_SOURCE: OutsideSource = OutsideSource {
    tab: PLUGIN,
    place: part_tiles::VOICE,
    named_by: PLUGIN_SETTING.id(),
    columns: |_, rows| instrument_tab(rows, PLUGIN).columns,
    buttons: Some(&PLUGIN_BUTTONS),
};

/// A MIDI device, named by the device, with what starts, saves and deletes one at the foot of its settings.
const MIDI_DEVICE_SOURCE: OutsideSource = OutsideSource {
    tab: MIDI,
    place: part_tiles::MIDI_DEVICE,
    named_by: DEVICE.id(),
    columns: |tabs, rows| tabs.device_columns(rows),
    buttons: Some(&MIDI_DEVICE_BUTTONS),
};

/// Adds the tabs of a sound's owner: an instrument's parts, or a mixer's effects and where it goes; none for an
/// instrument the set does not have.
pub(crate) fn add_sound_tabs(tabs: &mut TabBuilder, scope: ReadScope<'_>, owner: SoundOwner) {
    match owner {
        SoundOwner::Instrument(key) => {
            add_instrument_tabs(tabs, scope, &key);
        }
        SoundOwner::Mixer(place) => add_mixer_tabs(tabs, scope, place),
    }
}

/// Adds an instrument's tabs by its key, its Engine above them all, then a built-in synth's Type and Preset: each part
/// of a built-in synth's sound, a kit's drums in place of its oscillators and envelopes; what makes the sound of one
/// that plays sampled sounds, a plugin or, where the system has external MIDI, a MIDI device, and its effects where it
/// is heard through the mixers; and what any other engine adds, on one tab with no tile. None where the set has no such
/// instrument.
fn add_instrument_tabs(
    tabs: &mut TabBuilder,
    scope: ReadScope<'_>,
    instrument: &str,
) -> Option<()> {
    let sound_ref = SoundRef::of(scope, instrument)?;
    let owner = sound_ref.owner();
    let sound = owner.sound_in(scope)?;
    let shown = SoundTabs { scope, owner, sound, sound_ref: Some(sound_ref) };
    let own = scope.setlist().instrument(instrument)?;
    let engine = own.get(&SOUND_ENGINE);
    let rows: SharedRows = InstrumentRef { name: instrument.to_string() }.shared();
    let mut above_tabs = PageRow::settings(&rows, &[SOUND_ENGINE.id()]);
    if engine == SoundEngine::Synth {
        let preset = PresetRef { instrument: instrument.to_string() }.shared();
        above_tabs.extend(PageRow::settings(&preset, &[TYPE.id(), PRESET.id()]));
    }
    let add = |tabs: &mut TabBuilder| match engine {
        SoundEngine::Synth => shown.add_synth_tabs(tabs, &rows),
        SoundEngine::Fluidsynth => shown.add_outside_tabs(tabs, (own, &rows), &SAMPLED_SOURCE),
        SoundEngine::Plugin => shown.add_outside_tabs(tabs, (own, &rows), &PLUGIN_SOURCE),
        SoundEngine::Midi if HAS_EXTERNAL_MIDI => {
            shown.add_outside_tabs(tabs, (own, &rows), &MIDI_DEVICE_SOURCE);
        }
        SoundEngine::Off | SoundEngine::OtherTrack | SoundEngine::Midi => {
            tabs.add(OTHER_TRACK, || instrument_tab(&rows, OTHER_TRACK));
        }
    };
    tabs.change_added(add, |tab| tab.above_tabs.clone_from(&above_tabs));
    Some(())
}

/// Adds the tabs of one of the current song's mixers, those that every sound played through the mixers ends with.
fn add_mixer_tabs(tabs: &mut TabBuilder, scope: ReadScope<'_>, mixer: MixerPlace) {
    let sound = Sound::of_synth(scope.song().mixer(mixer).sound());
    let shown = SoundTabs { scope, owner: SoundOwner::Mixer(mixer), sound, sound_ref: None };
    shown.add_last_tabs(tabs, || shown.mixer_output_tab(mixer));
}

/// A built-in sound as the set holds it now, an instrument's or a mixer's, whose tabs are asked of that set.
struct SoundTabs<'a> {
    scope: ReadScope<'a>,
    owner: SoundOwner,
    sound: Sound,
    sound_ref: Option<SoundRef>,
}

/// An item of one of a sound's lists as its block shows it: the list, its number from 1, its rows, and whether it holds
/// something chosen.
struct BlockItem {
    list: &'static str,
    number: usize,
    rows: SharedRows,
    is_chosen: bool,
}

impl BlockItem {
    /// The row of the setting that chooses the item's type, as its block declares it.
    fn type_row(&self, declared: &TabBlock) -> PageRow {
        PageRow::Setting { rows: self.rows.clone(), setting: declared.type_setting() }
    }
}

impl SoundTabs<'_> {
    /// Adds the tabs of a built-in synth, a tile for each part: its oscillators and its envelopes, or a kit's drums; its
    /// filter, its amp, its modulators, its Mod Matrix, its effects, and where it goes.
    fn add_synth_tabs(&self, tabs: &mut TabBuilder, rows: &SharedRows) {
        let room = self.oscillator_room();
        match plays_a_kit(&self.sound) {
            true => self.add_drum_tabs(tabs),
            false => {
                let oscillators = (part_tabs::OSCILLATORS, VoicePlace::Part(OSCILLATORS));
                self.add_part_tabs(tabs, oscillators, || self.oscillators_tab(room));
                self.add_playing_style(tabs);
            }
        }
        let filter = (part_tabs::FILTER, VoicePlace::Part(SoundWords::FILTER));
        self.add_part_tabs(tabs, filter, || self.filter_tab(room));
        self.add_part_tabs(tabs, (part_tabs::AMP, VoicePlace::Part(AMP)), || self.amp_tab());
        if self.sound.synth().has_envelopes() {
            for (place, part) in ENVELOPE_PARTS.into_iter().enumerate() {
                let envelope = (part_tabs::ENVELOPES.at(place), VoicePlace::Part(part));
                self.add_part_tabs(tabs, envelope, || self.envelope_tab(place, part));
            }
        }
        for place in 0..LFO_COUNT {
            tabs.add(part_tabs::MODULATORS.at(place), || self.modulator_tab(place));
        }
        tabs.add(part_tabs::MATRIX, || self.matrix_tab());
        self.add_last_tabs(tabs, || self.output_tab(rows));
    }

    /// Adds the tabs of an instrument whose sound is made outside the built-in synth: the tab of what makes it, then,
    /// where it is heard through the mixers, its effects, and where it goes.
    fn add_outside_tabs(
        &self,
        tabs: &mut TabBuilder,
        (instrument, rows): (&Instrument, &SharedRows),
        source: &OutsideSource,
    ) {
        tabs.add(source.tab, || self.source_tab(rows, source));
        if instrument.plays_into_a_submixer(self.scope.global().midi_devices()) {
            self.add_last_tabs(tabs, || self.output_tab(rows));
        }
    }

    /// Adds the tabs that every sound played through the mixers ends with, a mixer's own included: a tab for each effect
    /// block, and its Output.
    fn add_last_tabs(&self, tabs: &mut TabBuilder, output_tab: impl FnOnce() -> PageTab) {
        for place in 0..EFFECT_BLOCKS {
            let block = VoicePlace::Item { list: EFFECTS, number: place + 1 };
            self.add_part_tabs(tabs, (part_tabs::FX.at(place), block), || self.effect_tab(place));
        }
        tabs.add(part_tabs::OUTPUT, output_tab);
    }

    /// Adds the tab of a part of the sound that has a tile of its own, by its name and what builds it; one for each tab
    /// of its type's object where that has several.
    fn add_part_tabs(
        &self,
        tabs: &mut TabBuilder,
        (name, place): (TabName, VoicePlace),
        part_tab: impl Fn() -> PageTab,
    ) {
        let own = place.editor(&self.sound).map_or_else(Vec::new, |editor| (editor.tabs)());
        if matches!(own.as_slice(), [] | [_]) {
            return tabs.add(name, part_tab);
        }
        for (index, own) in own.into_iter().enumerate() {
            let build = || self.part_tab_at(part_tab(), place, (index, own));
            tabs.add(name.with_index_in_part(index), build);
        }
    }

    /// One of the several tabs of a part's object, by its index among them and its name, made from the part's whole tab:
    /// the rows that are not the type's own, such as Voices, and those that the type shows above its columns are above the
    /// columns of the one tab.
    fn part_tab_at(
        &self,
        whole: PageTab,
        place: VoicePlace,
        (index, name): (usize, TabName),
    ) -> PageTab {
        let part = self.part(place);
        let of_type = part.rows.address();
        let is_above = |row: &PageRow| match row {
            PageRow::Setting { rows, .. } => rows.address() != of_type,
            PageRow::Heading(_) => false,
            PageRow::Fixed { .. } | PageRow::Button { .. } | PageRow::InputLevel { .. } => true,
        };
        let rows = whole.columns.into_iter().flat_map(|column| column.rows);
        let top = rows.filter(is_above).chain(part.rows_above_columns()).collect();
        let label = name.label();
        let columns = part.columns_of_tab(index, &label);
        PageTab { label_in_part: Some(label), top, columns, ..whole }
    }

    /// Adds to the last tab added, that of the oscillators, the columns of each generator that is always on where a hand
    /// frets the instrument, after the tab's own; nothing where the tab is not built.
    fn add_playing_style(&self, tabs: &mut TabBuilder) {
        let last = tabs.names().last().copied();
        if let Some(tab) = last.and_then(|name| tabs.tab_mut(name)) {
            tab.columns.extend(self.playing_style_columns());
        }
    }

    /// The columns of the generators that play the instrument's track as a hand does, read and changed through the track's
    /// own; none for an instrument that no hand frets, and for one of a track of another song.
    fn playing_style_columns(&self) -> Vec<PageColumn> {
        let SoundOwner::Instrument(key) = &self.owner else { return Vec::new() };
        let of_track = self.scope.setlist().instrument_track(key);
        let id = of_track.filter(|(song, _)| std::ptr::eq(*song, self.scope.song()));
        let Some(track) = id.and_then(|(song, id)| song.track(id)) else { return Vec::new() };
        let holder = GeneratorOwner::Track(TrackRef { id: track.id() });
        let columns = |entry: &GeneratorEntry| {
            let (playing, _) = track.hand_playing(entry.name)?;
            let address = GeneratorAddress { holder: holder.clone(), kind: entry.name };
            let tab = address.tab(self.scope)?;
            let first = PageColumn::new(playing.heading.to_string(), tab.top);
            Some(std::iter::once(first).chain(tab.columns))
        };
        GENERATOR_REGISTRY.iter().filter_map(columns).flatten().collect()
    }

    /// The tab of what makes a sound outside the built-in synth, as its source declares it: its tile showing the setting
    /// that names it, and the tab's settings with its own buttons at their foot.
    fn source_tab(&self, rows: &SharedRows, source: &OutsideSource) -> PageTab {
        let named_by = PageRow::Setting { rows: rows.clone(), setting: source.named_by };
        let detail = self.shown_value(Some(&named_by));
        let tile = TabTile::new(source.place, &source.tab.label());
        PageTab {
            tile: Some(TabTile { detail, has_settings: true, ..tile }),
            foot_bar: source.buttons,
            columns: (source.columns)(self, rows),
            ..PageTab::new(source.tab)
        }
    }

    /// The two columns of a track's MIDI device: the device chosen, and under it its MIDI settings, the track's own
    /// before its latency and the button that measures it; and the device's name, and under it the settings of its audio
    /// input and the level of each input.
    fn device_columns(&self, rows: &SharedRows) -> Vec<PageColumn> {
        let SoundOwner::Instrument(instrument) = &self.owner else { return Vec::new() };
        let device = DeviceRef { instrument: instrument.clone() }.shared();
        let placed = MidiDevice::settings_layout().tab_placements();
        let groups: Vec<_> =
            placed.into_iter().flat_map(|tab| PageTab::from_placed(tab, &device).columns).collect();
        let [name, midi, latency, audio] = groups.as_slice() else { return Vec::new() };
        let mut first = PageRow::settings(rows, &[DEVICE.id()]);
        first.extend(midi.clone().into_rows_under_heading());
        first.extend(instrument_tab(rows, MIDI).columns.into_iter().flat_map(|own| own.rows));
        first.extend(latency.rows.iter().cloned());
        first.extend(PageRow::buttons(rows, &LATENCY_BUTTONS));
        let mut second = name.rows.clone();
        second.extend(audio.clone().into_rows_under_heading());
        second.extend(self.input_levels(instrument));
        [first, second].map(|rows| PageColumn::new(String::new(), rows)).to_vec()
    }

    /// The level of each audio input that an instrument's MIDI device plays into.
    fn input_levels(&self, instrument: &str) -> Vec<PageRow> {
        let Some(instrument) = self.scope.setlist().instrument(instrument) else {
            return Vec::new();
        };
        let numbers = instrument.midi_device(self.scope.global().midi_devices()).input_numbers();
        let level = |(input, number)| PageRow::InputLevel { input, number };
        numbers.into_iter().enumerate().map(level).collect()
    }

    /// How the oscillators, or a kit's drums, and the filter share their row of tiles.
    fn oscillator_room(&self) -> OscillatorRoom {
        match plays_a_kit(&self.sound) {
            true => OscillatorRoom::Wide,
            false => OscillatorRoom::of(&self.sound.synth().part_type(OSCILLATORS)),
        }
    }

    /// The Oscillators tab: their type on its tile, which changes the oscillators alone where the Type above the tabs
    /// loads a whole sound, then Voices and Glide, or Pitch glide, and the oscillators' settings.
    fn oscillators_tab(&self, room: OscillatorRoom) -> PageTab {
        let voice = [VOICES.id(), GLIDES.id(), GLIDE.id(), GLIDE.id().again(), GLIDE_SHAPE.id()];
        let title = self.sound.synth().part_title(OSCILLATORS);
        let place = VoicePlace::Part(OSCILLATORS);
        let type_row = self.type_row(OSCILLATORS);
        let columns = self.part_boxes(title, self.sound_rows(&voice), place);
        let tile = TabTile {
            detail: self.shown_value(type_row.as_ref()),
            part: Some(place.key()),
            ..TabTile::new(part_tiles::oscillators(room), title)
        };
        PageTab { tile: Some(tile), type_row, columns, ..PageTab::new(part_tabs::OSCILLATORS) }
    }

    /// Adds a tab for each drum of a kit, on the oscillators' tile, the kit's type worked out once for those built.
    fn add_drum_tabs(&self, tabs: &mut TabBuilder) {
        let kit_type = LazyCell::new(|| self.shown_value(self.type_row(OSCILLATORS).as_ref()));
        for (place, drum) in kit_of(&self.sound).voices().items.into_iter().enumerate() {
            tabs.add(part_tabs::DRUMS.at(place), || self.drum_tab(place, drum, &kit_type));
        }
    }

    /// The tab of a kit's drum, by its place in the kit, its tile naming the kit's type, its pictures as high as its
    /// Level.
    fn drum_tab(
        &self,
        place: usize,
        drum: NamedObject<KitVoiceSettings>,
        kit_type: &str,
    ) -> PageTab {
        let NamedObject { name, object } = drum;
        let voice = VoicePlace::KitVoice { number: place + 1 };
        let title = self.sound.synth().part_title(OSCILLATORS);
        let tile = TabTile {
            detail: kit_type.to_string(),
            tabs_across: part_tiles::DRUMS_ACROSS,
            label: Some(name.clone()),
            label_detail: Some(shown_model_of(&object).to_string()),
            part: Some(voice.key()),
            level_percent: u32::try_from(object.get(&LEVEL)).unwrap_or_default(),
            ..TabTile::new(part_tiles::DRUMS, title)
        };
        PageTab {
            columns: self.part_boxes(&name, Vec::new(), voice),
            title: Some(name),
            tile: Some(tile),
            ..PageTab::new(part_tabs::DRUMS.at(place))
        }
    }

    /// The tab of an envelope, by its place among the voice's: where it is wired, and its type's settings, so that a
    /// switch of its wiring stays in its place whatever the type's settings are.
    fn envelope_tab(&self, place: usize, part: &'static str) -> PageTab {
        let connection: Vec<_> =
            envelope_connection(part).into_iter().map(|connection| connection.id()).collect();
        let name = part_tabs::ENVELOPES.at(place);
        self.part_tab(name, part_tiles::envelope(place), (part, &connection))
    }

    /// Whether a part is an envelope that moves nothing, its own connection switched off and no route of the Mod Matrix
    /// reading it.
    fn is_idle_envelope(&self, part: &str) -> bool {
        self.sound.synth().is_disconnected(part)
            && !connected_routes(&self.sound).iter().any(|route| route.reads_part(part))
    }

    /// The Filter tab: whether the notes share one filter, and its type's settings.
    fn filter_tab(&self, room: OscillatorRoom) -> PageTab {
        let place = part_tiles::filter(room);
        self.part_tab(part_tabs::FILTER, place, (SoundWords::FILTER, &[FILTER_SHARING.id()]))
    }

    /// The Amp tab: its type's settings.
    fn amp_tab(&self) -> PageTab {
        self.part_tab(part_tabs::AMP, part_tiles::AMP, (AMP, &[]))
    }

    /// The tab of a part of the voice, its type chosen on its tile, pale for an envelope that moves nothing: the settings
    /// of the sound's own that are over its type's, and its type's settings.
    fn part_tab(
        &self,
        name: TabName,
        place: TilePlace,
        (part, over_type): (&'static str, &[SettingId]),
    ) -> PageTab {
        let title = self.sound.synth().part_title(part);
        let voice = VoicePlace::Part(part);
        let type_row = self.type_row(part);
        let tile = TabTile {
            detail: self.shown_value(type_row.as_ref()),
            part: Some(voice.key()),
            is_empty: self.sound.synth().part_type(part) == spec::NONE,
            is_unused: self.is_idle_envelope(part),
            short_title: named_in(MSG_PART_NAMES, part).to_uppercase(),
            ..TabTile::new(place, title)
        };
        let columns = self.part_boxes(title, self.sound_rows(over_type), voice);
        let title = Some(title.to_string());
        PageTab { title, tile: Some(tile), type_row, columns, ..PageTab::new(name) }
    }

    /// The tab of a modulator, by its place among the sound's, on the tile that they share, which counts those that a
    /// route of the Mod Matrix reads, pale where none reads it.
    fn modulator_tab(&self, place: usize) -> PageTab {
        let number = place + 1;
        let name = part_tabs::MODULATORS.at(place);
        let rows = SoundItemRef::<ModulatorSlot>::new(self.owner.clone(), number, &self.sound);
        let item = BlockItem { list: LFOS, number, rows: rows.shared(), is_chosen: true };
        let routes = connected_routes(&self.sound);
        let is_read = |number: usize| routes.iter().any(|route| route.reads_modulator(number));
        let used = (1..=LFO_COUNT).filter(|number| is_read(*number)).count();
        let fills = [(fill::COUNT, used.into()), (fill::TOTAL, LFO_COUNT.into())];
        let declared = ModulatorSlot::block();
        let type_row = item.type_row(&declared);
        let tile = TabTile {
            detail: named(synths::MSG_MODULATORS_USED, &fills),
            is_count: true,
            panel_detail: Some(self.shown_value(Some(&type_row))),
            tabs_across: part_tiles::MODULATORS_ACROSS,
            label: Some(number.to_string()),
            part: Some(VoicePlace::Item { list: LFOS, number }.key()),
            is_unused: !is_read(number),
            ..TabTile::new(part_tiles::MODULATORS, synths::MSG_LFOS_TAB)
        };
        let columns = self.item_columns(&declared, item);
        PageTab { tile: Some(tile), type_row: Some(type_row), columns, ..PageTab::new(name) }
    }

    /// The Mod Matrix tab: its table of lanes, its tile counting the routes that move something.
    fn matrix_tab(&self) -> PageTab {
        let table = Some(matrix_table(self.scope, &self.owner, &self.sound));
        let fills = [
            (fill::COUNT, connected_routes(&self.sound).len().into()),
            (fill::TOTAL, MATRIX_SLOTS.into()),
        ];
        let tile = TabTile {
            detail: named(synths::MSG_ROUTES_USED, &fills),
            is_count: true,
            part: Some(part_tiles::MATRIX_PART.to_string()),
            ..TabTile::new(part_tiles::MATRIX, synths::MSG_MATRIX_TAB)
        };
        PageTab { tile: Some(tile), table, ..PageTab::new(part_tabs::MATRIX) }
    }

    /// The tab of an effect block, by its place among the sound's, its effect chosen on its tile: the effect's settings,
    /// Bypass at the foot of the first box.
    fn effect_tab(&self, place: usize) -> PageTab {
        let name = part_tabs::FX.at(place);
        let title = name.label();
        let item = self.effect_item(place + 1);
        let declared = EffectBlock::block();
        let type_row = item.type_row(&declared);
        let plugin = PluginEffectSettings::of_block(&self.sound.item(EFFECTS, item.number));
        let tile = TabTile {
            name: plugin.and_then(|settings| settings.own(&PLUGIN_SETTING)),
            detail: self.shown_value(Some(&type_row)),
            part: Some(VoicePlace::Item { list: EFFECTS, number: item.number }.key()),
            is_empty: !item.is_chosen,
            ..TabTile::new(part_tiles::effect(place), &title)
        };
        let columns = self.item_columns(&declared, item);
        PageTab { tile: Some(tile), type_row: Some(type_row), columns, ..PageTab::new(name) }
    }

    /// The buttons among an item's rows, after its chosen thing's own: a plugin effect's Open under its Plugin field,
    /// as a plugin synth's Plugin tab has under its own; none for any other item.
    fn item_buttons(&self, item: &BlockItem) -> Vec<PageRow> {
        let is_plugin_effect = item.list == EFFECTS
            && self.sound.synth().list_item::<EffectBlock>(item.number).get(&EFFECT)
                == spec::PLUGIN_EFFECT;
        match is_plugin_effect {
            true => PageRow::buttons(&item.rows, &PLUGIN_BUTTONS),
            false => Vec::new(),
        }
    }

    /// The Output tab: the submixer the instrument plays into, where it is between left and right, and its sound's
    /// Volume, on every engine whose sound plays through the mixers.
    fn output_tab(&self, rows: &SharedRows) -> PageTab {
        let mut tab = instrument_tab(rows, part_tabs::OUTPUT);
        let mixer_row = PageRow::Setting { rows: rows.clone(), setting: MIXER.id() };
        let mixer = self.shown_value(Some(&mixer_row));
        let detail = named(synths::MSG_SUBMIXER_NAME, &[(fill::NUMBER, mixer.as_str().into())]);
        tab.tile = Some(output_tile(detail));
        with_last_rows(tab, self.sound_rows(&[VOLUME.id()]))
    }

    /// What a setting's row shows, such as the name of a part's type; nothing where there is none.
    fn shown_value(&self, row: Option<&PageRow>) -> String {
        let Some(PageRow::Setting { rows, setting }) = row else { return String::new() };
        let facts = rows.row(self.scope, *setting);
        facts.map(|facts| shown_row(&facts).text.whole()).unwrap_or_default()
    }

    /// A mixer's Output tab, its Character chosen on its tile: its Volume, the Character's settings that act on it, a
    /// submixer's Mute, and what plays into it.
    fn mixer_output_tab(&self, mixer: MixerPlace) -> PageTab {
        let own_rows = mixer.shared();
        let type_row = Some(PageRow::Setting { rows: own_rows.clone(), setting: CHARACTER.id() });
        let tile = Some(output_tile(self.shown_value(type_row.as_ref())));
        let mut rows = PageRow::settings(&own_rows, &[VOLUME.id()]);
        let held_open = amp::held_open(&self.sound.part_type(AMP));
        let is_held_open = |name: &str| held_open.iter().any(|setting| setting.name() == name);
        let part = VoicePartRef { owner: self.owner.clone(), place: VoicePlace::Part(AMP) };
        let columns = part.columns(self.scope);
        let acting = columns.iter().flat_map(|column| &column.rows);
        let acting = acting.filter(|row| row.facts.setting.is_some_and(is_held_open));
        let part_rows = part.shared();
        rows.extend(
            acting.map(|row| PageRow::Setting { rows: part_rows.clone(), setting: row.id }),
        );
        if let MixerPlace::Submixer(index) = mixer {
            rows.extend(PageRow::settings(&own_rows, &[MUTE.id()]));
            let text = plays_text(self.scope, index + 1);
            rows.push(PageRow::Fixed { label: synths::MSG_PLAYS_LABEL, text });
        }
        let columns = vec![PageColumn::new(synths::MSG_OUTPUT_TAB.to_string(), rows)];
        PageTab { tile, type_row, columns, ..PageTab::new(part_tabs::OUTPUT) }
    }

    /// The effect block of a number, counted from 1.
    fn effect_item(&self, number: usize) -> BlockItem {
        let rows = SoundItemRef::<EffectBlock>::new(self.owner.clone(), number, &self.sound);
        let effect = self.sound.synth().list_item::<EffectBlock>(number).get(&EFFECT);
        let is_chosen = effects::entry(&effect).is_some();
        BlockItem { list: EFFECTS, number, rows: rows.shared(), is_chosen }
    }

    /// The columns of an item of one of the sound's lists, as the item's object declares its block, while it contains
    /// something chosen: the chosen thing's columns, the first under the block's heading filled with the item's number and
    /// under its own heading where it has one, its buttons under the field that names its plugin, and the rows at its
    /// foot.
    fn item_columns(&self, declared: &TabBlock, item: BlockItem) -> Vec<PageColumn> {
        let buttons = self.item_buttons(&item);
        let BlockItem { list, number, rows, is_chosen } = item;
        let heading = named(declared.heading(), &[(fill::NUMBER, number.into())]);
        let mut first = PageColumn::new(heading, Vec::new());
        let mut further = Vec::new();
        if is_chosen {
            let part = self.part(VoicePlace::Item { list, number });
            further = part.page_columns(&first.heading);
            let own = (!further.is_empty()).then(|| further.remove(0));
            first.rows.extend(part.first_heading());
            first.rows.extend(own.into_iter().flat_map(|column| column.rows));
            let under = first.rows.iter().position(names_plugin);
            let at = under.map_or(first.rows.len(), |under| under + 1);
            first.rows.splice(at..at, buttons);
            first.rows.extend(PageRow::settings(&rows, declared.foot()));
        }
        std::iter::once(first).chain(further).collect()
    }

    /// The rows of some of the sound's own settings; none for a mixer's sound, which has no such rows.
    fn sound_rows(&self, settings: &[SettingId]) -> Vec<PageRow> {
        let rows = self.sound_ref.as_ref().map(|sound| sound.shared());
        rows.map_or_else(Vec::new, |rows| PageRow::settings(&rows, settings))
    }

    /// The row of the type of a part of the voice; none for a mixer's sound, whose parts have no such row.
    fn type_row(&self, part: &str) -> Option<PageRow> {
        self.sound_rows(part_type_setting(part).as_slice()).pop()
    }

    /// A voice part as its type's object shows it; with no columns where its type is described otherwise.
    fn part(&self, place: VoicePlace) -> ShownPart {
        let part = VoicePartRef { owner: self.owner.clone(), place };
        ShownPart {
            columns: part.columns(self.scope),
            fewest_lines: part.most_lines(self.scope),
            rows: part.shared(),
        }
    }

    /// The boxes of a voice part's tab: under its title the rows that head it, those its type shows above its columns and
    /// those of its columns under the title, then a box for each other column.
    fn part_boxes(
        &self,
        title: &str,
        mut head: Vec<PageRow>,
        place: VoicePlace,
    ) -> Vec<PageColumn> {
        let part = self.part(place);
        head.extend(part.rows_above_columns());
        let is_of_part = |column: &PageColumn| column.heading.eq_ignore_ascii_case(title);
        let (of_part, others): (Vec<_>, Vec<_>) =
            part.page_columns(title).into_iter().partition(is_of_part);
        head.extend(of_part.into_iter().flat_map(|column| column.rows));
        let first = PageColumn::new(title.to_string(), head);
        std::iter::once(first).chain(others).collect()
    }
}

/// A voice part as its type's object shows it: its columns, the most lines any of them can show over every combination
/// of the part's choices (3513 A, 7311 A), and its rows.
struct ShownPart {
    columns: Vec<VisibleColumn>,
    fewest_lines: usize,
    rows: SharedRows,
}

impl ShownPart {
    /// Some rows of the part, each by its setting.
    fn page_rows<'r>(&self, rows: impl IntoIterator<Item = &'r ObjectRow>) -> Vec<PageRow> {
        let row = |row: &ObjectRow| PageRow::Setting { rows: self.rows.clone(), setting: row.id };
        rows.into_iter().map(row).collect()
    }

    /// The rows the part shows above its columns, as Drone does its Glide.
    fn rows_above_columns(&self) -> Vec<PageRow> {
        let above = self.columns.iter().filter(|column| column.heading.is_none());
        above.flat_map(|column| self.page_rows(&column.rows)).collect()
    }

    /// The part's columns, one with no heading of its own under the heading given, each with the room of the most lines.
    fn page_columns(&self, heading: &str) -> Vec<PageColumn> {
        let column = |column: &VisibleColumn| {
            self.page_column(column, heading, self.page_rows(&column.rows))
        };
        self.columns.iter().filter_map(column).collect()
    }

    /// The columns of one of the part's tabs, by its index, each with every row it can show, under its heading or, where
    /// it has none of its own, the tab's.
    fn columns_of_tab(&self, index: usize, heading: &str) -> Vec<PageColumn> {
        let of_tab = self.columns.iter().filter(|column| column.tab == index);
        let column = |column: &VisibleColumn| {
            let every_row = column.rows.iter().chain(&column.hidden_rows);
            self.page_column(column, heading, self.page_rows(every_row))
        };
        of_tab.filter_map(column).collect()
    }

    /// A column of the part with some rows, under its own heading or the one given; none for the rows above its columns.
    fn page_column(
        &self,
        column: &VisibleColumn,
        heading: &str,
        rows: Vec<PageRow>,
    ) -> Option<PageColumn> {
        let shown = PageColumn::new(column.heading.as_ref()?.text(heading), rows);
        let is_row_start = column.is_row_start;
        Some(PageColumn { fewest_lines: self.fewest_lines, is_row_start, ..shown })
    }

    /// The row of the first column's own heading; none where it has none.
    fn first_heading(&self) -> Option<PageRow> {
        match self.columns.first()?.heading.as_ref()? {
            ColumnHeading::Own(text) => Some(PageRow::Heading(text.clone())),
            ColumnHeading::OfPlace => None,
        }
    }
}

/// The tile of a sound's Output, with what it says beside its title, such as the mixer it goes to.
fn output_tile(detail: String) -> TabTile {
    let part = Some(part_tiles::OUTPUT_PART.to_string());
    TabTile { detail, part, ..TabTile::new(part_tiles::OUTPUT, synths::MSG_OUTPUT_TAB) }
}

/// Whether a row is the field that names a plugin, under which its Open goes.
fn names_plugin(row: &PageRow) -> bool {
    matches!(row, PageRow::Setting { setting, .. } if *setting == PLUGIN_SETTING.id())
}

/// A tab with more rows at the foot of its first box.
fn with_last_rows(mut tab: PageTab, rows: Vec<PageRow>) -> PageTab {
    if let Some(first) = tab.columns.first_mut() {
        first.rows.extend(rows);
    }
    tab
}

/// The instrument's tab of a name, of an instrument's rows, its settings as its layout places them.
fn instrument_tab(rows: &SharedRows, name: TabName) -> PageTab {
    let placed = Instrument::settings_layout().tab_placements();
    let placed = placed.into_iter().find(|tab| tab.name == name);
    placed.map_or_else(|| PageTab::new(name), |placed| PageTab::from_placed(placed, rows))
}

/// What plays into a submixer, counted from 1: its instruments by their tracks' names, the first few named and the rest
/// counted.
fn plays_text(scope: ReadScope<'_>, submixer: usize) -> String {
    let song = scope.song();
    let ids = song.tracks_in_submixer(submixer as i64, scope.global().midi_devices());
    let tracks: Vec<String> = ids.into_iter().map(|track| song.track_name(track)).collect();
    match tracks.is_empty() {
        true => marks::MSG_NONE_SHOWN.to_string(),
        false => shown::first_names(&tracks, PLAYS_NAMED),
    }
}
