// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tunes a song is written from, each reading those before it: its riff, written first where its style's first
//! hook is a riff or a groove; its main tune, set into the riff's gaps; its verse tune, written against the main tune;
//! and its pre-chorus tune, written from the measures of both.

use llamatron_core::editing::described::HasSettings;
use llamatron_math::constants::units::PAIR;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::KeyScale;

use crate::chart::SectionKind;
use crate::choices::composition::{TuneNode, PRE_CHORUS_PLAN, THREAD, VERSE_PLAN};
use crate::choices::section::ChosenSection;
use crate::choices::WizardChoices;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::ChorusWriter;
use crate::chorus_tune::{
    main_tune_bars, main_tune_part, writer_choice, written_chorus_tune, ChorusLeadIn, ChorusTune,
    MainTuneInputs, CHORUS_TUNE_BARS,
};
use crate::draws::{DrawSource, SeededPicks};
use crate::harmony::{chords_of, Loops};
use crate::pre_chorus_tune::{
    written_pre_chorus_tune, PreChorusInputs, PreChorusTune, PRE_CHORUS_BARS,
};
use crate::riff::{drawn_riff, Riff};
use crate::song_kind::SongKind;
use crate::verse_tune::{written_verse_tune, VerseInputs, VerseTune};

/// The choices, the form, the scale and the kind the song's tunes and sections are written from.
pub(crate) struct TuneInputs<'a> {
    pub(crate) choices: &'a WizardChoices,
    pub(crate) form: &'a [ChosenSection],
    pub(crate) scale: KeyScale,
    pub(crate) kind: SongKind,
}

impl<'a> TuneInputs<'a> {
    pub(crate) fn new(
        choices: &'a WizardChoices,
        form: &'a [ChosenSection],
        scale: KeyScale,
        kind: SongKind,
    ) -> TuneInputs<'a> {
        TuneInputs { choices, form, scale, kind }
    }
}

impl TuneInputs<'_> {
    /// The writer the song's tunes are written by.
    fn writer_choice(&self) -> ChorusWriter {
        writer_choice(self.choices.subgenre(), self.choices.composition())
    }

    /// The verse's plan: the person's, else drawn from the subgenre's, not two pairs after a pre-chorus, since then
    /// the pre-chorus is the song's departure.
    fn verse_plan(&self, arrival: ChorusLeadIn, generator: &mut MersenneTwister) -> LinePlan {
        if let Some(plan) = self.choices.composition().own(&VERSE_PLAN) {
            return plan;
        }
        self.choices
            .subgenre()
            .verse_plans
            .draw_among(
                |plan| arrival == ChorusLeadIn::FromTheVerse || *plan != LinePlan::VerseTwoPairs,
                generator,
            )
            .copied()
            .unwrap_or(LinePlan::VerseLineAndAnswer)
    }

    /// The main tune set into a riff's gaps, unless the hook or the chorus was written by hand, which the wizard never
    /// moves.
    fn in_riffs_gaps(&self, tune: ChorusTune, riff: Option<&Riff>) -> ChorusTune {
        let composition = self.choices.composition();
        let by_hand = [TuneNode::MainIdea, TuneNode::Chorus]
            .iter()
            .any(|node| composition.by_hand(*node).is_some());
        if by_hand {
            return tune;
        }
        tune.in_gaps_of(riff)
    }
}

/// The tunes a song is written from.
pub(crate) struct SongTunes {
    pub(crate) riff: Option<Riff>,
    pub(crate) chorus: Option<ChorusTune>,
    pub(crate) verse: Option<VerseTune>,
    pub(crate) pre_chorus: Option<PreChorusTune>,
}

/// The song's tunes, each written from those before it.
pub(crate) fn song_tunes(song: &TuneInputs<'_>, loops: &Loops, draws: &SeededPicks) -> SongTunes {
    let riff = song
        .choices
        .subgenre()
        .riff
        .map(|style| drawn_riff(style, &mut draws.from(DrawSource::Riff)));
    let chorus =
        song_chorus_tune(song, loops, draws).map(|tune| song.in_riffs_gaps(tune, riff.as_ref()));
    let verse = song_verse_tune(song, chorus.as_ref(), loops, draws);
    let mut tunes = SongTunes { riff, chorus, verse, pre_chorus: None };
    tunes.pre_chorus = song_pre_chorus_tune(song, &tunes, loops, draws);
    tunes
}

/// The song's one chorus tune, over the chorus's chords for its eight bars, where its kind has a chorus.
fn song_chorus_tune(
    song: &TuneInputs<'_>,
    loops: &Loops,
    draws: &SeededPicks,
) -> Option<ChorusTune> {
    let part = main_tune_part(song.kind)?;
    let chords = chords_of(part, main_tune_bars(song.kind), None, loops);
    let frame = MainTuneInputs {
        subgenre: song.choices.subgenre(),
        composition: song.choices.composition(),
        kind: song.kind,
        scale: song.scale,
        chords: &chords,
        arrival: arrival_of(song.form),
        long_notes: song.choices.contrast_strengths().long_notes,
    };
    written_chorus_tune(&frame, draws)
}

/// The song's verse tune, written against its chorus tune, where the song has a chorus apart from its verse. After a
/// pre-chorus, the verse's plan is one with no departure of its own: not two pairs.
fn song_verse_tune(
    song: &TuneInputs<'_>,
    chorus: Option<&ChorusTune>,
    loops: &Loops,
    draws: &SeededPicks,
) -> Option<VerseTune> {
    let chorus =
        chorus.filter(|tune| tune.part == SectionKind::Chorus && tune.bars == CHORUS_TUNE_BARS)?;
    let composition = song.choices.composition();
    let arrival = arrival_of(song.form);
    let mut generator = draws.for_take(DrawSource::VerseTune, composition.take(TuneNode::Verse));
    let writer = song.writer_choice().writer(song.scale, &mut generator);
    let chords = chords_of(SectionKind::Verse, CHORUS_TUNE_BARS, None, loops);
    let frame = VerseInputs {
        writer: writer.as_ref(),
        chords: &chords,
        plan: song.verse_plan(arrival, &mut generator),
        thread: composition.own(&THREAD).unwrap_or(song.choices.subgenre().thread),
        arrival,
        contrast: song.choices.contrast_strengths(),
    };
    let written = written_verse_tune(&frame, chorus, &mut generator);
    Some(written.with_notes_by_hand(composition.by_hand(TuneNode::Verse)))
}

/// The song's pre-chorus tune, where a pre-chorus leads into its chorus, its style writes one, and it has a verse tune
/// and a chorus tune to be measured against; written over the pre-chorus's chords as they lead into the chorus.
fn song_pre_chorus_tune(
    song: &TuneInputs<'_>,
    tunes: &SongTunes,
    loops: &Loops,
    draws: &SeededPicks,
) -> Option<PreChorusTune> {
    let style = song.choices.subgenre().pre_chorus_tune?;
    let (Some(verse), Some(chorus)) = (tunes.verse.as_ref(), tunes.chorus.as_ref()) else {
        return None;
    };
    if arrival_of(song.form) != ChorusLeadIn::AfterPreChorus {
        return None;
    }
    let composition = song.choices.composition();
    let mut generator =
        draws.for_take(DrawSource::PreChorusTune, composition.take(TuneNode::PreChorus));
    let writer = song.writer_choice().writer(song.scale, &mut generator);
    let chords =
        chords_of(SectionKind::PreChorus, PRE_CHORUS_BARS, Some(SectionKind::Chorus), loops);
    let frame = PreChorusInputs {
        writer: writer.as_ref(),
        chords: &chords,
        verse,
        chorus,
        riff: tunes.riff.as_ref(),
    };
    let mut choices = frame.drawn_choices(style, song.kind, &mut generator);
    choices.plan = composition.own(&PRE_CHORUS_PLAN).unwrap_or(choices.plan);
    let written = written_pre_chorus_tune(&frame, choices, &mut generator);
    Some(written.with_notes_by_hand(composition.by_hand(TuneNode::PreChorus)))
}

/// Whether a pre-chorus leads into a chorus anywhere in the form.
fn arrival_of(form: &[ChosenSection]) -> ChorusLeadIn {
    let leads_in = form.windows(PAIR).any(|pair| {
        pair[0].section().part == SectionKind::PreChorus
            && pair[1].section().part == SectionKind::Chorus
    });
    if leads_in {
        ChorusLeadIn::AfterPreChorus
    } else {
        ChorusLeadIn::FromTheVerse
    }
}
