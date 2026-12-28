// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures that the parts of an instrument or a mixer ask for, each with the part it is of, so that one made
//! before is found again and a part whose pictures are not made yet is told from the others.

use std::collections::BTreeMap;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::addresses::sound_addresses::{SoundOwner, VoicePlace};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::SOUND_ENGINE;
use llamatron_model::objects::song::settings::TEMPO;
use llamatron_synthesis::constants::spec::{EFFECTS, LFOS, OSCILLATORS};
use llamatron_synthesis::pictures::movement::{NoteOnPictures, SoundingPlace};
use llamatron_synthesis::pictures::DrawnAt;
use llamatron_synthesis::synth::envelopes::ENV1_PLACE;
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::sound::drawn_part::DrawnPart;
use llamatron_synthesis::synth::sound::picture_request::{MadePictures, PictureRequest};
use llamatron_synthesis::synth::sound::{SynthSound, ENVELOPE_PARTS, VOICE_PARTS};

use crate::part_picture::{PartPicture, PartPictureMoment};

/// The sample rate that pictures are worked out at, in hertz.
const PICTURE_RATE: f64 = 48_000.0;

/// Which pictures a request is for: an instrument or a mixer, a part of its sound, and the heading of an entry of the
/// part's pictures.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PicturePlace {
    owner: SoundOwner,
    part: VoicePlace,
    heading: &'static str,
}

/// An entry of the pictures of a part of an instrument, asked for.
#[derive(Clone, Debug)]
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
    /// The requests of every part of an instrument or a mixer that has pictures: a built-in synth's parts, or the effects
    /// of a mixer and of any other instrument that plays into one; none for one that does not.
    pub fn every(scope: ReadScope<'_>, owner: &SoundOwner) -> Vec<PartPictureRequest> {
        let parts = drawn_parts(scope, owner).unwrap_or_default();
        let at = DrawnAt { rate: PICTURE_RATE, tempo: scope.song().get(&TEMPO).to_float() };
        let of_part = |(part, drawn): (VoicePlace, DrawnPart)| {
            PictureRequest::every(&drawn, at).into_iter().map(move |request| {
                let heading = request.heading();
                let place = PicturePlace { owner: owner.clone(), part, heading };
                PartPictureRequest { place, request }
            })
        };
        parts.into_iter().flat_map(of_part).collect()
    }

    /// The key of the part whose pictures it asks for.
    pub fn part_key(&self) -> String {
        self.place.part.key()
    }

    /// Whether any of the pictures it asks for is in the panel.
    pub fn has_panel_picture(&self) -> bool {
        self.request.has_panel_picture()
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

    /// Where a sounding note is on them, a picture at a time, by its place among them.
    pub fn moments(&self, note: &NoteOnPictures) -> Vec<PartPictureMoment> {
        let pictures = self.made.pictures();
        let placed = |moment: (usize, _)| {
            PartPicture::placed_moment(moment.clone(), &pictures[moment.0].picture)
        };
        let moments = sounding_place(self.place.part).map(|place| self.made.moments(place, note));
        moments.into_iter().flatten().map(placed).collect()
    }
}

/// Where a sounding note is on the pictures shown of an instrument's parts, by the parts' keys, from each entry of
/// pictures with the request that it is shown for: a picture's place is among all those of its part.
pub fn moments_by_part<'a>(
    shown: impl Iterator<Item = (&'a PartPictureRequest, &'a MadePartPictures)>,
    note: &NoteOnPictures,
) -> BTreeMap<String, Vec<PartPictureMoment>> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut moments: BTreeMap<String, Vec<PartPictureMoment>> = BTreeMap::new();
    for (request, made) in shown {
        let count = counts.entry(request.part_key()).or_default();
        let mut moved = made.moments(note);
        for moment in &mut moved {
            moment.picture += *count;
        }
        *count += made.pictures().len();
        if !moved.is_empty() {
            moments.entry(request.part_key()).or_default().append(&mut moved);
        }
    }
    moments
}

/// Where a sounding note is read for the pictures of a part: nowhere for the Amp's envelope, whose picture stays still;
/// at any other envelope by its place; and at what the voice has one of for any other part.
fn sounding_place(part: VoicePlace) -> Option<SoundingPlace> {
    let envelope = ENVELOPE_PARTS.iter().position(|envelope| part == VoicePlace::Part(envelope));
    match envelope {
        Some(ENV1_PLACE) => None,
        Some(place) => Some(SoundingPlace::Envelope(place)),
        None => Some(SoundingPlace::Voice),
    }
}

/// The parts of an instrument or a mixer as they are drawn; none where the set does not have it, or where it plays into
/// no mixer.
fn drawn_parts(scope: ReadScope<'_>, owner: &SoundOwner) -> Option<Vec<(VoicePlace, DrawnPart)>> {
    let sound = owner.sound_in(scope)?;
    let SoundOwner::Instrument(key) = owner else { return Some(effect_parts(sound.synth())) };
    let played = scope.setlist().instrument(key)?;
    match played.get(&SOUND_ENGINE) {
        SoundEngine::Synth => Some(synth_parts(sound.synth())),
        _ => played
            .plays_into_a_submixer(scope.global().midi_devices())
            .then(|| effect_parts(sound.synth())),
    }
}

/// The parts of a built-in synth's sound as they are drawn: its voices' parts, with no envelopes where its oscillators
/// play none, its glide beside its oscillators, its kit's voices, its effects and its modulators.
pub fn synth_parts(sound: &SynthSound) -> Vec<(VoicePlace, DrawnPart)> {
    let is_played = |part: &&'static str| !ENVELOPE_PARTS.contains(part) || sound.has_envelopes();
    let of_part = |part: &'static str| Some((VoicePlace::Part(part), sound.drawn_part(part)?));
    let mut parts: Vec<_> =
        VOICE_PARTS.iter().copied().filter(is_played).filter_map(of_part).collect();
    parts.extend(sound.drawn_glide().map(|glide| (VoicePlace::Part(OSCILLATORS), glide)));
    let voices = (1..).map_while(|number| {
        Some((VoicePlace::KitVoice { number }, sound.drawn_kit_voice(number)?))
    });
    parts.extend(voices);
    parts.extend(effect_parts(sound));
    parts.extend(list_parts(sound, LFOS, LFO_COUNT));
    parts
}

/// The effects of a sound.
fn effect_parts(sound: &SynthSound) -> Vec<(VoicePlace, DrawnPart)> {
    list_parts(sound, EFFECTS, sound.items(EFFECTS).len())
}

/// The first items of one of a sound's lists that contain something drawn, those that the sound leaves out as they are
/// unset.
fn list_parts(
    sound: &SynthSound,
    list: &'static str,
    count: usize,
) -> Vec<(VoicePlace, DrawnPart)> {
    let item = |number| Some((VoicePlace::Item { list, number }, sound.drawn_item(list, number)?));
    (1..=count).filter_map(item).collect()
}
