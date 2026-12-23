// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a subgenre's players: the tune's sound, and each player's sound, octave, way of giving way to the tune
//! and of joining its notes, type and job, its strums, and the rhythm it plays in each state.

use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::instrument::settings::{MAX_GM_SOUND, MIN_GM_SOUND};

use super::constants::{
    ENTRY, GIVES_WAY, NOTES, OCTAVE, PLAYERS, RHYTHM, ROLE, SOUND, STRUM, TUNE_SOUND, TYPE, VOICING,
};
use super::drum_parts::{declared_states, entry_levels, rhythms_beside, state_name, REST};
use super::part_list::{change, for_good, inside, path, Change, PartList};
use crate::band::{GuitarMarks, MemberStyle, MemberType, PlayerRole};
use crate::subgenre::Subgenre;
use crate::traits::guitar;
use crate::traits::rhythm::{Rhythm, RhythmContent, Strum};

/// The General MIDI sounds next to a sound.
fn sounds_beside(sound: i64) -> Vec<i64> {
    let is_sound = |number: &i64| (MIN_GM_SOUND..=MAX_GM_SOUND).contains(number);
    [sound - 1, sound + 1].into_iter().filter(is_sound).collect()
}

/// Which player of a subgenre a part is of, by its place among the players.
#[derive(Clone, Copy)]
struct PlayerPlace {
    player: &'static MemberStyle,
    place: usize,
}

fn change_player(style: &mut Subgenre, place: usize, change: impl Fn(&mut MemberStyle)) {
    let mut players = style.players.to_vec();
    if let Some(player) = players.get_mut(place) {
        change(player);
    }
    style.players = for_good(players);
}

/// Another rhythm for one of a guitarist's marks; nothing changes for a player who is no guitarist.
fn set_mark(
    player: &mut MemberStyle,
    mark: impl Fn(&mut GuitarMarks) -> &mut &'static Rhythm,
    rhythm: &'static Rhythm,
) {
    if let Some(marks) = &mut player.guitar {
        *mark(marks) = rhythm;
    }
}

/// Milliseconds across its strings, more than the Accompaniment's Spread takes.
pub const REFUSED_SPREAD: i64 = 1_000;

/// A strum the Accompaniment refuses.
static REFUSED_STRUM: Rhythm = Rhythm {
    key: "strums too wide",
    of: &guitar::TIGHT,
    name: None,
    played: RhythmContent::Strum(Strum { spread: REFUSED_SPREAD, loose_timing: 0 }),
};

/// A subgenre whose guitarists strum wider than the Accompaniment takes.
pub fn with_refused_strums(style: &Subgenre) -> &'static Subgenre {
    let mut refused = style.clone();
    for place in 0..style.players.len() {
        change_player(&mut refused, place, |player| {
            set_mark(player, |marks| &mut marks.strum, &REFUSED_STRUM);
        });
    }
    Box::leak(Box::new(refused))
}

impl PlayerPlace {
    /// Something else said of the player.
    fn change(self, change_of: impl Fn(&mut MemberStyle) + Send + Sync + 'static) -> Change {
        change(move |style| change_player(style, self.place, &change_of))
    }

    /// Each other value of one of the player's fields, said of the player.
    fn choices<T: Copy + PartialEq + Send + Sync + 'static>(
        self,
        every: &[T],
        field: impl Fn(&mut MemberStyle) -> &mut T + Copy + Send + Sync + 'static,
    ) -> Vec<Change> {
        let current = *field(&mut self.player.clone());
        let others = every.iter().copied().filter(|other| *other != current);
        others.map(|other| self.change(move |player| *field(player) = other)).collect()
    }

    /// Each other rhythm of one of a guitarist's marks, said of the player.
    fn guitar_choices(
        self,
        current: &'static Rhythm,
        mark: impl Fn(&mut GuitarMarks) -> &mut &'static Rhythm + Copy + Send + Sync + 'static,
    ) -> Vec<Change> {
        let others = rhythms_beside(current).into_iter().filter(|other| *other != current);
        others.map(|other| self.change(move |player| set_mark(player, mark, other))).collect()
    }
}

pub(super) fn add_players(parts: &mut PartList) {
    let sounds = sounds_beside(parts.style.tune_sound);
    parts.add_choice(path(&[TUNE_SOUND]), &sounds, |style| &mut style.tune_sound);
    for (place, player) in parts.style.players.iter().enumerate() {
        let part = path(&[PLAYERS, player.track]);
        let at = PlayerPlace { player, place };
        add_player(parts, at, &part);
        if let Some(guitar) = &player.guitar {
            add_strums(parts, (at, guitar), &part);
        }
        for state in declared_states(&player.enters) {
            add_player_state(parts, at, (state, inside(&part, state_name(state))));
        }
    }
}

/// What a player is, whatever its state.
fn add_player(parts: &mut PartList, at: PlayerPlace, part: &[String]) {
    let sounds = sounds_beside(at.player.sound);
    let octaves = [at.player.octave - 1, at.player.octave + 1];
    parts.add(inside(part, SOUND), at.choices(&sounds, |player| &mut player.sound));
    parts.add(inside(part, OCTAVE), at.choices(&octaves, |player| &mut player.octave));
    let ways = at.choices(GivingWay::ALL, |player| &mut player.gives_way);
    parts.add(inside(part, GIVES_WAY), ways);
    parts.add(inside(part, NOTES), at.choices(NoteLength::ALL, |player| &mut player.notes));
    let types = at.choices(MemberType::ALL, |player| &mut player.player_type);
    parts.add(inside(part, TYPE), types);
    parts.add(inside(part, ROLE), at.choices(PlayerRole::ALL, |player| &mut player.role));
}

/// How wide and how loose a guitarist's strums are.
fn add_strums(parts: &mut PartList, (at, guitar): (PlayerPlace, &GuitarMarks), part: &[String]) {
    let changes = at.guitar_choices(guitar.strum, |marks| &mut marks.strum);
    parts.add(inside(part, STRUM), changes);
}

/// What a player plays in place of a state's rhythm: nothing where it plays, and where it is out a rhythm of its other
/// states; and of these, and of the row's others, the first that leaves the player's clips the generators they have.
fn turned_over(player: &'static MemberStyle, state: usize) -> Option<&'static Rhythm> {
    let current = player.part[state];
    let has_the_same_generators = |rhythm: &&'static Rhythm| {
        let mut other = player.clone();
        other.part[state] = rhythm;
        other.has_accompaniment() == player.has_accompaniment()
    };
    let rest = (!current.is_rest()).then_some(&REST);
    let others = player.part.into_iter().chain(rhythms_beside(current));
    let others = others.filter(|other| *other != current && !other.is_rest());
    rest.into_iter().chain(others).find(has_the_same_generators)
}

/// One state of a player: whether it plays, the rhythm it plays, the notes of the chord a guitar strikes, and its entry.
fn add_player_state(parts: &mut PartList, at: PlayerPlace, (state, part): (usize, Vec<String>)) {
    let turned = turned_over(at.player, state);
    let turned = turned.map(|rhythm| at.change(move |player| player.part[state] = rhythm));
    parts.add(part.clone(), turned.into_iter().collect());
    let every = rhythms_beside(at.player.part[state]);
    let others = at.choices(&every, move |player| &mut player.part[state]);
    parts.add(inside(&part, RHYTHM), others);
    if let Some(guitar) = &at.player.guitar {
        let changes =
            at.guitar_choices(guitar.voicing[state], move |marks| &mut marks.voicing[state]);
        parts.add(inside(&part, VOICING), changes);
    }
    let levels = entry_levels(&at.player.enters, state);
    parts.add(inside(&part, ENTRY), at.choices(&levels, move |player| &mut player.enters[state]));
}
