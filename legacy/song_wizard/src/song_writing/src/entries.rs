// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Who plays when (WIZ-47.12, WIZ-21.3): for each section of a song, the players that are in, the state each plays in and
//! the bar it comes in at. A player is due where the section's Energy reaches its first state. Those due come in by the
//! song's order of entry, at most two at a section's start and one more at each later phrase of four bars, a long intro
//! adding its rhythm section a player a phrase; a player that has just come in starts a state lower; under Energy 8 one
//! player sits out or waits for the second phrase; and a player of chords plays a state lower where another comes in
//! beside it. A person's choice for a section comes last and changes that section alone.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::band::{Intensity, PlayerRole, RhythmPlayer, STATES};
use crate::band_choices::{BandDrummer, BandMember};
use crate::chart::SectionKind;

/// The bars of a phrase, in which players come in.
pub(crate) const PHRASE_BARS: usize = 4;
/// The most players that come in at a section's start (WIZ-21.3).
const MOST_NEW_PLAYERS: usize = 2;
/// The Energy from which the whole band may play.
const WHOLE_BAND_ENERGY: i64 = 8;
/// How many players sit out under that Energy, and in the section before the peak, so that the peak is the largest join.
const RESTING: usize = 1;
const RESTING_BEFORE_THE_PEAK: usize = 2;
/// How many of a kind's returns pass before the same end of the order waits for the second phrase again.
const WAITING_TURNS: i64 = 2;
/// The bars from which an intro adds its players in layers.
const LAYERED_INTRO_BARS: usize = 2 * PHRASE_BARS;

/// The order in which a band's rhythm section comes in; its other players follow it, in the band's own order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryOrder {
    ChordsBassDrums,
    ChordsDrumsBass,
    DrumsBassChords,
    BassDrumsChords,
}

/// Every order, as a person picks among them, each by the name a person sees.
impl ClosedSet for EntryOrder {
    const ALL: &'static [EntryOrder] = &[
        EntryOrder::ChordsBassDrums,
        EntryOrder::ChordsDrumsBass,
        EntryOrder::DrumsBassChords,
        EntryOrder::BassDrumsChords,
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_ENTRY_CHORDS_BASS_DRUMS,
        labels::MSG_WIZARD_ENTRY_CHORDS_DRUMS_BASS,
        labels::MSG_WIZARD_ENTRY_DRUMS_BASS_CHORDS,
        labels::MSG_WIZARD_ENTRY_BASS_DRUMS_CHORDS,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// A part of the rhythm section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RhythmPart {
    Chords,
    Bass,
    Drums,
}

const RHYTHM_PARTS: usize = 3;

impl EntryOrder {
    fn parts(self) -> [RhythmPart; RHYTHM_PARTS] {
        use RhythmPart::{Bass, Chords, Drums};
        match self {
            EntryOrder::ChordsBassDrums => [Chords, Bass, Drums],
            EntryOrder::ChordsDrumsBass => [Chords, Drums, Bass],
            EntryOrder::DrumsBassChords => [Drums, Bass, Chords],
            EntryOrder::BassDrumsChords => [Bass, Drums, Chords],
        }
    }
}

/// The first section a style has a player in, whatever the Energy before it: a kind, and which return of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstEntry {
    pub(crate) track: &'static str,
    pub(crate) part: SectionKind,
    pub(crate) number: i64,
}

/// How a player comes into a section: the state it plays in, and the bar it comes in at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub state: Intensity,
    pub from_bar: usize,
}

/// Who plays in a section: each player of the band, in the band's order, and the drummer, None for one that is out; and
/// the players who are in before anyone's choices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionEntries {
    pub(crate) by_energy: Vec<RhythmPlayer>,
    pub(crate) members: Vec<Option<Entry>>,
    pub(crate) drummer: Option<Entry>,
}

impl SectionEntries {
    /// How a player comes into the section; None where it is out.
    pub(crate) fn of(&self, playing: RhythmPlayer) -> Option<Entry> {
        match playing {
            RhythmPlayer::Member(place) => self.members.get(place).copied().flatten(),
            RhythmPlayer::Drummer => self.drummer,
        }
    }

    fn put(&mut self, playing: RhythmPlayer, entry: Option<Entry>) {
        match playing {
            RhythmPlayer::Member(place) => self.members[place] = entry,
            RhythmPlayer::Drummer => self.drummer = entry,
        }
    }
}

/// A section as the entries are worked out for it.
pub(crate) struct EntrySection<'s> {
    pub(crate) part: SectionKind,
    pub(crate) number: i64,
    pub(crate) bars: usize,
    pub(crate) energy: i64,
    /// The players with a line of the section's own to play, the riff or the lead's, who are never late.
    pub(crate) carriers: Vec<RhythmPlayer>,
    /// The players whose part has no room beside the section's tune, each with the state it has none in.
    pub(crate) without_room: Vec<(RhythmPlayer, Intensity)>,
    /// Whether the rhythm section is out for the first half.
    pub(crate) breaks_down: bool,
    /// Whether the section comes before the song's peak.
    pub(crate) is_before_the_peak: bool,
    /// For each player of the band, then for the drummer, a person's choice of whether it plays here.
    pub(crate) chosen: &'s [Option<bool>],
    /// Whether a person chose what the drums play here.
    pub(crate) has_chosen_drums: bool,
}

/// The band as it comes in: its players, its drummer, the song's order of entry and the style's first entries.
pub(crate) struct EntryBand<'b> {
    pub(crate) members: &'b [BandMember],
    pub(crate) drummer: &'b BandDrummer,
    pub(crate) order: EntryOrder,
    pub(crate) first_entries: &'static [FirstEntry],
}

impl EntryBand<'_> {
    /// Who plays in each of a song's sections, in order.
    pub(crate) fn entries(&self, sections: &[EntrySection<'_>]) -> Vec<SectionEntries> {
        let mut entries: Vec<SectionEntries> = Vec::new();
        for (place, section) in sections.iter().enumerate() {
            let due = self.due_in(sections, place);
            let planned = self.planned(section, &due, entries.last());
            entries.push(planned);
        }
        for (planned, section) in entries.iter_mut().zip(sections) {
            self.lay_choices_over(planned, section);
        }
        entries
    }

    /// Every player in the song's order of entry: the rhythm section, then the others in the band's order.
    fn ordered(&self) -> Vec<RhythmPlayer> {
        let mut ordered: Vec<RhythmPlayer> = Vec::new();
        for part in self.order.parts() {
            ordered.extend(self.player_of(part));
        }
        let members = (0..self.members.len()).map(RhythmPlayer::Member);
        let others: Vec<RhythmPlayer> = members.filter(|each| !ordered.contains(each)).collect();
        ordered.extend(others);
        ordered
    }

    /// The player of a part of the rhythm section: the band's first of its role that is in, one the style saves for a
    /// later section after every other.
    fn player_of(&self, part: RhythmPart) -> Option<RhythmPlayer> {
        let role = match part {
            RhythmPart::Chords => PlayerRole::Chords,
            RhythmPart::Bass => PlayerRole::Bass,
            RhythmPart::Drums => return Some(RhythmPlayer::Drummer),
        };
        let is_it = |member: &BandMember| member.is_in && member.style.role == role;
        let from_the_start =
            |member: &BandMember| is_it(member) && self.first_entry_of(member).is_none();
        let place = self.members.iter().position(from_the_start);
        place.or_else(|| self.members.iter().position(is_it)).map(RhythmPlayer::Member)
    }

    /// The first section the style has a player of the band in; None for one it saves for no section.
    fn first_entry_of(&self, member: &BandMember) -> Option<&'static FirstEntry> {
        self.first_entries.iter().find(|first| first.track == member.style.track)
    }

    /// Whether a player is one of the rhythm section.
    fn is_of_the_rhythm_section(&self, playing: RhythmPlayer) -> bool {
        self.order.parts().into_iter().any(|part| self.player_of(part) == Some(playing))
    }

    /// The players due in a section, in the order of entry: those whose first state its Energy reaches and that play
    /// something its tune leaves room for, once the style has let them in.
    fn due_in(&self, sections: &[EntrySection<'_>], place: usize) -> Vec<RhythmPlayer> {
        let section = &sections[place];
        let has_room = |playing: RhythmPlayer| {
            let state = self.state_of(playing, section.energy);
            state.is_some_and(|state| !section.without_room.contains(&(playing, state)))
        };
        let is_due = |playing: &RhythmPlayer| {
            section.carriers.contains(playing)
                || (has_room(*playing) && !self.is_saved(*playing, sections, place))
        };
        self.ordered().into_iter().filter(is_due).collect()
    }

    /// The state a player's part is in at an Energy; None where it is out, or plays nothing there.
    fn state_of(&self, playing: RhythmPlayer, energy: i64) -> Option<Intensity> {
        match playing {
            RhythmPlayer::Member(place) => {
                let member = self.members.get(place).filter(|member| member.is_in)?;
                let state = member.style.state_at(energy)?;
                member.style.way_in(state).map(|_| state)
            }
            RhythmPlayer::Drummer => self.drummer.style.state_at(energy),
        }
    }

    /// Whether the style saves a player for a later section than this one.
    fn is_saved(&self, playing: RhythmPlayer, sections: &[EntrySection<'_>], place: usize) -> bool {
        let RhythmPlayer::Member(member) = playing else { return false };
        let first = self.first_entry_of(&self.members[member]);
        let is_first = |first: &FirstEntry| {
            sections.iter().position(|each| (each.part, each.number) == (first.part, first.number))
        };
        first.and_then(is_first).is_some_and(|first| place < first)
    }

    /// A section's entries before anyone's choices: the players due, those new to it come in by turns.
    fn planned(
        &self,
        section: &EntrySection<'_>,
        due: &[RhythmPlayer],
        before: Option<&SectionEntries>,
    ) -> SectionEntries {
        let members = vec![None; self.members.len()];
        let mut entries = SectionEntries { members, ..SectionEntries::default() };
        let resting = self.resting_in(section, due);
        let playing = due.iter().copied().filter(|each| !resting.contains(each));
        let was_in = |each: &RhythmPlayer| before.is_some_and(|before| before.of(*each).is_some());
        let (staying, new): (Vec<RhythmPlayer>, Vec<RhythmPlayer>) = playing.partition(was_in);
        let is_joined = new.iter().any(|each| self.plays_chords(*each));
        let makes_room = |player| is_joined && self.plays_chords(player);
        let staying = staying.into_iter().map(|player| (player, 0, makes_room(player)));
        let lowers = |(player, from_bar)| (player, from_bar, before.is_some());
        let coming = self.turns(section, &new).into_iter().map(lowers);
        for (player, from_bar, is_lowered) in staying.chain(coming) {
            let entry = self.entry(player, section, from_bar);
            let lowered = is_lowered.then(|| self.lowered(player, section, entry));
            entries.put(player, lowered.or(Some(entry)));
        }
        self.wait_a_phrase(section, &mut entries);
        self.break_down(section, &mut entries);
        entries
    }

    /// The players who sit a section out though they are due: under the Energy of the whole band, where everyone is due,
    /// the last to come in of those beside the rhythm section, two of them before the peak.
    fn resting_in(&self, section: &EntrySection<'_>, due: &[RhythmPlayer]) -> Vec<RhythmPlayer> {
        if !self.is_everyone(due) || section.energy >= WHOLE_BAND_ENERGY {
            return Vec::new();
        }
        let resting = if section.is_before_the_peak { RESTING_BEFORE_THE_PEAK } else { RESTING };
        let may_rest = |each: &RhythmPlayer| {
            !self.is_of_the_rhythm_section(*each) && !section.carriers.contains(each)
        };
        due.iter().rev().copied().filter(may_rest).take(resting).collect()
    }

    /// Whether some players are the whole band.
    fn is_everyone(&self, players: &[RhythmPlayer]) -> bool {
        let in_the_band = self.members.iter().filter(|member| member.is_in).count();
        players.len() > in_the_band
    }

    /// The bar each new player of a section comes in at.
    fn turns(
        &self,
        section: &EntrySection<'_>,
        new: &[RhythmPlayer],
    ) -> Vec<(RhythmPlayer, usize)> {
        let phrases = section.bars.div_ceil(PHRASE_BARS).max(1);
        match section.part {
            SectionKind::Ending => {
                new.iter().take(MOST_NEW_PLAYERS).map(|player| (*player, 0)).collect()
            }
            SectionKind::Intro if section.bars >= LAYERED_INTRO_BARS => {
                self.layered_turns(new, phrases)
            }
            _ => phrase_turns(section, new, phrases),
        }
    }

    /// The bar each player comes in at in a long intro: the rhythm section alone, a player a phrase, the last phrase
    /// taking two where one is left over.
    fn layered_turns(&self, new: &[RhythmPlayer], phrases: usize) -> Vec<(RhythmPlayer, usize)> {
        let layered = new.iter().filter(|each| self.is_of_the_rhythm_section(**each));
        let from_bar = |place: usize| place.min(phrases - 1) * PHRASE_BARS;
        layered.enumerate().map(|(place, player)| (*player, from_bar(place))).collect()
    }

    /// How a player plays a section from a bar on.
    fn entry(&self, playing: RhythmPlayer, section: &EntrySection<'_>, from_bar: usize) -> Entry {
        let state = self.state_of(playing, section.energy).unwrap_or(Intensity::Quiet);
        Entry { state, from_bar }
    }

    /// An entry of a player that was out before, or of one that makes room for a player that was: a state lower where
    /// that state plays something the section's tune leaves room for, except where the whole band may play and for a
    /// player with a line of its own.
    fn lowered(&self, playing: RhythmPlayer, section: &EntrySection<'_>, entry: Entry) -> Entry {
        if section.energy >= WHOLE_BAND_ENERGY || section.carriers.contains(&playing) {
            return entry;
        }
        let lower = entry.state.index().checked_sub(1).map(|index| STATES[index]);
        let has_room = |state: &Intensity| !section.without_room.contains(&(playing, *state));
        let lower = lower.filter(|state| self.plays_something(playing, *state) && has_room(state));
        Entry { state: lower.unwrap_or(entry.state), ..entry }
    }

    /// Whether a player's part in a state has any note.
    fn plays_something(&self, playing: RhythmPlayer, state: Intensity) -> bool {
        match playing {
            RhythmPlayer::Member(place) => self.members[place].style.way_in(state).is_some(),
            RhythmPlayer::Drummer => true,
        }
    }

    /// Where the whole band is still in under the Energy that allows it, as in a band of a rhythm section alone, one
    /// player waits for the second phrase: the last of the order at a kind's first, third and fifth return, the first of
    /// it at the others, so that no two verses open alike.
    fn wait_a_phrase(&self, section: &EntrySection<'_>, entries: &mut SectionEntries) {
        let ordered = self.ordered();
        let playing: Vec<RhythmPlayer> =
            ordered.into_iter().filter(|each| entries.of(*each).is_some()).collect();
        let is_whole = self.is_everyone(&playing) && section.energy < WHOLE_BAND_ENERGY;
        let has_time = section.bars > PHRASE_BARS && section.part != SectionKind::Ending;
        if !is_whole || !has_time {
            return;
        }
        let may_wait = |each: &RhythmPlayer| !section.carriers.contains(each);
        let mut waiting = playing.into_iter().filter(may_wait);
        let first_waits = section.number % WAITING_TURNS == 0;
        let chosen = if first_waits { waiting.next() } else { waiting.next_back() };
        if let Some(player) = chosen {
            let waited =
                |entry: Entry| Entry { from_bar: entry.from_bar.max(PHRASE_BARS), ..entry };
            entries.put(player, entries.of(player).map(waited));
        }
    }

    /// The bass and the drums out for the first half of a section that breaks down.
    fn break_down(&self, section: &EntrySection<'_>, entries: &mut SectionEntries) {
        if !section.breaks_down {
            return;
        }
        let leaving = [self.player_of(RhythmPart::Bass), Some(RhythmPlayer::Drummer)];
        for player in leaving.into_iter().flatten() {
            let entry = entries.of(player);
            let from_bar = section.bars / 2;
            entries.put(player, entry.map(|entry| Entry { from_bar, ..entry }));
        }
    }

    /// Whether a player's work is the chords, or what lies behind them.
    fn plays_chords(&self, playing: RhythmPlayer) -> bool {
        let RhythmPlayer::Member(place) = playing else { return false };
        matches!(self.members[place].style.role, PlayerRole::Chords | PlayerRole::Texture)
    }

    /// A person's choices for a section laid over its entries: drums a person shaped play from the start, a player
    /// switched on plays the whole section, and one switched off is out.
    fn lay_choices_over(&self, entries: &mut SectionEntries, section: &EntrySection<'_>) {
        let members = (0..self.members.len()).map(RhythmPlayer::Member);
        let players: Vec<RhythmPlayer> = members.chain([RhythmPlayer::Drummer]).collect();
        let is_in = |player: &RhythmPlayer| entries.of(*player).is_some();
        entries.by_energy = players.iter().copied().filter(is_in).collect();
        if section.has_chosen_drums {
            entries.drummer = Some(self.entry(RhythmPlayer::Drummer, section, 0));
        }
        for (player, chosen) in players.into_iter().zip(section.chosen) {
            let by_energy = entries.of(player);
            let switched_on = || Some(self.entry(player, section, 0));
            let entry = match chosen {
                Some(false) => None,
                Some(true) => by_energy.or_else(switched_on),
                None => by_energy,
            };
            entries.put(player, entry);
        }
    }
}

/// The bar each new player of a section comes in at: two at its start, those with a line of the section's own before the
/// others, and one at each later phrase, those left over put off to the next section.
fn phrase_turns(
    section: &EntrySection<'_>,
    new: &[RhythmPlayer],
    phrases: usize,
) -> Vec<(RhythmPlayer, usize)> {
    let phrase_of = |place: usize| (place + 1).saturating_sub(MOST_NEW_PLAYERS);
    let (first, others): (Vec<RhythmPlayer>, Vec<RhythmPlayer>) =
        new.iter().partition(|each| section.carriers.contains(each));
    first
        .into_iter()
        .chain(others)
        .enumerate()
        .filter(|(place, _)| phrase_of(*place) < phrases)
        .map(|(place, player)| (player, phrase_of(place) * PHRASE_BARS))
        .collect()
}
