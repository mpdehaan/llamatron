// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song as an Ableton Live 12 set, in Session View and Arrangement View: each
//! scene and track slot holds its clip, and in Arrangement View the scenes play one after another, each as long as its
//! longest clip. The set is built from a template saved by Live: its first MIDI track, which must hold a clip, is copied for
//! each track of the song with any instruments on it, the other MIDI and audio tracks left out and the return tracks kept.

use std::io::Read;

use llamatron_engine::clip::Clip;
use llamatron_engine::error::{RenderError, Rendered};
use llamatron_engine::realizer::{Grid, GridColumn, GridRow};
use llamatron_engine::timing::{keyswitch_events, timed_events};
use llamatron_math::Rational;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_names::characters;
use llamatron_names::fill;
use llamatron_names::live_xml;
use llamatron_names::name_templates;
use llamatron_names::words;
use llamatron_strings::errors;
use llamatron_strings::named;

use crate::xml::{parse, Element};

/// The point between a Live automation tag's name and its number.
const TAG_SEPARATOR: char = '.';

/// The template that comes with the program.
pub const DEFAULT_TEMPLATE: &[u8] = include_bytes!("../templates/live12.als");
const EMPTY_CLIP_BEATS: i128 = 4;
/// The beats of a whole note, as Live counts time in beats.
const BEATS_A_WHOLE_NOTE: i128 = 4;
/// The digits Python's '{:.17g}' keeps, and the smallest exponent it writes plainly.
const SIGNIFICANT_DIGITS: i32 = 17;
const SMALLEST_PLAIN_EXPONENT: i32 = -4;
const NOTE_OFF_VELOCITY: &str = "64";
const NO_GROOVE: &str = "-1";
const BEFORE_CLIP: &str = "-63072000";
const FIRST_CC_TARGET: i64 = 2;
const LIVE_SIGNATURE_UNIT_STEP: i64 = 99;
const XML_DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";

/// The refusal of a song or a template the exporter cannot make a set of.
fn refusal(message: &str) -> RenderError {
    RenderError::Refused(message.to_string())
}

fn refused<T>(message: &str) -> Rendered<T> {
    Err(refusal(message))
}

/// The refusal of a template that lacks an element the set needs, named by its path.
fn lacking<T>(path: &str) -> Rendered<T> {
    refused(&named(
        errors::ERR_LIVE_TEMPLATE_LACKS,
        &[(fill::PATH, path.to_string().into())],
    ))
}

/// A float written as Python's '{:.17g}' writes it.
fn general_17(value: f64) -> String {
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0".to_string()
        } else {
            "0".to_string()
        };
    }
    let scientific = format!("{value:.16e}");
    let (digits, exponent) = scientific
        .split_once(characters::EXPONENT_MARK)
        .unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    if !(SMALLEST_PLAIN_EXPONENT..SIGNIFICANT_DIGITS).contains(&exponent) {
        let digits = digits
            .trim_end_matches(characters::TRAILING_ZERO)
            .trim_end_matches(characters::DECIMAL_POINT);
        let sign = if exponent < 0 {
            characters::MINUS_SIGN
        } else {
            characters::PLUS_SIGN
        };
        return format!("{digits}e{sign}{:02}", exponent.abs());
    }
    let places = (SIGNIFICANT_DIGITS - 1 - exponent).max(0) as usize;
    let fixed = format!("{value:.places$}");
    if fixed.contains(characters::DECIMAL_POINT) {
        fixed
            .trim_end_matches(characters::TRAILING_ZERO)
            .trim_end_matches(characters::DECIMAL_POINT)
            .to_string()
    } else {
        fixed
    }
}

/// A fraction of a whole note as beats, in the way Live writes numbers.
fn beats(whole_notes: Rational) -> String {
    general_17((whole_notes * Rational::whole(BEATS_A_WHOLE_NOTE)).to_float())
}

/// A tempo as Python's str writes it: the song's a whole number where it is one, every other a float.
fn tempo_text(tempo: f64, song: bool) -> String {
    if song && tempo.fract() == 0.0 {
        return format!("{}", tempo as i64);
    }
    llamatron_math::number::shortest_float_text(tempo)
}

/// A yes or no as Live writes it.
fn live_boolean(value: bool) -> &'static str {
    if value {
        words::TRUE
    } else {
        words::FALSE
    }
}

/// Set the Value of the element at a path inside an element, refusing a template that lacks it.
fn set_value(element: &mut Element, path: &str, value: &str) -> Rendered<()> {
    let Some(found) = element.find_mut(path) else {
        return lacking(path);
    };
    found.set(live_xml::VALUE, value);
    Ok(())
}

/// A time signature as Live's code for it: the beats less one, and 99 for each doubling of the unit.
fn live_time_signature(signature: &TimeSignature) -> i64 {
    let doublings = (u64::BITS - 1) as i64 - (signature.get_unit() as u64).leading_zeros() as i64;
    (signature.get_beats() - 1) + LIVE_SIGNATURE_UNIT_STEP * doublings
}

/// A song's grid as a Live set's XML, from a template saved by Live 12.
pub fn live_set(grid: &Grid, template: &[u8]) -> Rendered<Vec<u8>> {
    if grid.rows.is_empty() || grid.columns.is_empty() {
        return refused(errors::ERR_LIVE_SET_NEEDS_SCENES_AND_TRACKS);
    }
    let mut unzipped = String::new();
    flate2::read::GzDecoder::new(template)
        .read_to_string(&mut unzipped)
        .map_err(|problem| {
            RenderError::Refused(named(
                errors::ERR_LIVE_TEMPLATE_UNREADABLE,
                &[(fill::PROBLEM, (problem).to_string().into())],
            ))
        })?;
    let mut root = parse(&unzipped).map_err(|problem| RenderError::Refused(problem.0))?;
    let minor_version = root.get(live_xml::MINOR_VERSION).unwrap_or("");
    let saved_by_live_12 = root.get(live_xml::MAJOR_VERSION)
        == Some(live_xml::LIVE_12_MAJOR_VERSION)
        && minor_version.starts_with(live_xml::LIVE_12_MINOR_VERSION);
    if !saved_by_live_12 {
        return refused(errors::ERR_LIVE_TEMPLATE_NOT_LIVE_12);
    }
    let Some(live_set) = root.find_mut(live_xml::LIVE_SET) else {
        return lacking(live_xml::LIVE_SET);
    };
    let mut next_shared_id: i64 = live_set
        .find(live_xml::NEXT_POINTEE_ID)
        .and_then(|found| found.get(live_xml::VALUE))
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let starts = scene_starts(grid)?;
    set_tempo(grid, live_set, &starts)?;
    set_time_signature(grid, live_set)?;
    build_scenes(grid, live_set)?;
    build_tracks(grid, live_set, &mut next_shared_id, &starts)?;
    set_value(
        live_set,
        live_xml::NEXT_POINTEE_ID,
        &next_shared_id.to_string(),
    )?;
    let mut xml = XML_DECLARATION.to_string();
    root.write(&mut xml);
    Ok(xml.into_bytes())
}

/// The Live set gzipped, as a .als file holds it, or why the compression failed.
pub fn zipped(xml: &[u8]) -> std::io::Result<Vec<u8>> {
    use std::io::Write;
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(xml)?;
    encoder.finish()
}

/// How long a scene plays: as long as its longest clip.
fn row_length(row: &GridRow) -> Rendered<Rational> {
    let mut longest = Rational::ZERO;
    for (_, clip) in &row.clips {
        longest = longest.max(clip.total_length()?);
    }
    Ok(longest)
}

/// When each scene starts in Arrangement View, an empty one lasting a bar of four beats.
fn scene_starts(grid: &Grid) -> Rendered<Vec<Rational>> {
    let mut starts = Vec::new();
    let mut now = Rational::ZERO;
    for row in &grid.rows {
        starts.push(now);
        let length = row_length(row)?;
        now = now
            + if length == Rational::ZERO {
                Rational::new(EMPTY_CLIP_BEATS, BEATS_A_WHOLE_NOTE)
            } else {
                length
            };
    }
    Ok(starts)
}

/// A scene's tempo as Live writes it: its own, or the song's where it has none.
fn scene_tempo(grid: &Grid, row: &GridRow) -> String {
    match row.tempo {
        Some(tempo) => tempo_text(tempo, false),
        None => tempo_text(grid.tempo, true),
    }
}

/// A scene's tempos, each with when it starts inside the scene: its own at its start, then each change.
fn tempos_in(grid: &Grid, row: &GridRow) -> Vec<(Rational, String)> {
    let mut tempos = vec![(Rational::ZERO, scene_tempo(grid, row))];
    tempos.extend(
        row.tempo_changes
            .iter()
            .map(|(time, tempo)| (*time, tempo_text(*tempo, false))),
    );
    tempos
}

/// The main track's envelope automating a control, by the control's automation target.
fn envelope_events<'e>(
    main_track: &'e mut Element,
    control: &str,
) -> Rendered<Option<&'e mut Element>> {
    let Some(target) = main_track
        .find(control)
        .and_then(|found| found.find(live_xml::AUTOMATION_TARGET))
        .and_then(|found| found.get(live_xml::ID))
        .map(str::to_string)
    else {
        return refused(&named(
            errors::ERR_LIVE_TEMPLATE_NO_AUTOMATION_TARGET,
            &[(fill::CONTROL, (control).to_string().into())],
        ));
    };
    let Some(envelopes) = main_track.find_mut(live_xml::AUTOMATION_ENVELOPES_ENVELOPES) else {
        return Ok(None);
    };
    Ok(envelopes
        .children
        .iter_mut()
        .find(|envelope| {
            envelope
                .find(live_xml::ENVELOPE_TARGET_POINTEE_ID)
                .and_then(|found| found.get(live_xml::VALUE))
                == Some(target.as_str())
        })
        .and_then(|envelope| envelope.find_mut(live_xml::AUTOMATION_EVENTS)))
}

/// The set's tempo, and, where a scene has a tempo of its own, the tempo's automation in Arrangement View.
fn set_tempo(grid: &Grid, live_set: &mut Element, starts: &[Rational]) -> Rendered<()> {
    let Some(main_track) = live_set.find_mut(live_xml::MAIN_TRACK) else {
        return lacking(live_xml::MAIN_TRACK);
    };
    let song_tempo = tempo_text(grid.tempo, true);
    set_value(
        main_track,
        live_xml::DEVICE_CHAIN_MIXER_TEMPO_MANUAL,
        &song_tempo,
    )?;
    let Some(events) = envelope_events(main_track, live_xml::DEVICE_CHAIN_MIXER_TEMPO)? else {
        return Ok(());
    };
    for event in &mut events.children {
        event.set(live_xml::VALUE, &song_tempo);
    }
    if grid.rows.iter().any(|row| row.tempo.is_some()) {
        let mut next_id = events.children.len();
        for (row, start) in grid.rows.iter().zip(starts) {
            for (time, tempo) in tempos_in(grid, row) {
                events.add(
                    live_xml::FLOAT_EVENT,
                    &[
                        (live_xml::ID, &next_id.to_string()),
                        (live_xml::TIME, &beats(*start + time)),
                        (live_xml::VALUE, &tempo),
                    ],
                );
                next_id += 1;
            }
        }
    }
    Ok(())
}

/// The set's time signature, and its automation's points.
fn set_time_signature(grid: &Grid, live_set: &mut Element) -> Rendered<()> {
    let Some(main_track) = live_set.find_mut(live_xml::MAIN_TRACK) else {
        return lacking(live_xml::MAIN_TRACK);
    };
    let code = live_time_signature(&grid.time_signature).to_string();
    set_value(
        main_track,
        live_xml::DEVICE_CHAIN_MIXER_TIME_SIGNATURE_MANUAL,
        &code,
    )?;
    if let Some(events) = envelope_events(main_track, live_xml::DEVICE_CHAIN_MIXER_TIME_SIGNATURE)?
    {
        for event in &mut events.children {
            event.set(live_xml::VALUE, &code);
        }
    }
    Ok(())
}

/// The set's scenes, the template's first copied for each scene of the song, with its name and tempo.
fn build_scenes(grid: &Grid, live_set: &mut Element) -> Rendered<()> {
    let Some(scenes) = live_set.find_mut(live_xml::SCENES) else {
        return lacking(live_xml::SCENES);
    };
    let Some(prototype) = scenes.children.first().cloned() else {
        return refused(errors::ERR_LIVE_TEMPLATE_NO_SCENE);
    };
    let mut built = Vec::new();
    for (number, row) in grid.rows.iter().enumerate() {
        let mut scene = prototype.clone();
        scene.set(live_xml::ID, &number.to_string());
        set_value(&mut scene, live_xml::NAME, &row.name)?;
        set_value(&mut scene, live_xml::TEMPO, &scene_tempo(grid, row))?;
        set_value(
            &mut scene,
            live_xml::IS_TEMPO_ENABLED,
            live_boolean(row.tempo.is_some()),
        )?;
        built.push(scene);
    }
    scenes.children = built;
    Ok(())
}

/// Whether an element is one that needs a set-wide id, a target or a pointee.
fn is_shared(tag: &str) -> bool {
    let numbered_target = tag
        .rsplit_once(live_xml::TARGETS_PREFIX)
        .is_some_and(|(_, number)| is_whole_number(number));
    tag.ends_with(live_xml::TARGET) || tag.ends_with(live_xml::POINTEE) || numbered_target
}

/// Whether a text is digits alone, at least one.
fn is_whole_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Give an element that needs a set-wide id the next one free.
fn renumber_shared(element: &mut Element, next_shared_id: &mut i64) {
    if element.get(live_xml::ID).is_some() && is_shared(&element.tag) {
        element.set(live_xml::ID, &next_shared_id.to_string());
        *next_shared_id += 1;
    }
}

/// The template's MIDI clip, which every clip of the set is built from, found in its first MIDI track's clip slots.
fn clip_prototype_of(prototype: &Element) -> Rendered<Element> {
    let mut found = Vec::new();
    prototype
        .find(live_xml::DEVICE_CHAIN_MAIN_SEQUENCER_CLIP_SLOT_LIST)
        .ok_or_else(|| refusal(errors::ERR_LIVE_TEMPLATE_TRACK_NO_CLIP_SLOTS))?
        .each(&mut found);
    found
        .into_iter()
        .find(|element| element.tag == live_xml::MIDI_CLIP)
        .cloned()
        .ok_or_else(|| refusal(errors::ERR_LIVE_TEMPLATE_TRACK_NO_CLIP))
}

/// A track's CC lane: the CC's number, and the id of the automation target a clip's envelope for it points at.
struct Controller {
    number: i64,
    target: String,
}

/// A track's CC lanes, in the template's order.
fn controllers_of(track: &Element) -> Vec<Controller> {
    let Some(controllers) = track.find(live_xml::DEVICE_CHAIN_MAIN_SEQUENCER_MIDI_CONTROLLERS)
    else {
        return Vec::new();
    };
    let mut lanes = Vec::new();
    for item in &controllers.children {
        if let Some(lane) = controller_of(item) {
            lanes.push(lane);
        }
    }
    lanes
}

/// The CC lane an item of a track's MIDI controllers stands for, its CC's number read from the item's tag.
fn controller_of(item: &Element) -> Option<Controller> {
    let tagged = item.tag.split(TAG_SEPARATOR).nth(1)?.parse::<i64>().ok()?;
    let target = item.get(live_xml::ID)?.to_string();
    Some(Controller {
        number: tagged - FIRST_CC_TARGET,
        target,
    })
}

/// A copy of a track's empty clip slot, numbered for its scene.
fn numbered_slot(empty_slot: &Element, place: usize) -> Element {
    let mut slot = empty_slot.clone();
    slot.set(live_xml::ID, &place.to_string());
    slot
}

/// Fill a track's clip slots, one a scene, each holding its clip where the track plays one there, its frozen slots
/// empty, and its arrangement with each clip at its start.
fn fill_clips(
    track: &mut Element,
    template: &ClipTemplate<'_>,
    clips: &[Option<&Clip>],
    starts: &[Rational],
) -> Rendered<()> {
    let Some(slots) = track.find_mut(live_xml::DEVICE_CHAIN_MAIN_SEQUENCER_CLIP_SLOT_LIST) else {
        return refused(errors::ERR_LIVE_TEMPLATE_TRACK_NO_CLIP_SLOTS);
    };
    let Some(mut empty_slot) = slots.children.first().cloned() else {
        return refused(errors::ERR_LIVE_TEMPLATE_TRACK_NO_CLIP_SLOT);
    };
    if let Some(value) = empty_slot.find_mut(live_xml::CLIP_SLOT_VALUE) {
        value.children.clear();
    }
    let mut built_slots = Vec::new();
    for (place, clip) in clips.iter().enumerate() {
        let mut slot = numbered_slot(&empty_slot, place);
        if let Some(clip) = clip {
            let element = build_clip(template, clip, place, None)?;
            if let Some(value) = slot.find_mut(live_xml::CLIP_SLOT_VALUE) {
                value.children.push(element);
            }
        }
        built_slots.push(slot);
    }
    slots.children = built_slots;
    if let Some(frozen) = track.find_mut(live_xml::DEVICE_CHAIN_FREEZE_SEQUENCER_CLIP_SLOT_LIST) {
        let scenes = template.grid.rows.len();
        frozen.children = (0..scenes)
            .map(|place| numbered_slot(&empty_slot, place))
            .collect();
    }
    let mut arranged = Vec::new();
    for (place, (clip, start)) in clips.iter().zip(starts).enumerate() {
        if let Some(clip) = clip {
            arranged.push(build_clip(template, clip, place, Some(*start))?);
        }
    }
    if let Some(events) = track
        .find_mut(live_xml::DEVICE_CHAIN_MAIN_SEQUENCER_CLIP_TIMEABLE_ARRANGER_AUTOMATION_EVENTS)
    {
        events.children = arranged;
    }
    Ok(())
}

/// The set's tracks: the template's first MIDI track copied for each track of the song, with its clips, then the
/// template's return tracks.
fn build_tracks(
    grid: &Grid,
    live_set: &mut Element,
    next_shared_id: &mut i64,
    starts: &[Rational],
) -> Rendered<()> {
    let Some(tracks) = live_set.find_mut(live_xml::TRACKS) else {
        return lacking(live_xml::TRACKS);
    };
    let midi_tracks = tracks_tagged(&tracks.children, live_xml::MIDI_TRACK);
    let Some(prototype) = midi_tracks.first().cloned() else {
        return refused(errors::ERR_LIVE_TEMPLATE_NO_MIDI_TRACK);
    };
    let clip_prototype = clip_prototype_of(&prototype)?;
    let colors: Vec<String> = midi_tracks.iter().map(color_of).collect();
    let first_track_id = first_free_id(&tracks.children);
    let mut built = Vec::new();
    for (number, column) in grid.columns.iter().enumerate() {
        let color = &colors[number % colors.len()];
        let mut track = prototype.clone();
        track.set(live_xml::ID, &(first_track_id + number as i64).to_string());
        track.each_mut(&mut |element| renumber_shared(element, next_shared_id));
        name_track(&mut track, column, number)?;
        set_value(&mut track, live_xml::COLOR, color)?;
        let speaker_on = live_boolean(!column.mute);
        set_value(
            &mut track,
            live_xml::DEVICE_CHAIN_MIXER_SPEAKER_MANUAL,
            speaker_on,
        )?;
        let controllers = controllers_of(&track);
        let template = ClipTemplate {
            grid,
            prototype: &clip_prototype,
            color,
            controllers: &controllers,
        };
        fill_clips(&mut track, &template, &clips_of(grid, &column.name), starts)?;
        built.push(track);
    }
    built.extend(tracks_tagged(&tracks.children, live_xml::RETURN_TRACK));
    tracks.children = built;
    Ok(())
}

/// Copies of the tracks of a kind, by their tag, in the template's order.
fn tracks_tagged(tracks: &[Element], tag: &str) -> Vec<Element> {
    tracks
        .iter()
        .filter(|track| track.tag == tag)
        .cloned()
        .collect()
}

/// A template track's color, or Live's first where it has none.
fn color_of(track: &Element) -> String {
    let color = track
        .find(live_xml::COLOR)
        .and_then(|found| found.get(live_xml::VALUE));
    color.unwrap_or(live_xml::FIRST_COLOR).to_string()
}

/// The first track id past every one the template uses.
fn first_free_id(tracks: &[Element]) -> i64 {
    let ids = tracks.iter().filter_map(|track| track.get(live_xml::ID));
    ids.filter_map(|id| id.parse::<i64>().ok())
        .max()
        .unwrap_or(0)
        + 1
}

/// A track's names: the one it shows, the song's track's name or a numbered one for a track with no name, and the
/// one a person gave it.
fn name_track(track: &mut Element, column: &GridColumn, number: usize) -> Rendered<()> {
    let shown = if column.name.is_empty() {
        named(
            name_templates::LIVE_UNNAMED_TRACK,
            &[(fill::NUMBER, (number + 1).to_string().into())],
        )
    } else {
        column.name.clone()
    };
    set_value(track, live_xml::NAME_EFFECTIVE_NAME, &shown)?;
    set_value(track, live_xml::NAME_USER_NAME, &column.name)
}

/// The clip a track plays in each scene, or None where it plays none.
fn clips_of<'g>(grid: &'g Grid, track: &str) -> Vec<Option<&'g Clip>> {
    grid.rows.iter().map(|row| clip_on(row, track)).collect()
}

/// The clip a track plays in a scene.
fn clip_on<'g>(row: &'g GridRow, track: &str) -> Option<&'g Clip> {
    let found = row.clips.iter().find(|(name, _)| name == track);
    found.map(|(_, clip)| clip)
}

/// What every clip of one track is made from: the song's grid, the template's clip, the track's color and its CC
/// lanes.
struct ClipTemplate<'t> {
    grid: &'t Grid,
    prototype: &'t Element,
    color: &'t str,
    controllers: &'t [Controller],
}

/// A clip of a track, for the scene at a place: in its slot where no start is given, otherwise in Arrangement View at
/// that start.
fn build_clip(
    template: &ClipTemplate<'_>,
    clip: &Clip,
    place: usize,
    start: Option<Rational>,
) -> Rendered<Element> {
    let (notes, length) = timed_events(clip, clip.scale.as_ref())?;
    let clip_beats = if length > Rational::ZERO {
        beats(length)
    } else {
        EMPTY_CLIP_BEATS.to_string()
    };
    let mut element = template.prototype.clone();
    element.set(live_xml::ID, &place.to_string());
    set_value(
        &mut element,
        live_xml::NAME,
        clip.name.as_deref().unwrap_or(""),
    )?;
    set_value(&mut element, live_xml::COLOR, template.color)?;
    match start {
        None => place_in_slot(&mut element, &clip_beats)?,
        Some(start) => place_in_arrangement(&mut element, start, length)?,
    }
    set_loop(&mut element, clip, &clip_beats)?;
    set_value(&mut element, live_xml::GROOVE_SETTINGS_GROOVE_ID, NO_GROOVE)?;
    set_value(&mut element, live_xml::IS_IN_KEY, words::FALSE)?;
    let signature = clip.time_signature.unwrap_or(template.grid.time_signature);
    set_clip_time_signature(&mut element, &signature)?;
    let Some(notes_element) = element.find_mut(live_xml::NOTES) else {
        return refused(errors::ERR_LIVE_TEMPLATE_CLIP_NO_NOTES);
    };
    // A plugin in Live needs the keyswitch notes in the clip, beside the notes they change.
    let switches = keyswitch_events(clip, length);
    let key_notes = switches.iter().chain(&notes).map(|note| KeyNote {
        start: note.start,
        end: note.end,
        pitch: note.midi_number,
        velocity: note.velocity,
    });
    write_notes(notes_element, key_notes.collect())?;
    let Some(envelopes) = element.find_mut(live_xml::ENVELOPES_ENVELOPES) else {
        return refused(errors::ERR_LIVE_TEMPLATE_CLIP_NO_ENVELOPES);
    };
    write_envelopes(envelopes, clip, length, template.controllers);
    Ok(element)
}

/// A clip in its slot: starting at its own beginning and ending after its length.
fn place_in_slot(element: &mut Element, clip_beats: &str) -> Rendered<()> {
    element.set(live_xml::TIME, live_xml::ZERO);
    set_value(element, live_xml::CURRENT_START, live_xml::ZERO)?;
    set_value(element, live_xml::CURRENT_END, clip_beats)
}

/// A clip in Arrangement View, from its scene's start for its length, an empty clip lasting a bar of four beats.
fn place_in_arrangement(element: &mut Element, start: Rational, length: Rational) -> Rendered<()> {
    let lasting = if length > Rational::ZERO {
        length
    } else {
        Rational::new(EMPTY_CLIP_BEATS, BEATS_A_WHOLE_NOTE)
    };
    element.set(live_xml::TIME, &beats(start));
    set_value(element, live_xml::CURRENT_START, &beats(start))?;
    set_value(element, live_xml::CURRENT_END, &beats(start + lasting))?;
    set_value(element, live_xml::TAKE_ID, live_xml::FIRST_TAKE)
}

/// A clip's loop: the whole clip, looping where the clip loops.
fn set_loop(element: &mut Element, clip: &Clip, clip_beats: &str) -> Rendered<()> {
    let loop_settings = [
        (live_xml::LOOP_START, live_xml::ZERO),
        (live_xml::LOOP_END, clip_beats),
        (live_xml::START_RELATIVE, live_xml::ZERO),
        (live_xml::LOOP_ON, live_boolean(clip.looping)),
        (live_xml::OUT_MARKER, clip_beats),
        (live_xml::HIDDEN_LOOP_START, live_xml::ZERO),
        (live_xml::HIDDEN_LOOP_END, clip_beats),
    ];
    for (setting, value) in loop_settings {
        let path = named(
            name_templates::LIVE_LOOP_SETTING,
            &[(fill::SETTING, setting.to_string().into())],
        );
        set_value(element, &path, value)?;
    }
    Ok(())
}

/// A clip's time signature, its own or the song's.
fn set_clip_time_signature(element: &mut Element, signature: &TimeSignature) -> Rendered<()> {
    set_value(
        element,
        live_xml::TIME_SIGNATURE_TIME_SIGNATURES_REMOTEABLE_TIME_SIGNATURE_NUMERATOR,
        &signature.get_beats().to_string(),
    )?;
    set_value(
        element,
        live_xml::TIME_SIGNATURE_TIME_SIGNATURES_REMOTEABLE_TIME_SIGNATURE_DENOMINATOR,
        &signature.get_unit().to_string(),
    )
}

/// A note as a Live clip holds it. The fields' order is the order the notes are sorted in: by start, then end, pitch
/// and velocity.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct KeyNote {
    start: Rational,
    end: Rational,
    pitch: i64,
    velocity: i64,
}

/// A clip's notes, in a key track for each pitch, lowest first, each note numbered in the order written.
fn write_notes(element: &mut Element, mut notes: Vec<KeyNote>) -> Rendered<()> {
    notes.sort();
    let mut pitches: Vec<i64> = notes.iter().map(|note| note.pitch).collect();
    pitches.sort();
    pitches.dedup();
    let Some(key_tracks) = element.find_mut(live_xml::KEY_TRACKS) else {
        return refused(errors::ERR_LIVE_TEMPLATE_NOTES_NO_KEY_TRACKS);
    };
    key_tracks.children.clear();
    let mut note_id = 1;
    for (key_id, pitch) in pitches.iter().enumerate() {
        let key_track = key_tracks.add(live_xml::KEY_TRACK, &[(live_xml::ID, &key_id.to_string())]);
        let events = key_track.add(live_xml::NOTES, &[]);
        for note in notes.iter().filter(|note| note.pitch == *pitch) {
            events.add(
                live_xml::MIDI_NOTE_EVENT,
                &[
                    (live_xml::TIME, &beats(note.start)),
                    (live_xml::DURATION, &beats(note.end - note.start)),
                    (live_xml::VELOCITY, &note.velocity.to_string()),
                    (live_xml::OFF_VELOCITY, NOTE_OFF_VELOCITY),
                    (live_xml::NOTE_ID, &note_id.to_string()),
                ],
            );
            note_id += 1;
        }
        key_track.add(live_xml::MIDI_KEY, &[(live_xml::VALUE, &pitch.to_string())]);
    }
    set_value(
        element,
        live_xml::NOTE_ID_GENERATOR_NEXT_ID,
        &note_id.to_string(),
    )
}

/// One clip envelope for each CC number the clip sends, its points as Live draws them: a straight line where a value slides,
/// and a value that holds given a second point where the next starts, the first holding from before the clip.
fn write_envelopes(
    envelopes: &mut Element,
    clip: &Clip,
    length: Rational,
    controllers: &[Controller],
) {
    envelopes.children.clear();
    let mut lanes = crate::midi::control_points(clip, length);
    lanes.sort_by_key(|(number, _)| *number);
    for (envelope_id, (number, lane)) in lanes.iter().enumerate() {
        let controller = controllers.iter().find(|found| found.number == *number);
        let target = controller.map_or(live_xml::ZERO, |found| found.target.as_str());
        let envelope = envelopes.add(
            live_xml::CLIP_ENVELOPE,
            &[(live_xml::ID, &envelope_id.to_string())],
        );
        envelope
            .add(live_xml::ENVELOPE_TARGET, &[])
            .add(live_xml::POINTEE_ID, &[(live_xml::VALUE, target)]);
        let automation = envelope.add(live_xml::AUTOMATION, &[]);
        let events = automation.add(live_xml::EVENTS, &[]);
        let mut points = vec![(BEFORE_CLIP.to_string(), lane[0].1)];
        for (place, (time, value, _)) in lane.iter().enumerate() {
            if place > 0 && !lane[place - 1].2 {
                points.push((beats(*time), lane[place - 1].1));
            }
            points.push((beats(*time), *value));
        }
        for (event_id, (time, value)) in points.iter().enumerate() {
            events.add(
                live_xml::FLOAT_EVENT,
                &[
                    (live_xml::ID, &event_id.to_string()),
                    (live_xml::TIME, time),
                    (live_xml::VALUE, &value.to_string()),
                ],
            );
        }
        let view = automation.add(live_xml::AUTOMATION_TRANSFORM_VIEW_STATE, &[]);
        view.add(
            live_xml::IS_TRANSFORM_PENDING,
            &[(live_xml::VALUE, words::FALSE)],
        );
        view.add(live_xml::TIME_AND_VALUE_TRANSFORMS, &[]);
        envelope
            .add(live_xml::LOOP_SLOT, &[])
            .add(live_xml::VALUE, &[]);
        let scroller = envelope.add(live_xml::SCROLLER_TIME_PRESERVER, &[]);
        scroller.add(live_xml::LEFT_TIME, &[(live_xml::VALUE, live_xml::ZERO)]);
        scroller.add(live_xml::RIGHT_TIME, &[(live_xml::VALUE, live_xml::ZERO)]);
    }
}
