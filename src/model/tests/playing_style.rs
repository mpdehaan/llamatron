// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which Accompaniment plays a clip on a track of a Guitar and on a track of any other instrument, in which tuning, and
//! where a tuning that a person chooses with a style or in a clip is stored.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::addresses::addressed::{SettingRows as _, SharedRows};
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::addresses::sound_addresses::VoicePlace;
use llamatron_model::addresses::{ClipRef, GeneratorOwner, PresetRef};
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::generators::accompaniment::{CAPO, STROKES, TUNING};
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::guitar_presets::PRESET;
use llamatron_model::objects::generators::{GeneratorSettings, ENABLED};
use llamatron_model::objects::instrument::preset_choice::TYPE;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TrackType;
use llamatron_strings::labels::{MSG_AS_WRITTEN_BAR, MSG_OPEN_G_STRUM};
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::synth::oscillators::guitar::constants::TUNING as GUITAR_TUNING;
use llamatron_synthesis::synth::oscillators::guitar::fingering::OpenTuning;

use crate::instrument_tabs::ShownInstrument;
use crate::list_operations::{add_pattern, drop_on, first_cell};
use crate::operations::{RIFF, SONG};

/// The two types of oscillators whose tracks the tests read, as Type's list names them.
const GUITAR: &str = "Guitar";
const BASIC: &str = "Basic";
/// The capos by which the tests know the track's Accompaniment and the clip's from a new one, which has none.
const ON_TRACK: i64 = 1;
const ON_CLIP: i64 = 2;
const NEW: i64 = 0;
/// The tunings that the tests choose, as the lists name them, and the Guitar's own as a clip's list names it.
const DROP_D: &str = "drop D";
const GUITARS_DROP_D: &str = "drop D (from Guitar)";
const OPEN_G: &str = "open G";

/// An Accompaniment built into a track or a clip: not there, there and switched off, and switched on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BuiltIn {
    Absent,
    Off,
    On,
}

impl BuiltIn {
    /// The Accompaniment's settings, with a capo of its own; none where it is not there.
    fn settings(self, capo: i64) -> Option<GeneratorSettings> {
        if self == BuiltIn::Absent {
            return None;
        }
        let mut accompaniment = GeneratorSettings::of_kind(ACCOMPANIMENT)?;
        accompaniment.set(&ENABLED, Some(self == BuiltIn::On)).ok()?;
        accompaniment.set(&CAPO, Some(capo)).ok()?;
        Some(accompaniment)
    }
}

/// A track of a type of oscillators with one clip, in the first scene of the tests' set.
struct StyledTrack {
    shown: ShownInstrument,
    clip: ClipRef,
}

impl StyledTrack {
    fn of(kind: &str) -> Option<StyledTrack> {
        let mut shown = ShownInstrument::on(TrackType::Normal)?;
        add_pattern(&mut shown.set, RIFF)?;
        let (scene, _) = first_cell(&shown.set)?;
        let track = shown.track.id;
        drop_on(&mut shown.set, scene, track, RIFF).then_some(())?;
        let clip = ClipRef { scene: shown.set.song(SONG)?.scene_index(scene)?, track };
        let preset = PresetRef { instrument: shown.key.clone() }.shared();
        shown.choose_named(&preset, TYPE.id(), kind)?;
        Some(StyledTrack { shown, clip })
    }

    /// The rows of the Accompaniment built into the track, and of the one built into its clip.
    fn on_track(&self) -> SharedRows {
        let holder = GeneratorOwner::Track(self.shown.track);
        GeneratorAddress::BuiltIn { holder, kind: ACCOMPANIMENT }.shared()
    }

    fn on_clip(&self) -> SharedRows {
        let holder = GeneratorOwner::Clip(self.clip);
        GeneratorAddress::BuiltIn { holder, kind: ACCOMPANIMENT }.shared()
    }

    /// The Tuning of the track's Guitar: its rows and its place among them.
    fn guitar_tuning(&self) -> Option<(SharedRows, SettingId)> {
        let (rows, settings) = self.shown.part_rows(VoicePlace::Part(OSCILLATORS))?;
        let tuning = settings.into_iter().find(|setting| setting.name() == GUITAR_TUNING)?;
        Some((rows, tuning))
    }

    /// Chooses the Guitar's own Tuning by its name.
    fn tune_guitar(&mut self, tuning: &str) -> Option<()> {
        let (rows, setting) = self.guitar_tuning()?;
        self.shown.choose_named(&rows, setting, tuning)
    }

    /// The tuning that the Guitar's own Tuning shows.
    fn guitar_tuned(&self) -> Option<String> {
        let (rows, setting) = self.guitar_tuning()?;
        self.shown.shown(&rows, setting)
    }

    fn track(&self) -> Option<&Track> {
        self.shown.set.song(SONG)?.track(self.clip.track)
    }

    fn clip(&self) -> Option<&ClipSlot> {
        self.shown.set.song(SONG)?.scene(self.clip.scene)?.clip_slot(self.clip.track)
    }

    /// Builds an Accompaniment into the track, and one into its clip.
    fn build_in(&mut self, on_track: BuiltIn, on_clip: BuiltIn) -> Option<()> {
        let song = self.shown.set.song_mut(SONG)?;
        let track = song.track_mut(self.clip.track)?;
        track.set_built_in(ACCOMPANIMENT, on_track.settings(ON_TRACK).as_ref()).ok()?;
        let clip = song.scene_mut(self.clip.scene)?.clip_slot_mut(self.clip.track)?;
        clip.set_built_in(ACCOMPANIMENT, on_clip.settings(ON_CLIP).as_ref()).ok()
    }

    /// The Accompaniment that the clip plays through.
    fn played(&self) -> Option<GeneratorSettings> {
        let played = self.clip()?.built_ins_played(self.track()?);
        played.into_iter().find(|(kind, _)| *kind == ACCOMPANIMENT).map(|(_, settings)| settings)
    }
}

/// The track's Accompaniment is always on where its instrument is a Guitar, and plays what is written where nothing was
/// chosen; a clip's own, switched on, is played in its place, on every track.
#[test]
fn a_clip_plays_through_its_own_accompaniment_else_its_tracks_which_is_always_on_for_a_guitar() {
    use BuiltIn::{Absent, Off, On};
    let guitar = |capo| Some((capo, OpenTuning::DropD));
    let basic = |capo| Some((capo, OpenTuning::Standard));
    let cases = [
        (GUITAR, Absent, Absent, guitar(NEW)),
        (GUITAR, Off, Absent, guitar(ON_TRACK)),
        (GUITAR, On, Absent, guitar(ON_TRACK)),
        (GUITAR, Absent, Off, guitar(NEW)),
        (GUITAR, Off, Off, guitar(ON_TRACK)),
        (GUITAR, On, Off, guitar(ON_TRACK)),
        (GUITAR, Absent, On, guitar(ON_CLIP)),
        (GUITAR, Off, On, guitar(ON_CLIP)),
        (GUITAR, On, On, guitar(ON_CLIP)),
        (BASIC, Absent, Absent, None),
        (BASIC, Off, Absent, None),
        (BASIC, On, Absent, basic(ON_TRACK)),
        (BASIC, Absent, Off, None),
        (BASIC, Off, Off, None),
        (BASIC, On, Off, basic(ON_TRACK)),
        (BASIC, Absent, On, basic(ON_CLIP)),
        (BASIC, Off, On, basic(ON_CLIP)),
        (BASIC, On, On, basic(ON_CLIP)),
    ];
    for (kind, on_track, on_clip, expected) in cases {
        let mut track = StyledTrack::of(kind).expect("a track of the type");
        if kind == GUITAR {
            track.tune_guitar(DROP_D).expect("the Guitar's Tuning lists it");
        }
        track.build_in(on_track, on_clip).expect("the two built in");
        let played = track.played();
        let heard = played.as_ref().map(|played| (played.get(&CAPO), played.get(&TUNING)));
        assert_eq!(heard, expected, "{kind}: the track's {on_track:?}, the clip's {on_clip:?}");
        let strikes = played.map(|played| played.get(&STROKES));
        let is_new = expected.is_some_and(|(capo, _)| capo == NEW);
        assert_eq!(strikes, expected.map(|_| !is_new), "{kind}: a new one plays what is written");
    }
}

/// A new Guitar's style is named as the one that plays what is written; a style chosen that names a tuning tunes the
/// Guitar, and the track's Accompaniment stores none.
#[test]
fn a_style_with_a_tuning_tunes_the_guitar_and_is_named_by_the_page() {
    let mut track = StyledTrack::of(GUITAR).expect("a Guitar's track");
    let rows = track.on_track();
    let setting = PRESET.id().again();
    let preset = |track: &StyledTrack| track.shown.shown(&rows, setting);
    assert_eq!(preset(&track).as_deref(), Some(MSG_AS_WRITTEN_BAR));
    track.shown.choose_named(&rows, setting, MSG_OPEN_G_STRUM).expect("Preset lists it");
    assert_eq!(preset(&track).as_deref(), Some(MSG_OPEN_G_STRUM));
    assert_eq!(track.guitar_tuned().as_deref(), Some(OPEN_G));
    let stored = track.track().and_then(|track| track.built_in(ACCOMPANIMENT));
    assert_eq!(stored.expect("it is stored").own(&TUNING), None);
}

/// A clip's own Tuning tunes the strings that play the clip, and the Guitar's again once that is chosen.
#[test]
fn a_clips_tuning_tunes_its_strings_until_the_guitars_own_is_chosen_again() {
    let mut track = StyledTrack::of(GUITAR).expect("a Guitar's track");
    track.tune_guitar(DROP_D).expect("the Guitar's Tuning lists it");
    track.build_in(BuiltIn::Absent, BuiltIn::On).expect("one built into the clip");
    let rows = track.on_clip();
    let tuned = |track: &StyledTrack| {
        let placer = track.clip()?.note_placer(track.track()?)?;
        Some(placer.hand().tuning)
    };
    for (chosen, stored) in [(OPEN_G, Some(OpenTuning::OpenG)), (GUITARS_DROP_D, None)] {
        track.shown.choose_named(&rows, TUNING.id(), chosen).expect("Tuning lists it");
        assert_eq!(tuned(&track), Some(stored.unwrap_or(OpenTuning::DropD)), "{chosen}");
        let own = track.clip().and_then(|clip| clip.built_in(ACCOMPANIMENT));
        assert_eq!(own.expect("it is there").own(&TUNING), stored, "{chosen}");
        assert_eq!(track.guitar_tuned().as_deref(), Some(DROP_D), "the Guitar's own stays");
    }
}
