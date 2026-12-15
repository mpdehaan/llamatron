// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs of a built-in sound's page as every front end shows them: an instrument's tabs, its settings and each part
//! of its sound, and a mixer's tab, its settings and its effect blocks; each tab's rows above its columns, each column's
//! rows by the object each row is of, and how its columns stand beside each other.

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use llamatron_core::editing::described::{HasLayout as _, HasSettings as _};
use llamatron_core::editing::edited::{RowIndex, VisibleColumn, VisibleRow};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::addresses::addressed::{AddressedObject as _, SettingRows as _, SharedRows};
use llamatron_model::addresses::sound_addresses::{
    item_labels, kit_of, plays_a_kit, FieldLabels, SoundItemRef, SoundOwner, SoundRef,
    VoicePartRef, VoicePlace,
};
use llamatron_model::addresses::InstrumentRef;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::{Instrument, SOUND_ENGINE};
use llamatron_model::objects::setlist::shown::named_in;
use llamatron_strings::{marks, synths};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, AMP, EFFECTS, LFOS, OSCILLATORS};
use llamatron_synthesis::effects::{self, EFFECT_BLOCKS};
use llamatron_synthesis::mixers::{MixerPlace, CHARACTER, MIXER_EFFECT_BLOCKS, MUTE, VOLUME};
use llamatron_synthesis::synth::matrix::settings::MatrixRoute;
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::sound::block::{EffectBlock, BYPASS, EFFECT};
use llamatron_synthesis::synth::sound::list_item::SoundListItem;
use llamatron_synthesis::synth::sound::modulator_slot::{ModulatorSlot, MODULATOR};
use llamatron_synthesis::synth::sound::settings::{
    DISCONNECT_AMP, DISCONNECT_FILTER, FILTER_SHARING, GLIDE, GLIDES, GLIDE_SHAPE, VOICES,
};
use llamatron_synthesis::synth::sound::{part_type_setting, ENVELOPE_PARTS};
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;
use llamatron_synthesis::synth::{amp, matrix};

use crate::document::Document;
use crate::prelude::*;

/// The lines the Engine's column takes: its heading and MIDI's five settings, the most an Engine adds, so that changing
/// the Engine never changes the tab's height.
const ENGINE_COLUMN_LINES: usize = 6;
/// How many of a submixer's instruments its Plays names before it counts the rest.
const PLAYS_NAMED: usize = 3;

/// The tabs of an instrument's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundTabKind {
    Settings,
    Oscillators,
    Envelopes,
    Filter,
    Amp,
    Effects,
    Modulators,
    Matrix,
    Voice,
}

impl SoundTabKind {
    pub fn label(self) -> &'static str {
        match self {
            SoundTabKind::Settings => synths::MSG_INSTRUMENT_SETTINGS_TAB,
            SoundTabKind::Oscillators => synths::MSG_OSCILLATORS_TAB,
            SoundTabKind::Envelopes => synths::MSG_ENVELOPES_TAB,
            SoundTabKind::Filter => synths::MSG_FILTER_TAB,
            SoundTabKind::Amp => synths::MSG_AMP_TAB,
            SoundTabKind::Effects => synths::MSG_FX_TAB,
            SoundTabKind::Modulators => synths::MSG_LFOS_TAB,
            SoundTabKind::Matrix => synths::MSG_MATRIX_TAB,
            SoundTabKind::Voice => synths::MSG_VOICE_TAB,
        }
    }

    /// Whether the tab starts a group of unlike tabs: the voice's parts after a gap from the instrument's settings, and
    /// its modulation after a gap from them.
    pub fn starts_group(self) -> bool {
        matches!(self, SoundTabKind::Oscillators | SoundTabKind::Modulators)
    }
}

/// A row of a sound's page, by the object it is of: the instrument's own setting, the sound's own, a setting of an
/// effect block, a Modulators slot or a Mod Matrix route by its number from 1, a row of a part of the voice, a kit's
/// voice's name by its number from 1, a mixer's own setting, or what plays into a submixer by its number from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundRow {
    Instrument(SettingId),
    Sound(SettingId),
    Block { number: usize, setting: SettingId },
    Modulator { number: usize, setting: SettingId },
    Route { number: usize, setting: SettingId },
    Part { place: VoicePlace, key: RowIndex },
    KitVoice(usize),
    Mixer(SettingId),
    Plays(usize),
}

/// A row as its tab places it, with a gap above it where it stands apart from the rows before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundField {
    pub row: SoundRow,
    pub has_gap_above: bool,
}

/// A column of a sound's tab: its heading, its rows, and how it stands among the columns beside it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SoundColumn {
    pub heading: Option<String>,
    pub fields: Vec<SoundField>,
    /// Whether it is drawn in a box of its own, as an effect block or a Modulators slot is.
    pub is_boxed: bool,
    /// Whether it is drawn inside the box of the column before it, as one more column of the same thing.
    pub is_joined: bool,
    /// The fewest lines it takes, so that a column whose rows come and go keeps its height.
    pub reserved_lines: usize,
    /// How many of its rows stand above its heading, such as an effect's choice above its first column's heading.
    pub fields_above_heading: usize,
    /// Blank lines at its top, so that its heading stands beside a heading lower in the column before it.
    pub blank_lines_above: usize,
}

/// A tab of a sound's page: its label, its rows above its columns, and its columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundTab {
    pub label: String,
    pub top: Vec<SoundField>,
    pub columns: Vec<SoundColumn>,
}

/// The page of a built-in sound, an instrument's or a mixer's, as the set holds it now, asked of that set; each voice
/// part's columns are worked out once, the first time a row of the part is asked for, since a tab asks for each of its
/// rows; and so is where the Mod Matrix's routes stand, which every cell of its table asks for.
pub struct SoundPage {
    owner: SoundOwner,
    sound: Sound,
    sound_ref: Option<SoundRef>,
    part_columns: RefCell<Vec<(VoicePlace, Rc<Vec<VisibleColumn>>)>>,
    route_context: OnceCell<Arc<<MatrixRoute as SoundListItem>::Context>>,
}

fn field(row: SoundRow) -> SoundField {
    SoundField { row, has_gap_above: false }
}

fn column(heading: Option<String>, fields: Vec<SoundField>) -> SoundColumn {
    SoundColumn { heading, fields, ..SoundColumn::default() }
}

impl SoundPage {
    /// The page of an instrument by its key; None where the set holds no such instrument.
    pub fn of_instrument(document: &Document, instrument: &str) -> Option<SoundPage> {
        let sound_ref = SoundRef::of(document.scope(), instrument)?;
        let owner = sound_ref.owner();
        let sound = owner.sound_in(document.scope())?;
        Some(SoundPage {
            owner,
            sound,
            sound_ref: Some(sound_ref),
            part_columns: RefCell::default(),
            route_context: OnceCell::new(),
        })
    }

    /// The page of one of the current song's mixers.
    pub fn of_mixer(document: &Document, mixer: MixerPlace) -> SoundPage {
        let sound = Sound::of_synth(document.song().mixer(mixer).sound());
        SoundPage {
            owner: SoundOwner::Mixer(mixer),
            sound,
            sound_ref: None,
            part_columns: RefCell::default(),
            route_context: OnceCell::new(),
        }
    }

    pub fn owner(&self) -> &SoundOwner {
        &self.owner
    }

    pub fn sound(&self) -> &Sound {
        &self.sound
    }

    /// A route of the sound's Mod Matrix, by its number from 1, where it stands worked out once for every route.
    pub fn route(&self, number: usize) -> SoundItemRef<MatrixRoute> {
        let context =
            self.route_context.get_or_init(|| Arc::new(MatrixRoute::context(self.sound.synth())));
        SoundItemRef::from_context(self.owner.clone(), number, Arc::clone(context))
    }

    /// Whether the sound plays a kit in place of its oscillators.
    pub fn is_kit(&self) -> bool {
        plays_a_kit(&self.sound)
    }

    /// The kit's voice whose settings the page shows, by its number from 1, for a voice asked for that the kit may not
    /// have: the nearest it has.
    pub fn chosen_voice(&self, kit_voice: usize) -> usize {
        kit_voice.max(1).min(kit_of(&self.sound).voices().items.len())
    }

    fn instrument<'a>(&self, document: &'a Document) -> Option<&'a Instrument> {
        match &self.owner {
            SoundOwner::Instrument(name) => document.setlist().instrument(name),
            SoundOwner::Mixer(_) => None,
        }
    }

    /// An instrument's tabs: its settings; a built-in synth's parts, a kit's with no envelopes; a General MIDI player's
    /// sound and effects, as it plays its sounds itself.
    pub fn tab_kinds(&self, document: &Document) -> Vec<SoundTabKind> {
        let mut kinds = vec![SoundTabKind::Settings];
        match self.instrument(document).map(|instrument| instrument.get(&SOUND_ENGINE)) {
            Some(SoundEngine::Synth) => {
                kinds.push(SoundTabKind::Oscillators);
                if !self.is_kit() {
                    kinds.push(SoundTabKind::Envelopes);
                }
                kinds.extend([
                    SoundTabKind::Filter,
                    SoundTabKind::Amp,
                    SoundTabKind::Effects,
                    SoundTabKind::Modulators,
                    SoundTabKind::Matrix,
                ]);
            }
            Some(SoundEngine::Fluidsynth) => {
                kinds.extend([SoundTabKind::Voice, SoundTabKind::Effects]);
            }
            _ => {}
        }
        kinds
    }

    /// An instrument's tab of a kind, a kit's voice of a number from 1 chosen.
    pub fn tab(&self, document: &Document, kind: SoundTabKind, kit_voice: usize) -> SoundTab {
        let (top, columns) = match kind {
            SoundTabKind::Settings => self.settings_tab(document),
            SoundTabKind::Voice => self.declared_tab(document, kind.label()),
            SoundTabKind::Oscillators => self.oscillators_tab(document, kit_voice),
            SoundTabKind::Envelopes => (Vec::new(), self.envelope_columns(document)),
            SoundTabKind::Filter => self.filter_tab(document),
            SoundTabKind::Amp => self.amp_tab(document),
            SoundTabKind::Effects => {
                (Vec::new(), self.effect_columns(document, EFFECT_BLOCKS as usize))
            }
            SoundTabKind::Modulators => (Vec::new(), self.modulator_columns(document)),
            // The Mod Matrix is a table of its lanes, `matrix_lanes`.
            SoundTabKind::Matrix => (Vec::new(), Vec::new()),
        };
        SoundTab { label: kind.label().to_string(), top, columns }
    }

    /// A mixer's tab: its Volume, a submixer's Mute, its Character and the Character's settings that act on it, what
    /// plays into it, and its effects' boxes.
    pub fn mixer_tab(&self, document: &Document) -> SoundTab {
        let SoundOwner::Mixer(mixer) = self.owner else {
            return SoundTab { label: String::new(), top: Vec::new(), columns: Vec::new() };
        };
        let mut top = vec![field(SoundRow::Mixer(VOLUME.id()))];
        if let MixerPlace::Submixer(_) = mixer {
            top.push(field(SoundRow::Mixer(MUTE.id())));
        }
        top.push(field(SoundRow::Mixer(CHARACTER.id())));
        let held_open = amp::held_open(&self.sound.part_type(AMP));
        let is_held_open = |name: &str| held_open.iter().any(|setting| setting.name() == name);
        let place = VoicePlace::Part(AMP);
        let columns = self.part_columns(document, place);
        let rows = columns.iter().flat_map(|column| &column.rows);
        let acting = rows.filter(|row| row.facts.setting.is_some_and(is_held_open));
        top.extend(acting.map(|row| field(SoundRow::Part { place, key: row.key })));
        if let MixerPlace::Submixer(index) = mixer {
            top.push(field(SoundRow::Plays(index + 1)));
        }
        let columns = self.effect_columns(document, MIXER_EFFECT_BLOCKS);
        SoundTab { label: mixer.label(), top, columns }
    }

    /// The rows a row is changed through, held apart for a page's field, and the setting it changes there: the
    /// instrument's or the mixer's own, the sound's, an item's of one of its lists or a part's of its voice; None for a
    /// row of no setting, a kit's voice's name or what plays into a submixer.
    pub fn edit(&self, document: &Document, row: SoundRow) -> Option<(SharedRows, SettingId)> {
        let owner = self.owner.clone();
        let sound = &self.sound;
        match (row, &self.owner) {
            (SoundRow::Instrument(setting), SoundOwner::Instrument(name)) => {
                Some((InstrumentRef { name: name.clone() }.shared(), setting))
            }
            (SoundRow::Mixer(setting), SoundOwner::Mixer(mixer)) => Some((mixer.shared(), setting)),
            (SoundRow::Sound(setting), _) => Some((self.sound_ref.as_ref()?.shared(), setting)),
            (SoundRow::Block { number, setting }, _) => {
                Some((SoundItemRef::<EffectBlock>::new(owner, number, sound).shared(), setting))
            }
            (SoundRow::Modulator { number, setting }, _) => {
                Some((SoundItemRef::<ModulatorSlot>::new(owner, number, sound).shared(), setting))
            }
            (SoundRow::Route { number, setting }, _) => {
                Some((self.route(number).shared(), setting))
            }
            (SoundRow::Part { place, key }, _) => {
                let setting = row_of(&self.part_columns(document, place), key)?.id;
                Some((VoicePartRef { owner, place }.shared(), setting))
            }
            _ => None,
        }
    }

    /// A row's facts as the set holds it; None for a row of no setting, a kit's voice's name or what plays into a
    /// submixer.
    pub fn row_facts(&self, document: &Document, row: SoundRow) -> Option<ResolvedRow> {
        let owner = self.owner.clone();
        match row {
            SoundRow::Instrument(setting) => match &self.owner {
                SoundOwner::Instrument(name) => {
                    InstrumentRef { name: name.clone() }.row(document.scope(), setting)
                }
                SoundOwner::Mixer(_) => None,
            },
            SoundRow::Sound(setting) => {
                self.sound_ref.as_ref()?.row_facts(document.scope(), setting)
            }
            SoundRow::Block { number, setting } => {
                SoundItemRef::<EffectBlock>::new(owner, number, &self.sound)
                    .row_facts(document.scope(), setting)
            }
            SoundRow::Modulator { number, setting } => {
                SoundItemRef::<ModulatorSlot>::new(owner, number, &self.sound)
                    .row_facts(document.scope(), setting)
            }
            SoundRow::Route { number, setting } => {
                self.route(number).row_facts(document.scope(), setting)
            }
            SoundRow::Part { place, key } => {
                row_of(&self.part_columns(document, place), key).map(|row| row.facts.clone())
            }
            SoundRow::Mixer(setting) => match self.owner {
                SoundOwner::Mixer(mixer) => mixer.row_facts(document.scope(), setting),
                SoundOwner::Instrument(_) => None,
            },
            SoundRow::KitVoice(_) | SoundRow::Plays(_) => None,
        }
    }

    /// The label and the text of what plays into a submixer; None for any other row.
    pub fn fixed_row(&self, document: &Document, row: SoundRow) -> Option<(String, String)> {
        match row {
            SoundRow::Plays(submixer) => {
                Some((synths::MSG_PLAYS_LABEL.to_string(), plays_text(document, submixer)))
            }
            _ => None,
        }
    }

    /// A row's labels: its full label, and the one its column shows, a Mod Matrix route's its lane's number.
    pub fn labels(&self, row: SoundRow, facts: &ResolvedRow) -> FieldLabels {
        let own = || FieldLabels {
            full: facts.label.to_string(),
            shown: facts.short_label.unwrap_or(facts.label).to_string(),
        };
        match row {
            SoundRow::Sound(_) => SoundRef::labels(facts).unwrap_or_else(own),
            SoundRow::Block { number, .. } | SoundRow::Modulator { number, .. } => {
                item_labels(number, facts)
            }
            SoundRow::Route { number, .. } => FieldLabels {
                shown: named(matrix::text::MSG_LANE_LABEL, &[(fill::NUMBER, number.into())]),
                ..item_labels(number, facts)
            },
            SoundRow::Part { place, .. } => {
                VoicePartRef { owner: self.owner.clone(), place }.labels(facts)
            }
            SoundRow::Instrument(_)
            | SoundRow::Mixer(_)
            | SoundRow::KitVoice(_)
            | SoundRow::Plays(_) => own(),
        }
    }

    /// The Settings tab: the Engine above two columns, the settings every instrument has and beside them, under the
    /// Engine's heading, what the Engine adds, a built-in synth's with its sound's Filter. An instrument used from another
    /// track has only its Engine and its Track.
    fn settings_tab(&self, document: &Document) -> (Vec<SoundField>, Vec<SoundColumn>) {
        let (_, mut columns) = self.declared_tab(document, SoundTabKind::Settings.label());
        let engine = self.instrument(document).map(|instrument| instrument.get(&SOUND_ENGINE));
        if let Some(last) = columns.last_mut() {
            last.heading = engine.and_then(SoundEngine::heading).map(str::to_string);
            if engine == Some(SoundEngine::Synth) {
                last.fields.extend(self.sound_fields(document, &[FILTER_SHARING.id()]));
            }
            last.reserved_lines = ENGINE_COLUMN_LINES;
        }
        columns.retain(|column| column.reserved_lines > 0 || !column.fields.is_empty());
        (vec![field(SoundRow::Instrument(SOUND_ENGINE.id()))], columns)
    }

    /// The instrument's tab of a label, its settings as its layout places them that show for the instrument now.
    fn declared_tab(
        &self,
        document: &Document,
        label: &str,
    ) -> (Vec<SoundField>, Vec<SoundColumn>) {
        let placed =
            Instrument::layout().tab_placements().into_iter().find(|tab| tab.label == label);
        let Some(placed) = placed else { return (Vec::new(), Vec::new()) };
        let shown = |ids: &[SettingId]| {
            let is_shown = |id: &&SettingId| {
                self.row_facts(document, SoundRow::Instrument(**id))
                    .is_none_or(|row| row.is_visible)
            };
            ids.iter().filter(is_shown).map(|id| field(SoundRow::Instrument(*id))).collect()
        };
        let columns = placed
            .columns
            .iter()
            .map(|(heading, ids)| column(heading.map(str::to_string), shown(ids)))
            .collect();
        (shown(&placed.top), columns)
    }

    /// The Oscillators tab: the type, Voices and Glide over the oscillators' settings, or, for a kit, its voices.
    fn oscillators_tab(
        &self,
        document: &Document,
        kit_voice: usize,
    ) -> (Vec<SoundField>, Vec<SoundColumn>) {
        let mut top = self.type_fields(document, OSCILLATORS);
        top.extend(
            self.sound_fields(document, &[VOICES.id(), GLIDES.id(), GLIDE.id(), GLIDE_SHAPE.id()]),
        );
        let mut columns = self.kit_columns(document, kit_voice);
        columns.extend(self.edited_columns(document, VoicePlace::Part(OSCILLATORS)));
        (top, columns)
    }

    /// The columns of a kit: its voices' names, then the chosen voice's settings, the first of their columns under the
    /// voice's name; none for any other sound.
    fn kit_columns(&self, document: &Document, kit_voice: usize) -> Vec<SoundColumn> {
        if !self.is_kit() {
            return Vec::new();
        }
        let voices = kit_of(&self.sound).voices();
        let chosen = self.chosen_voice(kit_voice);
        let names = (1..=voices.items.len()).map(|number| field(SoundRow::KitVoice(number)));
        let mut columns = vec![column(voices.heading.map(str::to_string), names.collect())];
        let mut settings = self.edited_columns(document, VoicePlace::KitVoice { number: chosen });
        if let (Some(first), Some(voice)) = (settings.first_mut(), voices.item(chosen)) {
            first.heading.get_or_insert_with(|| voice.name.to_uppercase());
        }
        columns.extend(settings);
        columns
    }

    /// A column for each of Env 1 to Env 3: its type, its type's settings, and where it is wired.
    fn envelope_columns(&self, document: &Document) -> Vec<SoundColumn> {
        let connection = |part: &str| match part {
            spec::ENV1 => vec![DISCONNECT_AMP.id()],
            spec::ENV2 => vec![DISCONNECT_FILTER.id()],
            _ => Vec::new(),
        };
        let envelope = |part: &'static str| {
            let mut fields = self.type_fields(document, part);
            fields.extend(self.part_fields(document, VoicePlace::Part(part)));
            fields.extend(self.sound_fields(document, &connection(part)));
            column(Some(named_in(MSG_PART_HEADINGS, part)), fields)
        };
        ENVELOPE_PARTS.into_iter().map(envelope).collect()
    }

    /// The Filter tab: the filter's type over its settings; an empty slot keeps one empty column under its type.
    fn filter_tab(&self, document: &Document) -> (Vec<SoundField>, Vec<SoundColumn>) {
        let place = VoicePlace::Part(SoundWords::FILTER);
        let mut columns = self.edited_columns(document, place);
        if !place.is_edited(&self.sound) {
            columns.push(SoundColumn::default());
        }
        (self.type_fields(document, SoundWords::FILTER), columns)
    }

    /// The Amp tab: its type, the sound's Volume, and its type's settings.
    fn amp_tab(&self, document: &Document) -> (Vec<SoundField>, Vec<SoundColumn>) {
        let mut fields = self.sound_fields(document, &[VOLUME.id()]);
        fields.extend(self.part_fields(document, VoicePlace::Part(AMP)));
        (self.type_fields(document, AMP), vec![column(None, fields)])
    }

    /// A boxed column for each Modulators slot, its type above its type's settings.
    fn modulator_columns(&self, document: &Document) -> Vec<SoundColumn> {
        let slot = |number: usize| {
            let mut fields = vec![field(SoundRow::Modulator { number, setting: MODULATOR.id() })];
            fields.extend(self.part_fields(document, VoicePlace::Item { list: LFOS, number }));
            let heading = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, number.into())]);
            SoundColumn { is_boxed: true, ..column(Some(heading), fields) }
        };
        (1..=LFO_COUNT).map(slot).collect()
    }

    /// The boxes of the sound's effect blocks, one for each, each with the columns of its effect's object inside it.
    fn effect_columns(&self, document: &Document, blocks: usize) -> Vec<SoundColumn> {
        (1..=blocks).flat_map(|number| self.effect_box(document, number)).collect()
    }

    /// The columns of one effect block: its effect's choice, then its effect's settings with its Bypass under them in
    /// a box, and the effect's further columns joined beside it, each started lower, so that its heading stands beside
    /// the first column's.
    fn effect_box(&self, document: &Document, number: usize) -> Vec<SoundColumn> {
        let block = |setting: SettingId| SoundRow::Block { number, setting };
        let mut fields = vec![field(block(EFFECT.id()))];
        let mut further = Vec::new();
        let mut first_heading = None;
        let held = self.sound.synth().list_item::<EffectBlock>(number).get(&EFFECT);
        if effects::entry(&held).is_some() {
            let mut own = self.edited_columns(document, VoicePlace::Item { list: EFFECTS, number });
            let beside = own.split_off(own.len().min(1));
            if let Some(first) = own.pop() {
                first_heading = first.heading;
                fields.extend(first.fields);
            }
            let lowered = usize::from(first_heading.is_some());
            further = beside
                .into_iter()
                .map(|column| SoundColumn {
                    is_boxed: true,
                    is_joined: true,
                    blank_lines_above: lowered,
                    ..column
                })
                .collect();
            fields.push(SoundField { row: block(BYPASS.id()), has_gap_above: true });
        }
        let first = SoundColumn {
            is_boxed: true,
            fields_above_heading: 1,
            ..column(first_heading, fields)
        };
        let mut columns = vec![first];
        columns.extend(further);
        columns
    }

    /// The fields of those of the sound's settings that show for it now.
    fn sound_fields(&self, document: &Document, settings: &[SettingId]) -> Vec<SoundField> {
        let is_shown = |setting: &&SettingId| {
            self.row_facts(document, SoundRow::Sound(**setting)).is_some_and(|row| row.is_visible)
        };
        settings.iter().filter(is_shown).map(|setting| field(SoundRow::Sound(*setting))).collect()
    }

    /// The field of a part's type.
    fn type_fields(&self, document: &Document, part: &str) -> Vec<SoundField> {
        let setting: Vec<SettingId> = part_type_setting(part).into_iter().collect();
        self.sound_fields(document, &setting)
    }

    /// The columns of a voice part's rows as its type's object shows them; none where its type is described otherwise.
    fn part_columns(&self, document: &Document, place: VoicePlace) -> Rc<Vec<VisibleColumn>> {
        let mut known = self.part_columns.borrow_mut();
        if let Some((_, columns)) = known.iter().find(|(at, _)| *at == place) {
            return Rc::clone(columns);
        }
        let part = VoicePartRef { owner: self.owner.clone(), place };
        let columns = Rc::new(part.columns(document.scope()));
        known.push((place, Rc::clone(&columns)));
        columns
    }

    /// A voice part's columns as its type's object describes them.
    fn edited_columns(&self, document: &Document, place: VoicePlace) -> Vec<SoundColumn> {
        let fields = |column: &VisibleColumn| {
            column.rows.iter().map(|row| field(SoundRow::Part { place, key: row.key })).collect()
        };
        let columns = self.part_columns(document, place);
        columns.iter().map(|each| column(each.heading.clone(), fields(each))).collect()
    }

    /// Every row of a voice part, its columns one after another, for a part shown in one column of a tab shared with
    /// others, as each envelope is.
    fn part_fields(&self, document: &Document, place: VoicePlace) -> Vec<SoundField> {
        let columns = self.edited_columns(document, place);
        columns.into_iter().flat_map(|column| column.fields).collect()
    }
}

/// A voice part's row by its place among the part's rows.
fn row_of(columns: &[VisibleColumn], key: RowIndex) -> Option<&VisibleRow> {
    columns.iter().flat_map(|column| &column.rows).find(|row| row.key == key)
}

/// What plays into a submixer, counted from 1: its instruments by their tracks' names, the first few named and the
/// rest counted.
fn plays_text(document: &Document, submixer: usize) -> String {
    let song = document.song();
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

/// Every mixer's page of the current song, each submixer's and then the master's.
pub fn mixer_pages(document: &Document) -> Vec<SoundPage> {
    MixerPlace::every().into_iter().map(|mixer| SoundPage::of_mixer(document, mixer)).collect()
}
