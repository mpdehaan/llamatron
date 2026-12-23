// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The object a page shows: a track, a scene or a clip, with the generators it lists and builds in; the instrument a
//! track plays; a generator, a
//! scale, a pattern or a groove the set names; one of the current song's draws; the current song's mixers; or the set
//! itself. Whether the set holds it, and how its rows, its names and the generators it holds itself are found.

use crate::addresses::addressed::{AddressedObject as _, SettingRows as _, SharedRows};
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::ReadScope;
use crate::addresses::sound_addresses::SoundOwner;
use crate::addresses::{
    DrawRef, GeneratorOwner, GrooveRef, PatternRef, ScaleRef, SetRef, TrackRef,
};
use crate::commands::pending_object::SharedPending;
use crate::file::constants::file_format::DRAW_NAMES;
use crate::objects::generators::registry::kind_of;
use crate::objects::groove::choice::groove_label;
use crate::objects::groove::CELLS;
use crate::objects::instrument::owner::InstrumentOwner;
use crate::objects::instrument::preset_choice::PresetChoice;
use crate::objects::pattern::notes::shown_pattern_name;
use crate::objects::song::draw_settings::slot_values_setting;
use crate::pages::own_editors::EditedSetting;
use crate::pages::page_tab::PageTab;
use crate::pages::sound_tabs::instrument_tabs;

/// The object a page shows: a track, a scene or a clip; the instrument of a track, by the track; a generator, a scale, a
/// pattern or a groove, by the name the set holds it under; a draw; the current song's mixers; the set; or an object a
/// person fills in before it changes the set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageObject {
    Holder(GeneratorOwner),
    Instrument(TrackRef),
    Generator(GeneratorAddress),
    Scale(ScaleRef),
    Draw(DrawRef),
    Pattern(PatternRef),
    Groove(GrooveRef),
    Mixers,
    Set,
    Pending(SharedPending),
}

impl PageObject {
    /// The generator the set holds by a name; None where it holds none.
    pub fn generator(scope: ReadScope<'_>, name: &str) -> Option<PageObject> {
        let section = kind_of(scope.setlist(), name)?.section;
        Some(PageObject::Generator(GeneratorAddress::Named { section, name: name.to_string() }))
    }

    /// The object whose page shows the rows at an address: a named generator's own, a built-in generator's holder's, a
    /// track's, a scene's, a clip's, a groove's, or a voice part's sound's; none for rows of anything else, which no
    /// setting edited on a page of its own is of.
    pub fn showing(scope: ReadScope<'_>, rows: &RowsAddress) -> Option<PageObject> {
        Some(match rows {
            RowsAddress::VoicePart(part) => return PageObject::sounding(scope, &part.owner),
            RowsAddress::Generator(GeneratorAddress::BuiltIn { holder, .. }) => {
                PageObject::Holder(holder.clone())
            }
            RowsAddress::Generator(generator) => PageObject::Generator(generator.clone()),
            RowsAddress::Track(track) => PageObject::Holder(GeneratorOwner::Track(*track)),
            RowsAddress::Scene(scene) => PageObject::Holder(GeneratorOwner::Scene(*scene)),
            RowsAddress::Clip(clip) => PageObject::Holder(GeneratorOwner::Clip(*clip)),
            RowsAddress::Groove(groove) => PageObject::Groove(groove.clone()),
            _ => return None,
        })
    }

    /// The object whose page shows a sound: the current song's mixers, or the instrument of the track of the current
    /// song that holds it; none for an instrument no such track holds, such as a preview's.
    fn sounding(scope: ReadScope<'_>, owner: &SoundOwner) -> Option<PageObject> {
        let SoundOwner::Instrument(key) = owner else {
            return Some(PageObject::Mixers);
        };
        let held = InstrumentOwner::of_key(key).filter(|held| held.song == scope.song_name())?;
        Some(PageObject::Instrument(TrackRef { id: held.track }))
    }

    /// Whether the set holds it, as its page needs it to.
    pub fn exists(&self, scope: ReadScope<'_>) -> bool {
        match self {
            PageObject::Holder(holder) => holder.exists(scope.song()),
            PageObject::Instrument(track) => track.track_in(scope.song()).is_some(),
            PageObject::Generator(generator) => generator.exists(scope),
            PageObject::Scale(scale) => scope.setlist().named_scale(&scale.name).is_some(),
            PageObject::Draw(draw) => DRAW_NAMES.contains(&draw.name.as_str()),
            PageObject::Pattern(pattern) => scope.setlist().pattern(&pattern.name).is_some(),
            PageObject::Groove(groove) => groove.exists(scope),
            PageObject::Mixers | PageObject::Set | PageObject::Pending(_) => true,
        }
    }

    /// The rows of its own settings; none for an instrument and the mixers, whose pages show their sounds' tabs alone,
    /// and a pending object, whose tabs place the rows of its parts.
    pub fn rows(&self) -> Option<SharedRows> {
        match self {
            PageObject::Holder(holder) => Some(holder.rows()),
            PageObject::Generator(generator) => Some(generator.shared()),
            PageObject::Scale(scale) => Some(scale.shared()),
            PageObject::Draw(draw) => Some(draw.shared()),
            PageObject::Pattern(pattern) => Some(pattern.shared()),
            PageObject::Groove(groove) => Some(groove.shared()),
            PageObject::Set => Some(SetRef.shared()),
            PageObject::Instrument(_) | PageObject::Mixers | PageObject::Pending(_) => None,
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

    /// Its own name, which its page renames: a holder's as its song holds it, a generator's, a scale's or a pattern's as
    /// the set names it; None for an instrument, whose page shows no name of its own, a draw, which keeps its name, a
    /// groove and the mixers, whose pages rename nothing, and the set, which names itself by its file.
    pub fn own_name(&self, scope: ReadScope<'_>) -> Option<String> {
        match self {
            PageObject::Holder(holder) => Some(holder.own_name(scope.song())),
            PageObject::Generator(generator) => generator.name().map(str::to_string),
            PageObject::Scale(ScaleRef { name }) | PageObject::Pattern(PatternRef { name }) => {
                Some(name.clone())
            }
            PageObject::Instrument(_)
            | PageObject::Draw(_)
            | PageObject::Groove(_)
            | PageObject::Mixers
            | PageObject::Set
            | PageObject::Pending(_) => None,
        }
    }

    /// The name it is shown by: a track's, also for its instrument, or a scene's as Arrange shows it, a pattern's or a
    /// groove's as the sidebar shows it, any other named thing's own; None for a clip, the mixers and the set, which
    /// have none.
    pub fn shown_name(&self, scope: ReadScope<'_>) -> Option<String> {
        match self {
            PageObject::Holder(GeneratorOwner::Track(track)) | PageObject::Instrument(track) => {
                Some(scope.song().track_name(track.id))
            }
            PageObject::Holder(GeneratorOwner::Scene(scene)) => {
                Some(scope.song().scene_name(scene.index))
            }
            PageObject::Pattern(PatternRef { name }) => {
                Some(shown_pattern_name(scope.setlist(), name))
            }
            PageObject::Generator(generator) => generator.name().map(str::to_string),
            PageObject::Scale(ScaleRef { name }) | PageObject::Draw(DrawRef { name }) => {
                Some(name.clone())
            }
            PageObject::Groove(GrooveRef { name }) => Some(groove_label(name).to_string()),
            PageObject::Holder(GeneratorOwner::Clip(_))
            | PageObject::Mixers
            | PageObject::Set
            | PageObject::Pending(_) => None,
        }
    }

    /// The key of the instrument it is; none for any other object.
    pub fn instrument_key(&self, scope: ReadScope<'_>) -> Option<String> {
        let PageObject::Instrument(track) = self else { return None };
        Some(InstrumentOwner { song: scope.song_name(), track: track.id }.key())
    }

    /// The tabs of the instrument it is, with the preset chosen on its page; none for any other object, or an instrument the
    /// set does not hold.
    pub fn instrument_tabs(&self, scope: ReadScope<'_>, preset: &PresetChoice) -> Vec<PageTab> {
        let key = self.instrument_key(scope);
        key.and_then(|key| instrument_tabs(scope, &key, preset)).unwrap_or_default()
    }

    /// The generators it holds itself, each with a tab of its own: those built into a track or a clip, of the kinds its
    /// track takes, in their tabs' order; or the generator itself.
    pub fn generators(&self, scope: ReadScope<'_>) -> Vec<GeneratorAddress> {
        match self {
            PageObject::Holder(holder) => {
                let kinds = holder.track_kind(scope.song()).built_in_kinds();
                let address = |kind| GeneratorAddress::BuiltIn { holder: holder.clone(), kind };
                kinds.into_iter().map(address).collect()
            }
            PageObject::Generator(generator) => vec![generator.clone()],
            PageObject::Instrument(_)
            | PageObject::Scale(_)
            | PageObject::Draw(_)
            | PageObject::Pattern(_)
            | PageObject::Groove(_)
            | PageObject::Mixers
            | PageObject::Set
            | PageObject::Pending(_) => Vec::new(),
        }
    }
}
