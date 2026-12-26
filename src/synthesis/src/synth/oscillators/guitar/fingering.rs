// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a guitar plays a note: the tunings of its open strings, and the fretting hand that places notes before they
//! are played, its first finger staying at its position. A note goes on the string that reaches it from there, the
//! lower fret winning where two do; a note out of reach on the string whose fret is nearest the hand; notes that
//! sound together on strings of their own; a note the note before glides into, or a note slurred from it, on that
//! note's string; a harmonic on the open string that sounds it; and a squeal two octaves below its pitch.

use std::ops::RangeInclusive;

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;

use super::constants as words;
use super::touches::{harmonic_partial, squeal_semitones, GuitarTechnique, TechniqueSlots};
use crate::synth::note_details::{LanePlace, NoteMarks, NoteToPlace};

/// The most strings a tuning has: a guitar's six.
pub const MOST_STRINGS: usize = 6;
/// The highest fret a note is played at.
pub const HIGHEST_FRET: i64 = 22;
/// How many frets past its position the hand reaches without moving.
pub const REACH: i64 = 4;
/// The lowest fret a note that needs a fret is played at.
const FIRST_FRET: i64 = 1;

/// The open strings of each tuning, by MIDI number, lowest first: a guitar's six, a bass's four or five.
pub(crate) const STANDARD_STRINGS: &[i64] = &[40, 45, 50, 55, 59, 64];
const DROP_D_STRINGS: &[i64] = &[38, 45, 50, 55, 59, 64];
const OPEN_G_STRINGS: &[i64] = &[38, 43, 50, 55, 59, 62];
const OPEN_D_STRINGS: &[i64] = &[38, 45, 50, 54, 57, 62];
const DADGAD_STRINGS: &[i64] = &[38, 45, 50, 55, 57, 62];
const FOUR_STRINGS: &[i64] = &[28, 33, 38, 43];
const FOUR_STRINGS_DROP_D: &[i64] = &[26, 33, 38, 43];
const FIVE_STRINGS: &[i64] = &[23, 28, 33, 38, 43];

/// The tuning of the open strings: a guitar's, or a bass's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpenTuning {
    Standard,
    DropD,
    OpenG,
    OpenD,
    Dadgad,
    FourString,
    FourStringDropD,
    FiveString,
}

impl ClosedSet for OpenTuning {
    const ALL: &'static [OpenTuning] = &[
        OpenTuning::Standard,
        OpenTuning::DropD,
        OpenTuning::OpenG,
        OpenTuning::OpenD,
        OpenTuning::Dadgad,
        OpenTuning::FourString,
        OpenTuning::FourStringDropD,
        OpenTuning::FiveString,
    ];
    const WORDS: &'static [&'static str] = &[
        words::STANDARD,
        words::DROP_D,
        words::OPEN_G,
        words::OPEN_D,
        words::DADGAD,
        words::FOUR_STRING,
        words::FOUR_STRING_DROP_D,
        words::FIVE_STRING,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

impl OpenTuning {
    /// The open strings' notes, by MIDI number, lowest first, one a string.
    pub const fn open_strings(self) -> &'static [i64] {
        match self {
            OpenTuning::Standard => STANDARD_STRINGS,
            OpenTuning::DropD => DROP_D_STRINGS,
            OpenTuning::OpenG => OPEN_G_STRINGS,
            OpenTuning::OpenD => OPEN_D_STRINGS,
            OpenTuning::Dadgad => DADGAD_STRINGS,
            OpenTuning::FourString => FOUR_STRINGS,
            OpenTuning::FourStringDropD => FOUR_STRINGS_DROP_D,
            OpenTuning::FiveString => FIVE_STRINGS,
        }
    }

    /// How many strings it tunes.
    pub const fn strings(self) -> usize {
        self.open_strings().len()
    }

    /// The notes an instrument in the tuning plays, by MIDI number: from its lowest open string to its highest string's
    /// highest fret.
    pub const fn range(self) -> RangeInclusive<i64> {
        let open = self.open_strings();
        open[0]..=open[open.len() - 1] + HIGHEST_FRET
    }
}

/// The fretting hand: the tuning it plays in, the fret a capo stops every string at (0 for none), and the fret its
/// first finger stays at, counted from the capo, from which it reaches REACH frets higher (at 0, the open strings to the
/// fourth fret), and its instrument's techniques in slot order, by which it reads a note's. A place's fret is counted
/// from the nut, the capo's frets in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrettingHand {
    pub tuning: OpenTuning,
    pub capo: i64,
    pub position: i64,
    pub techniques: TechniqueSlots,
}

/// What a note's string is chosen beside: the strings the notes sounding as it starts use, the place of the note
/// before, and that place again where the note before glides into it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct StringsInUse {
    taken: [bool; MOST_STRINGS],
    before: Option<LanePlace>,
    slid: Option<LanePlace>,
}

impl StringsInUse {
    /// The strings the placed notes still sounding as a chord starts use, the place of the note before, and the place
    /// it glides from.
    fn at(notes: &[NoteToPlace], start: Rational, before: Option<NoteToPlace>) -> StringsInUse {
        let slid = before.filter(|before| before.marks.glide).and_then(|before| before.place());
        let before = before.and_then(|before| before.place());
        let mut in_use = StringsInUse { before, slid, ..StringsInUse::default() };
        let sounding = notes.iter().filter(|note| note.is_sounding_at(start));
        for place in sounding.filter_map(NoteToPlace::place) {
            in_use.take(place);
        }
        in_use
    }

    /// The same with a place's string taken.
    fn take(&mut self, place: LanePlace) {
        self.taken[place.lane().min(MOST_STRINGS - 1)] = true;
    }

    /// The same with every string free.
    fn freed(self) -> StringsInUse {
        StringsInUse { taken: [false; MOST_STRINGS], ..self }
    }

    /// Whether a place is on the string the note before glides from, so that the note is reached by sliding.
    fn is_slid_to(&self, place: Option<LanePlace>) -> bool {
        self.slid.zip(place).is_some_and(|(slid, place)| slid.lane() == place.lane())
    }
}

impl FrettingHand {
    /// Every note of a list that has no place yet given one, in time order, so that a note's string follows from its
    /// pitch, the notes sounding with it and the note before it, and nothing else: the notes that start together are
    /// placed as one chord.
    pub fn place_notes(&self, notes: &mut [NoteToPlace]) {
        let starts: Vec<Rational> = notes.iter().map(|note| note.start).collect();
        let mut order: Vec<usize> = (0..notes.len()).collect();
        order.sort_by_key(|index| starts[*index]);
        let mut before: Option<NoteToPlace> = None;
        for chord in order.chunk_by(|one, other| starts[*one] == starts[*other]) {
            let mut in_use = StringsInUse::at(notes, notes[chord[0]].start, before);
            self.place_chord(notes, chord, &mut in_use);
            before = chord.last().map(|last| notes[*last]);
        }
    }

    /// The notes of a chord that have no place given one, a string each, the lowest and the highest first so that they
    /// win a string over the middle ones.
    fn place_chord(&self, notes: &mut [NoteToPlace], chord: &[usize], in_use: &mut StringsInUse) {
        for place in chord.iter().filter_map(|index| notes[*index].place()) {
            in_use.take(place);
        }
        let mut unplaced: Vec<usize> =
            chord.iter().copied().filter(|index| notes[*index].place().is_none()).collect();
        unplaced.sort_by_key(|index| notes[*index].pitch);
        for index in outside_in(&unplaced) {
            let place = self.place_of(&notes[index], in_use);
            if let Some(place) = place {
                in_use.take(place);
            }
            notes[index].marks.style.place = place;
            notes[index].marks.style.slid = in_use.is_slid_to(place);
        }
    }

    /// Where a note is played: a harmonic where a free string's open length sounds it; a squeal two octaves below its
    /// pitch, where the pinched harmonic sounds it, where a string reaches that; else at its pitch.
    fn place_of(&self, note: &NoteToPlace, in_use: &StringsInUse) -> Option<LanePlace> {
        let marked = note.marks.style.techniques;
        let natural = self.techniques.has(marked, GuitarTechnique::Harmonic);
        let natural = natural.then(|| self.natural_harmonic(note.pitch, in_use)).flatten();
        let squeal = self.techniques.has(marked, GuitarTechnique::Squeal);
        let pinched = squeal.then(|| self.fretted(note, note.pitch - squeal_semitones(), in_use));
        natural.or(pinched.flatten()).or_else(|| self.fretted(note, note.pitch, in_use))
    }

    /// Where a note is fretted to sound a pitch: on the string of the note before where the note is slurred from it,
    /// or of a place it glides from, where that string reaches it; else on the free string nearest the hand, else,
    /// where every string that reaches it is taken, the string it would have with all free, which it plays again;
    /// never open where a technique needs a fret; none where no string reaches it.
    fn fretted(&self, note: &NoteToPlace, pitch: i64, in_use: &StringsInUse) -> Option<LanePlace> {
        let marked = note.marks.style.techniques;
        let lowest = if self.techniques.needs_a_fret(marked) { FIRST_FRET } else { 0 };
        let is_slurred = self.techniques.has(marked, GuitarTechnique::Legato);
        let follows = if is_slurred { in_use.before } else { in_use.slid };
        let on_followed = follows.and_then(|place| self.on_string(place.lane(), pitch, lowest));
        on_followed
            .or_else(|| self.nearest(pitch, in_use, lowest))
            .or_else(|| self.nearest(pitch, &in_use.freed(), lowest))
    }

    /// The open place of a free string whose open length sounds a pitch as a natural harmonic, the lowest partial
    /// winning, as the clearest; none where no free string does.
    fn natural_harmonic(&self, pitch: i64, in_use: &StringsInUse) -> Option<LanePlace> {
        let open = self.open_strings();
        let free = (0..self.tuning.strings()).filter(|string| !in_use.taken[*string]);
        let partials =
            free.filter_map(|string| Some((harmonic_partial(pitch - open[string])?, string)));
        let (_, string) = partials.min()?;
        Some(LanePlace::new(string, self.capo))
    }

    /// The place of a pitch at a lowest fret or above on a free string nearest the hand, the lower fret winning between
    /// two as near.
    fn nearest(&self, pitch: i64, in_use: &StringsInUse, lowest: i64) -> Option<LanePlace> {
        let free = (0..self.tuning.strings()).filter(|string| !in_use.taken[*string]);
        let places = free.filter_map(|string| self.on_string(string, pitch, lowest));
        places.min_by_key(|place| (self.distance(place.position()), place.position()))
    }

    /// The place of a pitch on a string, where the string reaches it at a lowest fret above the capo or higher.
    fn on_string(&self, string: usize, pitch: i64, lowest: i64) -> Option<LanePlace> {
        let open = self.tuning.open_strings().get(string)? + self.capo;
        let fret = pitch - open;
        let reached = (lowest..=HIGHEST_FRET - self.capo).contains(&fret);
        reached.then_some(LanePlace::new(string, fret + self.capo))
    }

    /// How many frets a place's fret is outside the hand's reach.
    fn distance(&self, fret: i64) -> i64 {
        let above_capo = fret - self.capo;
        (self.position - above_capo).max(above_capo - (self.position + REACH)).max(0)
    }

    /// The notes the strings sound with nothing fretted: the tuning's open strings raised by the capo, lowest first.
    pub fn open_strings(&self) -> Vec<i64> {
        self.tuning.open_strings().iter().map(|open| open + self.capo).collect()
    }

    /// The places of notes that sound together, alone, in the order given, each on a string of its own where the strings
    /// allow: none for a note no string reaches.
    pub fn places_of(&self, pitches: &[i64]) -> Vec<Option<LanePlace>> {
        let (start, end) = (Rational::ZERO, Rational::whole(1));
        let to_place =
            |pitch: &i64| NoteToPlace { start, end, pitch: *pitch, marks: NoteMarks::default() };
        let mut notes: Vec<NoteToPlace> = pitches.iter().map(to_place).collect();
        self.place_notes(&mut notes);
        notes.iter().map(NoteToPlace::place).collect()
    }
}

/// The notes of a chord, lowest first, in the order they choose a string: the lowest, the highest, then inward.
fn outside_in(sorted: &[usize]) -> Vec<usize> {
    let (mut low, mut high) = (0, sorted.len());
    let mut order = Vec::with_capacity(sorted.len());
    while low < high {
        order.push(sorted[low]);
        low += 1;
        if low < high {
            high -= 1;
            order.push(sorted[high]);
        }
    }
    order
}

#[cfg(test)]
mod tests {
    use super::super::touches::{BASS_TECHNIQUES, BEND, ELECTRIC_TECHNIQUES};
    use super::*;
    use crate::synth::note_details::Techniques;

    const MIDDLE_C: i64 = 60;
    const LOW_E: usize = 0;
    const A_STRING: usize = 1;
    const D_STRING: usize = 2;
    const G_STRING: usize = 3;
    const B_STRING: usize = 4;
    const HIGH_E: usize = 5;

    fn hand(position: i64) -> FrettingHand {
        FrettingHand {
            tuning: OpenTuning::Standard,
            capo: 0,
            position,
            techniques: TechniqueSlots::ELECTRIC,
        }
    }

    /// A note of a pitch from one step to another, counted in whole notes.
    fn note(start: i128, end: i128, pitch: i64) -> NoteToPlace {
        let (start, end) = (Rational::whole(start), Rational::whole(end));
        NoteToPlace { start, end, pitch, marks: NoteMarks::default() }
    }

    /// The places the hand at a position gives a list of notes.
    fn placed(position: i64, mut notes: Vec<NoteToPlace>) -> Vec<Option<LanePlace>> {
        hand(position).place_notes(&mut notes);
        notes.iter().map(NoteToPlace::place).collect()
    }

    /// The place the hand at a position gives one note of a pitch with techniques, alone.
    fn alone(position: i64, pitch: i64, techniques: Techniques) -> Option<LanePlace> {
        let mut played = note(0, 1, pitch);
        played.marks.style.techniques = techniques;
        placed(position, vec![played])[0]
    }

    #[test]
    fn middle_c_at_position_0_is_on_the_b_string_at_the_first_fret() {
        let first_fret = 1;
        let place = alone(0, MIDDLE_C, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(B_STRING, first_fret)));
    }

    #[test]
    fn middle_c_at_position_7_is_on_the_d_string_at_the_tenth_fret() {
        let (position, tenth_fret) = (7, 10);
        let place = alone(position, MIDDLE_C, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(D_STRING, tenth_fret)));
    }

    #[test]
    fn an_open_string_is_played_at_position_0() {
        let open_g = 55;
        let place = alone(0, open_g, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(G_STRING, 0)));
    }

    #[test]
    fn a_bent_note_is_never_played_on_an_open_string() {
        let (open_g, fifth_fret) = (55, 5);
        let bent = Techniques::default().with(BEND);
        assert_eq!(alone(0, open_g, bent), Some(LanePlace::new(D_STRING, fifth_fret)));
    }

    #[test]
    fn above_position_0_a_note_an_open_string_plays_is_fretted_on_the_string_below() {
        let (high_e, position, fifth_fret) = (64, 5, 5);
        let place = alone(position, high_e, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(B_STRING, fifth_fret)));
    }

    #[test]
    fn where_two_strings_reach_a_note_the_lower_fret_wins() {
        let b_below_middle_c = 59;
        let place = alone(0, b_below_middle_c, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(B_STRING, 0)));
    }

    #[test]
    fn a_tune_climbing_past_position_0_goes_up_the_thinnest_string() {
        let (high_c, eighth_fret) = (72, 8);
        let place = alone(0, high_c, Techniques::default());
        assert_eq!(place, Some(LanePlace::new(HIGH_E, eighth_fret)));
    }

    #[test]
    fn a_note_below_the_lowest_string_has_no_place() {
        let below_low_e = 39;
        assert_eq!(alone(0, below_low_e, Techniques::default()), None);
    }

    #[test]
    fn a_note_above_the_highest_fret_has_no_place() {
        let above_the_highest_fret = STANDARD_STRINGS[HIGH_E] + HIGHEST_FRET + 1;
        assert_eq!(alone(0, above_the_highest_fret, Techniques::default()), None);
    }

    #[test]
    fn standard_tuning_plays_from_the_open_low_e_to_the_high_e_strings_highest_fret() {
        let (low_e, high_d) = (40, 86);
        assert_eq!(OpenTuning::Standard.range(), low_e..=high_d);
    }

    /// The hand of a bass tuning at Position 0.
    fn bass_hand(tuning: OpenTuning) -> FrettingHand {
        FrettingHand {
            tuning,
            capo: 0,
            position: 0,
            techniques: TechniqueSlots::new(BASS_TECHNIQUES),
        }
    }

    #[test]
    fn a_five_string_bass_plays_its_low_b_on_the_b_string_and_a_four_string_cannot() {
        let low_b = 23;
        let five = bass_hand(OpenTuning::FiveString).places_of(&[low_b]);
        assert_eq!(five, vec![Some(LanePlace::new(0, 0))]);
        assert_eq!(bass_hand(OpenTuning::FourString).places_of(&[low_b]), vec![None]);
    }

    /// A bass's open strings: the low B, E, D of drop D, and its highest, G; how many strings a four-string and a
    /// five-string bass have.
    const BASS_LOW_B: i64 = 23;
    const BASS_LOW_E: i64 = 28;
    const BASS_LOW_D: i64 = 26;
    const BASS_G: i64 = 43;
    const FOUR: usize = 4;
    const FIVE: usize = 5;

    #[test]
    fn each_bass_tuning_has_its_own_count_of_strings_and_range() {
        let top = BASS_G + HIGHEST_FRET;
        assert_eq!(OpenTuning::FourString.strings(), FOUR);
        assert_eq!(OpenTuning::FourString.range(), BASS_LOW_E..=top);
        assert_eq!(OpenTuning::FourStringDropD.range(), BASS_LOW_D..=top);
        assert_eq!(OpenTuning::FiveString.strings(), FIVE);
        assert_eq!(OpenTuning::FiveString.range(), BASS_LOW_B..=top);
    }

    #[test]
    fn a_four_note_chord_on_a_four_string_bass_takes_all_four_strings() {
        let open_strings = OpenTuning::FourString.open_strings();
        let places = bass_hand(OpenTuning::FourString).places_of(open_strings);
        let strings: Vec<usize> = places.iter().flatten().map(|place| place.lane()).collect();
        assert_eq!(strings, (0..FOUR).collect::<Vec<usize>>());
    }

    #[test]
    fn a_note_a_glide_runs_into_on_the_same_string_is_marked_slid() {
        let (low_a, b, third_step) = (57, 59, 2);
        let mut gliding = note(0, 1, low_a);
        gliding.marks.glide = true;
        let mut notes = vec![gliding, note(1, third_step, b)];
        hand(0).place_notes(&mut notes);
        assert!(!notes[0].marks.style.slid);
        assert!(notes[1].marks.style.slid);
    }

    #[test]
    fn a_drop_tuning_plays_down_to_its_dropped_string() {
        let low_d = 38;
        assert_eq!(*OpenTuning::DropD.range().start(), low_d);
    }

    #[test]
    fn a_hand_written_chord_plays_each_note_on_a_string_of_its_own_within_the_hands_reach() {
        let position = 3;
        let c_major_barre = [48, 55, 60, 64, 67];
        let chord = c_major_barre.iter().map(|pitch| note(0, 1, *pitch)).collect();
        let places: Vec<LanePlace> = placed(position, chord).into_iter().flatten().collect();
        let mut strings: Vec<usize> = places.iter().map(|place| place.lane()).collect();
        strings.sort_unstable();
        strings.dedup();
        assert_eq!(strings.len(), c_major_barre.len(), "{places:?}");
        let reached = |place: &LanePlace| hand(position).distance(place.position()) == 0;
        assert!(places.iter().all(reached), "{places:?}");
    }

    #[test]
    fn a_note_starting_while_another_on_its_string_sounds_takes_the_nearest_free_string() {
        let (c, c_sharp) = (MIDDLE_C, MIDDLE_C + 1);
        let (first_fret, sixth_fret) = (1, 6);
        let (second_step, third_step, fifth_step) = (1, 2, 4);
        let (long, short) = (note(0, fifth_step, c), note(second_step, third_step, c_sharp));
        let places = placed(0, vec![long, short]);
        let expected = [
            Some(LanePlace::new(B_STRING, first_fret)),
            Some(LanePlace::new(G_STRING, sixth_fret)),
        ];
        assert_eq!(places, expected);
    }

    #[test]
    fn a_note_after_one_that_has_ended_is_placed_by_its_pitch_alone() {
        let (c, c_sharp) = (MIDDLE_C, MIDDLE_C + 1);
        let (first_fret, second_fret) = (1, 2);
        let third_step = 2;
        let (first, second) = (note(0, 1, c), note(1, third_step, c_sharp));
        let places = placed(0, vec![first, second]);
        let expected = [
            Some(LanePlace::new(B_STRING, first_fret)),
            Some(LanePlace::new(B_STRING, second_fret)),
        ];
        assert_eq!(places, expected);
    }

    /// The techniques of a note marked with one of the electric guitar's.
    fn marked(technique: GuitarTechnique) -> Techniques {
        let slot = ELECTRIC_TECHNIQUES.iter().position(|own| *own == technique);
        Techniques::default().with(slot.expect("the electric guitar plays it"))
    }

    #[test]
    fn a_harmonic_is_played_on_the_open_string_whose_lowest_partial_sounds_it() {
        let (low_a, e_above_middle_c, middle_c) = (57, 64, 60);
        let harmonic = marked(GuitarTechnique::Harmonic);
        assert_eq!(alone(0, low_a, harmonic), Some(LanePlace::new(A_STRING, 0)));
        assert_eq!(alone(0, e_above_middle_c, harmonic), Some(LanePlace::new(A_STRING, 0)));
        let fretted = alone(0, middle_c, Techniques::default());
        assert_eq!(alone(0, middle_c, harmonic), fretted, "no open string sounds middle C");
    }

    #[test]
    fn a_squeal_is_fretted_two_octaves_below_its_pitch_where_a_string_reaches_it() {
        let (high_g, high_c, third_fret) = (79, 72, 3);
        let squeal = marked(GuitarTechnique::Squeal);
        assert_eq!(alone(0, high_g, squeal), Some(LanePlace::new(G_STRING, 0)));
        assert_eq!(alone(0, high_c, squeal), Some(LanePlace::new(A_STRING, third_fret)));
        let below_every_string = OpenTuning::Standard.open_strings()[0] + squeal_semitones() - 1;
        let plain = alone(0, below_every_string, Techniques::default());
        assert_eq!(alone(0, below_every_string, squeal), plain);
    }

    #[test]
    fn a_legato_note_stays_on_the_string_of_the_note_before() {
        let (low_a, high_e) = (57, 64);
        let (second_fret, ninth_fret) = (2, 9);
        let (second_step, third_step) = (1, 2);
        let mut slurred = note(second_step, third_step, high_e);
        slurred.marks.style.techniques = marked(GuitarTechnique::Legato);
        let places = placed(0, vec![note(0, second_step, low_a), slurred]);
        let expected = [
            Some(LanePlace::new(G_STRING, second_fret)),
            Some(LanePlace::new(G_STRING, ninth_fret)),
        ];
        assert_eq!(places, expected);
    }

    #[test]
    fn a_tapped_note_is_never_played_on_an_open_string() {
        let (open_g, fifth_fret) = (55, 5);
        let tapped = marked(GuitarTechnique::Tap);
        assert_eq!(alone(0, open_g, tapped), Some(LanePlace::new(D_STRING, fifth_fret)));
    }

    #[test]
    fn a_note_a_glide_runs_into_stays_on_the_string_it_glides_from() {
        let (low_a, high_e) = (57, 64);
        let (second_fret, ninth_fret) = (2, 9);
        let (third_step, fourth_step) = (2, 3);
        let mut gliding = note(0, third_step, low_a);
        gliding.marks.glide = true;
        let after = note(1, fourth_step, high_e);
        let places = placed(0, vec![gliding, after]);
        let expected = [
            Some(LanePlace::new(G_STRING, second_fret)),
            Some(LanePlace::new(G_STRING, ninth_fret)),
        ];
        assert_eq!(places, expected);
    }

    #[test]
    fn a_note_that_brings_a_place_keeps_it_and_its_string_is_taken() {
        let (low_g, low_c) = (43, 48);
        let third_fret = 3;
        let mut brought = note(0, 1, low_g);
        brought.marks.style.place = Some(LanePlace::new(LOW_E, third_fret));
        let places = placed(0, vec![brought, note(0, 1, low_c)]);
        let expected =
            [Some(LanePlace::new(LOW_E, third_fret)), Some(LanePlace::new(A_STRING, third_fret))];
        assert_eq!(places, expected);
    }

    #[test]
    fn a_clips_notes_are_placed_the_same_whatever_comes_before_them() {
        let tune = [64, 67, 69, 71, 72, 71, 69, 67];
        let second_bar = tune.len() as i128;
        let bar = |first: i128| {
            tune.iter().zip(first..).map(|(pitch, step)| note(step, step + 1, *pitch)).collect()
        };
        let once = placed(0, bar(0));
        let looped: Vec<NoteToPlace> = [bar(0), bar(second_bar)].concat();
        let twice = placed(0, looped);
        assert_eq!(twice[..tune.len()], twice[tune.len()..]);
        assert_eq!(once, twice[..tune.len()]);
    }
}
