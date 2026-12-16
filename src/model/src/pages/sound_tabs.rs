// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs of a built-in sound's page as the set holds it: an instrument's tabs, its settings and each part of its
//! sound, and a mixer's tab, its settings and its effect blocks; each row read and changed through the object it is of.

use llamatron_core::editing::block::TabBlock;
use llamatron_core::editing::described::{HasLayout as _, HasSettings as _};
use llamatron_core::editing::edited::{VisibleColumn, VisibleRow};
use llamatron_core::editing::listing::NamedObject;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_strings::text::fill;
use llamatron_strings::{marks, named, synths};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, AMP, EFFECTS, LFOS, OSCILLATORS};
use llamatron_synthesis::effects::{self, EFFECT_BLOCKS};
use llamatron_synthesis::mixers::{MixerPlace, CHARACTER, MIXER_EFFECT_BLOCKS, MUTE, VOLUME};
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
use crate::objects::choices::sound_engine::SoundEngine;
use crate::objects::instrument::sound::Sound;
use crate::objects::instrument::{Instrument, SOUND_ENGINE};
use crate::objects::setlist::shown::named_in;
use crate::pages::matrix_table::matrix_table;
use crate::pages::page_tab::{PageBlock, PageColumn, PageRow, PageTab};

/// How many of a submixer's instruments its Plays names before it counts the rest.
const PLAYS_NAMED: usize = 3;

/// An instrument's tabs by its key, a kit's voice of a number from 1 chosen: its settings; a built-in synth's parts, a
/// kit's with no envelopes; a General MIDI player's voice and effects, as it plays its sounds itself. None where the set
/// holds no such instrument.
pub fn instrument_tabs(
    scope: ReadScope<'_>,
    instrument: &str,
    kit_voice: usize,
) -> Option<Vec<PageTab>> {
    let sound_ref = SoundRef::of(scope, instrument)?;
    let owner = sound_ref.owner();
    let sound = owner.sound_in(scope)?;
    let shown = SoundTabs { scope, owner, sound, sound_ref: Some(sound_ref) };
    let engine = scope.setlist().instrument(instrument)?.get(&SOUND_ENGINE);
    let mut tabs = vec![shown.settings_tab(instrument, engine)];
    match engine {
        SoundEngine::Synth => {
            tabs.push(shown.oscillators_tab(kit_voice));
            if !plays_a_kit(&shown.sound) {
                tabs.push(shown.envelopes_tab());
            }
            tabs.extend([shown.filter_tab(), shown.amp_tab(), shown.effects_tab()]);
            tabs.extend([shown.modulators_tab(), shown.matrix_tab()]);
        }
        SoundEngine::Fluidsynth => {
            tabs.push(shown.instrument_tab(instrument, synths::MSG_VOICE_TAB));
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
    /// The Settings tab: the Engine above two columns, the settings every instrument has and beside them, under the
    /// Engine's heading, what the Engine adds, a built-in synth's with its sound's Filter sharing, the column keeping the
    /// room of the engine that adds the most. An instrument used from another track has only its Engine and its Track.
    fn settings_tab(&self, instrument: &str, engine: SoundEngine) -> PageTab {
        let label = synths::MSG_INSTRUMENT_SETTINGS_TAB;
        let mut tab = self.instrument_tab(instrument, label);
        if let Some(last) = tab.columns.last_mut() {
            last.heading = engine.heading().map(str::to_string);
            last.rows.extend(self.sound_rows(&engine_sound_settings(engine)));
            last.fewest_lines = engine_column_lines(label);
        }
        let rows: SharedRows = InstrumentRef { name: instrument.to_string() }.shared();
        tab.top = PageRow::settings(&rows, &[SOUND_ENGINE.id()]);
        tab
    }

    /// The instrument's tab of a label, its settings as its layout places them.
    fn instrument_tab(&self, instrument: &str, label: &str) -> PageTab {
        let placed =
            Instrument::layout().tab_placements().into_iter().find(|tab| tab.label == label);
        let rows: SharedRows = InstrumentRef { name: instrument.to_string() }.shared();
        placed.map_or_else(
            || PageTab::new(label.to_string()),
            |placed| PageTab::from_placed(placed, &rows),
        )
    }

    /// The Oscillators tab: the type, Voices and Glide over the oscillators' settings, or, for a kit, its voices.
    fn oscillators_tab(&self, kit_voice: usize) -> PageTab {
        let mut top = self.type_rows(OSCILLATORS);
        top.extend(self.sound_rows(&[VOICES.id(), GLIDES.id(), GLIDE.id(), GLIDE_SHAPE.id()]));
        let mut columns = self.kit_columns(kit_voice);
        columns.extend(self.part_columns(VoicePlace::Part(OSCILLATORS)));
        let is_group_start = true;
        PageTab { top, columns, is_group_start, ..PageTab::new(synths::MSG_OSCILLATORS_TAB.into()) }
    }

    /// The columns of a kit: its voices' names, the one of a number from 1 chosen, else the nearest the kit has, then the
    /// chosen voice's settings, the first of their columns under the voice's name; none for any other sound.
    fn kit_columns(&self, kit_voice: usize) -> Vec<PageColumn> {
        if !plays_a_kit(&self.sound) {
            return Vec::new();
        }
        let voices = kit_of(&self.sound).voices();
        let chosen = kit_voice.max(1).min(voices.items.len());
        let name = |(at, voice): (usize, &NamedObject<_>)| {
            let (number, name) = (at + 1, voice.name.clone());
            PageRow::Voice { number, name, is_chosen: number == chosen }
        };
        let names = voices.items.iter().enumerate().map(name).collect();
        let mut columns = vec![PageColumn::new(voices.heading.map(str::to_string), names)];
        let mut settings = self.part_columns(VoicePlace::KitVoice { number: chosen });
        if let (Some(first), Some(voice)) = (settings.first_mut(), voices.item(chosen)) {
            first.heading.get_or_insert_with(|| voice.name.to_uppercase());
        }
        columns.extend(settings);
        columns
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
            PageColumn::new(Some(named_in(MSG_PART_HEADINGS, part)), rows)
        };
        let columns = ENVELOPE_PARTS.into_iter().map(envelope).collect();
        PageTab { columns, ..PageTab::new(synths::MSG_ENVELOPES_TAB.into()) }
    }

    /// The Filter tab: the filter's type over its settings.
    fn filter_tab(&self) -> PageTab {
        let columns = self.part_columns(VoicePlace::Part(SoundWords::FILTER));
        let top = self.type_rows(SoundWords::FILTER);
        PageTab { top, columns, ..PageTab::new(synths::MSG_FILTER_TAB.into()) }
    }

    /// The Amp tab: its type, the sound's Volume, and its type's settings.
    fn amp_tab(&self) -> PageTab {
        let mut rows = self.sound_rows(&[VOLUME.id()]);
        rows.extend(self.part_rows(VoicePlace::Part(AMP)));
        let (top, columns) = (self.type_rows(AMP), vec![PageColumn::new(None, rows)]);
        PageTab { top, columns, ..PageTab::new(synths::MSG_AMP_TAB.into()) }
    }

    /// The Effects tab: an instrument's effect blocks.
    fn effects_tab(&self) -> PageTab {
        let blocks = self.effect_blocks(EFFECT_BLOCKS as usize);
        PageTab { blocks, ..PageTab::new(synths::MSG_FX_TAB.into()) }
    }

    /// The Modulators tab: a block for each slot, its number over its type, then its modulator's columns.
    fn modulators_tab(&self) -> PageTab {
        let block = |number: usize| {
            let rows = SoundItemRef::<ModulatorSlot>::new(self.owner.clone(), number, &self.sound);
            let item = BlockItem { list: LFOS, number, rows: rows.shared(), is_chosen: true };
            self.item_block(&ModulatorSlot::block(), item)
        };
        let blocks = (1..=LFO_COUNT).map(block).collect();
        PageTab { blocks, is_group_start: true, ..PageTab::new(synths::MSG_LFOS_TAB.into()) }
    }

    /// The Mod Matrix tab: its table of lanes.
    fn matrix_tab(&self) -> PageTab {
        let table = Some(matrix_table(self.scope, &self.owner, &self.sound));
        PageTab { table, ..PageTab::new(synths::MSG_MATRIX_TAB.into()) }
    }

    /// A mixer's tab: its Volume, a submixer's Mute, its Character and the Character's settings that act on it, what
    /// plays into it, and its effects' blocks.
    fn mixer_tab(&self, mixer: MixerPlace) -> PageTab {
        let rows: SharedRows = mixer.shared();
        let mut top = PageRow::settings(&rows, &[VOLUME.id()]);
        if let MixerPlace::Submixer(_) = mixer {
            top.extend(PageRow::settings(&rows, &[MUTE.id()]));
        }
        top.extend(PageRow::settings(&rows, &[CHARACTER.id()]));
        let held_open = amp::held_open(&self.sound.part_type(AMP));
        let is_held_open = |name: &str| held_open.iter().any(|setting| setting.name() == name);
        let part = VoicePartRef { owner: self.owner.clone(), place: VoicePlace::Part(AMP) };
        let columns = part.columns(self.scope);
        let acting = columns.iter().flat_map(|column| &column.rows);
        let acting = acting.filter(|row| row.facts.setting.is_some_and(is_held_open));
        let part_rows = part.shared();
        top.extend(acting.map(|row| PageRow::Setting { rows: part_rows.clone(), setting: row.id }));
        if let MixerPlace::Submixer(index) = mixer {
            let text = plays_text(self.scope, index + 1);
            top.push(PageRow::Fixed { label: synths::MSG_PLAYS_LABEL, text });
        }
        let blocks = self.effect_blocks(MIXER_EFFECT_BLOCKS);
        PageTab { top, blocks, ..PageTab::new(mixer.label()) }
    }

    /// The sound's effect blocks, one for each of a count, each holding its effect's columns where it holds an effect.
    fn effect_blocks(&self, count: usize) -> Vec<PageBlock> {
        let block = |number: usize| {
            let rows = SoundItemRef::<EffectBlock>::new(self.owner.clone(), number, &self.sound);
            let held = self.sound.synth().list_item::<EffectBlock>(number).get(&EFFECT);
            let is_chosen = effects::entry(&held).is_some();
            let item = BlockItem { list: EFFECTS, number, rows: rows.shared(), is_chosen };
            self.item_block(&EffectBlock::block(), item)
        };
        (1..=count).map(block).collect()
    }

    /// The block of an item of one of the sound's lists, as the item's object declares it: its heading filled with its
    /// number, the rows at its head, and, while it holds something chosen, the chosen thing's columns and the rows at its
    /// foot.
    fn item_block(&self, declared: &TabBlock, item: BlockItem) -> PageBlock {
        let BlockItem { list, number, rows, is_chosen } = item;
        let heading =
            declared.heading().map(|heading| named(heading, &[(fill::NUMBER, number.into())]));
        let head = PageRow::settings(&rows, declared.head());
        if !is_chosen {
            return PageBlock { heading, head, ..PageBlock::default() };
        }
        let columns = self.part_columns(VoicePlace::Item { list, number });
        PageBlock { heading, head, columns, foot: PageRow::settings(&rows, declared.foot()) }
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

    /// A voice part's columns as its type's object shows them; none where its type is described otherwise.
    fn part_columns(&self, place: VoicePlace) -> Vec<PageColumn> {
        let part = VoicePartRef { owner: self.owner.clone(), place };
        let rows = part.shared();
        let column = |column: VisibleColumn| {
            let row = |row: &VisibleRow| PageRow::Setting { rows: rows.clone(), setting: row.id };
            PageColumn::new(column.heading, column.rows.iter().map(row).collect())
        };
        part.columns(self.scope).into_iter().map(column).collect()
    }

    /// Every row of a voice part, its columns one after another, for a part shown in one column of a tab shared with
    /// others, as each envelope is.
    fn part_rows(&self, place: VoicePlace) -> Vec<PageRow> {
        self.part_columns(place).into_iter().flat_map(|column| column.rows).collect()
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

/// The lines the Engine's column, the last of the instrument's tab of a label, takes: its heading and the rows of the
/// engine that adds the most, each counted from its declaration, so that changing the Engine never changes the tab's
/// height.
fn engine_column_lines(label: &str) -> usize {
    let layout = Instrument::layout();
    let placed = layout.tab_placements().into_iter().find(|tab| tab.label == label);
    let Some((_, engine_column)) = placed.and_then(|tab| tab.columns.last().cloned()) else {
        return 0;
    };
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
