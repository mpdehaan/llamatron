// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tunes a song is written from, each reading those before it: its riff, written first where its style's first
//! hook is a riff or a groove; its main tune, set into the riff's gaps; its verse tune, written against the main tune;
//! and its pre-chorus tune, written from the measures of both.

use llamatron_music_theory::numeral::KeyScale;
use llamatron_names::units::PAIR;

use crate::chart::{Choices, OwnSection, Part};
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_tune::{
    main_tune_bars, main_tune_part, written_chorus_tune, Arrival, ChorusFrame, ChorusTune,
    CHORUS_TUNE_BARS,
};
use crate::draws::{Draws, Source};
use crate::harmony::{chords_of, Loops};
use crate::pre_chorus_tune::{
    written_pre_chorus_tune, PreChorusFrame, PreChorusTune, PRE_CHORUS_BARS,
};
use crate::riff::{drawn_riff, Riff};
use crate::song_kind::SongKind;
use crate::verse_tune::{written_verse_tune, VerseFrame, VerseTune};

/// The choices, the form, the scale and the kind the song's tunes and sections are written from.
pub(crate) struct SongForm<'a> {
    pub choices: &'a Choices,
    pub form: &'a [OwnSection],
    pub scale: KeyScale,
    pub kind: SongKind,
}

impl<'a> SongForm<'a> {
    pub(crate) fn new(
        choices: &'a Choices,
        form: &'a [OwnSection],
        scale: KeyScale,
        kind: SongKind,
    ) -> SongForm<'a> {
        SongForm {
            choices,
            form,
            scale,
            kind,
        }
    }
}

/// The tunes a song is written from.
pub struct SongTunes {
    pub riff: Option<Riff>,
    pub chorus: Option<ChorusTune>,
    pub verse: Option<VerseTune>,
    pub pre_chorus: Option<PreChorusTune>,
}

/// The song's tunes, each written from those before it.
pub(crate) fn song_tunes(song: &SongForm<'_>, loops: &Loops, draws: &Draws) -> SongTunes {
    let riff = song
        .choices
        .subgenre()
        .riff
        .map(|style| drawn_riff(style, &mut draws.from(Source::Riff)));
    let chorus = song_chorus_tune(song, loops, draws).map(|tune| tune.in_gaps_of(riff.as_ref()));
    let verse = song_verse_tune(song, chorus.as_ref(), loops, draws);
    let mut tunes = SongTunes {
        riff,
        chorus,
        verse,
        pre_chorus: None,
    };
    tunes.pre_chorus = song_pre_chorus_tune(song, &tunes, loops, draws);
    tunes
}

/// The song's one chorus tune, over the chorus's chords for its eight bars, where its kind has a chorus.
fn song_chorus_tune(song: &SongForm<'_>, loops: &Loops, draws: &Draws) -> Option<ChorusTune> {
    let part = main_tune_part(song.kind)?;
    let chords = chords_of(part, main_tune_bars(song.kind), None, loops);
    let frame = ChorusFrame {
        subgenre: song.choices.subgenre(),
        kind: song.kind,
        scale: song.scale,
        chords: &chords,
        arrival: arrival_of(song.form),
    };
    written_chorus_tune(&frame, draws)
}

/// The song's verse tune, written against its chorus tune, where the song has a chorus apart from its verse. After a
/// pre-chorus, the verse's plan is one with no departure of its own: not two pairs.
fn song_verse_tune(
    song: &SongForm<'_>,
    chorus: Option<&ChorusTune>,
    loops: &Loops,
    draws: &Draws,
) -> Option<VerseTune> {
    let chorus =
        chorus.filter(|tune| tune.part == Part::Chorus && tune.bars == CHORUS_TUNE_BARS)?;
    let subgenre = song.choices.subgenre();
    let arrival = arrival_of(song.form);
    let mut generator = draws.from(Source::VerseTune);
    let writer = subgenre.chorus_writer.writer(song.scale, &mut generator);
    let chords = chords_of(Part::Verse, CHORUS_TUNE_BARS, None, loops);
    let plan = subgenre
        .verse_plans
        .draw_among(
            |plan| arrival == Arrival::FromTheVerse || *plan != LinePlan::VerseTwoPairs,
            &mut generator,
        )
        .copied()
        .unwrap_or(LinePlan::VerseLineAndAnswer);
    let frame = VerseFrame {
        writer: writer.as_ref(),
        chords: &chords,
        plan,
        thread: subgenre.thread,
        arrival,
    };
    Some(written_verse_tune(&frame, chorus, &mut generator))
}

/// The song's pre-chorus tune, where a pre-chorus leads into its chorus, its style writes one, and it has a verse tune
/// and a chorus tune to be measured against; written over the pre-chorus's chords as they lead into the chorus.
fn song_pre_chorus_tune(
    song: &SongForm<'_>,
    tunes: &SongTunes,
    loops: &Loops,
    draws: &Draws,
) -> Option<PreChorusTune> {
    let style = song.choices.subgenre().pre_chorus_tune?;
    let (Some(verse), Some(chorus)) = (tunes.verse.as_ref(), tunes.chorus.as_ref()) else {
        return None;
    };
    if arrival_of(song.form) != Arrival::AfterPreChorus {
        return None;
    }
    let mut generator = draws.from(Source::PreChorusTune);
    let writer = song
        .choices
        .subgenre()
        .chorus_writer
        .writer(song.scale, &mut generator);
    let chords = chords_of(Part::PreChorus, PRE_CHORUS_BARS, Some(Part::Chorus), loops);
    let frame = PreChorusFrame {
        writer: writer.as_ref(),
        chords: &chords,
        verse,
        chorus,
        riff: tunes.riff.as_ref(),
    };
    let choices = frame.drawn_choices(style, song.kind, &mut generator);
    Some(written_pre_chorus_tune(&frame, choices, &mut generator))
}

/// Whether a pre-chorus leads into a chorus anywhere in the form.
fn arrival_of(form: &[OwnSection]) -> Arrival {
    let leads_in = form.windows(PAIR).any(|pair| {
        pair[0].section.part == Part::PreChorus && pair[1].section.part == Part::Chorus
    });
    if leads_in {
        Arrival::AfterPreChorus
    } else {
        Arrival::FromTheVerse
    }
}
