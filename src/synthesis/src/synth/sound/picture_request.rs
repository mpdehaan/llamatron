// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One entry of a part's pictures asked for: everything that it is made from and nothing else, so that pictures made
//! once are found again wherever another request would make the same ones.

use llamatron_core::data::Data;

use super::drawn_part::DrawnPart;
use crate::pictures::movement::{Follows, NoteOnPictures, PictureMoment, SoundingPlace};
use crate::pictures::{DrawnAt, FilterSweep, HeadedPicture, Picture, PictureEntry, PictureInputs};
use crate::synth::filters::CompiledFilter;

/// An entry of a part's pictures asked for: the component's name, the entry, the part's data without the settings that
/// do not move the entry, and what the rest of the sound and the song give it.
#[derive(Clone)]
pub struct PictureRequest {
    component: &'static str,
    entry: PictureEntry,
    part: Data,
    at: DrawnAt,
    sweep: FilterSweep,
}

/// What a request made: its pictures, beside the request and whether they are made from the song's tempo and from Env
/// 2's data.
pub struct MadePictures {
    request: PictureRequest,
    pictures: Vec<HeadedPicture>,
    is_from_tempo: bool,
    is_from_envelope: bool,
}

impl PictureRequest {
    /// The requests for a part's pictures, one an entry, in the order its component declares them.
    pub fn every(part: &DrawnPart, at: DrawnAt) -> Vec<PictureRequest> {
        let request = |entry: &PictureEntry| PictureRequest {
            component: part.component(),
            entry: *entry,
            part: part.moving_data(entry),
            at,
            sweep: part.sweep().clone(),
        };
        part.plan().entries().iter().map(request).collect()
    }

    /// The heading of the entry asked for.
    pub fn heading(&self) -> &'static str {
        self.entry.heading
    }

    /// Whether another request makes the same pictures.
    pub fn is_same(&self, other: &PictureRequest) -> bool {
        self.is_at_same_tempo(other)
            && self.is_under_same_envelope(other)
            && self.is_same_beside_tempo_and_envelope(other)
    }

    fn is_at_same_tempo(&self, other: &PictureRequest) -> bool {
        self.at.tempo == other.at.tempo
    }

    fn is_under_same_envelope(&self, other: &PictureRequest) -> bool {
        self.sweep.envelope == other.sweep.envelope
    }

    /// Whether another request makes the same pictures wherever the tempo and Env 2 are the same.
    fn is_same_beside_tempo_and_envelope(&self, other: &PictureRequest) -> bool {
        self.component == other.component
            && self.heading() == other.heading()
            && self.at.rate == other.at.rate
            && self.sweep.highest == other.sweep.highest
            && self.part == other.part
    }

    /// Makes the pictures asked for.
    pub fn make(self) -> MadePictures {
        let inputs = PictureInputs::new(&self.part, self.at, &self.sweep);
        let pictures = self.entry.pictures(&inputs);
        let (is_from_tempo, is_from_envelope) = (inputs.is_tempo_read(), inputs.is_envelope_read());
        MadePictures { request: self, pictures, is_from_tempo, is_from_envelope }
    }
}

impl MadePictures {
    /// Whether another request would make these same pictures.
    pub fn answers(&self, request: &PictureRequest) -> bool {
        (!self.is_from_tempo || self.request.is_at_same_tempo(request))
            && (!self.is_from_envelope || self.request.is_under_same_envelope(request))
            && self.request.is_same_beside_tempo_and_envelope(request)
    }

    /// Where a sounding note is on each of the pictures that something moves on, by the picture's place among them.
    pub fn moments(
        &self,
        place: SoundingPlace,
        note: &NoteOnPictures,
    ) -> Vec<(usize, PictureMoment)> {
        let moment = |(at, headed): (usize, &HeadedPicture)| {
            Some((at, self.moment(&headed.picture, place, note)?))
        };
        self.pictures.iter().enumerate().filter_map(moment).collect()
    }

    fn moment(
        &self,
        picture: &Picture,
        place: SoundingPlace,
        note: &NoteOnPictures,
    ) -> Option<PictureMoment> {
        match (&picture.follows, place) {
            (Follows::Level(levels), SoundingPlace::Envelope(number)) => {
                let reported = *note.envelopes.get(number)?;
                let (time, drawn) = *levels.levels.get(levels.place_of(note, reported))?;
                let level = reported.unwrap_or(drawn);
                Some(PictureMoment::Point((time, level.clamp(picture.up.low, picture.up.high))))
            }
            (Follows::Cycles(drawn), SoundingPlace::Modulator(number)) => {
                let read = *note.modulators.get(number)?;
                let time = drawn.seconds_of(note.age, read);
                let level = match read {
                    Some(modulator) => modulator.value,
                    None => picture.curves.first()?.height_at(time)?,
                };
                Some(PictureMoment::Point((time, level.clamp(-1.0, 1.0))))
            }
            (Follows::Response, SoundingPlace::Voice) => {
                let PictureRequest { part, at, .. } = &self.request;
                Some(CompiledFilter::compiled(part, at.rate)?.sounding_response(note))
            }
            (Follows::Moment(levels), SoundingPlace::Voice) => {
                Some(PictureMoment::Row(levels.place_of(note, note.envelopes[FILTER_ENVELOPE])))
            }
            _ => None,
        }
    }

    pub fn pictures(&self) -> &[HeadedPicture] {
        &self.pictures
    }
}

/// The place of the envelope that sweeps the filter among the envelopes: Env 2's.
const FILTER_ENVELOPE: usize = 1;

#[cfg(test)]
mod tests {
    use llamatron_core::editing::setting::SettingId;

    use super::super::testing::TriedComponent;
    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::RATE;
    use crate::dsp::FIRST_TEMPO;
    use crate::effects::multitap;
    const AT: DrawnAt = DrawnAt { rate: RATE, tempo: FIRST_TEMPO };
    const FASTER: DrawnAt = DrawnAt { tempo: FIRST_TEMPO + 1.0, ..AT };

    /// A component's data with one of its settings moved.
    struct MovedData {
        setting: SettingId,
        data: Data,
    }

    /// A component's starting data with each of its settings at each other value it is tried at.
    fn moved_once(component: &TriedComponent) -> Vec<MovedData> {
        let starting = component.starting();
        let mut moved = Vec::new();
        for tried in component.settings(starting) {
            let stored =
                tried.values.iter().filter_map(|value| component.stored(starting, &tried, value));
            let other = stored.filter(|data| data != starting);
            moved.extend(other.map(|data| MovedData { setting: tried.setting, data }));
        }
        moved
    }

    /// The requests for the pictures of a component with some data of its own.
    fn requests(component: &TriedComponent, part: Data, at: DrawnAt) -> Vec<PictureRequest> {
        let drawn = component.drawn(part).expect("a registered component");
        PictureRequest::every(&drawn, at)
    }

    fn drawn_only(pictures: &[HeadedPicture]) -> Vec<&Picture> {
        pictures.iter().map(|headed| &headed.picture).collect()
    }

    /// What is wrong with a component's requests once one of its settings is moved: the pictures made before answer
    /// for a setting that moves them, or do not for one that does not; or a request makes other pictures than the
    /// part's whole data does.
    fn faults(component: &TriedComponent) -> Vec<String> {
        let starting = requests(component, component.starting().clone(), AT);
        let before: Vec<MadePictures> = starting.into_iter().map(PictureRequest::make).collect();
        let mut faults = Vec::new();
        for MovedData { setting, data } in moved_once(component) {
            let part = component.drawn(data.clone()).expect("a registered component");
            for (made, request) in before.iter().zip(requests(component, data, AT)) {
                let named =
                    format!("{}, {}: {}", component.name, request.heading(), setting.name());
                let is_moved = request.entry.moved_by.includes(setting);
                if made.answers(&request) == is_moved {
                    faults.push(format!("{named} moves it, {is_moved}, and is not asked for so"));
                }
                let whole = request.entry.pictures(&part.inputs(AT));
                if drawn_only(request.make().pictures()) != drawn_only(&whole) {
                    faults.push(format!("{named} makes another picture"));
                }
            }
        }
        faults
    }

    /// A picture is found again after a setting that does not move it, and asked for again after one that does.
    #[test]
    fn a_picture_answers_for_every_setting_that_does_not_move_it_and_for_no_other() {
        let faults: Vec<String> = TriedComponent::every().iter().flat_map(faults).collect();
        assert!(faults.is_empty(), "{faults:#?}");
    }

    /// Another tempo asks again only for a picture that is made from the tempo: the echoes of a delay whose times are
    /// note lengths, and neither an envelope's level nor the movement of an LFO that is not in time with the song.
    #[test]
    fn another_tempo_asks_again_only_for_a_picture_made_from_the_tempo() {
        let every = TriedComponent::every();
        let answered = |name: &str| {
            let mut named = every.iter().filter(|component| component.name == name);
            let component = named.next().expect("a registered component");
            let asked = |at| requests(component, component.starting().clone(), at);
            let made = asked(AT).into_iter().map(PictureRequest::make);
            made.zip(asked(FASTER)).all(|(made, request)| made.answers(&request))
        };
        assert!(!answered(multitap::constants::NAME));
        assert!(answered(spec::ADSR));
        assert!(answered(spec::LFO));
    }
}
