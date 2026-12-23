// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures that an instrument's parts ask for, each with the part it is of, so that one made before is found again
//! and a part whose pictures are not made yet is told from the others.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::addresses::sound_addresses::VoicePlace;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::SOUND_ENGINE;
use llamatron_model::objects::song::settings::TEMPO;
use llamatron_synthesis::constants::spec::{EFFECTS, KIT_VOICES, LFOS};
use llamatron_synthesis::pictures::DrawnAt;
use llamatron_synthesis::synth::sound::drawn_part::DrawnPart;
use llamatron_synthesis::synth::sound::picture_request::{MadePictures, PictureRequest};
use llamatron_synthesis::synth::sound::{SynthSound, ENVELOPE_PARTS, VOICE_PARTS};

use crate::part_picture::PartPicture;

/// The sample rate that pictures are worked out at, in hertz.
const PICTURE_RATE: f64 = 48_000.0;

/// Which pictures a request is for: an instrument, by its key, a part of its sound, and the heading of an entry of the
/// part's pictures.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PicturePlace {
    instrument: String,
    part: VoicePlace,
    heading: &'static str,
}

/// An entry of the pictures of a part of an instrument, asked for.
#[derive(Clone)]
pub struct PartPictureRequest {
    place: PicturePlace,
    request: PictureRequest,
}

/// What a request made, placed for a front end.
pub struct MadePartPictures {
    place: PicturePlace,
    made: MadePictures,
    pictures: Vec<PartPicture>,
}

impl PartPictureRequest {
    /// The requests of every part of an instrument that has pictures, by the instrument's key: a built-in synth's parts,
    /// or the effects of one that plays sampled sounds; none for any other engine.
    pub fn every(scope: ReadScope<'_>, instrument: &str) -> Vec<PartPictureRequest> {
        let Some(held) = scope.setlist().instrument(instrument) else { return Vec::new() };
        let sound = Sound::of(held);
        let parts = match held.get(&SOUND_ENGINE) {
            SoundEngine::Synth => synth_parts(sound.synth()),
            SoundEngine::Fluidsynth => list_parts(sound.synth(), EFFECTS),
            SoundEngine::Off | SoundEngine::Midi | SoundEngine::OtherTrack => Vec::new(),
        };
        let at = DrawnAt { rate: PICTURE_RATE, tempo: scope.song().get(&TEMPO).to_float() };
        let of_part = |(part, drawn): (VoicePlace, DrawnPart)| {
            PictureRequest::every(&drawn, at).into_iter().map(move |request| {
                let heading = request.heading();
                let place = PicturePlace { instrument: instrument.to_string(), part, heading };
                PartPictureRequest { place, request }
            })
        };
        parts.into_iter().flat_map(of_part).collect()
    }

    /// The key of the part whose pictures it asks for: the part's word in a sound's data, and its number in a list.
    pub fn part_key(&self) -> String {
        match self.place.part {
            VoicePlace::Part(part) => part.to_string(),
            VoicePlace::Item { list, number } => format!("{list} {number}"),
            VoicePlace::KitVoice { number } => format!("{KIT_VOICES} {number}"),
        }
    }

    /// Whether another request is for the same pictures of the same part, whatever they are made from.
    pub fn is_for_same_place(&self, other: &PartPictureRequest) -> bool {
        self.place == other.place
    }

    /// Whether another request is for the same place and makes the same pictures.
    pub fn is_same(&self, other: &PartPictureRequest) -> bool {
        self.is_for_same_place(other) && self.request.is_same(&other.request)
    }

    /// Makes the pictures asked for.
    pub fn make(self) -> MadePartPictures {
        let made = self.request.make();
        let pictures = made.pictures().iter().map(PartPicture::of).collect();
        MadePartPictures { place: self.place, made, pictures }
    }
}

impl MadePartPictures {
    /// Whether they are of the same place as a request, whatever it would make.
    pub fn is_for_same_place(&self, request: &PartPictureRequest) -> bool {
        self.place == request.place
    }

    /// Whether they are what a request would make.
    pub fn answers(&self, request: &PartPictureRequest) -> bool {
        self.is_for_same_place(request) && self.made.answers(&request.request)
    }

    pub fn pictures(&self) -> &[PartPicture] {
        &self.pictures
    }
}

/// The parts of a built-in synth's sound as they are drawn: its voices' parts, with no envelopes where its oscillators
/// play none, its kit's voices, its effects and its modulators.
fn synth_parts(sound: &SynthSound) -> Vec<(VoicePlace, DrawnPart)> {
    let is_played = |part: &&'static str| !ENVELOPE_PARTS.contains(part) || sound.has_envelopes();
    let of_part = |part: &'static str| Some((VoicePlace::Part(part), sound.drawn_part(part)?));
    let mut parts: Vec<_> =
        VOICE_PARTS.iter().copied().filter(is_played).filter_map(of_part).collect();
    let voices = (1..).map_while(|number| {
        Some((VoicePlace::KitVoice { number }, sound.drawn_kit_voice(number)?))
    });
    parts.extend(voices);
    parts.extend(list_parts(sound, EFFECTS));
    parts.extend(list_parts(sound, LFOS));
    parts
}

/// The items of one of a sound's lists that contain something drawn.
fn list_parts(sound: &SynthSound, list: &'static str) -> Vec<(VoicePlace, DrawnPart)> {
    let item = |number| Some((VoicePlace::Item { list, number }, sound.drawn_item(list, number)?));
    (1..=sound.items(list).len()).filter_map(item).collect()
}
