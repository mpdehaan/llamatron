// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The object a page shows: a track or a clip, with the generators built into it; a scene; a scale, a pattern or a groove
//! the set names; one of the current song's draws or mixers; the set itself; the global settings; or one tab of such an
//! object, shown in a window. Whether it exists, and how its rows, its names, its sound and the generators built into it
//! are found.

use llamatron_core::editing::tab_name::TabName;
use llamatron_synthesis::mixers::MixerPlace;

use crate::addresses::addressed::{AddressedObject as _, SettingRows as _, SharedRows};
use crate::addresses::chord_ref::ChordRef;
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::ReadScope;
use crate::addresses::sound_addresses::SoundOwner;
use crate::addresses::{
    DrawRef, GeneratorOwner, GlobalRef, GrooveRef, PatternRef, ScaleRef, SceneRef, SetRef, TrackRef,
};
use crate::file::constants::file_format::DRAW_NAMES;
use crate::objects::groove::choice::groove_label;
use crate::objects::groove::CELLS;
use crate::objects::ids::TrackId;
use crate::objects::instrument::owner::InstrumentOwner;
use crate::objects::instrument::Instrument;
use crate::objects::song::draw_settings::slot_values_setting;
use crate::objects::track_type::TrackType;
use crate::pages::own_editors::EditedSetting;
use crate::pages::page::{Page, TabWindow};

/// The object a page shows: a track or a clip; a scene; a scale, a pattern or a groove, by its name in the set; a draw;
/// one of the current song's mixers; the set; the global settings; the chord on a step of a pattern; or one of the tabs
/// of such an object, by its name, which a window over the object's page shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageObject {
    Holder(GeneratorOwner),
    Scene(SceneRef),
    Scale(ScaleRef),
    Draw(DrawRef),
    Pattern(PatternRef),
    Groove(GrooveRef),
    Mixer(MixerPlace),
    Set,
    Global,
    Chord(ChordRef),
    Window { of: Box<PageObject>, name: TabName },
}

impl PageObject {
    pub fn track(id: TrackId) -> PageObject {
        PageObject::Holder(GeneratorOwner::Track(TrackRef { id }))
    }

    /// The current song's mixer that the sidebar lists under a name; None for a name of no mixer.
    pub fn mixer(name: &str) -> Option<PageObject> {
        MixerPlace::from_label(name).map(PageObject::Mixer)
    }

    /// The object whose page shows the rows at an address: a generator's holder's, a track's, a scene's, a clip's, a
    /// groove's, or a voice part's sound's; none for rows of anything else, which no setting edited on a page of its own
    /// is of.
    pub fn showing(scope: ReadScope<'_>, rows: &RowsAddress) -> Option<PageObject> {
        Some(match rows {
            RowsAddress::VoicePart(part) => return PageObject::sounding(scope, &part.owner),
            RowsAddress::Generator(generator) => PageObject::Holder(generator.holder.clone()),
            RowsAddress::Track(track) => PageObject::Holder(GeneratorOwner::Track(*track)),
            RowsAddress::Scene(scene) => PageObject::Scene(*scene),
            RowsAddress::Clip(clip) => PageObject::Holder(GeneratorOwner::Clip(*clip)),
            RowsAddress::Groove(groove) => PageObject::Groove(groove.clone()),
            _ => return None,
        })
    }

    /// The object whose page shows a sound: the current song's mixer, or the track of the current song whose instrument
    /// has it; none for an instrument no such track has, such as a preview's.
    fn sounding(scope: ReadScope<'_>, owner: &SoundOwner) -> Option<PageObject> {
        let key = match owner {
            SoundOwner::Mixer(place) => return Some(PageObject::Mixer(*place)),
            SoundOwner::Instrument(key) => key,
        };
        let of_song = InstrumentOwner::of_key(key).filter(|of| of.song == scope.song_name())?;
        Some(PageObject::track(of_song.track))
    }

    /// Whether the set has it, as its page needs it to; a tab in a window, where the set has the object and the object's
    /// page offers such a window.
    pub fn exists(&self, scope: ReadScope<'_>) -> bool {
        match self {
            PageObject::Window { of, name } => {
                let offers_it = |window: &TabWindow| window.name == *name;
                of.exists(scope) && Page::of(of).tab_windows(of, scope).iter().any(offers_it)
            }
            PageObject::Holder(holder) => holder.exists(scope.song()),
            PageObject::Scene(scene) => scene.scene_in(scope.song()).is_some(),
            PageObject::Scale(scale) => scope.setlist().named_scale(&scale.name).is_some(),
            PageObject::Draw(draw) => DRAW_NAMES.contains(&draw.name.as_str()),
            PageObject::Pattern(pattern) => scope.setlist().pattern(&pattern.name).is_some(),
            PageObject::Groove(groove) => groove.exists(scope),
            PageObject::Chord(chord) => chord.exists(scope),
            PageObject::Mixer(_) | PageObject::Set | PageObject::Global => true,
        }
    }

    /// The rows of its own settings; none for a mixer, whose page shows its sound's tabs alone.
    pub fn rows(&self) -> Option<SharedRows> {
        match self {
            PageObject::Holder(holder) => Some(holder.rows()),
            PageObject::Scene(scene) => Some(scene.shared()),
            PageObject::Scale(scale) => Some(scale.shared()),
            PageObject::Draw(draw) => Some(draw.shared()),
            PageObject::Pattern(pattern) => Some(pattern.shared()),
            PageObject::Groove(groove) => Some(groove.shared()),
            PageObject::Set => Some(SetRef.shared()),
            PageObject::Global => Some(GlobalRef.shared()),
            PageObject::Chord(chord) => Some(chord.shared()),
            PageObject::Window { of, .. } => of.rows(),
            PageObject::Mixer(_) => None,
        }
    }

    /// The setting whose own editor is on its page: a groove's cells, the whole of its page, and a draw's slots, under
    /// its settings; none for any other object.
    pub fn own_editor(&self) -> Option<EditedSetting> {
        match self {
            PageObject::Groove(groove) => {
                Some(EditedSetting { rows: groove.shared(), setting: CELLS.id() })
            }
            PageObject::Draw(draw) => {
                Some(EditedSetting { rows: draw.shared(), setting: slot_values_setting() })
            }
            _ => None,
        }
    }

    /// Its own name, which its page renames: a track's, a clip's or a scene's as its song names it, a scale's or a
    /// pattern's as the set names it; None for a draw, a groove and a mixer, whose pages rename nothing, the set, which
    /// names itself by its file, the global settings, a chord, and a tab in a window.
    pub fn own_name(&self, scope: ReadScope<'_>) -> Option<String> {
        match self {
            PageObject::Holder(holder) => Some(holder.own_name(scope.song())),
            PageObject::Scene(scene) => Some(scope.song().scene_own_name(scene.index)),
            PageObject::Scale(ScaleRef { name }) | PageObject::Pattern(PatternRef { name }) => {
                Some(name.clone())
            }
            PageObject::Draw(_)
            | PageObject::Groove(_)
            | PageObject::Mixer(_)
            | PageObject::Set
            | PageObject::Global
            | PageObject::Chord(_)
            | PageObject::Window { .. } => None,
        }
    }

    /// Whether its page is a pattern's that is not a kit's, or a clip's of such patterns.
    pub fn shows_note_patterns(&self, scope: ReadScope<'_>) -> bool {
        let kind = match self {
            PageObject::Pattern(pattern) => scope.setlist().pattern_type(&pattern.name),
            PageObject::Holder(GeneratorOwner::Clip(clip)) => {
                Some(scope.song().track_type(clip.track))
            }
            _ => None,
        };
        kind.is_some_and(|kind| kind != TrackType::Kit)
    }

    /// The name it is shown by: a track's or a scene's as Arrange shows it, a pattern's or a groove's as the sidebar shows
    /// it, a mixer's, any other named thing's own; None for a clip, the set, the global settings, a chord and a tab in a
    /// window, which have none.
    pub fn shown_name(&self, scope: ReadScope<'_>) -> Option<String> {
        match self {
            PageObject::Holder(GeneratorOwner::Track(track)) => {
                Some(scope.song().track_name(track.id))
            }
            PageObject::Scene(scene) => Some(scope.song().scene_name(scene.index)),
            PageObject::Pattern(PatternRef { name })
            | PageObject::Scale(ScaleRef { name })
            | PageObject::Draw(DrawRef { name }) => Some(name.clone()),
            PageObject::Groove(GrooveRef { name }) => Some(groove_label(name).to_string()),
            PageObject::Mixer(place) => Some(place.label()),
            PageObject::Holder(GeneratorOwner::Clip(_))
            | PageObject::Set
            | PageObject::Global
            | PageObject::Chord(_)
            | PageObject::Window { .. } => None,
        }
    }

    /// Whose sound its page shows: a track's own instrument, or the mixer; none for any other object.
    pub fn sound_owner(&self, scope: ReadScope<'_>) -> Option<SoundOwner> {
        match self {
            PageObject::Holder(GeneratorOwner::Track(track)) => {
                let owner = InstrumentOwner { song: scope.song_name(), track: track.id };
                Some(SoundOwner::Instrument(owner.key()))
            }
            PageObject::Mixer(place) => Some(SoundOwner::Mixer(*place)),
            _ => None,
        }
    }

    /// The instrument that a track plays, where it is the track's own; none where the track plays through another's, and
    /// for any other object.
    pub fn own_instrument<'a>(&self, scope: ReadScope<'a>) -> Option<&'a Instrument> {
        let PageObject::Holder(GeneratorOwner::Track(track)) = self else { return None };
        let own = track.track_in(scope.song())?.own_instrument();
        Some(own).filter(|instrument| instrument.other_track().is_none())
    }

    /// The generators built into it, each with a tab of its own: a track's or a clip's, of the kinds its track takes, in
    /// their tabs' order; none for any other object.
    pub fn generators(&self, scope: ReadScope<'_>) -> Vec<GeneratorAddress> {
        let PageObject::Holder(holder) = self else { return Vec::new() };
        let kinds = holder.track_kind(scope.song()).built_in_kinds();
        let address = |kind| GeneratorAddress { holder: holder.clone(), kind };
        kinds.into_iter().map(address).collect()
    }
}
