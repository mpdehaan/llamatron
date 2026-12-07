// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A trial set for choosing how hooks are written by ear (WIZ-60.27): one song of a subgenre whose scenes are each a
//! chorus stating one hook twice over the chorus's first two chords, with the band. Most hooks are built toward the
//! rules with no score, every contour with two rhythm families; a few are chosen by the score as the wizard chooses
//! today. The scenes stand in a shuffled order, and which is which is written to a key outside the set, so that the
//! hooks are heard unlabeled.

use std::path::Path;

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::objects::setlist::Setlist;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::TuneNote;
use llamatron_names::characters::NEWLINE;
use llamatron_names::fill;
use llamatron_strings::named;
use llamatron_tracker::document::Document;
use llamatron_wizard::chart::{Chart, Choices, Part, Section};
use llamatron_wizard::draws::{Draws, Source};
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::main_idea::build::{build_hook, HookPlan, CONTOURS};
use llamatron_wizard::main_idea::rhythm::RHYTHM_FAMILIES;
use llamatron_wizard::main_idea::{choose_main_idea, MainIdea};
use llamatron_wizard::subgenre::{Subgenre, EIGHTHS_IN_A_BAR};
use llamatron_wizard::writing::write_song;

use crate::names::{
    BUILT_KEY_LINE, HOOK_TRIAL_FILE, HOOK_TRIAL_KEY, HOOK_TRIAL_KEY_FOLDER, HOOK_TRIAL_SEED,
    HOOK_TRIAL_SONG, PREVIEW_FOLDER, SCORED_KEY_LINE, SCORED_TRIALS, SHUFFLE_SEED, TRIAL_SUBGENRE,
    WROTE,
};

/// The bars a hook lasts, and the times it is stated in each trial scene.
const HOOK_BARS: usize = 2;
const STATEMENTS: usize = 2;
/// How many rhythm families each contour is built with.
const FAMILIES_A_CONTOUR: usize = 2;

/// One hook to be heard, and what made it, for the key.
struct Trial {
    idea: MainIdea,
    made_by: String,
}

/// Write the trial set and its key, and say where each went.
pub(crate) fn write_hook_trial(subgenre_name: Option<&str>) -> Result<(), String> {
    let presets = subgenre_named(subgenre_name.unwrap_or(TRIAL_SUBGENRE))?;
    let choices = Choices::new(presets, HOOK_TRIAL_SEED);
    let mut chart = Chart::write(&choices);
    let chorus = first_chorus(&chart)?;
    let chords: Vec<Numeral> = chorus.chords.iter().take(HOOK_BARS).copied().collect();
    let mut trials = trials(&chords);
    MersenneTwister::new(Seed::Whole(SHUFFLE_SEED)).shuffle(&mut trials);
    chart.sections = trials
        .iter()
        .enumerate()
        .map(|(place, trial)| trial_section(&chorus, &chords, place, trial))
        .collect();
    let set = write_song(
        &Setlist::empty().map_err(|problem| problem.message)?,
        &chart,
        HOOK_TRIAL_SONG,
    )?;
    save(set, &trials)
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

/// Every contour built with two rhythm families, then a few hooks chosen by the score from their own seeds.
fn trials(chords: &[Numeral]) -> Vec<Trial> {
    let mut generator = Draws::new(HOOK_TRIAL_SEED).from(Source::HookPitches);
    let mut trials: Vec<Trial> = CONTOURS
        .iter()
        .enumerate()
        .flat_map(|(place, contour)| {
            (0..FAMILIES_A_CONTOUR).map(move |turn| (place, turn, *contour))
        })
        .map(|(place, turn, contour)| {
            let family =
                RHYTHM_FAMILIES[(place * FAMILIES_A_CONTOUR + turn) % RHYTHM_FAMILIES.len()];
            built_trial(HookPlan { family, contour }, chords, &mut generator)
        })
        .collect();
    trials.extend((1..=SCORED_TRIALS).map(|seed| scored_trial(seed, chords)));
    trials
}

fn built_trial(plan: HookPlan, chords: &[Numeral], generator: &mut MersenneTwister) -> Trial {
    let made_by = named(
        BUILT_KEY_LINE,
        &[(
            fill::NAME,
            format!("{:?} {:?}", plan.contour, plan.family).into(),
        )],
    );
    Trial {
        idea: build_hook(plan, chords, generator),
        made_by,
    }
}

fn scored_trial(seed: i64, chords: &[Numeral]) -> Trial {
    Trial {
        idea: choose_main_idea(chords, &Draws::new(seed)),
        made_by: named(SCORED_KEY_LINE, &[(fill::NUMBER, seed.into())]),
    }
}

/// A chorus stating the trial's hook twice, over the hook's two chords twice.
fn trial_section(chorus: &Section, chords: &[Numeral], place: usize, trial: &Trial) -> Section {
    let mut section = chorus.clone();
    section.number = place as i64 + 1;
    section.chords = chords
        .iter()
        .cycle()
        .take(HOOK_BARS * STATEMENTS)
        .copied()
        .collect();
    section.tune = (0..STATEMENTS)
        .flat_map(|statement| {
            trial
                .idea
                .notes
                .iter()
                .map(move |note| moved(*note, statement))
        })
        .collect();
    section
}

fn moved(note: TuneNote, statement: usize) -> TuneNote {
    TuneNote {
        start: note.start + statement * HOOK_BARS * EIGHTHS_IN_A_BAR,
        ..note
    }
}

/// Save the set among the previews and the key among the demos.
fn save(set: Setlist, trials: &[Trial]) -> Result<(), String> {
    let path = Path::new(PREVIEW_FOLDER).join(HOOK_TRIAL_FILE);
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
    std::fs::create_dir_all(HOOK_TRIAL_KEY_FOLDER).map_err(|problem| problem.to_string())?;
    std::fs::write(HOOK_TRIAL_KEY, key.join(&NEWLINE.to_string()))
        .map_err(|problem| problem.to_string())?;
    println!("{}", named(WROTE, &[(fill::PATH, HOOK_TRIAL_KEY.into())]));
    Ok(())
}
