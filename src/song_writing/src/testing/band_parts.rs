// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a subgenre's players: the tune's sound, and each player's sound, octave, way of giving way to the tune
//! and of joining its notes, type and job, its strums, and its states with the figures it plays through.

use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::instrument::settings::{MAX_GM_SOUND, MIN_GM_SOUND};

use super::constants::{
    ENTRY, FIGURE, GIVES_WAY, NOTES, OCTAVE, PLAYERS, ROLE, SOUND, STRUM_LOOSENESS, STRUM_WIDTH,
    TUNE_SOUND, TYPE,
};
use super::drum_parts::{declared_states, entry_levels, state_name};
use super::part_list::{change, for_good, inside, path, Change, PartList};
use crate::band::{BarRouting, GuitarStyle, KeysBandStyle, MemberStyle, MemberType, PlayerRole};
use crate::subgenre::Subgenre;

/// The General MIDI sounds next to a sound.
fn sounds_beside(sound: i64) -> Vec<i64> {
    let is_sound = |number: &i64| (MIN_GM_SOUND..=MAX_GM_SOUND).contains(number);
    [sound - 1, sound + 1].into_iter().filter(is_sound).collect()
}

/// Something said of a routing for as long as the tests run, as a subgenre's own is.
fn lasting<T>(style: T) -> &'static T {
    Box::leak(Box::new(style))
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
}

pub(super) fn add_players(parts: &mut PartList) {
    let sounds = sounds_beside(parts.style.tune_sound);
    parts.add_choice(path(&[TUNE_SOUND]), &sounds, |style| &mut style.tune_sound);
    for (place, player) in parts.style.players.iter().enumerate() {
        let part = path(&[PLAYERS, player.track]);
        let at = PlayerPlace { player, place };
        add_player(parts, at, &part);
        if let BarRouting::Guitar(guitar) = player.accompaniment {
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
fn add_strums(
    parts: &mut PartList,
    (at, guitar): (PlayerPlace, &'static GuitarStyle),
    part: &[String],
) {
    let with = |guitar: GuitarStyle| {
        let routing = BarRouting::Guitar(lasting(guitar));
        at.change(move |player| player.accompaniment = routing)
    };
    let wider = GuitarStyle { spread: guitar.spread + 1, ..guitar.clone() };
    let looser = GuitarStyle { loose_timing: guitar.loose_timing + 1, ..guitar.clone() };
    parts.add(inside(part, STRUM_WIDTH), vec![with(wider)]);
    parts.add(inside(part, STRUM_LOOSENESS), vec![with(looser)]);
}

/// One state of a player: silent where it plays, and played where it is silent and another state is not; and the figure
/// it plays through and its entry.
fn add_player_state(parts: &mut PartList, at: PlayerPlace, (state, part): (usize, Vec<String>)) {
    let player = at.player;
    let other_way = match player.ways[state] {
        Some(_) => None,
        None => player.ways.iter().copied().flatten().next(),
    };
    if player.ways[state].is_some() || other_way.is_some() {
        let turned = at.change(move |player| player.ways[state] = other_way);
        parts.add(part.clone(), vec![turned]);
    }
    if let Some(routing) = without_figure(player.accompaniment, state) {
        let unfigured = at.change(move |player| player.accompaniment = routing);
        parts.add(inside(&part, FIGURE), vec![unfigured]);
    }
    let levels = entry_levels(&player.enters, state);
    parts.add(inside(&part, ENTRY), at.choices(&levels, move |player| &mut player.enters[state]));
}

/// How a player's ways reach the song with one state's bar of strokes or keys and band style left out; none where the
/// state has neither.
fn without_figure(routing: BarRouting, state: usize) -> Option<BarRouting> {
    match routing {
        BarRouting::AsWritten => None,
        BarRouting::Guitar(guitar) => {
            let mut guitar = guitar.clone();
            guitar.bars[state].take()?;
            Some(BarRouting::Guitar(lasting(guitar)))
        }
        BarRouting::KeysBand(keys) => {
            let mut styles = keys.styles;
            styles[state].take()?;
            Some(BarRouting::KeysBand(lasting(KeysBandStyle { styles })))
        }
    }
}
