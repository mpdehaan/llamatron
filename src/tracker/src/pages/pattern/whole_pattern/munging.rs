// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Munge dialog and its edits, which rearrange, copy, clear and reshape a pattern's steps.

use std::cell::RefCell;

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument_previews::is_preview;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::schema::tables::limits::{MAX_STEPS, MIN_STEPS};
use llamatron_model::schema::validation::{listed, InvalidValue};
use llamatron_names::midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_names::{file_format, fill};
use llamatron_strings::{errors, labels, messages, named};

use super::reconfiguring::other_pattern_names;
use super::{
    ask_text, change_pattern, PatternTarget, DOUBLED, MAX_LISTED_SPLITS, MIN_CHORDS_TO_LEAD,
    MIN_ROLL, MIN_STEPS_TO_REORDER, SPLIT_STEPS,
};
use crate::dialogs::grouped_choice::{Group, GroupedChoiceDialog};
use crate::dialogs::{typed_integer, ChoiceDialog, MessageDialog, Pick};
use crate::music::chord_text::ChordScale;
use crate::music::patterns::{covering_notes, scale_root, scales_of_pattern};
use crate::music::voice_leading::apply_voice_leading;
use crate::page_core::app::App;

thread_local! {
    static RANDOM: RefCell<MersenneTwister> = RefCell::new(MersenneTwister::unseeded());
}

/// Indexes into MSG_MUNGE_CHOICES.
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

fn munge_groups_in_table_order() -> Vec<(&'static str, Vec<usize>)> {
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

fn munge_groups() -> Vec<(&'static str, Vec<usize>)> {
    let mut groups = munge_groups_in_table_order();
    groups.sort_by_key(|(heading, _)| *heading);
    for (_, choices) in groups.iter_mut() {
        choices.sort_by_key(|choice| labels::MSG_MUNGE_CHOICES[*choice].to_lowercase());
    }
    groups
}

fn munge_pattern(
    app: &mut App,
    name: &str,
    change: impl FnOnce(&mut Pattern) -> Result<(), InvalidValue>,
) {
    change_pattern(app, name, |pattern| {
        change(pattern).map_err(|problem| problem.message)
    });
}

fn munge_without_refusal(app: &mut App, name: &str, change: impl FnOnce(&mut Pattern)) {
    munge_pattern(app, name, |pattern| {
        change(pattern);
        Ok(())
    });
}

pub fn munge(app: &mut App, target: &PatternTarget) {
    let mut groups = Vec::new();
    for (heading, choices) in munge_groups() {
        groups.push(Group {
            heading: heading.to_string(),
            picks: choices.iter().map(|choice| munge_pick(*choice)).collect(),
        });
    }
    let target = target.clone();
    let opened = app.session.open_munge_groups.clone();
    app.show_dialog(Box::new(GroupedChoiceDialog::new(
        messages::MSG_MUNGE_TITLE,
        groups,
        opened,
        move |app: &mut App, choice: &usize| apply_munge(app, &target, *choice),
    )));
}

fn munge_pick(choice: usize) -> Pick<usize> {
    Pick::of(labels::MSG_MUNGE_CHOICES[choice], choice)
}

fn refuse_if_too_long(app: &mut App, steps: usize) -> bool {
    if steps > MAX_STEPS as usize {
        app.refuse(&named(
            errors::ERR_MUNGE_TOO_MANY_STEPS,
            &[(fill::STEPS, steps.into()), (fill::MOST, MAX_STEPS.into())],
        ));
    }
    steps > MAX_STEPS as usize
}

fn with_random<T>(draw: impl FnOnce(&mut MersenneTwister) -> T) -> T {
    RANDOM.with(|random| draw(&mut random.borrow_mut()))
}

fn apply_munge(app: &mut App, target: &PatternTarget, choice: usize) {
    use munge::{
        CLEAR_ALL_BUT_PITCH, CLEAR_CHORDS, CLEAR_EVERY, CLEAR_STATEMENTS, COPY_AFTER_TO_END,
        COPY_AFTER_TO_START, COPY_BEFORE_TO_END, COPY_BEFORE_TO_START, CROP, DIVIDE_NOTES,
        HUMANIZE_VELOCITY, INTERLEAVE, INVERT_MELODY, JOIN_NOTES, MIRROR, PIVOT, RANDOMIZE,
        RANDOMIZE_AFTER, RANDOMIZE_BEFORE, RANDOMIZE_PITCHES, RANDOMIZE_RHYTHM, REVERSE,
        REVERSE_AFTER, REVERSE_BEFORE, ROLL_LEFT, ROLL_LEFT_AT_CURSOR, ROLL_RIGHT,
        ROLL_RIGHT_AT_CURSOR, SMOOTH_CCS, SMOOTH_VELOCITY, SPLICE, SPLICE_AT_CURSOR, SPLICE_BEFORE,
        SPLIT, VOICE_LEADING, VOICE_LEADING_OCTAVES,
    };
    let (name, step, steps) = (target.name.as_str(), target.step, target.steps);
    let last = steps.saturating_sub(1);
    match choice {
        REVERSE_AFTER if step >= last => app.refuse(errors::ERR_NOTHING_AFTER),
        REVERSE_AFTER => munge_pattern(app, name, |pattern| pattern.reverse_after(step)),
        REVERSE_BEFORE if step == 0 => app.refuse(errors::ERR_NOTHING_BEFORE),
        REVERSE_BEFORE => munge_pattern(app, name, |pattern| pattern.reverse_before(step)),
        REVERSE if steps < MIN_STEPS_TO_REORDER => app.refuse(errors::ERR_ONE_STEP),
        REVERSE => munge_pattern(app, name, Pattern::reverse),
        PIVOT if steps < MIN_STEPS_TO_REORDER => app.refuse(errors::ERR_NOTHING_TO_PIVOT),
        PIVOT => {
            let mut moved = step;
            munge_pattern(app, name, |pattern| {
                pattern.pivot_around(step).map(|to| moved = to)
            });
            app.cursor_to(&moved.to_string());
        }
        RANDOMIZE | RANDOMIZE_AFTER | RANDOMIZE_BEFORE if steps < MIN_STEPS_TO_REORDER => {
            app.refuse(errors::ERR_ONE_STEP);
        }
        RANDOMIZE => munge_pattern(app, name, |pattern| {
            with_random(|random| pattern.shuffle(random))
        }),
        RANDOMIZE_AFTER => munge_pattern(app, name, |pattern| {
            with_random(|random| pattern.shuffle_from(step, random))
        }),
        RANDOMIZE_BEFORE => munge_pattern(app, name, |pattern| {
            with_random(|random| pattern.shuffle_through(step, random))
        }),
        COPY_BEFORE_TO_END | COPY_AFTER_TO_END | COPY_BEFORE_TO_START | COPY_AFTER_TO_START => {
            copy_steps(app, target, choice);
        }
        INVERT_MELODY => invert_melody(app, target),
        VOICE_LEADING | VOICE_LEADING_OCTAVES => lead_voices(app, target, choice),
        DIVIDE_NOTES => {
            let covering = app
                .document
                .setlist()
                .pattern(name)
                .map(|pattern| covering_notes(pattern, target.step_size))
                .unwrap_or_default();
            munge_without_refusal(app, name, |pattern| pattern.divide_long_notes(&covering));
        }
        CROP if step >= last => app.refuse(errors::ERR_NOTHING_TO_CROP),
        CROP => munge_pattern(app, name, |pattern| pattern.set_steps(step as i128 + 1)),
        CLEAR_EVERY => {
            let prompt = NumberPrompt {
                title: messages::MSG_CLEAR_EVERY_PROMPT,
                low: MIN_STEPS,
                high: steps as i64,
            };
            ask_number(app, name, prompt, |pattern, every| {
                pattern.clear_every(every)
            });
        }
        HUMANIZE_VELOCITY => {
            let prompt = NumberPrompt {
                title: messages::MSG_HUMANIZE_PROMPT,
                low: MIN_VELOCITY,
                high: MAX_VELOCITY,
            };
            ask_number(app, name, prompt, |pattern, most| {
                with_random(|random| pattern.humanize_velocity(most, random));
                Ok(())
            });
        }
        ROLL_LEFT_AT_CURSOR if step == 0 => app.refuse(errors::ERR_NOTHING_BEFORE),
        ROLL_LEFT_AT_CURSOR => munge_pattern(app, name, |pattern| pattern.roll_through(step)),
        ROLL_RIGHT_AT_CURSOR if step >= last => app.refuse(errors::ERR_NOTHING_AFTER),
        ROLL_RIGHT_AT_CURSOR => munge_pattern(app, name, |pattern| pattern.roll_from(step)),
        ROLL_LEFT | ROLL_RIGHT => ask_roll(app, target, choice == ROLL_LEFT),
        MIRROR if refuse_if_too_long(app, steps * DOUBLED) => {}
        MIRROR => munge_pattern(app, name, Pattern::mirror),
        SPLIT => ask_split(app, target),
        INTERLEAVE | SPLICE | SPLICE_BEFORE | SPLICE_AT_CURSOR => {
            pick_other_pattern(app, target, choice);
        }
        CLEAR_ALL_BUT_PITCH => munge_without_refusal(app, name, Pattern::clear_all_but_pitch),
        CLEAR_STATEMENTS => munge_without_refusal(app, name, Pattern::clear_statements),
        CLEAR_CHORDS => munge_without_refusal(app, name, Pattern::clear_chords),
        SMOOTH_CCS => munge_without_refusal(app, name, Pattern::smooth_ccs),
        SMOOTH_VELOCITY => munge_without_refusal(app, name, Pattern::smooth_velocity),
        JOIN_NOTES => munge_without_refusal(app, name, Pattern::join_repeated_notes),
        RANDOMIZE_RHYTHM => munge_pattern(app, name, |pattern| {
            with_random(|random| pattern.randomize_rhythm(random))
        }),
        RANDOMIZE_PITCHES => munge_without_refusal(app, name, |pattern| {
            with_random(|random| pattern.randomize_pitches(random));
        }),
        _ => munge_without_refusal(app, name, Pattern::reverse_pitches),
    }
}

fn copy_steps(app: &mut App, target: &PatternTarget, choice: usize) {
    use munge::{COPY_AFTER_TO_START, COPY_BEFORE_TO_END, COPY_BEFORE_TO_START};
    let (first, last) = if matches!(choice, COPY_BEFORE_TO_END | COPY_BEFORE_TO_START) {
        (0, target.step)
    } else {
        (target.step, target.steps - 1)
    };
    let copied = last - first + 1;
    if refuse_if_too_long(app, target.steps + copied) {
        return;
    }
    let to_start = matches!(choice, COPY_BEFORE_TO_START | COPY_AFTER_TO_START);
    munge_pattern(app, &target.name, |pattern| {
        if to_start {
            pattern.repeat_at_start(first, last)
        } else {
            pattern.repeat_at_end(first, last)
        }
    });
    if to_start {
        app.cursor_to(&(target.step + copied).to_string());
    }
}

fn pick_other_pattern(app: &mut App, target: &PatternTarget, choice: usize) {
    use munge::{INTERLEAVE, SPLICE, SPLICE_BEFORE};
    let others = other_pattern_names(app, &target.name);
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
    let target = target.clone();
    let first = 0;
    let picks = Pick::names(&others);
    let dialog =
        ChoiceDialog::running(title, picks, first, move |app: &mut App, other: &String| {
            let Some(other) = app.document.setlist().pattern(other).cloned() else {
                return;
            };
            let added = if choice == INTERLEAVE {
                target.steps
            } else {
                other.step_count() as usize
            };
            if other.is_drum() != target.drum {
                app.refuse(errors::ERR_INTERLEAVE_DRUM_MISMATCH);
                return;
            }
            if refuse_if_too_long(app, target.steps + added) {
                return;
            }
            if choice == INTERLEAVE {
                munge_pattern(app, &target.name, |pattern| pattern.interleave(&other));
                app.cursor_to(&(target.step * DOUBLED).to_string());
                return;
            }
            let at = match choice {
                SPLICE => None,
                SPLICE_BEFORE => Some(0),
                _ => Some(target.step),
            };
            munge_pattern(app, &target.name, |pattern| pattern.splice(&other, at));
            // Keeps the cursor on the same note.
            if at.is_some() {
                app.cursor_to(&(target.step + added).to_string());
            }
        });
    app.show_dialog(Box::new(dialog));
}

fn ask_split(app: &mut App, target: &PatternTarget) {
    if is_preview(&target.name) {
        app.refuse(errors::ERR_PREVIEW_KEEPS_ITS_NAME);
        return;
    }
    let most = target.steps.saturating_sub(1);
    if most < MIN_ROLL {
        app.refuse(errors::ERR_ONE_STEP);
        return;
    }
    let name = target.name.clone();
    ask_text(
        app,
        messages::MSG_SPLIT_PROMPT,
        &SPLIT_STEPS.min(most).to_string(),
        move |app, text| {
            let Some(steps) = typed_integer(app, text) else {
                return;
            };
            if !(MIN_ROLL as i64..=most as i64).contains(&steps) {
                app.refuse(&named(
                    errors::ERR_SPLIT_OUT_OF_RANGE,
                    &[(fill::LOW, MIN_ROLL.into()), (fill::HIGH, most.into())],
                ));
                return;
            }
            let made = match app.document.split_pattern(&name, steps as usize) {
                Ok(made) => made,
                Err(problem) => return app.refuse(&problem),
            };
            let shown = listed(&made[..made.len().min(MAX_LISTED_SPLITS)]);
            let said = if made.len() > MAX_LISTED_SPLITS {
                named(
                    messages::MSG_SPLIT_CREATED_MANY,
                    &[
                        (fill::COUNT, made.len().into()),
                        (fill::NAMES, shown.as_str().into()),
                        (fill::MORE, (made.len() - MAX_LISTED_SPLITS).into()),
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

fn invert_melody(app: &mut App, target: &PatternTarget) {
    let written = app
        .document
        .setlist()
        .pattern(&target.name)
        .and_then(|pattern| pattern.stored_value(file_format::PatternSetting::SCALE_LENGTH))
        .and_then(Data::as_i64);
    let Some(size) = target.scale_size.or(written) else {
        app.refuse(errors::ERR_MUNGE_NO_SCALE);
        return;
    };
    let (step, octave) = (target.step, target.default_octave);
    munge_pattern(app, &target.name, |pattern| {
        pattern.invert_melody(step, size, octave)
    });
}

fn lead_voices(app: &mut App, target: &PatternTarget, choice: usize) {
    if target.scale_size.is_none() {
        app.refuse(errors::ERR_MUNGE_NO_SCALE);
        return;
    }
    let chords = app
        .document
        .setlist()
        .pattern(&target.name)
        .map_or(0, |pattern| {
            (0..target.steps)
                .filter(|step| {
                    crate::music::patterns::value(pattern, file_format::Row::DEGREE, *step)
                        .is_some()
                        && crate::music::patterns::value(pattern, file_format::Row::CHORD, *step)
                            .is_some()
                })
                .count()
        });
    if chords < MIN_CHORDS_TO_LEAD {
        app.refuse(errors::ERR_VOICE_LEADING_NEEDS_CHORDS);
        return;
    }
    let setlist = app.document.setlist();
    let Some(scale) = scales_of_pattern(setlist, app.document.song(), &target.name)
        .first()
        .and_then(|name| {
            let held = setlist.named_scale(name)?;
            ChordScale::new(&scale_root(setlist, name), held.kind().as_str()?)
        })
    else {
        return;
    };
    let (octave, octaves) = (
        target.default_octave,
        choice == munge::VOICE_LEADING_OCTAVES,
    );
    munge_pattern(app, &target.name, |pattern| {
        apply_voice_leading(pattern, &scale, octave, octaves)
    });
}

#[derive(Clone, Copy)]
struct NumberPrompt {
    title: &'static str,
    low: i64,
    high: i64,
}

fn ask_number(
    app: &mut App,
    name: &str,
    prompt: NumberPrompt,
    way: impl Fn(&mut Pattern, i64) -> Result<(), InvalidValue> + 'static,
) {
    let NumberPrompt { title, low, high } = prompt;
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
        munge_pattern(app, &name, |pattern| way(pattern, number));
    });
}

fn ask_roll(app: &mut App, target: &PatternTarget, left: bool) {
    let (name, steps) = (target.name.clone(), target.steps);
    let title = if left {
        messages::MSG_ROLL_LEFT_PROMPT
    } else {
        messages::MSG_ROLL_RIGHT_PROMPT
    };
    ask_text(app, title, "", move |app, text| {
        let Some(count) = typed_integer(app, text) else {
            return;
        };
        if !(MIN_ROLL as i64..=steps as i64).contains(&count) {
            app.refuse(&named(
                errors::ERR_ROLL_OUT_OF_RANGE,
                &[(fill::LOW, MIN_ROLL.into()), (fill::HIGH, steps.into())],
            ));
            return;
        }
        let count = if left { count } else { -count };
        munge_pattern(app, &name, |pattern| pattern.roll(count));
    });
}
