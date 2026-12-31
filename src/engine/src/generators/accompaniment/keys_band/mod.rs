// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Style generator in keys/band mode. Each chord of a clip plays as the figure of the style, built on the chords of
//! the track in Chords from, or else on the clip's own. In a clip without chords, the figure plays wherever nothing is
//! written while a chord of that track sounds. Single notes play as written, and the figure goes on after them.

mod chord_span;
mod chord_tones;
mod hits;
mod laid_figure;
mod lead_in;
mod note_limits;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::objects::choices::figure::{FigureFollows, FigureVoicing, FollowBy};
use llamatron_model::objects::generators::figures::{FigurePart, FigureStart};
use llamatron_model::objects::generators::keys_band::{FOLLOWS, VOICING};
use llamatron_model::objects::generators::{GeneratorSettings, FOLLOW_BY};
use llamatron_model::values::scale::Scale;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use self::chord_span::{join_same_chords, next_stretch, voice_nearest, ChordSpan};
use self::chord_tones::{key_triad, ChordTones};
use self::hits::{parts_of_hits, push_hit, stop_hits_at, HitNotes};
use self::laid_figure::LaidFigure;
use self::lead_in::LeadInSide;
use self::note_limits::NoteLimits;
use crate::chord_source::{nearest, pitch_classes, ChordSource, HeardChord};
use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::accompaniment::clip_parts::{clip_parts, ClipPart, PartRole};
use crate::generators::chords::to_followed_chord;
use crate::generators::parts::{parts_of, ClipEvent};
use crate::generators::GeneratorContext;
use crate::sound::NoteSound;

pub(crate) struct KeysBand {
    figure: LaidFigure,
    limits: NoteLimits,
    voicing: FigureVoicing,
    follows: FigureFollows,
    follow_by: FollowBy,
    bar: Rational,
    beat: Rational,
    chords: Option<ChordSource>,
}

impl KeysBand {
    pub(crate) fn from_settings(
        settings: &GeneratorSettings,
        place: &GeneratorContext,
        chords: Option<ChordSource>,
    ) -> KeysBand {
        KeysBand {
            figure: LaidFigure::from_settings(settings),
            limits: NoteLimits::from_settings(settings),
            voicing: settings.get(&VOICING),
            follows: settings.get(&FOLLOWS),
            follow_by: settings.get(&FOLLOW_BY),
            bar: place.bar,
            beat: place.beat,
            chords,
        }
    }

    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let own_chords;
        let (chords, filled) = match &self.chords {
            Some(chords) => (chords, chords.filling(clip)?),
            None => {
                own_chords = ChordSource::of(clip)?;
                (&own_chords, clip.clone())
            }
        };
        let first_bars = if self.figure.is_first_bars {
            notes_before(&filled, self.figure.length(self.bar))?
        } else {
            Vec::new()
        };
        let player = FigurePlayer {
            settings: self,
            scale: clip.scale.as_ref(),
            chords,
            figured_from: self.figured_from(),
            first_bars,
        };
        let played = player.play(&clip_parts(clip, self.beat, self.chords.as_ref())?);
        Ok(Clip { sounds: played.iter().flat_map(ClipEvent::sounds).collect(), ..clip.clone() })
    }

    /// When the figure begins. Where the clip's first bars are both the figure and the chords, they play as written.
    fn figured_from(&self) -> Rational {
        if self.figure.is_first_bars && self.chords.is_none() {
            self.figure.length(self.bar)
        } else {
            Rational::ZERO
        }
    }
}

fn notes_before(clip: &Clip, time: Rational) -> Rendered<Vec<ClipEvent>> {
    let mut parts = parts_of(&clip.resolved_sounds()?);
    parts.retain(|part| part.is_note() && part.start < time);
    Ok(parts)
}

/// `first_bars` is empty for a figure of strikes.
struct FigurePlayer<'c> {
    settings: &'c KeysBand,
    scale: Option<&'c Scale>,
    chords: &'c ChordSource,
    figured_from: Rational,
    first_bars: Vec<ClipEvent>,
}

impl FigurePlayer<'_> {
    fn play(&self, parts: &[ClipPart]) -> Vec<ClipEvent> {
        let stretches = self.stretches(parts);
        let mut played = Vec::new();
        let mut next = 0;
        for (index, part) in parts.iter().enumerate() {
            if !self.is_figured(part) {
                played.push(part.event.clone());
            }
            while next < stretches.len() && stretches[next].part == index {
                let following = next_stretch(&stretches, next, parts);
                played.extend(self.figure_over(&stretches[next], following));
                next += 1;
            }
        }
        played
    }

    fn stretches(&self, parts: &[ClipPart]) -> Vec<ChordSpan> {
        let mut stretches = Vec::new();
        for (index, part) in parts.iter().enumerate() {
            if self.is_figured(part) {
                stretches.extend(self.stretches_of(index, &part.event));
            }
        }
        join_same_chords(&mut stretches, parts);
        if self.voices_nearest() {
            voice_nearest(&mut stretches, &self.settings.limits);
        }
        stretches
    }

    fn voices_nearest(&self) -> bool {
        self.settings.voicing == FigureVoicing::Nearest
            && self.settings.figure.part == FigurePart::Chords
    }

    fn is_figured(&self, part: &ClipPart) -> bool {
        matches!(part.role, PartRole::Chord | PartRole::Filled)
            && part.event.start >= self.figured_from
    }

    /// A part cut wherever the chord under it changes.
    fn stretches_of(&self, index: usize, part: &ClipEvent) -> Vec<ChordSpan> {
        let end = part.start + part.place;
        let mut stretches = Vec::new();
        let mut start = part.start;
        while start < end {
            let change = self.chords.chord_after(start).map_or(end, |(time, _)| time.min(end));
            stretches.extend(self.stretch(index, part, (start, change)));
            start = change;
        }
        stretches
    }

    /// The root goes to the octave nearest to the part's lowest note. Before the first chord, the part's own notes are
    /// the chord.
    fn stretch(
        &self,
        index: usize,
        part: &ClipEvent,
        (start, end): (Rational, Rational),
    ) -> Option<ChordSpan> {
        let notes = part.notes();
        let lowest = notes.iter().min_by_key(|note| note.midi).copied()?;
        let own: HeardChord = (lowest.midi, pitch_classes(&notes));
        let heard = self
            .chords
            .chord_at(start)
            .map_or(own, |(root, classes)| (nearest(*root, lowest.midi), classes.clone()));
        let chord = self.key_chord(lowest.midi).unwrap_or(heard);
        let tones = ChordTones::new(chord.0, &chord.1, self.scale, self.settings.figure.tones);
        Some(ChordSpan {
            part: index,
            start,
            end,
            chord_start: start,
            chord,
            tones,
            voiced: None,
            model: with_loudness_of(lowest, part),
        })
    }

    /// The chord on the root of the key, where Follows is set to key and the scale has a triad there.
    fn key_chord(&self, near: i64) -> Option<HeardChord> {
        let follows_key =
            self.settings.follows == FigureFollows::Key && !self.settings.figure.is_first_bars;
        let scale = self.scale.filter(|_| follows_key)?;
        let root = scale.root().midi_number();
        let triad = key_triad(root, scale);
        (!triad.is_empty()).then(|| (nearest(root, near), triad))
    }

    fn figure_over(&self, stretch: &ChordSpan, following: Option<&ChordSpan>) -> Vec<ClipEvent> {
        let hits = if self.settings.figure.is_first_bars {
            self.first_bars_hits(stretch)
        } else {
            self.struck_hits(stretch, following)
        };
        parts_of_hits(&hits, (stretch.start, stretch.end))
    }

    /// Where the figure starts again inside a stretch, and where each of those runs ends: from the beat at or before
    /// the start of the chord, then at each bar line. A chord struck again inside a bar does not start it again.
    fn runs(&self, stretch: &ChordSpan) -> Vec<(Rational, Rational)> {
        let (bar, beat) = (self.settings.bar, self.settings.beat);
        let end = stretch.end;
        let bar_start = Rational::whole((stretch.start / bar).floor()) * bar;
        let counted_from = stretch.chord_start.max(bar_start);
        let mut from =
            bar_start + Rational::whole(((counted_from - bar_start) / beat).floor()) * beat;
        let mut next_bar = bar_start + bar;
        let mut runs = Vec::new();
        while from < end {
            runs.push((from, next_bar.min(end)));
            from = next_bar;
            next_bar = next_bar + bar;
        }
        runs
    }

    /// The index of the figure's bar that plays at a time.
    fn figure_bar(&self, stretch: &ChordSpan, time: Rational) -> usize {
        let bar_of = |time: Rational| (time / self.settings.bar).floor();
        let counted_from = match self.settings.figure.start {
            FigureStart::Clip => 0,
            FigureStart::Chord => bar_of(stretch.chord_start),
        };
        let bars = self.settings.figure.bars.len() as i128;
        (bar_of(time) - counted_from).rem_euclid(bars) as usize
    }

    fn struck_hits(&self, stretch: &ChordSpan, following: Option<&ChordSpan>) -> Vec<HitNotes> {
        let mut hits = Vec::new();
        for (from, until) in self.runs(stretch) {
            for strike in &self.settings.figure.bars[self.figure_bar(stretch, from)] {
                let hit = HitNotes {
                    start: from + strike.start,
                    length: strike.length,
                    notes: stretch.struck(strike, &self.settings.limits),
                };
                push_hit(&mut hits, hit, (stretch.start, until));
            }
        }
        if let Some(following) = following {
            self.lead_into(&mut hits, stretch, following);
        }
        hits
    }

    /// Replaces the end of a stretch with the notes that lead into the next chord, where the root changes and the
    /// stretch is long enough.
    fn lead_into(&self, hits: &mut Vec<HitNotes>, stretch: &ChordSpan, following: &ChordSpan) {
        let figure = &self.settings.figure;
        let changes =
            (following.tones.root - stretch.tones.root).rem_euclid(HALF_STEPS_PER_OCTAVE) != 0;
        let lasts_a_bar = stretch.end - stretch.chord_start >= self.settings.bar;
        let count = lead_in::count_of(figure.lead_in, lasts_a_bar);
        let from = stretch.end - figure.lead_in_length * Rational::whole(count as i128);
        if !changes || count == 0 || from < stretch.start {
            return;
        }
        stop_hits_at(hits, from);
        let last = hits
            .last()
            .and_then(|hit| hit.notes.first())
            .map_or(stretch.tones.root, |note| note.midi);
        let mut start = from;
        for pitch in self.lead_in_pitches(last, following, count) {
            let note = stretch.model.half_step(pitch - stretch.model.midi);
            let hit = HitNotes {
                start,
                length: figure.lead_in_length,
                notes: note.into_iter().collect(),
            };
            push_hit(hits, hit, (stretch.start, stretch.end));
            start = start + figure.lead_in_length;
        }
    }

    /// The pitches from the side that the line comes from, or from the other side where those are outside the limits.
    fn lead_in_pitches(&self, last: i64, following: &ChordSpan, count: usize) -> Vec<i64> {
        let limits = &self.settings.limits;
        let landing = self.settings.figure.landing;
        let Some(root) = limits.placed(following.tones.pitch(landing), landing.tone) else {
            return Vec::new();
        };
        let kind = (self.settings.figure.lead_in, count);
        let nearer = LeadInSide::from_last_note(last, root);
        [nearer, nearer.other()]
            .into_iter()
            .map(|side| lead_in::pitches_into(root, side, kind, self.scale))
            .find(|pitches| limits.has_all(pitches))
            .unwrap_or_default()
    }

    /// The clip's first bars, repeated from the start of the clip and moved onto the stretch's chord.
    fn first_bars_hits(&self, stretch: &ChordSpan) -> Vec<HitNotes> {
        let mut hits = Vec::new();
        let length = self.settings.figure.length(self.settings.bar);
        let first_root = self.first_bars.iter().filter_map(ClipEvent::lowest).min();
        let mut from = Rational::whole((stretch.start / length).floor()) * length;
        while from < stretch.end {
            for part in &self.first_bars {
                let hit = HitNotes {
                    start: from + part.start,
                    length: part.heard.min(part.place),
                    notes: self.moved_onto(&part.notes(), &stretch.chord, first_root),
                };
                push_hit(&mut hits, hit, (stretch.start, stretch.end));
            }
            from = from + length;
        }
        hits
    }

    /// Notes moved onto a chord as Chords moves them, or, without a scale, by the half steps from the lowest note of
    /// the first bars to the root of the chord.
    fn moved_onto(
        &self,
        notes: &[NoteSound],
        chord: &HeardChord,
        first_root: Option<i64>,
    ) -> Vec<NoteSound> {
        let shift = first_root.map_or(0, |root| nearest(chord.0, root) - root);
        let moved = |note: &NoteSound| match self.scale {
            Some(scale) => Some(to_followed_chord(*note, chord, scale, self.settings.follow_by)),
            None => note.half_step(shift),
        };
        let inside = |note: NoteSound| {
            let pitch = self.settings.limits.moved_inside(note.midi)?;
            note.half_step(pitch - note.midi)
        };
        notes.iter().filter_map(moved).filter_map(inside).collect()
    }
}

fn with_loudness_of(note: NoteSound, part: &ClipEvent) -> NoteSound {
    NoteSound { velocity: part.loudness().unwrap_or(note.velocity), ..note }
}

#[cfg(test)]
mod lick_tests;
#[cfg(test)]
mod settings_tests;
#[cfg(test)]
mod tests;
