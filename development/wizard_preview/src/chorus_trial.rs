// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A trial set for choosing how a chorus's tune is written, by ear (WIZ-60.27): one song of a subgenre whose scenes
//! are each an eight-bar chorus over the same chords, written by one of the competing methods on one of three seeds,
//! or by the wizard's own writer as the control. The band is cut down so that the tune is heard: the drums, the bass,
//! and the CHORDS guide track unmuted as one held chord. The scenes stand in a shuffled order, and which is which is
//! written to a key outside the set, so that the choruses are heard unlabeled.

use std::path::Path;

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::TuneNote;
use llamatron_names::characters::NEWLINE;
use llamatron_names::file_format::TrackSetting;
use llamatron_names::fill;
use llamatron_strings::named;
use llamatron_strings::song_wizard::MSG_WIZARD_CHORDS_TRACK;
use llamatron_tracker::document::Document;
use llamatron_wizard::band::Job;
use llamatron_wizard::chart::{Chart, Choices, Part, Section};
use llamatron_wizard::chorus_methods::METHODS;
use llamatron_wizard::draws::{Draws, Source};
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::grid::Grid;
use llamatron_wizard::main_idea::choose_main_idea;
use llamatron_wizard::melody::{tune_of, SectionPlan, TuneContext};
use llamatron_wizard::returns::VerseReturns;
use llamatron_wizard::solo::{SoloSetting, SoloStyle};
use llamatron_wizard::subgenre::Subgenre;
use llamatron_wizard::writing::write_song;

use crate::names::{
    CHORUS_TRIAL_FILE, CHORUS_TRIAL_KEY, CHORUS_TRIAL_KEY_FOLDER, CHORUS_TRIAL_SONG,
    CONTROL_KEY_LINE, GUIDE_LOUDNESS, GUIDE_OCTAVE_DOWN, METHOD_KEY_LINE, PREVIEW_FOLDER,
    SHUFFLE_SEED, TRIAL_SEEDS, TRIAL_SUBGENRE, WROTE,
};

/// The bars of each trial chorus, and the bars of the hook the control writer chooses over.
const CHORUS_BARS: usize = 8;
const HOOK_BARS: usize = 2;

/// One chorus to be heard, and what made it, for the key.
struct Trial {
    tune: Vec<TuneNote>,
    made_by: String,
}

/// Write the trial set and its key, and say where each went.
pub(crate) fn write_chorus_trial(subgenre_name: Option<&str>) -> Result<(), String> {
    let presets = subgenre_named(subgenre_name.unwrap_or(TRIAL_SUBGENRE))?;
    let mut chart = Chart::write(&Choices::new(presets, TRIAL_SEEDS[0]));
    let chorus = first_chorus(&chart)?;
    let chords = eight_bars_of(&chorus);
    let mut trials = trials(&chords);
    MersenneTwister::new(Seed::Whole(SHUFFLE_SEED)).shuffle(&mut trials);
    let mut base = chorus;
    base.chords = chords;
    base.plays = bass_alone(&chart);
    chart.sections = trials
        .iter()
        .enumerate()
        .map(|(place, trial)| trial_section(&base, place, trial))
        .collect();
    let set = write_song(
        &Setlist::empty().map_err(|problem| problem.message)?,
        &chart,
        CHORUS_TRIAL_SONG,
    )?;
    save(with_guide_heard(set), &trials)
}

fn subgenre_named(name: &str) -> Result<&'static Subgenre, String> {
    SUBGENRES
        .iter()
        .find(|presets| presets.name == name)
        .copied()
        .ok_or_else(|| name.to_string())
}

fn first_chorus(chart: &Chart) -> Result<Section, String> {
    chart
        .sections
        .iter()
        .find(|section| section.part == Part::Chorus)
        .cloned()
        .ok_or_else(|| TRIAL_SUBGENRE.to_string())
}

/// The chorus's chords, repeated to fill the trial's eight bars.
fn eight_bars_of(chorus: &Section) -> Vec<Numeral> {
    chorus
        .chords
        .iter()
        .cycle()
        .take(CHORUS_BARS)
        .copied()
        .collect()
}

/// Each method's chorus on each seed, then the wizard's own writer's on each seed.
fn trials(chords: &[Numeral]) -> Vec<Trial> {
    let mut trials = Vec::new();
    for method in METHODS {
        for seed in TRIAL_SEEDS {
            let mut generator = Draws::new(seed).from(Source::ChorusTune);
            let made_by = named(
                METHOD_KEY_LINE,
                &[
                    (fill::NAME, format!("{method:?}").into()),
                    (fill::NUMBER, seed.into()),
                ],
            );
            trials.push(Trial {
                tune: method.chorus(chords, &mut generator),
                made_by,
            });
        }
    }
    trials.extend(TRIAL_SEEDS.iter().map(|seed| control_trial(*seed, chords)));
    trials
}

/// The wizard's own chorus: its scored hook over the first chords, then its answer, as it writes today.
fn control_trial(seed: i64, chords: &[Numeral]) -> Trial {
    let draws = Draws::new(seed);
    let main_idea = choose_main_idea(&chords[..HOOK_BARS], &draws);
    let plan = SectionPlan {
        returns: VerseReturns::default(),
        solo: SoloSetting {
            style: SoloStyle::Rock,
            grid: Grid::Eighths,
            scale: KeyScale::Major,
        },
    };
    let context = TuneContext {
        main_idea: &main_idea,
        draws: &draws,
        chorus: None,
        verse: None,
        pre_chorus: None,
        plan: &plan,
    };
    let first_chorus = 1;
    Trial {
        tune: tune_of(Part::Chorus, first_chorus, chords, &context),
        made_by: named(CONTROL_KEY_LINE, &[(fill::NUMBER, seed.into())]),
    }
}

/// Whether each player plays: the bass alone, so that the tune is heard over the drums, the bass and the guide.
fn bass_alone(chart: &Chart) -> Vec<Option<bool>> {
    chart
        .band
        .iter()
        .map(|member| Some(member.style.job == Job::Bass))
        .collect()
}

/// The base chorus, its chords and players set, stating the trial's tune.
fn trial_section(base: &Section, place: usize, trial: &Trial) -> Section {
    let mut section = base.clone();
    section.number = place as i64 + 1;
    section.tune = trial.tune.clone();
    section
}

/// The set with the guide track unmuted, so that its chords are heard as one held chord, an octave down and softer,
/// under the tune and out of its register.
fn with_guide_heard(mut set: Setlist) -> Setlist {
    if let Some(song) = set.song_mut(CHORUS_TRIAL_SONG) {
        let guide = MSG_WIZARD_CHORDS_TRACK;
        song.set_track_written(guide, TrackSetting::MUTE, Some(Data::Bool(false)));
        song.set_track_written(
            guide,
            TrackSetting::TRANSPOSE,
            Some(Data::whole(GUIDE_OCTAVE_DOWN)),
        );
        song.set_track_written(
            guide,
            TrackSetting::VELOCITY,
            Some(Data::whole(GUIDE_LOUDNESS)),
        );
    }
    set
}

/// Save the set among the previews and the key among the demos.
fn save(set: Setlist, trials: &[Trial]) -> Result<(), String> {
    let path = Path::new(PREVIEW_FOLDER).join(CHORUS_TRIAL_FILE);
    let mut document = Document::new(set, None);
    document.save_as(&path)?;
    println!(
        "{}",
        named(WROTE, &[(fill::PATH, path.display().to_string().into())])
    );
    let key: Vec<String> = trials
        .iter()
        .enumerate()
        .map(|(place, trial)| format!("{} {}", place + 1, trial.made_by))
        .collect();
    std::fs::create_dir_all(CHORUS_TRIAL_KEY_FOLDER).map_err(|problem| problem.to_string())?;
    std::fs::write(CHORUS_TRIAL_KEY, key.join(&NEWLINE.to_string()))
        .map_err(|problem| problem.to_string())?;
    println!("{}", named(WROTE, &[(fill::PATH, CHORUS_TRIAL_KEY.into())]));
    Ok(())
}
