// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The band of the first step (WIZ-1.9): a chord player, keys, a bass and a drum kit split into tracks (SW13), in the
//! order a made song's tracks stand (SW11). Each player has a track, a sound and, for the pitched players, a Musician
//! that moves its figure onto each bar's chord; and each part of the song gives the player a figure, a bar long, or
//! sits it out. The verse is played lighter than the chorus, and the kick and the bass lock together.

use llamatron_math::Rational;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_names::generator_names::{BACKING_SYNTH, BASSIST, RHYTHM_GUITARIST};
use llamatron_strings::song_wizard;

use crate::chart::{Chart, Part};
use crate::subgenre::Band;
use crate::writing::figure::{Figure, Sound, Stroke};
use crate::writing::kit::{KitPiece, CLOSED_HAT, CRASH, KICK, SNARE};

/// The eighths of a beat: a place on the beat is a multiple of it.
const EIGHTHS_IN_A_BEAT: usize = 2;
/// The eighths the snare's backbeat falls on: beats 2 and 4.
const BACKBEAT: [usize; 2] = [2, 6];
/// The octaves the pitched players play in.
const CHORD_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 3;
/// The home chord's degree, which every figure is written over.
const HOME: i64 = 1;

/// How hard each player strikes, on the beat and off it, in the verse and in the chorus: the verse sits lower, so
/// that the chorus is heard to lift.
const VERSE_STRUM: (i64, i64) = (76, 64);
const CHORUS_STRUM: (i64, i64) = (104, 90);
const VERSE_BASS: i64 = 96;
const CHORUS_BASS: (i64, i64) = (106, 92);
const PAD: i64 = 84;
const VERSE_KICK: i64 = 104;
const CHORUS_KICK: i64 = 118;
const VERSE_SNARE: i64 = 100;
const CHORUS_SNARE: i64 = 120;
const VERSE_HATS: (i64, i64) = (78, 58);
const CHORUS_HATS: (i64, i64) = (96, 74);
const CRASH_HIT: i64 = 112;
const HELD: i64 = 100;

/// How often a part's figure plays in its section: every bar, or once at the section's start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    EveryBar,
    Once,
}

/// A player of the band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    Guitar,
    Keys,
    Bass,
    Kick,
    Snare,
    Hats,
    Toms,
    Crash,
}

/// The band, in the order its tracks stand: the chord players, the bass, then the drums.
pub const BAND: [Player; 8] = [
    Player::Guitar,
    Player::Keys,
    Player::Bass,
    Player::Kick,
    Player::Snare,
    Player::Hats,
    Player::Toms,
    Player::Crash,
];

impl Player {
    pub fn track_name(self) -> &'static str {
        match self {
            Player::Guitar => song_wizard::MSG_WIZARD_GUITAR_TRACK,
            Player::Keys => song_wizard::MSG_WIZARD_KEYS_TRACK,
            Player::Bass => song_wizard::MSG_WIZARD_BASS_TRACK,
            Player::Kick => song_wizard::MSG_WIZARD_KICK_TRACK,
            Player::Snare => song_wizard::MSG_WIZARD_SNARE_TRACK,
            Player::Hats => song_wizard::MSG_WIZARD_HATS_TRACK,
            Player::Toms => song_wizard::MSG_WIZARD_TOMS_TRACK,
            Player::Crash => song_wizard::MSG_WIZARD_CRASH_TRACK,
        }
    }

    pub fn kind(self) -> TrackKind {
        if self.is_drum() {
            return TrackKind::Drum;
        }
        TrackKind::Normal
    }

    /// Whether the player is a piece of the drum kit.
    pub fn is_drum(self) -> bool {
        match self {
            Player::Guitar | Player::Keys | Player::Bass => false,
            Player::Kick | Player::Snare | Player::Hats | Player::Toms | Player::Crash => true,
        }
    }

    /// The player's instrument: its General MIDI sound, or the kit, the kick's track holding it for the other drums.
    pub fn instrument(self, band: &Band) -> Instrument {
        match self {
            Player::Guitar => Instrument::general_midi(Some(band.chord_player)),
            Player::Keys => Instrument::general_midi(Some(band.keys)),
            Player::Bass => Instrument::general_midi(Some(band.bass)),
            Player::Kick => Instrument::general_midi(None),
            Player::Snare | Player::Hats | Player::Toms | Player::Crash => {
                Instrument::through_track(Player::Kick.track_name())
            }
        }
    }

    /// The kind of Musician that plays the player's figure over the chords, or None for a drum.
    pub fn musician(self) -> Option<&'static str> {
        match self {
            Player::Guitar => Some(RHYTHM_GUITARIST),
            Player::Keys => Some(BACKING_SYNTH),
            Player::Bass => Some(BASSIST),
            Player::Kick | Player::Snare | Player::Hats | Player::Toms | Player::Crash => None,
        }
    }

    /// The player's figure in a part of the song and how often it plays, or None where the player sits out.
    pub fn figure(self, part: Part, chart: &Chart) -> Option<(Figure, Repeat)> {
        let lifted = matches!(part, Part::Intro | Part::Chorus);
        if part == Part::Ending {
            return self.ending_figure();
        }
        let figure = match self {
            Player::Guitar => strummed(lifted),
            Player::Keys if lifted => held_pad(),
            Player::Keys => return None,
            Player::Bass => bass_line(lifted, chart),
            Player::Kick => kick_bar(lifted, chart),
            Player::Snare => backbeat(lifted),
            Player::Hats => hats(lifted),
            Player::Toms => return None,
            Player::Crash => return lifted.then(|| (one_hit(CRASH, CRASH_HIT), Repeat::Once)),
        };
        Some((figure, Repeat::EveryBar))
    }

    /// The last chord, struck together and left to ring: every pitched player holds the home chord, and the kick and
    /// the crash strike once.
    fn ending_figure(self) -> Option<(Figure, Repeat)> {
        let held = |sound| Figure {
            steps: vec![Some(Stroke {
                sound,
                velocity: HELD,
            })],
            step_size: Rational::whole(1),
        };
        let figure = match self {
            Player::Guitar | Player::Keys => held(Sound::Chord {
                degree: HOME,
                octave: CHORD_OCTAVE,
            }),
            Player::Bass => held(Sound::Note {
                degree: HOME,
                octave: BASS_OCTAVE,
            }),
            Player::Kick => one_hit(KICK, CHORUS_KICK),
            Player::Crash => one_hit(CRASH, CRASH_HIT),
            Player::Snare | Player::Hats | Player::Toms => return None,
        };
        Some((figure, Repeat::Once))
    }
}

/// The louder of a pair on the beat, the softer off it.
fn on_or_off_beat(place: usize, (on, off): (i64, i64)) -> i64 {
    if place.is_multiple_of(EIGHTHS_IN_A_BEAT) {
        on
    } else {
        off
    }
}

/// The chord player's eighths on the home chord, lighter in the verse.
fn strummed(lifted: bool) -> Figure {
    let strength = if lifted { CHORUS_STRUM } else { VERSE_STRUM };
    Figure::of_eighths(|place| {
        let sound = Sound::Chord {
            degree: HOME,
            octave: CHORD_OCTAVE,
        };
        Some(Stroke {
            sound,
            velocity: on_or_off_beat(place, strength),
        })
    })
}

/// The keys' chord held through the bar.
fn held_pad() -> Figure {
    let sound = Sound::Chord {
        degree: HOME,
        octave: CHORD_OCTAVE,
    };
    Figure {
        steps: vec![Some(Stroke {
            sound,
            velocity: PAD,
        })],
        step_size: Rational::whole(1),
    }
}

/// The bass on the root: on the kick's notes in the verse, driving eighths in the chorus.
fn bass_line(lifted: bool, chart: &Chart) -> Figure {
    let sound = Sound::Note {
        degree: HOME,
        octave: BASS_OCTAVE,
    };
    let kicks = chart.kick_bar.verse;
    Figure::of_eighths(|place| {
        if lifted {
            return Some(Stroke {
                sound,
                velocity: on_or_off_beat(place, CHORUS_BASS),
            });
        }
        kicks[place].then_some(Stroke {
            sound,
            velocity: VERSE_BASS,
        })
    })
}

/// The kick on the chart's kick bar for the part.
fn kick_bar(lifted: bool, chart: &Chart) -> Figure {
    let (hits, velocity) = if lifted {
        (chart.kick_bar.chorus, CHORUS_KICK)
    } else {
        (chart.kick_bar.verse, VERSE_KICK)
    };
    Figure::of_eighths(|place| {
        hits[place].then_some(Stroke {
            sound: Sound::Drum(KICK),
            velocity,
        })
    })
}

/// The snare on beats 2 and 4.
fn backbeat(lifted: bool) -> Figure {
    let velocity = if lifted { CHORUS_SNARE } else { VERSE_SNARE };
    Figure::of_eighths(|place| {
        BACKBEAT.contains(&place).then_some(Stroke {
            sound: Sound::Drum(SNARE),
            velocity,
        })
    })
}

/// The closed hats on every eighth, accented on the beat.
fn hats(lifted: bool) -> Figure {
    let strength = if lifted { CHORUS_HATS } else { VERSE_HATS };
    Figure::of_eighths(|place| {
        Some(Stroke {
            sound: Sound::Drum(CLOSED_HAT),
            velocity: on_or_off_beat(place, strength),
        })
    })
}

/// One stroke of a piece of the kit at the bar's start.
fn one_hit(piece: KitPiece, velocity: i64) -> Figure {
    let mut figure = Figure::of_eighths(|_| None);
    figure.steps[0] = Some(Stroke {
        sound: Sound::Drum(piece),
        velocity,
    });
    figure
}
