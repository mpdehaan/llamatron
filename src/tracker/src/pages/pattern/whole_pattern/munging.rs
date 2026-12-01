// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Munging a pattern: rearranging, copying, clearing and reshaping its steps, each choice of the Munge picker.

use std::cell::RefCell;

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::schema::tables::limits::{MAX_STEPS, MIN_STEPS};
use llamatron_names::midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_names::{file_format, fill};
use llamatron_strings::{errors, labels, messages, named};

use super::reconfiguring::other_pattern_names;
use super::{
    ask_text, change_pattern, Place, DOUBLED, FEWEST_CHORDS_TO_LEAD, FEWEST_STEPS, FIRST_ROLL,
    SPLIT_NAMES_SHOWN, SPLIT_STEPS,
};
use crate::dialogs::grouped_choice::{Group, GroupedChoiceDialog};
use crate::dialogs::{typed_integer, ChoiceDialog, MessageDialog, Pick};
use crate::ui::app::App;

thread_local! {
    /// The program's own random stream, which the munges that edit a pattern at random draw from, no seed applying.
    static RANDOM: RefCell<MersenneTwister> = RefCell::new(MersenneTwister::unseeded());
}

/// The Munge dialog's choices, each its place in MSG_MUNGE_CHOICES.
mod munge {
    pub(super) const REVERSE_AFTER: usize = 0;
    pub(super) const REVERSE_BEFORE: usize = 1;
    pub(super) const REVERSE: usize = 2;
    pub(super) const PIVOT: usize = 3;
    pub(super) const RANDOMIZE: usize = 4;
    pub(super) const COPY_BEFORE_TO_END: usize = 5;
    pub(super) const COPY_AFTER_TO_END: usize = 6;
    pub(super) const COPY_BEFORE_TO_START: usize = 7;
    pub(super) const COPY_AFTER_TO_START: usize = 8;
    pub(super) const RANDOMIZE_AFTER: usize = 9;
    pub(super) const RANDOMIZE_BEFORE: usize = 10;
    pub(super) const CLEAR_ALL_BUT_PITCH: usize = 11;
    pub(super) const CLEAR_STATEMENTS: usize = 12;
    pub(super) const ROLL_LEFT: usize = 13;
    pub(super) const ROLL_RIGHT: usize = 14;
    pub(super) const CLEAR_CHORDS: usize = 15;
    pub(super) const MIRROR: usize = 16;
    pub(super) const INTERLEAVE: usize = 17;
    pub(super) const SMOOTH_CCS: usize = 18;
    pub(super) const SMOOTH_VELOCITY: usize = 19;
    pub(super) const SPLICE: usize = 20;
    pub(super) const SPLICE_BEFORE: usize = 21;
    pub(super) const SPLIT: usize = 22;
    pub(super) const SPLICE_AT_CURSOR: usize = 23;
    pub(super) const ROLL_LEFT_AT_CURSOR: usize = 24;
    pub(super) const ROLL_RIGHT_AT_CURSOR: usize = 25;
    pub(super) const JOIN_NOTES: usize = 26;
    pub(super) const DIVIDE_NOTES: usize = 27;
    pub(super) const RANDOMIZE_RHYTHM: usize = 28;
    pub(super) const RANDOMIZE_PITCHES: usize = 29;
    pub(super) const REVERSE_PITCHES: usize = 30;
    pub(super) const CLEAR_EVERY: usize = 31;
    pub(super) const CROP: usize = 32;
    pub(super) const HUMANIZE_VELOCITY: usize = 33;
    pub(super) const INVERT_MELODY: usize = 34;
    pub(super) const VOICE_LEADING: usize = 35;
    pub(super) const VOICE_LEADING_OCTAVES: usize = 36;
}

/// The heading each munge is listed under.
fn munge_groups_unsorted() -> Vec<(&'static str, Vec<usize>)> {
    use labels::MungeGroup;
    use munge::{
        CLEAR_ALL_BUT_PITCH, CLEAR_CHORDS, CLEAR_EVERY, CLEAR_STATEMENTS, COPY_AFTER_TO_END,
        COPY_AFTER_TO_START, COPY_BEFORE_TO_END, COPY_BEFORE_TO_START, CROP, DIVIDE_NOTES,
        HUMANIZE_VELOCITY, INTERLEAVE, INVERT_MELODY, JOIN_NOTES, MIRROR, PIVOT, RANDOMIZE,
        RANDOMIZE_AFTER, RANDOMIZE_BEFORE, RANDOMIZE_PITCHES, RANDOMIZE_RHYTHM, REVERSE,
        REVERSE_AFTER, REVERSE_BEFORE, REVERSE_PITCHES, ROLL_LEFT, ROLL_LEFT_AT_CURSOR, ROLL_RIGHT,
        ROLL_RIGHT_AT_CURSOR, SMOOTH_CCS, SMOOTH_VELOCITY, SPLICE, SPLICE_AT_CURSOR, SPLICE_BEFORE,
        SPLIT, VOICE_LEADING, VOICE_LEADING_OCTAVES,
    };
    vec![
        (
            MungeGroup::CLEAR,
            vec![
                CLEAR_ALL_BUT_PITCH,
                CLEAR_CHORDS,
                CLEAR_STATEMENTS,
                CLEAR_EVERY,
                CROP,
            ],
        ),
        (
            MungeGroup::COPY,
            vec![
                COPY_BEFORE_TO_END,
                COPY_AFTER_TO_END,
                COPY_BEFORE_TO_START,
                COPY_AFTER_TO_START,
                MIRROR,
            ],
        ),
        (
            MungeGroup::OTHER_PATTERNS,
            vec![INTERLEAVE, SPLICE, SPLICE_BEFORE, SPLICE_AT_CURSOR, SPLIT],
        ),
        (
            MungeGroup::PITCH,
            vec![
                REVERSE_PITCHES,
                RANDOMIZE_PITCHES,
                INVERT_MELODY,
                VOICE_LEADING,
                VOICE_LEADING_OCTAVES,
            ],
        ),
        (
            MungeGroup::REORDER,
            vec![
                REVERSE_AFTER,
                REVERSE_BEFORE,
                REVERSE,
                PIVOT,
                RANDOMIZE,
                RANDOMIZE_AFTER,
                RANDOMIZE_BEFORE,
            ],
        ),
        (
            MungeGroup::RHYTHM,
            vec![JOIN_NOTES, DIVIDE_NOTES, RANDOMIZE_RHYTHM],
        ),
        (
            MungeGroup::ROLL,
            vec![
                ROLL_LEFT,
                ROLL_RIGHT,
                ROLL_LEFT_AT_CURSOR,
                ROLL_RIGHT_AT_CURSOR,
            ],
        ),
        (
            MungeGroup::VELOCITY_AND_CCS,
            vec![HUMANIZE_VELOCITY, SMOOTH_VELOCITY, SMOOTH_CCS],
        ),
    ]
}

/// The munge dialog's headings sorted by name, each with its choices sorted by name, ignoring case.
fn munge_groups() -> Vec<(&'static str, Vec<usize>)> {
    let mut groups = munge_groups_unsorted();
    groups.sort_by_key(|(heading, _)| *heading);
    for (_, choices) in groups.iter_mut() {
        choices.sort_by_key(|choice| labels::MSG_MUNGE_CHOICES[*choice].to_lowercase());
    }
    groups
}

/// Change a pattern through a munge that refuses as the model does.
fn munged(
    app: &mut App,
    name: &str,
    change: impl FnOnce(&mut Pattern) -> Result<(), llamatron_model::schema::checking::InvalidValue>,
) {
    change_pattern(app, name, |pattern| {
        change(pattern).map_err(|problem| problem.message)
    });
}

/// Change a pattern by a munge that cannot fail.
fn munged_by(app: &mut App, name: &str, change: impl FnOnce(&mut Pattern)) {
    munged(app, name, |pattern| {
        change(pattern);
        Ok(())
    });
}

/// M: offer the ways of rearranging, copying and clearing the steps, under headings that open and close, and do the
/// chosen one.
pub fn munge(app: &mut App, place: &Place) {
    let mut groups = Vec::new();
    for (heading, choices) in munge_groups() {
        groups.push(Group {
            heading: heading.to_string(),
            picks: choices.iter().map(|choice| munge_pick(*choice)).collect(),
        });
    }
    let place = place.clone();
    let opened = app.session.open_munge_groups.clone();
    app.show_dialog(Box::new(GroupedChoiceDialog::new(
        messages::MSG_MUNGE_TITLE,
        groups,
        opened,
        move |app: &mut App, choice: &usize| munge_as(app, &place, *choice),
    )));
}

/// The Munge dialog's row for one way of changing a pattern, which is known by its place among the ways.
fn munge_pick(choice: usize) -> Pick<usize> {
    Pick::of(labels::MSG_MUNGE_CHOICES[choice], choice)
}

/// Whether a pattern of so many steps would hold more than a pattern may, saying so on the status line where it would.
fn grown_too_long(app: &mut App, steps: usize) -> bool {
    if steps > MAX_STEPS as usize {
        app.refuse(&named(
            errors::ERR_MUNGE_TOO_MANY_STEPS,
            &[(fill::STEPS, steps.into()), (fill::MOST, MAX_STEPS.into())],
        ));
    }
    steps > MAX_STEPS as usize
}

/// Draw from the program's own random stream.
fn at_random<T>(draw: impl FnOnce(&mut MersenneTwister) -> T) -> T {
    RANDOM.with(|random| draw(&mut random.borrow_mut()))
}

/// Do one of the munge dialog's choices. A rearranging leaves the cursor on its step, so that choosing the same way again
/// undoes it.
fn munge_as(app: &mut App, place: &Place, choice: usize) {
    use munge::{
        CLEAR_ALL_BUT_PITCH, CLEAR_CHORDS, CLEAR_EVERY, CLEAR_STATEMENTS, COPY_AFTER_TO_END,
        COPY_AFTER_TO_START, COPY_BEFORE_TO_END, COPY_BEFORE_TO_START, CROP, DIVIDE_NOTES,
        HUMANIZE_VELOCITY, INTERLEAVE, INVERT_MELODY, JOIN_NOTES, MIRROR, PIVOT, RANDOMIZE,
        RANDOMIZE_AFTER, RANDOMIZE_BEFORE, RANDOMIZE_PITCHES, RANDOMIZE_RHYTHM, REVERSE,
        REVERSE_AFTER, REVERSE_BEFORE, ROLL_LEFT, ROLL_LEFT_AT_CURSOR, ROLL_RIGHT,
        ROLL_RIGHT_AT_CURSOR, SMOOTH_CCS, SMOOTH_VELOCITY, SPLICE, SPLICE_AT_CURSOR, SPLICE_BEFORE,
        SPLIT, VOICE_LEADING, VOICE_LEADING_OCTAVES,
    };
    let (name, step, steps) = (place.name.as_str(), place.step, place.steps);
    let last = steps.saturating_sub(1);
    match choice {
        REVERSE_AFTER if step >= last => app.refuse(errors::ERR_NOTHING_AFTER),
        REVERSE_AFTER => munged(app, name, |pattern| pattern.reverse_after(step)),
        REVERSE_BEFORE if step == 0 => app.refuse(errors::ERR_NOTHING_BEFORE),
        REVERSE_BEFORE => munged(app, name, |pattern| pattern.reverse_before(step)),
        REVERSE if steps < FEWEST_STEPS => app.refuse(errors::ERR_ONE_STEP),
        REVERSE => munged(app, name, Pattern::reverse),
        PIVOT if steps < FEWEST_STEPS => app.refuse(errors::ERR_NOTHING_TO_PIVOT),
        PIVOT => {
            let mut moved = step;
            munged(app, name, |pattern| {
                pattern.pivot_around(step).map(|to| moved = to)
            });
            app.cursor_to(&moved.to_string());
        }
        RANDOMIZE | RANDOMIZE_AFTER | RANDOMIZE_BEFORE if steps < FEWEST_STEPS => {
            app.refuse(errors::ERR_ONE_STEP);
        }
        RANDOMIZE => munged(app, name, |pattern| {
            at_random(|random| pattern.shuffle(random))
        }),
        RANDOMIZE_AFTER => munged(app, name, |pattern| {
            at_random(|random| pattern.shuffle_from(step, random))
        }),
        RANDOMIZE_BEFORE => munged(app, name, |pattern| {
            at_random(|random| pattern.shuffle_through(step, random))
        }),
        COPY_BEFORE_TO_END | COPY_AFTER_TO_END | COPY_BEFORE_TO_START | COPY_AFTER_TO_START => {
            copy_steps(app, place, choice);
        }
        INVERT_MELODY => invert_melody(app, place),
        VOICE_LEADING | VOICE_LEADING_OCTAVES => lead_voices(app, place, choice),
        DIVIDE_NOTES => {
            let covering = app
                .document
                .get_setlist()
                .get_pattern(name)
                .map(|pattern| crate::music::patterns::covering_notes(pattern, place.step_size))
                .unwrap_or_default();
            munged_by(app, name, |pattern| pattern.divide_long_notes(&covering));
        }
        CROP if step >= last => app.refuse(errors::ERR_NOTHING_TO_CROP),
        CROP => munged(app, name, |pattern| pattern.set_steps(step as i128 + 1)),
        CLEAR_EVERY => {
            let asked = NumberAsked {
                title: messages::MSG_CLEAR_EVERY_PROMPT,
                low: MIN_STEPS,
                high: steps as i64,
            };
            ask_number(app, name, asked, |pattern, every| {
                pattern.clear_every(every)
            });
        }
        HUMANIZE_VELOCITY => {
            let asked = NumberAsked {
                title: messages::MSG_HUMANIZE_PROMPT,
                low: MIN_VELOCITY,
                high: MAX_VELOCITY,
            };
            ask_number(app, name, asked, |pattern, most| {
                at_random(|random| pattern.humanize_velocity(most, random));
                Ok(())
            });
        }
        ROLL_LEFT_AT_CURSOR if step == 0 => app.refuse(errors::ERR_NOTHING_BEFORE),
        ROLL_LEFT_AT_CURSOR => munged(app, name, |pattern| pattern.roll_through(step)),
        ROLL_RIGHT_AT_CURSOR if step >= last => app.refuse(errors::ERR_NOTHING_AFTER),
        ROLL_RIGHT_AT_CURSOR => munged(app, name, |pattern| pattern.roll_from(step)),
        ROLL_LEFT | ROLL_RIGHT => ask_roll(app, place, choice == ROLL_LEFT),
        MIRROR if grown_too_long(app, steps * DOUBLED) => {}
        MIRROR => munged(app, name, Pattern::mirror),
        SPLIT => ask_split(app, place),
        INTERLEAVE | SPLICE | SPLICE_BEFORE | SPLICE_AT_CURSOR => {
            pick_other_pattern(app, place, choice);
        }
        CLEAR_ALL_BUT_PITCH => munged_by(app, name, Pattern::clear_all_but_pitch),
        CLEAR_STATEMENTS => munged_by(app, name, Pattern::clear_statements),
        CLEAR_CHORDS => munged_by(app, name, Pattern::clear_chords),
        SMOOTH_CCS => munged_by(app, name, Pattern::smooth_ccs),
        SMOOTH_VELOCITY => munged_by(app, name, Pattern::smooth_velocity),
        JOIN_NOTES => munged_by(app, name, Pattern::join_repeated_notes),
        RANDOMIZE_RHYTHM => munged(app, name, |pattern| {
            at_random(|random| pattern.randomize_rhythm(random))
        }),
        RANDOMIZE_PITCHES => munged_by(app, name, |pattern| {
            at_random(|random| pattern.randomize_pitches(random));
        }),
        _ => munged_by(app, name, Pattern::reverse_pitches),
    }
}

/// Copy the cursor's step with the steps before it, or with the steps after it, to the end of the pattern or before its
/// start, unless the pattern would hold too many steps; after a copy before the start the cursor stays on its note.
fn copy_steps(app: &mut App, place: &Place, choice: usize) {
    use munge::{COPY_AFTER_TO_START, COPY_BEFORE_TO_END, COPY_BEFORE_TO_START};
    let (first, last) = if matches!(choice, COPY_BEFORE_TO_END | COPY_BEFORE_TO_START) {
        (0, place.step)
    } else {
        (place.step, place.steps - 1)
    };
    let copied = last - first + 1;
    if grown_too_long(app, place.steps + copied) {
        return;
    }
    let to_start = matches!(choice, COPY_BEFORE_TO_START | COPY_AFTER_TO_START);
    munged(app, &place.name, |pattern| {
        if to_start {
            pattern.repeat_at_start(first, last)
        } else {
            pattern.repeat_at_end(first, last)
        }
    });
    if to_start {
        app.cursor_to(&(place.step + copied).to_string());
    }
}

/// Choose another pattern and take its steps into this one, the other left as it is: spliced after the last step, before
/// the first or before the cursor's step, or interleaved, one after each step, which makes this one twice as long. The
/// cursor stays on its note.
fn pick_other_pattern(app: &mut App, place: &Place, choice: usize) {
    use munge::{INTERLEAVE, SPLICE, SPLICE_BEFORE};
    let others = other_pattern_names(app, &place.name);
    if others.is_empty() {
        app.refuse(errors::ERR_NO_OTHER_PATTERNS);
        return;
    }
    let title = match choice {
        INTERLEAVE => messages::MSG_INTERLEAVE_CHOICE_TITLE,
        SPLICE => messages::MSG_SPLICE_CHOICE_TITLE,
        SPLICE_BEFORE => messages::MSG_SPLICE_BEFORE_CHOICE_TITLE,
        _ => messages::MSG_SPLICE_AT_CURSOR_CHOICE_TITLE,
    };
    let place = place.clone();
    let first = 0;
    let picks = Pick::names(&others);
    let dialog =
        ChoiceDialog::running(title, picks, first, move |app: &mut App, other: &String| {
            let Some(other) = app.document.get_setlist().get_pattern(other).cloned() else {
                return;
            };
            let added = if choice == INTERLEAVE {
                place.steps
            } else {
                other.get_steps() as usize
            };
            if other.is_drum() != place.drum {
                app.refuse(errors::ERR_INTERLEAVE_DRUM_MISMATCH);
                return;
            }
            if grown_too_long(app, place.steps + added) {
                return;
            }
            if choice == INTERLEAVE {
                munged(app, &place.name, |pattern| pattern.interleave(&other));
                app.cursor_to(&(place.step * DOUBLED).to_string());
                return;
            }
            // Steps put before the cursor's step move it along, and the cursor stays on its note.
            let at = match choice {
                SPLICE => None,
                SPLICE_BEFORE => Some(0),
                _ => Some(place.step),
            };
            munged(app, &place.name, |pattern| pattern.splice(&other, at));
            if at.is_some() {
                app.cursor_to(&(place.step + added).to_string());
            }
        });
    app.show_dialog(Box::new(dialog));
}

/// Ask how many steps each new pattern has, make new patterns of the pattern's steps, so many each, and say which were
/// made; the pattern itself is left as it is.
fn ask_split(app: &mut App, place: &Place) {
    if llamatron_model::objects::instrument_previews::is_preview(&place.name) {
        // An instrument's preview pattern makes no patterns of the set's.
        app.refuse(errors::ERR_PREVIEW_KEEPS_ITS_NAME);
        return;
    }
    let most = place.steps.saturating_sub(1);
    if most < FIRST_ROLL {
        app.refuse(errors::ERR_ONE_STEP);
        return;
    }
    let name = place.name.clone();
    ask_text(
        app,
        messages::MSG_SPLIT_PROMPT,
        &SPLIT_STEPS.min(most).to_string(),
        move |app, text| {
            let Some(steps) = typed_integer(app, text) else {
                return;
            };
            if !(FIRST_ROLL as i64..=most as i64).contains(&steps) {
                app.refuse(&named(
                    errors::ERR_SPLIT_OUT_OF_RANGE,
                    &[(fill::LOW, FIRST_ROLL.into()), (fill::HIGH, most.into())],
                ));
                return;
            }
            let made = match app.document.split_pattern(&name, steps as usize) {
                Ok(made) => made,
                Err(problem) => return app.refuse(&problem),
            };
            let shown = llamatron_model::schema::checking::listed(
                &made[..made.len().min(SPLIT_NAMES_SHOWN)],
            );
            let said = if made.len() > SPLIT_NAMES_SHOWN {
                named(
                    messages::MSG_SPLIT_CREATED_MANY,
                    &[
                        (fill::COUNT, made.len().into()),
                        (fill::NAMES, shown.as_str().into()),
                        (fill::MORE, (made.len() - SPLIT_NAMES_SHOWN).into()),
                    ],
                )
            } else {
                named(
                    messages::MSG_SPLIT_CREATED,
                    &[
                        (fill::COUNT, made.len().into()),
                        (fill::NAMES, shown.as_str().into()),
                    ],
                )
            };
            app.show_dialog(Box::new(MessageDialog::new(
                messages::MSG_SPLIT_TITLE,
                vec![said],
            )));
        },
    );
}

/// Mirror the pattern's notes around the note on the cursor's step, by the degrees of the scale the pattern plays under,
/// or of the scale length it was written for.
fn invert_melody(app: &mut App, place: &Place) {
    let written = app
        .document
        .get_setlist()
        .get_pattern(&place.name)
        .and_then(|pattern| pattern.get_written(file_format::PatternSetting::SCALE_LENGTH))
        .and_then(Data::as_i64);
    let Some(size) = place.scale_size.or(written) else {
        app.refuse(errors::ERR_MUNGE_NO_SCALE);
        return;
    };
    let (step, octave) = (place.step, place.default_octave);
    munged(app, &place.name, |pattern| {
        pattern.invert_melody(step, size, octave)
    });
}

/// Write the inversions that move each chord the least from the chord before, measured in the scale the pattern plays
/// under.
fn lead_voices(app: &mut App, place: &Place, choice: usize) {
    if place.scale_size.is_none() {
        app.refuse(errors::ERR_MUNGE_NO_SCALE);
        return;
    }
    let chords = app
        .document
        .get_setlist()
        .get_pattern(&place.name)
        .map_or(0, |pattern| {
            (0..place.steps)
                .filter(|step| {
                    crate::music::patterns::value(pattern, file_format::Row::DEGREE, *step)
                        .is_some()
                        && crate::music::patterns::value(pattern, file_format::Row::CHORD, *step)
                            .is_some()
                })
                .count()
        });
    if chords < FEWEST_CHORDS_TO_LEAD {
        app.refuse(errors::ERR_VOICE_LEADING_NEEDS_CHORDS);
        return;
    }
    let setlist = app.document.get_setlist();
    let Some(scale) =
        crate::music::patterns::scales_of_pattern(setlist, app.document.song(), &place.name)
            .first()
            .and_then(|name| {
                let held = setlist.get_named_scale(name)?;
                crate::music::chord_text::ChordScale::new(
                    &crate::music::patterns::scale_root(setlist, name),
                    held.get_kind().as_str()?,
                )
            })
    else {
        return;
    };
    let (octave, octaves) = (place.default_octave, choice == munge::VOICE_LEADING_OCTAVES);
    munged(app, &place.name, |pattern| {
        crate::music::voice_leading::apply_voice_leading(pattern, &scale, octave, octaves)
    });
}

/// A whole number a munge asks for: the question's title, and the lowest and the highest number it takes.
#[derive(Clone, Copy)]
struct NumberAsked {
    title: &'static str,
    low: i64,
    high: i64,
}

/// Ask for a whole number within limits and munge the pattern with it, saying on the status line why a number or the munge
/// was refused.
fn ask_number(
    app: &mut App,
    name: &str,
    asked: NumberAsked,
    way: impl Fn(&mut Pattern, i64) -> Result<(), llamatron_model::schema::checking::InvalidValue>
        + 'static,
) {
    let NumberAsked { title, low, high } = asked;
    let name = name.to_string();
    ask_text(app, title, "", move |app, text| {
        let Some(number) = typed_integer(app, text) else {
            return;
        };
        if !(low..=high).contains(&number) {
            app.refuse(&named(
                errors::ERR_MUNGE_NUMBER_OUT_OF_RANGE,
                &[(fill::LOW, low.into()), (fill::HIGH, high.into())],
            ));
            return;
        }
        munged(app, &name, |pattern| way(pattern, number));
    });
}

/// Ask how many steps to turn the pattern, and turn it: a step pushed off one end comes in at the other.
fn ask_roll(app: &mut App, place: &Place, left: bool) {
    let (name, steps) = (place.name.clone(), place.steps);
    let title = if left {
        messages::MSG_ROLL_LEFT_PROMPT
    } else {
        messages::MSG_ROLL_RIGHT_PROMPT
    };
    ask_text(app, title, "", move |app, text| {
        let Some(count) = typed_integer(app, text) else {
            return;
        };
        if !(FIRST_ROLL as i64..=steps as i64).contains(&count) {
            app.refuse(&named(
                errors::ERR_ROLL_OUT_OF_RANGE,
                &[(fill::LOW, FIRST_ROLL.into()), (fill::HIGH, steps.into())],
            ));
            return;
        }
        let count = if left { count } else { -count };
        munged(app, &name, |pattern| pattern.roll(count));
    });
}
