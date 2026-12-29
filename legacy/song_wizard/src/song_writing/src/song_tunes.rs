// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tunes a song is written from, each reading those before it: its riff, written first where its style's first
//! hook is a riff or a groove; its main tune, set into the riff's gaps; its verse tune, written against the main tune;
//! and its pre-chorus tune, written from the measures of both.

use llamatron_core::editing::described::HasSettings;
use llamatron_math::constants::units::PAIR;
use llamatron_music_theory::numeral::KeyScale;

use crate::chart::SectionKind;
use crate::choices::composition::{TuneNode, PRE_CHORUS_STRUCTURE, VERSE_LINK, VERSE_STRUCTURE};
use crate::choices::section::ChosenSection;
use crate::choices::WizardChoices;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::MelodyMethod;
use crate::chorus_tune::{
    main_tune_bars, main_tune_part, melody_method, written_chorus_tune, ChorusLeadIn, ChorusTune,
    MainTuneInputs, CHORUS_TUNE_BARS,
};
use crate::constants::draw_sources::DrawSource;
use crate::draws::SeededPicks;
use crate::harmony::{chords_of, Loops};
use crate::pre_chorus_tune::{
    written_pre_chorus_tune, PreChorusInputs, PreChorusTune, PRE_CHORUS_BARS,
};
use crate::riff::{drawn_riff, Riff};
use crate::song_type::SongType;
use crate::subgenre::ChorusPresets;
use crate::verse_tune::{written_verse_tune, VerseInputs, VerseTune};

/// The choices, the form, the scale and the type the song's tunes and sections are written from.
pub(crate) struct TuneInputs<'a> {
    pub(crate) choices: &'a WizardChoices,
    pub(crate) form: &'a [ChosenSection],
    pub(crate) scale: KeyScale,
    pub(crate) song_type: SongType,
}

impl<'a> TuneInputs<'a> {
    pub(crate) fn new(
        choices: &'a WizardChoices,
        form: &'a [ChosenSection],
        scale: KeyScale,
        song_type: SongType,
    ) -> TuneInputs<'a> {
        TuneInputs { choices, form, scale, song_type }
    }
}

impl TuneInputs<'_> {
    /// The melody method the song's tunes are written by.
    fn melody_method(&self) -> MelodyMethod {
        melody_method(self.choices.subgenre(), self.choices.composition())
    }

    /// The verse's structure: the person's, else drawn from the subgenre's, not AABB after a pre-chorus, since then
    /// the pre-chorus is the song's departure.
    fn verse_structure(
        &self,
        presets: &ChorusPresets,
        arrival: ChorusLeadIn,
        draws: &SeededPicks,
    ) -> PhraseStructure {
        if let Some(structure) = self.choices.composition().own(&VERSE_STRUCTURE) {
            return structure;
        }
        let may_follow = |structure: &PhraseStructure| {
            arrival == ChorusLeadIn::FromTheVerse || *structure != PhraseStructure::VerseAabb
        };
        let generator = &mut draws.from(DrawSource::VERSE_STRUCTURE);
        let drawn = presets.verse_structures.draw_among(may_follow, generator);
        drawn.copied().unwrap_or(PhraseStructure::VerseAbab)
    }

    /// The main tune set into a riff's gaps, unless the hook or the chorus was written by hand, which the wizard never
    /// moves.
    fn in_riffs_gaps(&self, tune: ChorusTune, riff: Option<&Riff>) -> ChorusTune {
        let composition = self.choices.composition();
        let by_hand = [TuneNode::Hook, TuneNode::Chorus]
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
        .map(|style| drawn_riff(style, &mut draws.from(DrawSource::RIFF)));
    let chorus =
        song_chorus_tune(song, loops, draws).map(|tune| song.in_riffs_gaps(tune, riff.as_ref()));
    let verse = song_verse_tune(song, chorus.as_ref(), loops, draws);
    let mut tunes = SongTunes { riff, chorus, verse, pre_chorus: None };
    tunes.pre_chorus = song_pre_chorus_tune(song, &tunes, loops, draws);
    tunes
}

/// The song's one chorus tune, over the chorus's chords for its eight bars, where its type has a chorus.
fn song_chorus_tune(
    song: &TuneInputs<'_>,
    loops: &Loops,
    draws: &SeededPicks,
) -> Option<ChorusTune> {
    let part = main_tune_part(song.song_type)?;
    let chords = chords_of(part, main_tune_bars(song.song_type), None, loops);
    let frame = MainTuneInputs {
        subgenre: song.choices.subgenre(),
        composition: song.choices.composition(),
        song_type: song.song_type,
        scale: song.scale,
        chords: &chords,
        arrival: arrival_of(song.form),
        sustained_notes: song.choices.contrast_strengths().sustained_notes,
    };
    written_chorus_tune(&frame, draws)
}

/// The song's verse tune, written against its chorus tune, where the song has a chorus apart from its verse, over the
/// verse's chords as they lead into what follows it. After a pre-chorus, the verse's structure is one with no departure
/// of its own: not AABB.
fn song_verse_tune(
    song: &TuneInputs<'_>,
    chorus: Option<&ChorusTune>,
    loops: &Loops,
    draws: &SeededPicks,
) -> Option<VerseTune> {
    let chorus = chorus.filter(|tune| tune.plan.is_four_line_chorus())?;
    let presets = song.choices.subgenre().by_type.chorus.as_ref()?;
    let composition = song.choices.composition();
    let arrival = arrival_of(song.form);
    let mut generator = draws.for_take(DrawSource::VERSE_TUNE, composition.take(TuneNode::Verse));
    let writer = song.melody_method().writer(song.scale, &mut generator);
    let chords =
        chords_of(SectionKind::Verse, CHORUS_TUNE_BARS, Some(arrival.after_verse()), loops);
    let frame = VerseInputs {
        writer: writer.as_ref(),
        chords: &chords,
        structure: song.verse_structure(presets, arrival, draws),
        verse_link: composition.own(&VERSE_LINK).unwrap_or(presets.verse_link),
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
    let style = song.choices.subgenre().by_type.chorus.as_ref()?.pre_chorus_tune?;
    let (Some(verse), Some(chorus)) = (tunes.verse.as_ref(), tunes.chorus.as_ref()) else {
        return None;
    };
    if arrival_of(song.form) != ChorusLeadIn::AfterPreChorus {
        return None;
    }
    let composition = song.choices.composition();
    let mut generator =
        draws.for_take(DrawSource::PRE_CHORUS_TUNE, composition.take(TuneNode::PreChorus));
    let writer = song.melody_method().writer(song.scale, &mut generator);
    let chords =
        chords_of(SectionKind::PreChorus, PRE_CHORUS_BARS, Some(SectionKind::Chorus), loops);
    let frame = PreChorusInputs {
        writer: writer.as_ref(),
        chords: &chords,
        verse,
        chorus,
        riff: tunes.riff.as_ref(),
    };
    let structure_draws = &mut draws.from(DrawSource::PRE_CHORUS_STRUCTURE);
    let mut choices = frame.drawn_choices(style, song.song_type, structure_draws);
    choices.structure = composition.own(&PRE_CHORUS_STRUCTURE).unwrap_or(choices.structure);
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
