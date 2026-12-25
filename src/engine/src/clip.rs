// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One cell of the grid a song renders into: the sounds it plays in order, the scale its
//! degrees take, and whether it loops. A clip of no length of its own ends after its last position. A finished clip
//! is the clip its generators left together with how the Realizer times it.

use std::ops::Deref;
use std::rc::Rc;

use llamatron_math::Rational;
use llamatron_model::values::scale::Scale;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_strings::errors;
use llamatron_strings::text::fill;
use llamatron_synthesis::synth::oscillators::NotePlacer;

use crate::error::{refused, RenderError, Rendered};
use crate::fades::ClipFade;
use crate::generators::timing::NudgePlan;
use crate::groove::GrooveOffsets;
use crate::keyswitch::SwitchNote;
use crate::pattern_plays::PatternPlays;
use crate::positions::{fit_to_length, piece_of};
use crate::said_lines::LineCue;
use crate::sound::{NoteSound, Playable};
use crate::timing::{NoteEvent, StrumPlan};

/// A CC value a clip sends: when, its number (a lane until the clip is finished, then the track's CC number), its value, and
/// whether it slides to the next value for the same number rather than holding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlChange {
    pub time: Rational,
    pub number: i64,
    pub value: i64,
    pub slide: bool,
}

impl ControlChange {
    pub(crate) fn moved_by(&self, offset: Rational) -> ControlChange {
        ControlChange { time: self.time + offset, ..*self }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub name: Option<String>,
    pub sounds: Vec<Playable>,
    pub scale: Option<Scale>,
    pub(crate) length: Option<Rational>,
    pub(crate) note_length: Option<Rational>,
    pub looping: bool,
    pub time_signature: Option<TimeSignature>,
    /// The CC values the clip sends, in time order.
    pub controls: Vec<ControlChange>,
    /// The keyswitch notes the clip sends, in time order, which only the timing of what reaches an instrument plugin reads.
    pub(crate) keyswitches: Vec<SwitchNote>,
    /// The fades the clip plays with, which only the sound engine hears: never a CC, so no MIDI export carries them.
    pub fades: Vec<ClipFade>,
    /// Where each pattern played in the clip and the steps it played, which only the pattern editor's play head reads.
    pub plays: PatternPlays,
    /// The line of Words each pass of a pattern in the clip says, in time order, which only a speech synth hears.
    pub lines: Vec<LineCue>,
}

/// How a finished clip's notes are timed, which the Realizer works out once the clip's generators are done, so that no
/// generator, grab or length ever sees it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipTiming {
    /// The groove the clip plays with.
    pub groove: Option<GrooveOffsets>,
    /// How the clip's notes are rushed and dragged, and moved by loose musicians, or None.
    pub(crate) nudge: Option<NudgePlan>,
    /// How the clip strums its chords at the very end, or None.
    pub(crate) strum: Option<StrumPlan>,
    /// The notes a Hocket hands the clip from another track, which the timing plays with its own.
    pub(crate) handed: Vec<NoteEvent>,
    /// How much earlier than its note each keyswitch is sent, in whole notes, worked out from the instrument's
    /// milliseconds at the clip's tempo, or None for at the same moment.
    pub(crate) keyswitch_lead: Option<Rational>,
    /// Whether a glided step runs on into the next note, as it does where the track's instrument has Glide on.
    pub(crate) glides: Glides,
    /// What places the clip's notes in lanes once they are timed, where the track's instrument plays in lanes, so that
    /// a clip plays in the same lanes on every pass, from any starting point and in every export.
    pub(crate) placer: Option<NotePlacer>,
}

/// Whether a track's glided steps run on into the next note.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Glides {
    #[default]
    Played,
    Ignored,
}

impl Glides {
    /// The glides of a track whose instrument has Glide on or off.
    pub(crate) fn of(glide_on: bool) -> Glides {
        if glide_on {
            Glides::Played
        } else {
            Glides::Ignored
        }
    }
}

impl ClipTiming {
    /// Where a note written at a start sounds: moved by the clip's groove, keeping its gate so that a delayed note ends
    /// later too, then by its rushes and drags on top, never before the clip's start.
    pub(crate) fn onset_at(&self, start: Rational) -> Rational {
        let grooved = match &self.groove {
            Some(groove) => groove.moved(start),
            None => start,
        };
        match &self.nudge {
            Some(nudge) => (grooved + nudge.moved(start)).max(Rational::ZERO),
            None => grooved,
        }
    }
}

/// A clip as the grid holds it: the clip its generators left, shared with every clip that reads it, and how its notes
/// are timed. Everything a clip answers, a finished clip answers too.
#[derive(Clone, Debug, PartialEq)]
pub struct FinishedClip {
    clip: Rc<Clip>,
    pub timing: ClipTiming,
}

impl FinishedClip {
    /// A clip with its timing on it.
    pub(crate) fn timed(clip: Rc<Clip>, timing: ClipTiming) -> FinishedClip {
        FinishedClip { clip, timing }
    }

    /// A clip as its generators left it, its notes where they are written.
    pub(crate) fn untimed(clip: Rc<Clip>) -> FinishedClip {
        FinishedClip::timed(clip, ClipTiming::default())
    }
}

impl Deref for FinishedClip {
    type Target = Clip;

    fn deref(&self) -> &Clip {
        &self.clip
    }
}

impl Clip {
    /// A clip of sounds in a scale, of no length of its own.
    pub(crate) fn of(sounds: Vec<Playable>, scale: Option<Scale>) -> Clip {
        Clip {
            name: None,
            sounds,
            scale,
            length: None,
            note_length: None,
            looping: true,
            time_signature: None,
            controls: Vec::new(),
            keyswitches: Vec::new(),
            fades: Vec::new(),
            plays: PatternPlays::default(),
            lines: Vec::new(),
        }
    }

    /// The clip with CC values, put in time order, those at one time kept in the order given.
    pub(crate) fn with_controls(mut self, mut controls: Vec<ControlChange>) -> Clip {
        controls.sort_by_key(|control| control.time);
        self.controls = controls;
        self
    }

    /// The sounds with every missing length filled in from the note length, which a rendered clip's already are.
    pub fn resolved_sounds(&self) -> Rendered<Vec<Playable>> {
        self.sounds.iter().map(|sound| self.filled(sound)).collect()
    }

    fn filled(&self, sound: &Playable) -> Rendered<Playable> {
        Ok(match sound {
            Playable::Phrase { length, parts } => Playable::Phrase {
                length: *length,
                parts: parts.iter().map(|part| self.filled(part)).collect::<Rendered<_>>()?,
            },
            Playable::Held { length, sound } => {
                Playable::Held { length: *length, sound: Box::new(self.filled(sound)?) }
            }
            other if other.length().is_some() => other.clone(),
            Playable::Chord { notes, .. } => Playable::chord(
                notes.iter().map(|note| self.filled_note(note)).collect::<Rendered<_>>()?,
            ),
            other => other.with_length(Some(self.missing_length()?)),
        })
    }

    fn filled_note(&self, note: &NoteSound) -> Rendered<NoteSound> {
        if note.length.is_some() {
            return Ok(*note);
        }
        Ok(NoteSound { length: Some(self.missing_length()?), ..*note })
    }

    fn missing_length(&self) -> Rendered<Rational> {
        self.note_length
            .ok_or_else(|| RenderError::Refused(errors::ERR_POSITION_HAS_NO_LENGTH.to_string()))
    }

    /// The resolved sounds, filling the clip's own length where it has one.
    pub(crate) fn played_sounds(&self) -> Rendered<Vec<Playable>> {
        let sounds = self.resolved_sounds()?;
        Ok(match self.length {
            None => sounds,
            Some(length) => fit_to_length(&sounds, length),
        })
    }

    /// How long the clip lasts.
    pub fn total_length(&self) -> Rendered<Rational> {
        if let Some(length) = self.length {
            return Ok(length);
        }
        let mut total = Rational::ZERO;
        for sound in &self.sounds {
            total = total + self.filled_place(sound)?;
        }
        Ok(total)
    }

    /// How long a sound lasts once its missing lengths are filled in, refused where filling it would be, worked out
    /// without making the filled sound.
    fn filled_place(&self, sound: &Playable) -> Rendered<Rational> {
        match sound {
            Playable::Phrase { length, parts } => {
                for part in parts {
                    self.filled_place(part)?;
                }
                Ok(*length)
            }
            Playable::Held { length, sound } => {
                self.filled_place(sound)?;
                Ok(*length)
            }
            Playable::Chord { length: None, notes } => self.longest_filled(notes),
            other => match other.length() {
                Some(length) => Ok(length),
                None => self.missing_length(),
            },
        }
    }

    /// How long a chord lasts once each note with no length takes the clip's note length: as long as its longest
    /// note, and no time at all with no note.
    fn longest_filled(&self, notes: &[NoteSound]) -> Rendered<Rational> {
        let mut longest = Rational::ZERO;
        for note in notes {
            let own = match note.length {
                Some(length) => length,
                None => self.missing_length()?,
            };
            longest = longest.max(own);
        }
        Ok(longest)
    }

    /// The part of the clip from start to end: a note crossing either edge is cut, and anything past the clip's end is
    /// silence, so that the section lasts exactly end less start.
    pub(crate) fn section(&self, start: Rational, end: Rational) -> Rendered<Clip> {
        if start < Rational::ZERO || end <= start {
            return Err(refused(
                errors::ERR_INVALID_SECTION,
                &[(fill::START, &start), (fill::END, &end)],
            ));
        }
        let mut sounds = Vec::new();
        let mut sound_start = Rational::ZERO;
        for sound in self.played_sounds()? {
            if sound_start >= end {
                break;
            }
            let sound_end = sound_start + sound.place();
            if start <= sound_start && sound_end <= end {
                sounds.push(sound);
            } else {
                let piece_start = start.max(sound_start);
                let piece_end = end.min(sound_end);
                if piece_start < piece_end {
                    sounds.push(piece_of(
                        &sound,
                        piece_start - sound_start,
                        piece_end - piece_start,
                    ));
                }
            }
            sound_start = sound_end;
        }
        if sound_start < end {
            sounds.push(Playable::Rest(end - sound_start.max(start)));
        }
        Ok(Clip {
            name: self.name.clone(),
            sounds,
            scale: self.scale,
            length: None,
            note_length: self.note_length,
            looping: true,
            time_signature: None,
            keyswitches: Vec::new(),
            fades: Vec::new(),
            plays: PatternPlays::default(),
            lines: Vec::new(),
            controls: self
                .controls
                .iter()
                .filter(|control| start <= control.time && control.time < end)
                .map(|control| control.moved_by(Rational::ZERO - start))
                .collect(),
        })
    }

    /// A clip that plays this one some times in a row.
    pub(crate) fn repeated(&self, times: i128) -> Rendered<Clip> {
        let length = self.total_length()?;
        let played = self.played_sounds()?;
        let mut sounds = Vec::new();
        let mut controls = Vec::new();
        for place in 0..times {
            sounds.extend(played.iter().cloned());
            controls.extend(
                self.controls
                    .iter()
                    .map(|control| control.moved_by(length * Rational::whole(place))),
            );
        }
        Ok(Clip { sounds, controls, length: None, ..self.clone() })
    }

    /// A clip that plays this one over and over, cut to last a length, as a morph's target is to its pass.
    pub(crate) fn looped_to(&self, length: Rational) -> Rendered<Clip> {
        let own = self.total_length()?;
        let clip =
            if own > Rational::ZERO { self.repeated((length / own).ceil())? } else { self.clone() };
        clip.section(Rational::ZERO, length)
    }
}
