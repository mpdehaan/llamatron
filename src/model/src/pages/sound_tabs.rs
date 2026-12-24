// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs of a built-in sound's page as the set holds it: an instrument's tabs, its settings and each part of its
//! sound, and a mixer's tab, its settings and its effect blocks; each row read and changed through the object it is of.

use llamatron_core::editing::block::TabBlock;
use llamatron_core::editing::column::ColumnHeading;
use llamatron_core::editing::described::{HasLayout as _, HasSettings as _, SettingsTab};
use llamatron_core::editing::edited::{VisibleColumn, VisibleRow};
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, named, synths};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, AMP, EFFECTS, LFOS, OSCILLATORS};
pub use llamatron_synthesis::constants::tabs as part_tabs;
use llamatron_synthesis::effects::{self, EFFECT_BLOCKS};
use llamatron_synthesis::mixers::{MixerPlace, CHARACTER, MUTE, VOLUME};
use llamatron_synthesis::synth::amp;
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::sound::block::{EffectBlock, EFFECT};
use llamatron_synthesis::synth::sound::modulator_slot::ModulatorSlot;
use llamatron_synthesis::synth::sound::settings::{
    DISCONNECT_AMP, DISCONNECT_FILTER, FILTER_SHARING, GLIDE, GLIDES, GLIDE_SHAPE, VOICES,
};
use llamatron_synthesis::synth::sound::{part_type_setting, ENVELOPE_PARTS};
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::scope::ReadScope;
use crate::addresses::sound_addresses::{
    kit_of, plays_a_kit, SoundItemRef, SoundOwner, SoundRef, VoicePartRef, VoicePlace,
};
use crate::addresses::InstrumentRef;
use crate::commands::operation::Target;
use crate::commands::pending_object::SharedPending;
use crate::constants::tabs::{INSTRUMENT_SETTINGS, VOICE};
use crate::objects::choices::sound_engine::SoundEngine;
use crate::objects::instrument::pending_preset::PendingPreset;
use crate::objects::instrument::preset_choice::PresetChoice;
use crate::objects::instrument::sound::Sound;
use crate::objects::instrument::{Instrument, SOUND_ENGINE};
use crate::objects::setlist::shown::named_in;
use crate::pages::matrix_table::matrix_table;
use crate::pages::page_tab::{
    PageBlock, PageColumn, PageRow, PageTab, TabItem, TabItemId, TabItems,
};

/// How many of a submixer's instruments its Plays names before it counts the rest.
const PLAYS_NAMED: usize = 3;

/// The number of a kit's first voice, as voices are numbered from 1.
pub const FIRST_VOICE: usize = 1;

/// A kit's voice, by its number, among the items of the Oscillators tab.
pub fn kit_voice_item(number: usize) -> TabItemId {
    TabItemId { tab: part_tabs::OSCILLATORS, key: number.to_string() }
}

/// An instrument's tabs by its key, a preset chosen on its Presets tab: its settings; a built-in synth's presets and parts, a
/// kit's with no envelopes; a General MIDI player's voice and effects, as it plays its sounds itself. None where the set
/// holds no such instrument.
pub(crate) fn instrument_tabs(
    scope: ReadScope<'_>,
    instrument: &str,
    preset: &PresetChoice,
) -> Option<Vec<PageTab>> {
    let sound_ref = SoundRef::of(scope, instrument)?;
    let owner = sound_ref.owner();
    let sound = owner.sound_in(scope)?;
    let shown = SoundTabs { scope, owner, sound, sound_ref: Some(sound_ref) };
    let engine = scope.setlist().instrument(instrument)?.get(&SOUND_ENGINE);
    let rows: SharedRows = InstrumentRef { name: instrument.to_string() }.shared();
    let mut tabs = vec![shown.settings_tab(&rows, engine)];
    match engine {
        SoundEngine::Synth => {
            let track = scope.setlist().instrument_context(instrument)?.track;
            let presets = PendingPreset::new(track, preset.clone());
            tabs.extend(SharedPending::new(presets).page_tabs(scope));
            tabs.push(shown.oscillators_tab());
            if shown.sound.synth().has_envelopes() {
                tabs.push(shown.envelopes_tab());
            }
            tabs.extend([shown.filter_tab(), shown.amp_tab(), shown.effects_tab()]);
            tabs.extend([shown.modulators_tab(), shown.matrix_tab()]);
        }
        SoundEngine::Fluidsynth => {
            tabs.push(instrument_tab(&rows, VOICE));
            tabs.push(shown.effects_tab());
        }
        SoundEngine::Off | SoundEngine::Midi | SoundEngine::OtherTrack => {}
    }
    Some(tabs)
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
    /// The Settings tab of the instrument's rows, as its layout places them, the Engine above its column, under the
    /// Engine's heading what the Engine adds, a built-in synth's with its sound's Filter sharing, the column keeping the
    /// room of the engine that adds the most. An instrument used from another track has only its Engine and its Track.
    fn settings_tab(&self, rows: &SharedRows, engine: SoundEngine) -> PageTab {
        let mut tab = instrument_tab(rows, INSTRUMENT_SETTINGS);
        if let Some(last) = tab.columns.last_mut() {
            last.heading = engine.heading().map_or(last.heading.clone(), str::to_string);
            last.rows.extend(self.sound_rows(&engine_sound_settings(engine)));
            last.fewest_lines = engine_column_lines(INSTRUMENT_SETTINGS);
        }
        tab
    }

    /// The Oscillators tab: the type, Voices and Glide, or Pitch glide, over the oscillators' settings, or, for a kit,
    /// its voices.
    fn oscillators_tab(&self) -> PageTab {
        let mut top = self.type_rows(OSCILLATORS);
        let voice = [VOICES.id(), GLIDES.id(), GLIDE.id(), GLIDE.id().again(), GLIDE_SHAPE.id()];
        top.extend(self.sound_rows(&voice));
        let part = self.part(VoicePlace::Part(OSCILLATORS));
        top.extend(part.rows_above_columns());
        let columns = part.page_columns(&named_in(MSG_PART_HEADINGS, OSCILLATORS));
        PageTab { top, items: self.kit_voices(), columns, ..PageTab::new(part_tabs::OSCILLATORS) }
    }

    /// The voices of a kit, each with its settings, the first of their columns under the voice's name; none for any other
    /// sound.
    fn kit_voices(&self) -> Option<TabItems> {
        let voices = plays_a_kit(&self.sound).then(|| kit_of(&self.sound).voices())?;
        let names = voices.items.into_iter().map(|voice| voice.name);
        let items = (FIRST_VOICE..).zip(names).map(|(number, name)| self.kit_voice(number, name));
        let (heading, items) = (voices.heading.to_string(), items.collect());
        Some(TabItems { heading, detail_headings: None, items, is_added_to: false })
    }

    /// A kit's voice of a number and a name, which its rename is asked of.
    fn kit_voice(&self, number: usize, name: String) -> TabItem {
        let columns = self.part(VoicePlace::KitVoice { number }).page_columns(&name.to_uppercase());
        let target = Some(Target::Voice { owner: self.owner.clone(), number });
        TabItem { id: kit_voice_item(number), name, detail: None, target, columns }
    }

    /// The Envelopes tab: a column for each of Env 1 to Env 3, its type, its type's settings, and where it is wired.
    fn envelopes_tab(&self) -> PageTab {
        let connection = |part: &str| match part {
            spec::ENV1 => vec![DISCONNECT_AMP.id()],
            spec::ENV2 => vec![DISCONNECT_FILTER.id()],
            _ => Vec::new(),
        };
        let envelope = |part: &'static str| {
            let mut rows = self.type_rows(part);
            rows.extend(self.part_rows(VoicePlace::Part(part)));
            rows.extend(self.sound_rows(&connection(part)));
            PageColumn::new(named_in(MSG_PART_HEADINGS, part), rows)
        };
        let columns = ENVELOPE_PARTS.into_iter().map(envelope).collect();
        PageTab { columns, ..PageTab::new(part_tabs::ENVELOPES) }
    }

    /// The Filter tab: the filter's type over its settings.
    fn filter_tab(&self) -> PageTab {
        let heading = named_in(MSG_PART_HEADINGS, SoundWords::FILTER);
        let columns = self.part(VoicePlace::Part(SoundWords::FILTER)).page_columns(&heading);
        let top = self.type_rows(SoundWords::FILTER);
        PageTab { top, columns, ..PageTab::new(part_tabs::FILTER) }
    }

    /// The Amp tab: its type, the sound's Volume, and its type's settings.
    fn amp_tab(&self) -> PageTab {
        let mut rows = self.sound_rows(&[VOLUME.id()]);
        rows.extend(self.part_rows(VoicePlace::Part(AMP)));
        let columns = vec![PageColumn::new(named_in(MSG_PART_HEADINGS, AMP), rows)];
        PageTab { top: self.type_rows(AMP), columns, ..PageTab::new(part_tabs::AMP) }
    }

    /// The Effects tab: an instrument's effect blocks.
    fn effects_tab(&self) -> PageTab {
        PageTab { blocks: self.effect_blocks(), ..PageTab::new(part_tabs::FX) }
    }

    /// The Modulators tab: a block for each slot, its number over its type, then its modulator's columns.
    fn modulators_tab(&self) -> PageTab {
        let block = |number: usize| {
            let rows = SoundItemRef::<ModulatorSlot>::new(self.owner.clone(), number, &self.sound);
            let item = BlockItem { list: LFOS, number, rows: rows.shared(), is_chosen: true };
            self.item_block(&ModulatorSlot::block(), item)
        };
        let blocks = (1..=LFO_COUNT).map(block).collect();
        PageTab { blocks, ..PageTab::new(part_tabs::MODULATORS) }
    }

    /// The Mod Matrix tab: its table of lanes.
    fn matrix_tab(&self) -> PageTab {
        let table = Some(matrix_table(self.scope, &self.owner, &self.sound));
        PageTab { table, ..PageTab::new(part_tabs::MATRIX) }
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
        let block = |number: usize| {
            let rows = SoundItemRef::<EffectBlock>::new(self.owner.clone(), number, &self.sound);
            let held = self.sound.synth().list_item::<EffectBlock>(number).get(&EFFECT);
            let is_chosen = effects::entry(&held).is_some();
            let item = BlockItem { list: EFFECTS, number, rows: rows.shared(), is_chosen };
            self.item_block(&EffectBlock::block(), item)
        };
        (1..=EFFECT_BLOCKS).map(block).collect()
    }

    /// The block of an item of one of the sound's lists, as the item's object declares it: its heading filled with its
    /// number over the rows at its head, and, while it contains something chosen, the chosen thing's columns, the first
    /// after those rows, under its own heading where it has one, and the rows at its foot.
    fn item_block(&self, declared: &TabBlock, item: BlockItem) -> PageBlock {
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

    /// Every row of a voice part, its columns one after another, for a part shown in one column of a tab shared with
    /// others, as each envelope is.
    fn part_rows(&self, place: VoicePlace) -> Vec<PageRow> {
        let part = self.part(place);
        part.columns.iter().flat_map(|column| part.rows_of(column)).collect()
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

/// The settings of the sound an engine adds under the Engine's heading, after the instrument's own: the built-in synth's
/// Filter sharing.
fn engine_sound_settings(engine: SoundEngine) -> Vec<SettingId> {
    match engine {
        SoundEngine::Synth => vec![FILTER_SHARING.id()],
        SoundEngine::Off
        | SoundEngine::Midi
        | SoundEngine::Fluidsynth
        | SoundEngine::OtherTrack => Vec::new(),
    }
}

/// The instrument's tab of a name, of an instrument's rows, its settings as its layout places them.
fn instrument_tab(rows: &SharedRows, name: TabName) -> PageTab {
    let placed = placed_instrument_tab(name);
    placed.map_or_else(|| PageTab::new(name), |placed| PageTab::from_placed(placed, rows))
}

/// Where the instrument's layout places the settings of its tab of a name.
fn placed_instrument_tab(name: TabName) -> Option<SettingsTab> {
    Instrument::layout().tab_placements().into_iter().find(|tab| tab.name == name)
}

/// The lines the Engine's column, the last of the instrument's tab of a name, takes: its heading and the rows of the
/// engine that adds the most, each counted from its declaration, so that changing the Engine never changes the tab's
/// height.
fn engine_column_lines(name: TabName) -> usize {
    let placed = placed_instrument_tab(name);
    let Some((_, engine_column)) = placed.and_then(|tab| tab.columns().last().cloned()) else {
        return 0;
    };
    let layout = Instrument::layout();
    let lines = |engine: &SoundEngine| {
        let mut instrument = Instrument::off();
        instrument.put(&SOUND_ENGINE, Some(*engine));
        let can_show = |id: &&SettingId| {
            layout.setting(**id).is_some_and(|setting| setting.can_show(&instrument))
        };
        let rows = engine_column.iter().filter(can_show).count();
        usize::from(engine.heading().is_some()) + rows + engine_sound_settings(*engine).len()
    };
    SoundEngine::ALL.iter().map(lines).max().unwrap_or(0)
}

/// What plays into a submixer, counted from 1: its instruments by their tracks' names, the first few named and the rest
/// counted.
fn plays_text(scope: ReadScope<'_>, submixer: usize) -> String {
    let song = scope.song();
    let ids = song.tracks_in_submixer(submixer as i64);
    let tracks: Vec<String> = ids.into_iter().map(|track| song.track_name(track)).collect();
    let named_tracks = tracks[..tracks.len().min(PLAYS_NAMED)].join(synths::MSG_PLAYS_SEPARATOR);
    match tracks.len() {
        0 => marks::MSG_NONE_SHOWN.to_string(),
        count if count <= PLAYS_NAMED => named_tracks,
        count => named(
            synths::MSG_PLAYS_MORE,
            &[
                (fill::NAMES, named_tracks.as_str().into()),
                (fill::COUNT, (count - PLAYS_NAMED).into()),
            ],
        ),
    }
}
