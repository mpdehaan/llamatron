// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the low end of a song and of each player alone, before the guard that holds a loud output down: how much of its
//! energy lies below 100 Hz and from 100 to 200 Hz, how far it moves a speaker's cone, and its strongest low frequency,
//! over the whole song and over its loudest three seconds.

use std::ops::Range;

use llamatron_playback::offline::RenderedSound;
use llamatron_synthesis::dsp::testing::loudness::{lufs, WeightedSound};
use llamatron_synthesis::dsp::testing::note_readings::NoteSpectrum;
use llamatron_synthesis::dsp::Biquad;

/// Where the deep bass ends, and where the band over it, of a kick's knock and a bass's body, does.
const DEEP_HERTZ: Range<f64> = 0.0..100.0;
const LOW_HERTZ: Range<f64> = 100.0..200.0;
/// The loudest stretch of a song is this long, looked for at steps of half a second.
const LOUDEST_SECONDS: f64 = 3.0;
const SEARCH_SECONDS: f64 = 0.5;
/// A moment, over which two players are heard as sounding together.
const MOMENT_SECONDS: f64 = 0.1;
/// The least share of a moment's cone travel the second player gives where two share it.
const SHARED_FROM: f64 = 0.25;
/// Two sections of a Butterworth low pass, and their Q.
const LOW_PASSES: usize = 2;
const LOW_PASS_Q: f64 = std::f64::consts::FRAC_1_SQRT_2;
const STEREO: usize = 2;

/// What of a sound lies low over a stretch: its loudness in LUFS, and as mean squares its power, what of it lies below
/// 100 Hz and from 100 to 200 Hz, and the cone travel, on whose scale a 100 Hz tone has the travel of its own power.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LowEnd {
    pub(crate) loudness: f64,
    pub(crate) power: f64,
    pub(crate) deep: f64,
    pub(crate) low: f64,
    pub(crate) travel: f64,
}

/// The low end of the band or of one player alone: over the song and over the band's loudest three seconds, the
/// frequency under 200 Hz it is strongest at in them, where it is strongest under 200 Hz of all it is through the low
/// pass there, and its cone travel moment by moment.
#[derive(Clone, Debug)]
pub(crate) struct PlayerLowEnd {
    pub(crate) name: String,
    pub(crate) sound: String,
    pub(crate) song: LowEnd,
    pub(crate) loudest: LowEnd,
    pub(crate) strongest_hertz: Option<f64>,
    travel_moments: Vec<f64>,
}

/// The low end of a song: the band's, each player's alone, and by how much the guard on a loud output changes the song's
/// loudness, in decibels.
#[derive(Clone, Debug)]
pub(crate) struct SongLowEnd {
    pub(crate) band: PlayerLowEnd,
    pub(crate) players: Vec<PlayerLowEnd>,
    pub(crate) guard: f64,
}

impl SongLowEnd {
    /// The share of the song's cone travel that one player's sound gives.
    pub(crate) fn travel_share(&self, player: &PlayerLowEnd) -> f64 {
        let all: f64 = self.players.iter().map(|player| player.song.travel).sum();
        player.song.travel / all.max(f64::MIN_POSITIVE)
    }

    /// The share of the song's cone travel that falls in the moments where a second player gives a quarter of it or
    /// more, as a kick does on a bass's note.
    pub(crate) fn shared_travel(&self) -> f64 {
        let moments = self
            .players
            .first()
            .map_or(0, |player| player.travel_moments.len());
        let (mut shared, mut all) = (0.0, 0.0);
        for moment in 0..moments {
            let mut travels: Vec<f64> = Vec::new();
            travels.extend(
                self.players
                    .iter()
                    .map(|player| player.travel_moments[moment]),
            );
            travels.sort_by(|one, other| other.total_cmp(one));
            let together: f64 = travels.iter().sum();
            all += together;
            if travels
                .get(1)
                .is_some_and(|second| *second >= SHARED_FROM * together)
            {
                shared += together;
            }
        }
        shared / all.max(f64::MIN_POSITIVE)
    }
}

/// Reads the low end of a song's sounds over the same stretches: the whole song and the band's loudest three seconds.
pub(super) struct LowEndReader {
    song: Range<f64>,
    loudest: Range<f64>,
}

impl LowEndReader {
    pub(super) fn new(band: &WeightedSound, song_seconds: f64) -> LowEndReader {
        let steps = ((song_seconds - LOUDEST_SECONDS).max(0.0) / SEARCH_SECONDS) as usize;
        let mut loudest = 0.0..LOUDEST_SECONDS;
        for step in 1..=steps {
            let start = step as f64 * SEARCH_SECONDS;
            let stretch = start..start + LOUDEST_SECONDS;
            if band.power(&stretch) > band.power(&loudest) {
                loudest = stretch;
            }
        }
        LowEndReader {
            song: 0.0..song_seconds,
            loudest,
        }
    }

    /// The low end of a sound, the band's or one player's, named with what plays it.
    pub(super) fn read(
        &self,
        (name, sound): (String, String),
        played: &RenderedSound,
    ) -> PlayerLowEnd {
        let bands = SoundBands::new(played);
        let moments = (self.song.end / MOMENT_SECONDS) as usize;
        let travel_in = |moment: usize| {
            let start = moment as f64 * MOMENT_SECONDS;
            bands.travel.power(&(start..start + MOMENT_SECONDS))
        };
        PlayerLowEnd {
            name,
            sound,
            song: bands.low_end_in(&self.song),
            loudest: bands.low_end_in(&self.loudest),
            strongest_hertz: strongest_low_hertz(played, &self.loudest),
            travel_moments: (0..moments).map(travel_in).collect(),
        }
    }
}

/// A sound through each filter the low end is read through.
struct SoundBands {
    weighted: WeightedSound,
    whole: WeightedSound,
    deep: WeightedSound,
    low: WeightedSound,
    travel: WeightedSound,
}

impl SoundBands {
    fn new(played: &RenderedSound) -> SoundBands {
        let (samples, rate) = (&played.samples, f64::from(played.rate));
        SoundBands {
            weighted: WeightedSound::new(samples, rate),
            whole: WeightedSound::from_flat_band(samples, rate, 0.0..rate),
            deep: WeightedSound::from_flat_band(samples, rate, DEEP_HERTZ),
            low: WeightedSound::from_flat_band(samples, rate, LOW_HERTZ),
            travel: WeightedSound::from_cone_travel(samples, rate, DEEP_HERTZ.end),
        }
    }

    fn low_end_in(&self, stretch: &Range<f64>) -> LowEnd {
        LowEnd {
            loudness: lufs(self.weighted.power(stretch)),
            power: self.whole.power(stretch),
            deep: self.deep.power(stretch),
            low: self.low.power(stretch),
            travel: self.travel.power(stretch),
        }
    }
}

/// The frequency under 200 Hz a stretch of a sound is strongest at, both its sides together, through a low pass there;
/// none where what is left is strongest over 200 Hz, as a hat's is, or is silence.
fn strongest_low_hertz(played: &RenderedSound, stretch: &Range<f64>) -> Option<f64> {
    let rate = f64::from(played.rate);
    let frame = |seconds: f64| (seconds * rate) as usize;
    let mut filters = [Biquad::low_pass(LOW_HERTZ.end, LOW_PASS_Q, rate); LOW_PASSES];
    let frames = played.samples.as_chunks::<STEREO>().0;
    let heard = frames
        .iter()
        .skip(frame(stretch.start))
        .take(frame(stretch.end - stretch.start));
    let samples: Vec<f32> = heard
        .map(|[left, right]| {
            let mut sample = left + right;
            for filter in &mut filters {
                sample = filter.process(sample);
            }
            sample as f32
        })
        .collect();
    let strongest = NoteSpectrum::new(&samples, rate).strongest_hertz();
    (strongest < LOW_HERTZ.end).then_some(strongest)
}

#[cfg(test)]
mod tests {
    use llamatron_synthesis::dsp::testing::{sine, RATE, SECOND};

    use super::*;

    const SONG_SECONDS: usize = 8;
    const KICK_HERTZ: f64 = 50.0;
    const HIGH_HERTZ: f64 = 1000.0;
    const LEVEL: f64 = 0.1;
    const NEAR: f64 = 0.02;
    /// How much more power a tone has over its own seconds than over a song it fills half of.
    const HALF_THE_SONG: f64 = 2.0;
    /// Two stretches of a song that do not meet, in seconds.
    const EARLY: Range<usize> = 0..2;
    const LATE: Range<usize> = 4..6;

    /// A tone on both sides through some seconds of a song, and silence in the others.
    fn tone(hertz: f64, seconds: Range<usize>) -> RenderedSound {
        let sounds = |place: usize| seconds.contains(&(place / SECOND));
        let sample = |place: usize| {
            if sounds(place) {
                sine(hertz, LEVEL, place)
            } else {
                0.0
            }
        };
        RenderedSound {
            rate: RATE as u32,
            samples: (0..SONG_SECONDS * SECOND)
                .flat_map(|place| [sample(place); STEREO])
                .collect(),
        }
    }

    /// The low end of a song of some players, the first of them in the band's place.
    fn low_end_of(sounds: &[RenderedSound]) -> SongLowEnd {
        let band = WeightedSound::new(&sounds[0].samples, RATE);
        let reader = LowEndReader::new(&band, SONG_SECONDS as f64);
        let read = |sound| reader.read((String::new(), String::new()), sound);
        SongLowEnd {
            band: read(&sounds[0]),
            players: sounds.iter().map(read).collect(),
            guard: 0.0,
        }
    }

    #[test]
    fn a_low_tone_gives_the_travel_and_a_high_one_none_of_it() {
        let halves = [0..SONG_SECONDS / 2, SONG_SECONDS / 2..SONG_SECONDS];
        let [first, second] = halves;
        let low_end = low_end_of(&[tone(KICK_HERTZ, second), tone(HIGH_HERTZ, first)]);
        let [kick, high] = &low_end.players[..] else {
            panic!("two players");
        };
        assert!(low_end.travel_share(kick) > 1.0 - NEAR);
        assert!(low_end.travel_share(high) < NEAR);
        assert!((kick.song.deep / kick.song.power - 1.0).abs() < NEAR);
        let strongest = kick.strongest_hertz.expect("a low tone");
        assert!((strongest - KICK_HERTZ).abs() < 1.0);
        assert_eq!(high.strongest_hertz, None);
        // The loudest three seconds lie in the kick's half, whose power is twice the song's.
        assert!(kick.loudest.power > kick.song.power * (HALF_THE_SONG - NEAR));
    }

    #[test]
    fn two_low_players_share_the_travel_only_where_they_sound_together() {
        let together = [tone(KICK_HERTZ, EARLY), tone(KICK_HERTZ, EARLY)];
        assert!(low_end_of(&together).shared_travel() > 1.0 - NEAR);
        let in_turn = [tone(KICK_HERTZ, EARLY), tone(KICK_HERTZ, LATE)];
        assert!(low_end_of(&in_turn).shared_travel() < NEAR);
    }
}
