// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What each part offers the Mod Matrix, compared with what the voice plays: a type that offers each source and each
//! destination played with a route from it, scaled by it or to it, each picker of every type read for the names it
//! shows, and a type's oscillators moved one by one.

use std::iter::once_with;

use libtest_mimic::Trial;
use llamatron_core::data::Data;
use llamatron_core::editing::edited::{ObjectRow, SavedObjectAccess};
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, EFFECTS, LFOS, MATRIX, OSCILLATORS};
use llamatron_synthesis::synth::matrix::offered::offered;
use llamatron_synthesis::synth::matrix::settings::MatrixRoute;
use llamatron_synthesis::synth::matrix::{Destination, Source, DESTINATION, SOURCE, VIA};
use llamatron_synthesis::synth::note_details::Techniques;
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_synthesis::synth::oscillators::growl::constants as growl;
use llamatron_synthesis::synth::oscillators::{self, OscillatorCount};
use llamatron_synthesis::synth::sound::list_item::SoundListItem as _;
use llamatron_synthesis::synth::sound::{editor, offered_types, ENVELOPE_PARTS};
use llamatron_synthesis::{effects, synth::modulators};
use llamatron_tests::sounds::{destination_word, list, moved, shown_rows, source_word};
use llamatron_tests::synth_playing::{
    differs, instrument, played, route, sound, text, typed, whole, PlayedAs,
};
use llamatron_tests::tried_settings::{
    effect_rows, effect_variants, stored, tried_in, tried_settings, TriedRow, FULL_MIX,
};

use crate::item_test::{test, test_of_each};

/// The routes' Amount, in percent, and the Rate of the LFO that moves each destination, fast enough to swing both ways
/// within a note and slow enough that a slow circuit follows it.
const FULL_AMOUNT: i128 = 100;
const MOVING_RATE: i128 = 50;
/// The Modulators slot of that LFO, the slot each modulator is tried in and the block each effect is, from 0.
const MOVING_SLOT: usize = 0;
const TRIED_SLOT: usize = 1;
const TRIED_BLOCK: usize = 0;
/// The first output of a Snail's Slow circuit and of its Slower one, and how far each is routed onto the cutoff.
const SLOW_OUTPUT: usize = 0;
const SLOWER_OUTPUT: usize = 3;
const LISTENING_AMOUNT: i128 = 30;

/// The tests of this file, that of every route a part offers one for each route.
pub(super) fn tests() -> Vec<Trial> {
    let mut tests =
        test_of_each(every_route(), RouteTrial::name, every_route_a_part_offers_is_heard);
    tests.extend([
        test(every_type_that_plays_voices_offers_its_wave_its_pitch_and_its_tuning),
        test(every_type_offers_all_its_oscillators_and_the_only_one_as_osc_1),
        test(a_type_of_several_oscillators_offers_osc_1_only_where_it_plays_it_alone),
        test(every_synth_lists_accent_and_glide_under_source_and_under_via),
        test(no_picker_of_a_route_shows_a_name_twice),
        test(a_route_to_one_oscillator_leaves_the_other_where_it_is),
    ]);
    tests
}

/// A place in a sound whose types offer the matrix something: a part of the voice, the tried slot or the tried block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OfferingPlace {
    Part(&'static str),
    Slot,
    Block,
}

impl OfferingPlace {
    /// The place whose part gives a source: none for a note's own, a MIDI CC's, and those of the slots not tried.
    fn of_source(source: Source) -> Option<OfferingPlace> {
        match source {
            Source::Envelope(place) => Some(OfferingPlace::Part(ENVELOPE_PARTS[place])),
            Source::Lfo(TRIED_SLOT) | Source::Snail(TRIED_SLOT, _) => Some(OfferingPlace::Slot),
            Source::Oscillator | Source::Osc(_) => Some(OfferingPlace::Part(OSCILLATORS)),
            Source::Lfo(_)
            | Source::Snail(..)
            | Source::Velocity
            | Source::Accent
            | Source::Glide
            | Source::Random
            | Source::Control(_) => None,
        }
    }

    /// The place whose part a destination moves: none for those of the slots and the blocks not tried.
    fn of_destination(destination: Destination) -> Option<OfferingPlace> {
        match destination {
            Destination::Rate(TRIED_SLOT) | Destination::Weight(TRIED_SLOT, _) => {
                Some(OfferingPlace::Slot)
            }
            Destination::Knob(TRIED_BLOCK, _) => Some(OfferingPlace::Block),
            Destination::Rate(_) | Destination::Weight(..) | Destination::Knob(..) => None,
            Destination::Cutoff | Destination::Resonance => {
                Some(OfferingPlace::Part(SoundWords::FILTER))
            }
            Destination::Amp => Some(OfferingPlace::Part(spec::AMP)),
            _ => Some(OfferingPlace::Part(OSCILLATORS)),
        }
    }

    /// Every type a person may choose in the place.
    fn types(self) -> Vec<&'static str> {
        let types = match self {
            OfferingPlace::Part(part) => offered_types(part),
            OfferingPlace::Slot => modulators::offered(),
            OfferingPlace::Block => effects::offered(),
        };
        types.into_iter().map(|(kind, _)| kind).collect()
    }

    /// The sounds a type is tried in here, each made as it is asked for: the one its settings are tried in, then each
    /// with one of them moved, since what a route moves may be heard only with another setting moved.
    fn sounds(self, kind: &'static str) -> Box<dyn Iterator<Item = Data>> {
        match self {
            OfferingPlace::Part(part) => Box::new(sounds_of_part(part, kind)),
            OfferingPlace::Slot => {
                let with_slot = |slot| with_setting(LFOS, list(vec![moving_lfo(), slot]));
                Box::new(modulator_slots(kind).into_iter().map(with_slot))
            }
            OfferingPlace::Block => {
                let with_block = |block| with_setting(EFFECTS, list(vec![block]));
                Box::new(effect_blocks(kind).into_iter().map(with_block))
            }
        }
    }

    /// What makes a move of the place's part heard where the part sounds only through a route: the tried slot's outputs,
    /// an LFO's one and an output of each circuit of a Snail's that a route weights, onto the cutoff.
    fn listening(self) -> Vec<Data> {
        if self != OfferingPlace::Slot {
            return Vec::new();
        }
        let outputs = [
            Source::Lfo(TRIED_SLOT),
            Source::Snail(TRIED_SLOT, SLOW_OUTPUT),
            Source::Snail(TRIED_SLOT, SLOWER_OUTPUT),
        ];
        outputs.map(|output| route(source_word(output), spec::CUTOFF, LISTENING_AMOUNT)).to_vec()
    }
}

/// The LFO that moves each destination.
fn moving_lfo() -> Data {
    sound(&[(spec::ON, Data::Bool(true)), (spec::RATE_PERCENT, whole(MOVING_RATE))])
}

/// The sound the parts not tried stand in, one of its settings as given.
fn with_setting(key: &str, value: Data) -> Data {
    let mut sound = tried_in(spec::AMP, spec::CLEAN);
    sound.set(key, value);
    sound
}

/// The sound a type of a voice's part is tried in, then that sound with each of the type's settings at each value its
/// page moves it to.
fn sounds_of_part(part: &'static str, kind: &'static str) -> impl Iterator<Item = Data> {
    let row_of = move |setting| TriedRow::of(part, kind, setting)?.ok();
    let at_each_value =
        |row: TriedRow| row.values().into_iter().filter_map(move |value| row.with_value(&value));
    let settings = once_with(move || tried_settings(part, kind)).flatten();
    let moved = settings.filter_map(row_of).flat_map(at_each_value);
    let moved_sounds = moved.map(|instrument| Sound::of(&instrument).synth().to_data());
    once_with(move || tried_in(part, kind)).chain(moved_sounds)
}

/// A Modulators slot of a type, on, then with each of its settings moved; the slot alone where it has no modulator.
fn modulator_slots(kind: &'static str) -> Vec<Data> {
    let mut slot = typed(kind);
    let Some(editor) = editor(LFOS, kind) else { return vec![slot] };
    slot.set(spec::ON, Data::Bool(true));
    let mut slots = vec![slot.clone()];
    for row in shown_rows(&editor, &slot) {
        slots.extend(with_row_moved(&editor, &slot, &row));
    }
    slots
}

/// An effect's block at full Mix in each combination of its choices it is tried in, then with each of its settings
/// moved.
fn effect_blocks(effect: &'static str) -> Vec<Data> {
    let mut blocks = effect_variants(effect, FULL_MIX);
    for tried in effect_rows(effect) {
        blocks.extend(with_row_moved(&tried.editor, &tried.block, &tried.row));
    }
    blocks
}

/// A part's data with one of its page's rows at each value the row takes.
fn with_row_moved(editor: &SavedObjectAccess, data: &Data, row: &ObjectRow) -> Vec<Data> {
    let at = |value: &PlainValue| stored(editor, data, row.key, value);
    moved(&row.facts).iter().filter_map(at).collect()
}

/// The ways a sound's oscillators play: a held note and a phrase, each plainly and marked with each technique its type
/// declares, one at a time, so that a route moving how a technique plays, such as the Guitar's Bend amount, is heard on
/// its notes.
fn ways_played(sound: &Data) -> Vec<(PlayedAs, Techniques)> {
    let spec = Sound::of(&instrument(sound.clone())).part(OSCILLATORS);
    let kind = spec.get(spec::TYPE).and_then(Data::as_str).unwrap_or_default().to_string();
    let declared = oscillators::techniques(&kind, &spec).len();
    let marked = (0..declared).map(|slot| Techniques::default().with(slot));
    let plain_and_marked = [Techniques::default()].into_iter().chain(marked);
    plain_and_marked.flat_map(|techniques| PlayedAs::ALL.map(|way| (way, techniques))).collect()
}

/// An instrument playing a sound with routes in its first lanes, as a set with both opens.
fn with_routes(sound: &Data, routes: Vec<Data>) -> Instrument {
    let mut routed = sound.clone();
    if routed.get(LFOS).is_none() {
        routed.set(LFOS, list(vec![moving_lfo()]));
    }
    routed.set(MATRIX, list(routes));
    instrument(routed)
}

/// Whether a sound still has a route it is opened with, or has dropped it.
fn has_route(sound: &Data, route: &Data) -> bool {
    let opened = with_routes(sound, vec![route.clone()]);
    let routes = Sound::of(&opened).synth().items(MATRIX);
    routes.iter().any(|held| held.get(spec::SOURCE).is_some())
}

/// A route from, scaled by or to something that a place's types offer, and the routes beside it that make what it does
/// heard.
struct RouteTrial {
    place: OfferingPlace,
    route: Data,
    listening: Vec<Data>,
}

impl RouteTrial {
    /// The route's Source, Via and Destination, as a set file names them.
    fn name(&self) -> String {
        let word = |end: &str| self.route.get(end).and_then(Data::as_str).unwrap_or_default();
        [spec::SOURCE, spec::VIA, spec::DESTINATION].map(word).join(" ")
    }

    /// The first type of the place that offers the route.
    fn first_offering_type(&self) -> Option<&'static str> {
        let is_offered = |kind: &&'static str| {
            self.place.sounds(kind).next().is_some_and(|sound| has_route(&sound, &self.route))
        };
        self.place.types().into_iter().find(is_offered)
    }

    /// Whether a sound plays differently with the route than without it, in one of the ways it plays.
    fn is_heard_in(&self, sound: &Data) -> bool {
        let RouteTrial { route, listening, .. } = self;
        let routed = listening.iter().chain([route]).cloned().collect();
        let (without, with) = (with_routes(sound, listening.clone()), with_routes(sound, routed));
        ways_played(sound).into_iter().any(|(way, techniques)| {
            differs(&way.played(&without, techniques), &way.played(&with, techniques))
        })
    }
}

/// The routes that try each source and each destination the parts offer once: from each source onto the cutoff, scaling
/// the velocity's move of the cutoff by it, and from an LFO to each destination.
fn every_route() -> Vec<RouteTrial> {
    let table = offered();
    let from_sources = table.sources.iter().filter_map(|offer| {
        let mut scaled = route(source_word(Source::Velocity), spec::CUTOFF, FULL_AMOUNT);
        scaled.set(spec::VIA, text(&offer.word));
        let read = route(&offer.word, spec::CUTOFF, FULL_AMOUNT);
        Some((OfferingPlace::of_source(offer.what)?, vec![read, scaled], Vec::new()))
    });
    let moving = source_word(Source::Lfo(MOVING_SLOT));
    let to_destinations = table.destinations.iter().filter_map(|offer| {
        let moves = route(moving, &offer.word, FULL_AMOUNT);
        let place = OfferingPlace::of_destination(offer.what)?;
        Some((place, vec![moves], place.listening()))
    });
    let trials = |(place, routes, listening): (OfferingPlace, Vec<Data>, Vec<Data>)| {
        let trial = move |route| RouteTrial { place, route, listening: listening.clone() };
        routes.into_iter().map(trial)
    };
    from_sources.chain(to_destinations).flat_map(trials).collect()
}

/// Each source a part offers, as a route's Source and as its Via, and each destination changes the sound that a type
/// offering it plays, plainly or with one of its techniques. Each is tried on one type, the first that offers it.
fn every_route_a_part_offers_is_heard(trial: &RouteTrial) {
    let kind = trial.first_offering_type().expect("a type that offers the route");
    let is_heard = trial.place.sounds(kind).any(|sound| trial.is_heard_in(&sound));
    assert!(is_heard, "{kind} offers it, and it is heard in no sound");
}

/// A sound of a type of oscillators has a route from its wave, to its pitch, its Tune and its Fine wherever the type
/// plays voices, whose pitch and wave are the voice's own, and nowhere else: a drum's and a kit's hits have neither.
fn every_type_that_plays_voices_offers_its_wave_its_pitch_and_its_tuning() {
    let tuned = [Destination::Pitch, Destination::Tune, Destination::Fine];
    let to_tuning = tuned.map(|moves| route(spec::VELOCITY, destination_word(moves), FULL_AMOUNT));
    let from_wave = route(source_word(Source::Oscillator), spec::CUTOFF, FULL_AMOUNT);
    for entry in oscillators::REGISTRY {
        let sound = tried_in(OSCILLATORS, entry.name);
        for route in to_tuning.iter().chain([&from_wave]) {
            let is_offered = has_route(&sound, route);
            assert_eq!(is_offered, entry.plays.has_voices(), "{}: {route:?}", entry.name);
        }
    }
}

/// A route's Source, Via and Moves.
const ENDS: [SettingId; 3] = [SOURCE.id(), VIA.id(), DESTINATION.id()];
/// The names of a type's oscillators together and of the first, the numbers an oscillator goes by, and the tuning of one
/// that a route moves, each part of it with the names it goes by: Growl's Osc 2 has a Detune where the others have a
/// Tune.
const ALL_OSCILLATORS: &str = "Osc (All)";
const FIRST_OSCILLATOR: &str = "Osc 1";
const OSCILLATOR_NUMBERS: [usize; 3] = [1, 2, 3];
const TUNING_NAMES: [&[&str]; 3] = [&["Pitch"], &["Tune", "Detune"], &["Fine"]];
/// How many oscillators Growl and Drone tune one by one.
const PAIR: usize = 2;

/// The names a picker of a sound's route offers, the route as given.
pub(super) fn picked(sound: &Data, route: &Data, end: SettingId) -> Vec<String> {
    let sound = Sound::of(&instrument(sound.clone()));
    let row = MatrixRoute::row(end).expect("a route's Source, Via and Moves");
    let choices =
        row.allowed().choices(&MatrixRoute::of_item(route), &MatrixRoute::context(sound.synth()));
    choices.into_iter().map(|choice| choice.label).collect()
}

/// What a type of oscillators offers a new route to read and to move, by name.
struct OfferedNames {
    read: Vec<String>,
    moved: Vec<String>,
}

impl OfferedNames {
    fn of(kind: &'static str) -> OfferedNames {
        let (sound, unrouted) = (tried_in(OSCILLATORS, kind), Data::map_of(Vec::new()));
        OfferedNames {
            read: picked(&sound, &unrouted, SOURCE.id()),
            moved: picked(&sound, &unrouted, DESTINATION.id()),
        }
    }

    /// The names of an oscillator's tuning that are offered: its Pitch, its Tune and its Fine together, or none.
    fn tuning(&self, oscillator: &str) -> Vec<&'static str> {
        let is_moved = |name: &&str| self.moved.contains(&format!("{oscillator} / {name}"));
        let offered: Vec<&str> = TUNING_NAMES.concat().into_iter().filter(is_moved).collect();
        let is_whole = offered.is_empty() || offered.len() == TUNING_NAMES.len();
        assert!(is_whole, "{oscillator}: {:?}", self.moved);
        offered
    }

    fn has_tuning(&self, oscillator: &str) -> bool {
        !self.tuning(oscillator).is_empty()
    }

    fn is_read(&self, oscillator: &str) -> bool {
        self.read.iter().any(|name| name == oscillator)
    }

    /// The numbers of the oscillators tuned one by one.
    fn tuned_alone(&self) -> Vec<usize> {
        let is_tuned = |number: &usize| self.has_tuning(&format!("Osc {number}"));
        OSCILLATOR_NUMBERS.into_iter().filter(is_tuned).collect()
    }
}

/// Every type that plays voices offers Osc (All) to read, and its Pitch, Tune and Fine to move. A type of one
/// oscillator offers the same again as Osc 1, so that a route made to either goes on under it.
fn every_type_offers_all_its_oscillators_and_the_only_one_as_osc_1() {
    for entry in oscillators::REGISTRY {
        let names = OfferedNames::of(entry.name);
        let has_voices = entry.plays.has_voices();
        assert_eq!(names.has_tuning(ALL_OSCILLATORS), has_voices, "{}", entry.name);
        assert_eq!(names.is_read(ALL_OSCILLATORS), has_voices, "{}", entry.name);
        assert_eq!(entry.count == OscillatorCount::None, !has_voices, "{}", entry.name);
        let is_only_osc_1 = names.tuned_alone() == [1] && names.is_read(FIRST_OSCILLATOR);
        assert_eq!(is_only_osc_1, entry.count == OscillatorCount::One, "{}", entry.name);
    }
}

/// Of the types with several oscillators, Asheville, Drone and Growl offer by number those they tune one by one, Osc 1
/// to read among them; the others tune none alone, and offer no Osc 1.
fn a_type_of_several_oscillators_offers_osc_1_only_where_it_plays_it_alone() {
    let several = oscillators::REGISTRY.iter().filter(|it| it.count == OscillatorCount::Several);
    for entry in several {
        let names = OfferedNames::of(entry.name);
        let numbers: &[usize] = match entry.name {
            spec::ASHEVILLE => &OSCILLATOR_NUMBERS,
            drone::NAME | growl::NAME => &OSCILLATOR_NUMBERS[..PAIR],
            _ => &[],
        };
        assert_eq!(names.tuned_alone(), numbers, "{}", entry.name);
        assert_eq!(names.is_read(FIRST_OSCILLATOR), !numbers.is_empty(), "{}", entry.name);
    }
}

/// Every synth lists a note's Accent and its Glide under a route's Source and under its Via, whatever its oscillators.
fn every_synth_lists_accent_and_glide_under_source_and_under_via() {
    let unrouted = Data::map_of(Vec::new());
    for entry in oscillators::REGISTRY {
        let sound = tried_in(OSCILLATORS, entry.name);
        for end in [SOURCE.id(), VIA.id()] {
            let names = picked(&sound, &unrouted, end);
            for mark in ["Accent", "Glide"] {
                let is_listed = names.iter().any(|name| name == mark);
                assert!(is_listed, "{}: {mark} in {names:?}", entry.name);
            }
        }
    }
}

/// The names that are more than once among some.
fn repeated(names: &[String]) -> Vec<String> {
    let is_repeated = |(at, name): &(usize, &String)| names[..*at].contains(name);
    names.iter().enumerate().filter(is_repeated).map(|(_, name)| name.clone()).collect()
}

/// The names the pickers of a type's sounds show twice, with each of its settings moved, and where a route moves
/// something the type plays, listed or not.
fn repeated_in_pickers(place: OfferingPlace, kind: &'static str) -> Vec<String> {
    let sounds: Vec<Data> = place.sounds(kind).collect();
    let unrouted = Data::map_of(Vec::new());
    let as_set = sounds.iter().flat_map(|sound| ENDS.map(|end| picked(sound, &unrouted, end)));
    let every_route =
        offered().destinations.iter().map(|to| route(spec::VELOCITY, &to.word, FULL_AMOUNT));
    let routed = every_route
        .filter(|route| has_route(&sounds[0], route))
        .map(|route| picked(&sounds[0], &route, DESTINATION.id()));
    let repeats = as_set.chain(routed).flat_map(|names| repeated(&names));
    repeats.map(|name| format!("{place:?} {kind}: {name}")).collect()
}

/// No Source, Via or Moves picker shows one name twice, whatever type each part of the sound is.
fn no_picker_of_a_route_shows_a_name_twice() {
    let parts = [OSCILLATORS, SoundWords::FILTER, spec::AMP].into_iter().chain(ENVELOPE_PARTS);
    let places = parts.map(OfferingPlace::Part).chain([OfferingPlace::Slot, OfferingPlace::Block]);
    let of_place = |place: OfferingPlace| place.types().into_iter().map(move |kind| (place, kind));
    let repeats: Vec<String> = places
        .flat_map(of_place)
        .flat_map(|(place, kind)| repeated_in_pickers(place, kind))
        .collect();
    assert!(repeats.is_empty(), "shown twice: {repeats:#?}");
}

/// A type whose oscillators are tuned one by one, with nothing in it that lets one oscillator be heard in the other's
/// sound, the choices that set its further voices on pitches of their own, and the settings that silence its Osc 1 and
/// its Osc 2.
struct TunedAlone {
    kind: &'static str,
    apart: &'static [(&'static str, i128)],
    further: &'static [(&'static str, &'static str)],
    silent: [&'static [(&'static str, i128)]; PAIR],
}

/// Where Balance sounds Osc 1 alone and Osc 2 alone, and as many voices as let Osc 1 and Osc 2 have two more each.
const OSC1_ALONE: i128 = 0;
const OSC2_ALONE: i128 = 100;
const SIX_VOICES: i128 = 6;

const TUNED_ALONE: [TunedAlone; 3] = [
    TunedAlone {
        kind: spec::ASHEVILLE,
        apart: &[(spec::DRIFT, 0), (spec::OSC3_MIX, 0)],
        further: &[],
        silent: [&[(spec::OSC1_MIX, 0)], &[(spec::OSC2_MIX, 0)]],
    },
    TunedAlone {
        kind: drone::NAME,
        apart: &[
            (drone::DRIFT, 0),
            (drone::RASP, 0),
            (drone::PULL, 0),
            (drone::HOWL, 0),
            (drone::SUB, 0),
            (drone::VOICES, SIX_VOICES),
        ],
        // In Unison Tune also spreads the further voices, Osc 1's among them.
        further: &[(drone::TUNING, drone::OCTAVES)],
        silent: [&[(drone::BALANCE, OSC2_ALONE)], &[(drone::BALANCE, OSC1_ALONE)]],
    },
    TunedAlone {
        kind: growl::NAME,
        apart: &[(growl::DRIFT, 0), (growl::NOISE, 0), (growl::FM, 0)],
        further: &[],
        silent: [&[(growl::LEVEL1, 0)], &[(growl::LEVEL2, 0)]],
    },
];

impl TunedAlone {
    /// The type's sound with one of its two oscillators heard alone, Osc 1 or Osc 2 from 0.
    fn heard_alone(&self, oscillator: usize) -> Data {
        let own = self.apart.iter().chain(self.silent[1 - oscillator]);
        let own = own.map(|(setting, value)| (*setting, whole(*value)));
        let further = self.further.iter().map(|(setting, choice)| (*setting, text(choice)));
        let typed = [(spec::TYPE, text(self.kind))].into_iter().chain(own).chain(further);
        with_setting(OSCILLATORS, sound(&typed.collect::<Vec<_>>()))
    }

    /// Asserts that a route to one oscillator's Pitch, Tune or Fine is heard on that oscillator and leaves the other
    /// the same sample for sample.
    fn assert_only_one_moves(&self, moved: usize, tuning: &str) {
        let to_it = route(
            spec::VELOCITY,
            &format!("osc{}_{}", moved + 1, tuning.to_lowercase()),
            FULL_AMOUNT,
        );
        let playings = |heard: usize| {
            let sound = self.heard_alone(heard);
            [Vec::new(), vec![to_it.clone()]].map(|routes| played(&with_routes(&sound, routes)))
        };
        let [before, after] = playings(moved);
        assert!(differs(&before, &after), "{}: not heard, {to_it:?}", self.kind);
        let [before, after] = playings(1 - moved);
        assert!(before.iter().any(|sample| *sample != 0.0), "{}: silent", self.kind);
        assert_eq!(before, after, "{}: the other moved, {to_it:?}", self.kind);
    }
}

/// On Asheville, Drone and Growl a route to one oscillator's Pitch, Tune (Growl's Osc 2's Detune) or Fine moves that
/// oscillator and leaves the other where it is: Drone's further voices each follow the oscillator they play as.
fn a_route_to_one_oscillator_leaves_the_other_where_it_is() {
    for tuned in &TUNED_ALONE {
        let names = OfferedNames::of(tuned.kind);
        for moved in 0..PAIR {
            let tunings = names.tuning(&format!("Osc {}", moved + 1));
            assert_eq!(tunings.len(), TUNING_NAMES.len(), "{}: {tunings:?}", tuned.kind);
            for tuning in tunings {
                tuned.assert_only_one_moves(moved, tuning);
            }
        }
    }
}
