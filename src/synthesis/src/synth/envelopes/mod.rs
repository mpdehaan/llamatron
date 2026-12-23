// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The envelope parts a voice's three slots hold (../llamatron_designs/notes/synthesis/ENVELOPES.md, CHIP_ENVELOPES.md): the snappy
//! ADSR, AD and AR, the SID chip's own ADSR from its rate table, the vactrol with its hyperbolic fall, age and stability,
//! the acid bass's gate with its accent and charging capacitor, and the handheld chip's sixteen steps.
//!
//! Each answers a level from 0 to about 1 at a time into its note, in closed form, so that no sample ever depends on the
//! chunk it falls in. Env1 is the amp, Env2 the filter's sweep and Env3 the pitch envelope.

pub(crate) mod acid_gate;
pub(crate) mod ad;
pub mod adsr;
pub(crate) mod ar;
pub(crate) mod chip_fall;
pub(crate) mod chip_steps;
pub(crate) mod pictures;
pub(crate) mod sid_adsr;
#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;
pub mod text;
pub(crate) mod two_stage;
pub(crate) mod vactrol;

/// The envelopes a voice has, Env 1 to Env 3, and each one's place among them.
pub const ENVELOPE_COUNT: usize = 3;
pub const ENV1_PLACE: usize = 0;
pub const ENV2_PLACE: usize = 1;
pub const ENV3_PLACE: usize = 2;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{self, HasLayout, ObjectLayout};
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::marks;

use self::acid_gate::AcidGateEnvelope;
use self::ad::AdEnvelope;
use self::adsr::AdsrEnvelope;
use self::ar::ArEnvelope;
use self::chip_fall::ChipFallEnvelope;
use self::chip_steps::ChipStepsEnvelope;
use self::sid_adsr::SidAdsrEnvelope;
use self::vactrol::VactrolEnvelope;
use crate::constants::{spec, tabs};
use crate::dsp::smoother::SETTLED;
use crate::pictures::PicturePlan;
use crate::registry::{self, Registered};
use crate::synth::matrix::offered::SourceOffer;
use crate::synth::matrix::Source;
use crate::synth::photocell::{Photocell, Strike};
use crate::synth::sound::PartType;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part};

/// What every type of envelope gives the Mod Matrix: its level to read.
pub(crate) const OFFERS: MatrixOffers =
    MatrixOffers { sources: &[SourceOffer::of_part(Source::Envelope(0))], destinations: &[] };

/// A level too quiet to hear, below which an envelope is done.
pub(crate) const SILENT: f64 = 1e-4;
const T60: f64 = 6.908;
/// The shortest rise that does not click, half a millisecond, about 24 samples: as snappy as the quickest analog
/// envelopes, with no step at a note's start sharp enough to be heard as a tick.
pub(crate) const SHORTEST_ATTACK: f64 = 0.0005;
/// The shortest decay or release to -60 dB that does not click, 2 ms: its first sample falls by under a twelfth.
const SHORTEST_TIME: f64 = 0.002;
const CURVE_POWER: f64 = 5.64;
const TIMER_CURVE: f64 = 50.0;
const STRAIGHT: f64 = 1.0;
const SWELL_BEND: f64 = 5.0;
const SNAP_SPEED: f64 = 8.0;
const ACCENT_ATTACK: f64 = 0.001;
const END_FADE: f64 = 0.008;
const ACCENT_LOUDER: f64 = 0.7;
const CHIP_TICKS: f64 = 64.0;
const CHIP_LEVELS: f64 = 15.0;
const CHIP_FADE: f64 = 0.005;

/// What a note tells its envelope: its age and, once it has ended, its age then, in seconds.
#[derive(Clone, Copy)]
pub struct NoteTime {
    pub age: f64,
    pub released: Option<f64>,
}

/// What one voice's envelope keeps: its level where its note ended, a vactrol's start and drive, its rise and fall in
/// seconds and its strike once its lamp has gone off, an acid accent, and whether it has fallen silent.
#[derive(Clone, Copy, Default)]
pub struct EnvelopeState {
    pub(crate) released_from: Option<f64>,
    /// Where the note's envelope starts from: 0 for a fresh note, or the level a restruck voice's envelope had reached,
    /// so that striking a note again never jumps to silence and clicks.
    pub start_level: f64,
    /// The level it gave last, which a restruck voice's envelope starts from.
    pub last: f64,
    pub(crate) drive: f64,
    pub(crate) rise: f64,
    pub(crate) fall: f64,
    pub(crate) strike: Option<Strike>,
    pub(crate) accented: bool,
    pub done: bool,
    /// An edit's glide: the level the envelope gave as an edit replaced its settings, until its next level is worked
    /// out, and then how far that level stood from the edited envelope's own, which glides away as the edit's move runs
    /// out.
    pub(crate) found_at_edit: Option<f64>,
    pub(crate) edit_distance: f64,
    /// How far into its note it gave its last level, in seconds.
    pub(crate) last_age: f64,
}

impl EnvelopeState {
    /// Glide from the level it gave last, as an edit replaces its envelope's settings while its note sounds.
    pub fn glide_from_last(&mut self) {
        self.found_at_edit = Some(self.last);
    }

    /// The envelope's own level as an edit glides it, as much of the distance left as the edit's move has still to go.
    /// An envelope still gliding is not done.
    #[inline]
    fn glided(&mut self, own: f64, edit_left: f64) -> f64 {
        if edit_left == SETTLED {
            self.edit_distance = 0.0;
        }
        if self.edit_distance != 0.0 {
            self.done = false;
        }
        own + self.edit_distance * edit_left
    }
}

pub enum CompiledEnvelope {
    Adsr {
        attack: f64,
        hold: f64,
        decay: f64,
        sustain: f64,
        release: f64,
        snap: f64,
        target: Option<f64>,
        bend: Option<f64>,
        struck: bool,
    },
    SidAdsr(sid_adsr::SidAdsr),
    /// A photoresistor cell, the vactrol's.
    Photocell(Photocell),
    AcidGate(acid_gate::AcidGate),
    ChipSteps(chip_steps::ChipSteps),
    ChipFall(chip_fall::ChipFall),
    /// No envelope: a level of nothing throughout, so that Env2 sweeps no filter and Env3 bends no pitch. Env1, the
    /// loudness, never holds it.
    Off,
}

/// A note as an envelope hears it struck: its velocity from 0 to 1, whether it is accented, and when it starts, in
/// seconds on the voice's clock.
#[derive(Clone, Copy, Debug)]
pub struct StruckNote {
    pub velocity: f64,
    pub accent: bool,
    pub seconds: f64,
}

/// What the vactrol remembers across the notes of its instrument: how many hits it has had, its last note, from which
/// the cell's light at any later moment is worked out, and its tiredness.
#[derive(Clone, Copy, Default)]
pub struct EnvelopeMemory {
    pub(crate) hits: u64,
    /// The vactrol's last note: its state as it started, and when, from which its light at any later moment is worked out.
    pub(crate) last_note: Option<(EnvelopeState, f64)>,
    /// The vactrol cell's light history, 0 when rested to 1 when long lit, and when it was last worked out.
    pub(crate) history: f64,
    pub(crate) history_at: f64,
    /// When the vactrol's last note was released, once it has been, in seconds on the voice's clock.
    pub(crate) released_at: Option<f64>,
}

impl EnvelopeMemory {
    /// A note that began at a time was released at another: kept when it is the last note, so that a gated vactrol
    /// knows how long its light was held.
    pub fn note_released(&mut self, began: f64, released: f64) {
        if self.last_note.is_some_and(|(_, last_began)| last_began == began) {
            self.released_at = Some(released);
        }
    }
}

/// The chip release: a chip envelope's level out of the chip's levels, its first eased in over the shortest attack, from
/// silence or where a restruck note's last had reached, so that a note's start does not click, and faded straight to
/// silence once the note is released, the envelope done then.
pub(crate) fn chip_release(level: f64, state: &mut EnvelopeState, note: NoteTime) -> f64 {
    let rise = (note.age / SHORTEST_ATTACK).min(1.0);
    let mut out = level / CHIP_LEVELS * rise + state.start_level * (1.0 - rise);
    if let Some(released) = note.released {
        let since = note.age - released;
        out *= (1.0 - since / CHIP_FADE).clamp(0.0, 1.0);
        if since >= CHIP_FADE {
            state.done = true;
        }
    }
    out
}

/// The envelope type that is no envelope, which Env2 and Env3 may hold.
pub const OFF: &str = spec::NONE;

/// An envelope's type, the ADSR where its data names none.
pub(crate) static ENVELOPE_TYPE: PartType = PartType::playing(spec::ADSR);

/// An envelope part from its spec, built by its registry's entry. A type no entry holds is no envelope.
pub fn compiled(spec: &Data) -> CompiledEnvelope {
    match registry::entry(REGISTRY, &ENVELOPE_TYPE.value_in(spec)) {
        Some(entry) => entry.kind.compiled(spec),
        None => CompiledEnvelope::Off,
    }
}

/// Which envelope type an entry is, each building its type's object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EnvelopeType {
    AcidGate,
    Ad,
    Adsr,
    Ar,
    ChipFall,
    ChipSteps,
    SidAdsr,
    Vactrol,
    Off,
}

impl EnvelopeType {
    /// The envelope of this type that the part's data holds, as the voice plays it.
    fn compiled(self, data: &Data) -> CompiledEnvelope {
        match self {
            EnvelopeType::AcidGate => AcidGateEnvelope::from_data(data).compiled(),
            EnvelopeType::Ad => AdEnvelope::from_data(data).compiled(),
            EnvelopeType::Adsr => AdsrEnvelope::from_data(data).compiled(),
            EnvelopeType::Ar => ArEnvelope::from_data(data).compiled(),
            EnvelopeType::ChipFall => ChipFallEnvelope::from_data(data).compiled(),
            EnvelopeType::ChipSteps => ChipStepsEnvelope::from_data(data).compiled(),
            EnvelopeType::SidAdsr => SidAdsrEnvelope::from_data(data).compiled(),
            EnvelopeType::Vactrol => VactrolEnvelope::from_data(data).compiled(),
            EnvelopeType::Off => CompiledEnvelope::Off,
        }
    }
}

/// An envelope type's settings: one tab, its entries in one column, headed by nothing, which the page shows under the
/// type in its slot's column.
pub(crate) fn envelope_layout<O: HasLayout>(
    entries: Vec<described::ObjectSetting<O>>,
) -> ObjectLayout<O> {
    ObjectLayout::column(tabs::ENVELOPES, entries)
}

/// The longest an envelope's stage of attack, decay or release reaches, in milliseconds, and where the ADSR, the AD and
/// the AR start their attack and their fall (the ADSR's and the AR's Release, the AD's Decay).
const LONGEST_STAGE: i64 = 10_000;
const STARTING_ATTACK: i64 = 5;
const STARTING_FALL: i64 = 200;
/// How far an attack curves either way, from a swell to a punch, and where it starts.
const MOST_CURVE: i64 = 100;
const STARTING_CURVE: i64 = 50;

pub(crate) static ATTACK: Setting<WholeKind> =
    declared::milliseconds(spec::ATTACK, synth_text::MSG_ATTACK, (0, LONGEST_STAGE))
        .defaulting_to(STARTING_ATTACK);
pub static RELEASE: Setting<WholeKind> =
    declared::milliseconds(spec::RELEASE, text::MSG_RELEASE, (0, LONGEST_STAGE))
        .defaulting_to(STARTING_FALL);
pub(crate) static ATTACK_CURVE: Setting<WholeKind> = declared::bounded(
    spec::ATTACK_CURVE,
    text::MSG_ATTACK_CURVE,
    (-MOST_CURVE, MOST_CURVE),
    marks::MSG_SIGNED_NUMBER_SHOWN,
)
.defaulting_to(STARTING_CURVE);
/// The longest stage the ADSR's Decay reaches, for the ADSR's own keys.
pub(crate) const LONGEST_DECAY: i64 = LONGEST_STAGE;

/// One envelope type as the program knows it: its name, its description beside its sound (none for Off), which type it
/// is, its editor (none for Off), and how it is drawn.
pub struct EnvelopeEntry {
    pub name: &'static str,
    pub part: Option<&'static Part>,
    pub(crate) kind: EnvelopeType,
    pub(crate) editor: Option<SavedObjectAccess>,
    pub(crate) pictures: PicturePlan,
}

impl Registered for EnvelopeEntry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn part(&self) -> Option<&'static Part> {
        self.part
    }

    fn shown_name(&self) -> &'static str {
        self.part.map_or(text::MSG_OFF_NAME, |part| part.shown_name)
    }

    fn picture_plan(&self) -> Option<PicturePlan> {
        Some(self.pictures)
    }

    fn editor(&self) -> Option<SavedObjectAccess> {
        self.editor
    }
}

/// Every envelope type, the one list of them.
pub static REGISTRY: &[EnvelopeEntry] = &[
    EnvelopeEntry {
        name: acid_gate::ACID_GATE.name,
        part: Some(&acid_gate::ACID_GATE),
        kind: EnvelopeType::AcidGate,
        editor: Some(SavedObjectAccess::of::<AcidGateEnvelope>()),
        pictures: acid_gate::PICTURES,
    },
    EnvelopeEntry {
        name: ad::AD.name,
        part: Some(&ad::AD),
        kind: EnvelopeType::Ad,
        editor: Some(SavedObjectAccess::of::<AdEnvelope>()),
        pictures: ad::PICTURES,
    },
    EnvelopeEntry {
        name: adsr::ADSR.name,
        part: Some(&adsr::ADSR),
        kind: EnvelopeType::Adsr,
        editor: Some(SavedObjectAccess::of::<AdsrEnvelope>()),
        pictures: adsr::PICTURES,
    },
    EnvelopeEntry {
        name: ar::AR.name,
        part: Some(&ar::AR),
        kind: EnvelopeType::Ar,
        editor: Some(SavedObjectAccess::of::<ArEnvelope>()),
        pictures: ar::PICTURES,
    },
    EnvelopeEntry {
        name: chip_fall::CHIP_FALL.name,
        part: Some(&chip_fall::CHIP_FALL),
        kind: EnvelopeType::ChipFall,
        editor: Some(SavedObjectAccess::of::<ChipFallEnvelope>()),
        pictures: chip_fall::PICTURES,
    },
    EnvelopeEntry {
        name: chip_steps::CHIP_STEPS.name,
        part: Some(&chip_steps::CHIP_STEPS),
        kind: EnvelopeType::ChipSteps,
        editor: Some(SavedObjectAccess::of::<ChipStepsEnvelope>()),
        pictures: chip_steps::PICTURES,
    },
    EnvelopeEntry {
        name: OFF,
        part: None,
        kind: EnvelopeType::Off,
        editor: None,
        pictures: PicturePlan::Nothing(text::MSG_OFF_NOT_DRAWN),
    },
    EnvelopeEntry {
        name: sid_adsr::SID_ADSR.name,
        part: Some(&sid_adsr::SID_ADSR),
        kind: EnvelopeType::SidAdsr,
        editor: Some(SavedObjectAccess::of::<SidAdsrEnvelope>()),
        pictures: sid_adsr::PICTURES,
    },
    EnvelopeEntry {
        name: vactrol::VACTROL.name,
        part: Some(&vactrol::VACTROL),
        kind: EnvelopeType::Vactrol,
        editor: Some(SavedObjectAccess::of::<VactrolEnvelope>()),
        pictures: vactrol::PICTURES,
    },
];

/// Every envelope type a slot offers, each its name and its name on the picker, Off among them, which Env 1 may be only
/// behind a drum's oscillators.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    registry::offered(REGISTRY)
}

impl CompiledEnvelope {
    /// Whether the note's velocity is how hard the envelope is struck, rather than a level applied after it.
    pub fn takes_velocity(&self) -> bool {
        matches!(self, CompiledEnvelope::Photocell(_))
    }

    /// Start a note's envelope, from what its instrument remembers.
    pub fn start(&self, memory: &mut EnvelopeMemory, note: StruckNote) -> EnvelopeState {
        match self {
            CompiledEnvelope::Photocell(cell) => cell.start(memory, note.velocity, note.seconds),
            CompiledEnvelope::AcidGate(gate) => gate.start(note),
            _ => EnvelopeState::default(),
        }
    }

    /// Start a restruck note's envelope from the level the old note's had reached, so that it restarts from where it
    /// is: a vactrol's cell from that light in the cell's own scale, which its instrument's memory of the note takes
    /// too; every other type from that level, which its own shape rises or eases from.
    pub fn restart_from(
        &self,
        state: &mut EnvelopeState,
        memory: &mut EnvelopeMemory,
        reached: f64,
    ) {
        match self {
            CompiledEnvelope::Photocell(cell) => cell.restart_from(state, memory, reached),
            _ => state.start_level = reached,
        }
    }

    /// The envelope's level at a time into its note, gliding from where an edit found it with as much of the edit's
    /// move left as given, so that an edit of any of its settings on a held note moves its level without a jump. Marks
    /// the state done once the note has fallen silent.
    #[inline]
    pub fn level(&self, state: &mut EnvelopeState, note: NoteTime, edit_left: f64) -> f64 {
        if let Some(found) = state.found_at_edit.take() {
            state.edit_distance = found - self.level_then(*state, note);
        }
        let own = self.level_now(state, note);
        let level = state.glided(own, edit_left);
        state.last = level;
        state.last_age = note.age;
        level
    }

    /// What this envelope would have given where its state gave its last level, worked out on a copy of the state: the
    /// level an edit's glide starts from the distance to, none for the same settings sent again.
    fn level_then(&self, mut state: EnvelopeState, note: NoteTime) -> f64 {
        let then = NoteTime { age: state.last_age, ..note };
        self.level_now(&mut state, then)
    }

    fn level_now(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
        match self {
            CompiledEnvelope::Adsr { .. } => self.adsr_level(state, note),
            CompiledEnvelope::SidAdsr(envelope) => envelope.level(state, note),
            CompiledEnvelope::Photocell(cell) => cell.level(state, note),
            CompiledEnvelope::AcidGate(gate) => gate.level(state, note),
            CompiledEnvelope::ChipSteps(steps) => steps.level(state, note),
            CompiledEnvelope::ChipFall(fall) => fall.level(state, note),
            CompiledEnvelope::Off => 0.0,
        }
    }
}
