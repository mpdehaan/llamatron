// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs of a built-in sound's page as the set has it now: an instrument's, one for each part of its sound, each with
//! its tile; and a mixer's tab, its settings and its effect blocks; each row read and changed through the object it is of.

use llamatron_core::editing::block::TabBlock;
use llamatron_core::editing::column::ColumnHeading;
use llamatron_core::editing::described::{HasLayout as _, HasSettings as _};
use llamatron_core::editing::edited::{VisibleColumn, VisibleRow};
use llamatron_core::editing::listing::NamedObject;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, named, shown, synths};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, AMP, EFFECTS, LFOS, OSCILLATORS};
pub use llamatron_synthesis::constants::tabs as part_tabs;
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
    DISCONNECT_AMP, DISCONNECT_FILTER, FILTER_SHARING, GLIDE, GLIDES, GLIDE_SHAPE, VOICES,
};
use llamatron_synthesis::synth::sound::{part_type_setting, ENVELOPE_PARTS};
use llamatron_synthesis::synth::text::{MSG_PART_HEADINGS, MSG_PART_NAMES};

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::scope::ReadScope;
use crate::addresses::sound_addresses::{
    kit_of, plays_a_kit, SoundItemRef, SoundOwner, SoundRef, VoicePartRef, VoicePlace,
};
use crate::addresses::{InstrumentRef, PresetRef};
use crate::commands::bars::{Bar, MIDI_DEVICE_BUTTONS, PLUGIN_BUTTONS};
use crate::constants::tabs::{ENGINE, PLUGIN, VOICE};
use crate::fields::shown_rows::shown_row;
use crate::objects::choices::sound_engine::SoundEngine;
use crate::objects::instrument::preset_choice::{PRESET, TYPE};
use crate::objects::instrument::sound::Sound;
use crate::objects::instrument::{
    Instrument, DEVICE, GM_SOUND, PLUGIN as PLUGIN_SETTING, SOUND_ENGINE,
};
use crate::objects::setlist::shown::named_in;
use crate::pages::matrix_table::{connected_routes, matrix_table};
use crate::pages::page_tab::{PageBlock, PageColumn, PageRow, PageTab, TabTile, TilePlace};
use crate::pages::part_tiles::{self, OscillatorRoom};

/// How many of a submixer's instruments its Plays names before it counts the rest.
const PLAYS_NAMED: usize = 3;

/// What makes the sound of an engine whose sound is made outside the built-in synth, as its Instrument page shows it:
/// the tab and tile of it, the setting that names it, and the buttons at the foot of its settings, where it has any.
struct OutsideSource {
    tab: TabName,
    named_by: SettingId,
    buttons: Option<&'static Bar>,
}

/// FluidSynth's sound, named by its General MIDI sound.
const SAMPLED_SOURCE: OutsideSource =
    OutsideSource { tab: VOICE, named_by: GM_SOUND.id(), buttons: None };

/// A plugin, named by the plugin, with Open at the foot of its settings.
const PLUGIN_SOURCE: OutsideSource =
    OutsideSource { tab: PLUGIN, named_by: PLUGIN_SETTING.id(), buttons: Some(&PLUGIN_BUTTONS) };

/// A hardware synth heard through an audio input, named by its MIDI device.
const MIDI_DEVICE_SOURCE: OutsideSource =
    OutsideSource { tab: ENGINE, named_by: DEVICE.id(), buttons: None };

/// An instrument's tabs by its key, with its Engine above them all, then a built-in synth's Type and Preset, or the MIDI
/// device with New and Edit: each part of a built-in synth's sound, a kit's drums in place of its oscillators and
/// envelopes; the voice and the effects of one that
/// plays sampled sounds, a plugin or a MIDI device with an audio input; and what any other engine adds, on one tab with
/// no tile. None where the set has no such instrument.
pub(crate) fn instrument_tabs(scope: ReadScope<'_>, instrument: &str) -> Option<Vec<PageTab>> {
    let sound_ref = SoundRef::of(scope, instrument)?;
    let owner = sound_ref.owner();
    let sound = owner.sound_in(scope)?;
    let shown = SoundTabs { scope, owner, sound, sound_ref: Some(sound_ref) };
    let own = scope.setlist().instrument(instrument)?;
    let engine = own.get(&SOUND_ENGINE);
    let rows: SharedRows = InstrumentRef { name: instrument.to_string() }.shared();
    let mut above_tabs = PageRow::settings(&rows, &[SOUND_ENGINE.id()]);
    let tabs = match engine {
        SoundEngine::Synth => {
            let preset = PresetRef { instrument: instrument.to_string() }.shared();
            above_tabs.extend(PageRow::settings(&preset, &[TYPE.id(), PRESET.id()]));
            shown.synth_tabs(&rows)
        }
        SoundEngine::Fluidsynth => shown.sampled_tabs(&rows, &SAMPLED_SOURCE),
        SoundEngine::Plugin => shown.sampled_tabs(&rows, &PLUGIN_SOURCE),
        SoundEngine::Midi => {
            above_tabs.extend(PageRow::settings(&rows, &[DEVICE.id()]));
            above_tabs.extend(PageRow::buttons(&rows, &MIDI_DEVICE_BUTTONS));
            match own.plays_into_a_submixer(scope.global().midi_devices()) {
                true => shown.sampled_tabs(&rows, &MIDI_DEVICE_SOURCE),
                false => vec![engine_tab(&rows, engine)],
            }
        }
        SoundEngine::Off | SoundEngine::OtherTrack => vec![engine_tab(&rows, engine)],
    };
    let under = |tab: PageTab| PageTab { above_tabs: above_tabs.clone(), ..tab };
    Some(tabs.into_iter().map(under).collect())
}

/// Every mixer's tab of the current song, each submixer's and then the master's.
pub fn mixer_tabs(scope: ReadScope<'_>) -> Vec<PageTab> {
    let tab = |mixer: MixerPlace| {
        let sound = Sound::of_synth(scope.song().mixer(mixer).sound());
        SoundTabs { scope, owner: SoundOwner::Mixer(mixer), sound, sound_ref: None }
            .mixer_tab(mixer)
    };
    MixerPlace::every().into_iter().map(tab).collect()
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

impl SoundTabs<'_> {
    /// The tabs of a built-in synth, a tile for each part: its oscillators and its envelopes, or a kit's drums; its filter,
    /// its amp, its modulators, its Mod Matrix, its effects, and where it goes.
    fn synth_tabs(&self, rows: &SharedRows) -> Vec<PageTab> {
        let room = self.oscillator_room();
        let mut tabs = match plays_a_kit(&self.sound) {
            true => self.drum_tabs(),
            false => vec![self.oscillators_tab(room)],
        };
        tabs.extend([self.filter_tab(room), self.amp_tab()]);
        if self.sound.synth().has_envelopes() {
            for (place, part) in ENVELOPE_PARTS.into_iter().enumerate() {
                tabs.push(self.envelope_tab(place, part));
            }
        }
        tabs.extend((0..LFO_COUNT).map(|place| self.modulator_tab(place)));
        tabs.push(self.matrix_tab());
        tabs.extend(self.effect_tabs());
        tabs.push(self.output_tab(rows));
        tabs
    }

    /// The tabs of an instrument whose sound is made outside the built-in synth, as its source declares: the tab of what
    /// makes it, its tile showing the setting that names it and the tab's settings with its own buttons at their foot,
    /// then its effects, and where it goes.
    fn sampled_tabs(&self, rows: &SharedRows, source: &OutsideSource) -> Vec<PageTab> {
        let mut voice = instrument_tab(rows, source.tab);
        let detail = self.shown_value(&PageRow::settings(rows, &[source.named_by]));
        let tile = TabTile::new(part_tiles::VOICE, &source.tab.label());
        voice.tile = Some(TabTile { detail, has_settings: true, ..tile });
        voice.foot_bar = source.buttons;
        let mut tabs = vec![voice];
        tabs.extend(self.effect_tabs());
        tabs.push(self.output_tab(rows));
        tabs
    }

    /// How the oscillators, or a kit's drums, and the filter share their row of tiles.
    fn oscillator_room(&self) -> OscillatorRoom {
        match plays_a_kit(&self.sound) {
            true => OscillatorRoom::Wide,
            false => OscillatorRoom::of(&self.sound.synth().part_type(OSCILLATORS)),
        }
    }

    /// The Oscillators tab: their type, which changes the oscillators alone where the Type above the tabs loads a whole
    /// sound, then Voices and Glide, or Pitch glide, and the oscillators' settings.
    fn oscillators_tab(&self, room: OscillatorRoom) -> PageTab {
        let voice = [VOICES.id(), GLIDES.id(), GLIDE.id(), GLIDE.id().again(), GLIDE_SHAPE.id()];
        let title = named_in(MSG_PART_HEADINGS, OSCILLATORS);
        let place = VoicePlace::Part(OSCILLATORS);
        let mut head = self.type_rows(OSCILLATORS);
        let detail = self.shown_value(&head);
        head.extend(self.sound_rows(&voice));
        let columns = self.part_boxes(&title, head, place);
        let tile = TabTile {
            detail,
            part: Some(place.key()),
            ..TabTile::new(part_tiles::oscillators(room), &title)
        };
        PageTab { tile: Some(tile), columns, ..PageTab::new(part_tabs::OSCILLATORS) }
    }

    /// A tab for each drum of a kit, on the oscillators' tile.
    fn drum_tabs(&self) -> Vec<PageTab> {
        let drums = kit_of(&self.sound).voices().items;
        drums.into_iter().enumerate().map(|(place, drum)| self.drum_tab(place, drum)).collect()
    }

    /// The tab of a kit's drum, by its place in the kit, its pictures as high as its Level.
    fn drum_tab(&self, place: usize, drum: NamedObject<KitVoiceSettings>) -> PageTab {
        let NamedObject { name, object } = drum;
        let voice = VoicePlace::KitVoice { number: place + 1 };
        let title = named_in(MSG_PART_HEADINGS, OSCILLATORS);
        let tile = TabTile {
            detail: self.shown_value(&self.type_rows(OSCILLATORS)),
            tabs_across: part_tiles::DRUMS_ACROSS,
            label: Some(name.clone()),
            label_detail: Some(shown_model_of(&object).to_string()),
            part: Some(voice.key()),
            level_percent: u32::try_from(object.get(&LEVEL)).unwrap_or_default(),
            ..TabTile::new(part_tiles::DRUMS, &title)
        };
        PageTab {
            columns: self.part_boxes(&name, Vec::new(), voice),
            title: Some(name),
            tile: Some(tile),
            ..PageTab::new(part_tabs::DRUMS.at(place))
        }
    }

    /// The tab of an envelope, by its place among the voice's: its type, its type's settings, and where it is wired.
    fn envelope_tab(&self, place: usize, part: &'static str) -> PageTab {
        let connection = match part {
            spec::ENV1 => vec![DISCONNECT_AMP.id()],
            spec::ENV2 => vec![DISCONNECT_FILTER.id()],
            _ => Vec::new(),
        };
        let name = part_tabs::ENVELOPES.at(place);
        let tab = self.part_tab(name, part_tiles::envelope(place), part);
        with_last_rows(tab, self.sound_rows(&connection))
    }

    /// The Filter tab: its type, its settings, and whether the notes share one filter.
    fn filter_tab(&self, room: OscillatorRoom) -> PageTab {
        let tab = self.part_tab(part_tabs::FILTER, part_tiles::filter(room), SoundWords::FILTER);
        with_last_rows(tab, self.sound_rows(&[FILTER_SHARING.id()]))
    }

    /// The Amp tab: its type and its settings.
    fn amp_tab(&self) -> PageTab {
        self.part_tab(part_tabs::AMP, part_tiles::AMP, AMP)
    }

    /// The tab of a part of the voice: its type and its type's settings, its tile naming the type.
    fn part_tab(&self, name: TabName, place: TilePlace, part: &'static str) -> PageTab {
        let title = named_in(MSG_PART_HEADINGS, part);
        let voice = VoicePlace::Part(part);
        let head = self.type_rows(part);
        let tile = TabTile {
            detail: self.shown_value(&head),
            part: Some(voice.key()),
            is_empty: self.sound.synth().part_type(part) == spec::NONE,
            short_title: named_in(MSG_PART_NAMES, part).to_uppercase(),
            ..TabTile::new(place, &title)
        };
        let columns = self.part_boxes(&title, head, voice);
        PageTab { title: Some(title), tile: Some(tile), columns, ..PageTab::new(name) }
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
        let tile = TabTile {
            detail: named(synths::MSG_MODULATORS_USED, &fills),
            is_count: true,
            panel_detail: Some(self.shown_value(&PageRow::settings(&item.rows, declared.head()))),
            tabs_across: part_tiles::MODULATORS_ACROSS,
            label: Some(number.to_string()),
            part: Some(VoicePlace::Item { list: LFOS, number }.key()),
            is_unused: !is_read(number),
            ..TabTile::new(part_tiles::MODULATORS, synths::MSG_LFOS_TAB)
        };
        let columns = self.item_block(&declared, item).into_columns();
        PageTab { tile: Some(tile), columns, ..PageTab::new(name) }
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

    /// A tab for each effect block: the effect and Bypass in its first box, then the effect's settings.
    fn effect_tabs(&self) -> Vec<PageTab> {
        (0..EFFECT_BLOCKS).map(|place| self.effect_tab(place)).collect()
    }

    /// The tab of an effect block, by its place among the sound's.
    fn effect_tab(&self, place: usize) -> PageTab {
        let name = part_tabs::FX.at(place);
        let title = name.label();
        let item = self.effect_item(place + 1);
        let declared = EffectBlock::block();
        let tile = TabTile {
            detail: self.shown_value(&PageRow::settings(&item.rows, declared.head())),
            part: Some(VoicePlace::Item { list: EFFECTS, number: item.number }.key()),
            is_empty: !item.is_chosen,
            ..TabTile::new(part_tiles::effect(place), &title)
        };
        let columns = self.item_block(&declared, item).into_columns();
        PageTab { tile: Some(tile), columns, ..PageTab::new(name) }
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
        let title = synths::MSG_OUTPUT_TAB;
        let mut tab = instrument_tab(rows, part_tabs::OUTPUT);
        let mixer = self.shown_value(&PageRow::settings(rows, &[MIXER.id()]));
        let detail = named(synths::MSG_MIXER_TAB, &[(fill::NUMBER, mixer.as_str().into())]);
        let part = Some(part_tiles::OUTPUT_PART.to_string());
        tab.tile = Some(TabTile { detail, part, ..TabTile::new(part_tiles::OUTPUT, title) });
        with_last_rows(tab, self.sound_rows(&[VOLUME.id()]))
    }

    /// What the first of some rows shows, such as the name of a part's type; nothing where there is none.
    fn shown_value(&self, rows: &[PageRow]) -> String {
        let Some(PageRow::Setting { rows, setting }) = rows.first() else { return String::new() };
        let facts = rows.row(self.scope, *setting);
        facts.map(|facts| shown_row(&facts).text).unwrap_or_default()
    }

    /// A mixer's tab: under one heading its Volume, a submixer's Mute, its Character and the Character's settings that
    /// act on it, and what plays into it; then its effects' blocks.
    fn mixer_tab(&self, mixer: MixerPlace) -> PageTab {
        let mute = matches!(mixer, MixerPlace::Submixer(_)).then(|| MUTE.id());
        let settings: Vec<SettingId> =
            [Some(VOLUME.id()), mute, Some(CHARACTER.id())].into_iter().flatten().collect();
        let mut rows = PageRow::settings(&mixer.shared(), &settings);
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
            let text = plays_text(self.scope, index + 1);
            rows.push(PageRow::Fixed { label: synths::MSG_PLAYS_LABEL, text });
        }
        let columns = vec![PageColumn::new(synths::MSG_OUTPUT_HEADING.to_string(), rows)];
        PageTab { columns, blocks: self.effect_blocks(), ..PageTab::new(mixer.tab()) }
    }

    /// The sound's effect blocks in one row, FX 1 to FX 4, each holding its effect's columns where it holds an effect.
    fn effect_blocks(&self) -> Vec<PageBlock> {
        let block = |number| self.item_block(&EffectBlock::block(), self.effect_item(number));
        (1..=EFFECT_BLOCKS).map(block).collect()
    }

    /// The effect block of a number, counted from 1.
    fn effect_item(&self, number: usize) -> BlockItem {
        let rows = SoundItemRef::<EffectBlock>::new(self.owner.clone(), number, &self.sound);
        let effect = self.sound.synth().list_item::<EffectBlock>(number).get(&EFFECT);
        let is_chosen = effects::entry(&effect).is_some();
        BlockItem { list: EFFECTS, number, rows: rows.shared(), is_chosen }
    }

    /// The block of an item of one of the sound's lists, as the item's object declares it: its heading filled with its
    /// number over the rows at its head, and, while it contains something chosen, the chosen thing's columns, the first
    /// after those rows, under its own heading where it has one, its buttons under the field that names its plugin, and
    /// the rows at its foot.
    fn item_block(&self, declared: &TabBlock, item: BlockItem) -> PageBlock {
        let buttons = self.item_buttons(&item);
        let BlockItem { list, number, rows, is_chosen } = item;
        let heading = named(declared.heading(), &[(fill::NUMBER, number.into())]);
        let head = PageRow::settings(&rows, declared.head());
        let mut block = PageBlock { first: PageColumn::new(heading, head), further: Vec::new() };
        if is_chosen {
            let part = self.part(VoicePlace::Item { list, number });
            block.further = part.page_columns(&block.first.heading);
            let own = (!block.further.is_empty()).then(|| block.further.remove(0));
            block.first.rows.extend(part.first_heading());
            block.first.rows.extend(own.into_iter().flat_map(|column| column.rows));
            let under = block.first.rows.iter().position(names_plugin);
            let at = under.map_or(block.first.rows.len(), |under| under + 1);
            block.first.rows.splice(at..at, buttons);
            block.first.rows.extend(PageRow::settings(&rows, declared.foot()));
        }
        block
    }

    /// The rows of some of the sound's own settings; none for a mixer's sound, which has no such rows.
    fn sound_rows(&self, settings: &[SettingId]) -> Vec<PageRow> {
        let rows = self.sound_ref.as_ref().map(|sound| sound.shared());
        rows.map_or_else(Vec::new, |rows| PageRow::settings(&rows, settings))
    }

    /// The row of a part's type.
    fn type_rows(&self, part: &str) -> Vec<PageRow> {
        let setting: Vec<SettingId> = part_type_setting(part).into_iter().collect();
        self.sound_rows(&setting)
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
    /// The rows of a column, each by its setting.
    fn rows_of(&self, column: &VisibleColumn) -> Vec<PageRow> {
        let row = |row: &VisibleRow| PageRow::Setting { rows: self.rows.clone(), setting: row.id };
        column.rows.iter().map(row).collect()
    }

    /// The rows the part shows above its columns, as Drone does its Glide.
    fn rows_above_columns(&self) -> Vec<PageRow> {
        let above = self.columns.iter().filter(|column| column.heading.is_none());
        above.flat_map(|column| self.rows_of(column)).collect()
    }

    /// The part's columns, one with no heading of its own under the heading given, each with the room of the most lines.
    fn page_columns(&self, heading: &str) -> Vec<PageColumn> {
        let column = |column: &VisibleColumn| {
            let shown =
                PageColumn::new(column.heading.as_ref()?.text(heading), self.rows_of(column));
            let is_row_start = column.is_row_start;
            Some(PageColumn { fewest_lines: self.fewest_lines, is_row_start, ..shown })
        };
        self.columns.iter().filter_map(column).collect()
    }

    /// The row of the first column's own heading; none where it has none.
    fn first_heading(&self) -> Option<PageRow> {
        match self.columns.first()?.heading.as_ref()? {
            ColumnHeading::Own(text) => Some(PageRow::Heading(text.clone())),
            ColumnHeading::OfPlace => None,
        }
    }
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

/// The one tab of an engine that plays no sound of llamatron's, what the engine adds under the engine's heading.
fn engine_tab(rows: &SharedRows, engine: SoundEngine) -> PageTab {
    let mut tab = instrument_tab(rows, ENGINE);
    if let (Some(first), Some(heading)) = (tab.columns.first_mut(), engine.heading()) {
        first.heading = heading.to_string();
    }
    tab
}

/// The instrument's tab of a name, of an instrument's rows, its settings as its layout places them.
fn instrument_tab(rows: &SharedRows, name: TabName) -> PageTab {
    let placed = Instrument::layout().tab_placements().into_iter().find(|tab| tab.name == name);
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
