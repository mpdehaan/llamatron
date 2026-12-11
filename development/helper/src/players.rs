// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The real-time player's step: what it hands its sender for every song, on made-up routes, and the live edits it hears.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::realizer::COMPARISON_SEED;
use llamatron_math::rational::Rational;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::song;
use llamatron_strings::characters;

use super::{CHANNELS, LATENCY_EVERY, MADE_UP_LATENCY, MADE_UP_PORTS, PROGRAM_EVERY, SYNTH_EVERY};
use crate::constants::commands;

/// Every song of a set rendered from one seed, as the harness's rendered_text writes it: each scene, then each clip's length
/// and its notes, each start, end, MIDI number and velocity.
/// A route for every track, made up so that every kind of route is tried: three ports, channels in turn, a program on every
/// other track, a built-in sound on every fourth and a device's latency on every fifth.
pub(super) fn made_up_routes(
    track_names: &[&str],
) -> Vec<(
    String,
    llamatron_tracker::playback::realtime::timeline::TrackOutput,
)> {
    track_names
        .iter()
        .enumerate()
        .map(|(place, name)| {
            let route = llamatron_tracker::playback::realtime::timeline::TrackOutput {
                port: format!("port{}", place % MADE_UP_PORTS),
                channel: (place % CHANNELS) as i64,
                program: (place % PROGRAM_EVERY == 1).then_some(place as i64),
                pan: None,
                keyswitches: true,
                sound: (place % SYNTH_EVERY == 0).then(|| commands::SYNTH.to_string()),
                early: if place % LATENCY_EVERY == 0 {
                    MADE_UP_LATENCY
                } else {
                    0.0
                },
            };
            (name.to_string(), route)
        })
        .collect()
}

/// Whether an event is the song's tempo or playback starting or stopping, told to a built-in instrument for its
/// modulators beyond what the retired Python sent, and so left out of what the timeline and player steps hold to it.
pub(super) fn is_tempo_message(
    event: &llamatron_tracker::playback::realtime::timeline::TimelineEvent,
) -> bool {
    use llamatron_tracker::playback::realtime::timeline::{
        CONTROL_CHANGE, PLAY_STARTED, PLAY_STOPPED, TEMPO_COARSE, TEMPO_FINE,
    };
    let beyond_python = [TEMPO_COARSE, TEMPO_FINE, PLAY_STARTED, PLAY_STOPPED];
    event.kind == CONTROL_CHANGE && beyond_python.contains(&event.number)
}

/// A sender that writes down everything a player hands it, a line each, for the player step.
pub(super) struct RecordingSender {
    lines: Vec<String>,
}

impl llamatron_tracker::playback::realtime::player::Sender for RecordingSender {
    fn add(&mut self, events: Vec<llamatron_tracker::playback::realtime::timeline::TimelineEvent>) {
        for event in events.into_iter().filter(|event| !is_tempo_message(event)) {
            self.lines.push(format!(
                "add {} {} {} {} {} {} {} {} {} {}",
                event.whole,
                llamatron_math::number::shortest_float_text(event.seconds),
                event.port,
                event.channel,
                event.kind,
                event.number,
                event.value,
                event.tag.scene,
                event.tag.track,
                event.tag.play
            ));
        }
    }

    fn forget(
        &mut self,
        tag: &llamatron_tracker::playback::realtime::timeline::ClipTag,
        after: f64,
    ) {
        let after = if after == f64::NEG_INFINITY {
            "-inf".to_string()
        } else {
            llamatron_math::number::shortest_float_text(after)
        };
        self.lines.push(format!(
            "forget {} {} {} {after}",
            tag.scene, tag.track, tag.play
        ));
    }

    fn stop_tag(&mut self, tag: &llamatron_tracker::playback::realtime::timeline::ClipTag) {
        self.lines
            .push(format!("stop {} {} {}", tag.scene, tag.track, tag.play));
    }

    fn stop_all(&mut self) {
        self.lines.push("stop all".to_string());
    }
}

/// The clock's step, and how the player step's scenario runs, as the Python's played_lines.
pub(super) const PLAYER_STEP: f64 = 0.1;
pub(super) const PLAYER_STEPS_PAST_THE_END: usize = 100;
pub(super) const PLAYER_SCENARIO_STEPS: usize = 60;
pub(super) const PLAYER_CLIP_STEP: usize = 10;
pub(super) const PLAYER_STOP_STEP: usize = 20;

/// What the real-time player hands its sender for every song of a set, every track on a made-up route: played from the
/// top to its end on a clock stepped a tenth of a second at a time, then the second scene launched by hand, the first
/// track's first clip launched alone a second later and the second track stopped a second after that, for six seconds.
pub(super) fn players(
    setlist: &llamatron_model::objects::setlist::Setlist,
) -> llamatron_engine::error::Rendered<String> {
    use llamatron_tracker::playback::realtime::player::{ClipLaunch, Player};
    let mut texts = Vec::new();
    for name in setlist.song_names() {
        let Some(song) = setlist.song(name) else {
            continue;
        };
        texts.push(format!("song {name}"));
        let routes = made_up_routes(&song.track_names());
        let score = llamatron_tracker::playback::realtime::score::PlayableSong::new(
            setlist,
            song,
            &routes,
            Some(COMPARISON_SEED),
        )?;
        let steps = (score.song_seconds() / PLAYER_STEP) as usize + PLAYER_STEPS_PAST_THE_END;
        let scenes = score.scene_count();
        if scenes == 0 {
            texts.push("no scenes".to_string());
            continue;
        }
        let mut sender = RecordingSender { lines: Vec::new() };
        let mut player = Player::new(score, 0.0);
        let mut now = 0.0;
        player.play_song(&mut sender, now);
        for _ in 0..steps {
            if !player.is_playing(now) {
                break;
            }
            now += PLAYER_STEP;
            player.tick(&mut sender, now);
        }
        sender.lines.push(format!(
            "ended {}",
            llamatron_math::number::shortest_float_text(now)
        ));
        let tracks: Vec<String> = song.track_names().into_iter().map(str::to_string).collect();
        player.play_scene(&mut sender, now, 1.min(scenes.saturating_sub(1)));
        for step in 0..PLAYER_SCENARIO_STEPS {
            now += PLAYER_STEP;
            player.tick(&mut sender, now);
            if step == PLAYER_CLIP_STEP && !tracks.is_empty() {
                let launch = ClipLaunch {
                    scene: 0,
                    tracks: vec![tracks[0].clone()],
                    forever: false,
                };
                player.play_clips(&mut sender, now, launch);
            }
            if step == PLAYER_STOP_STEP && tracks.len() > 1 {
                player.stop_clip(&mut sender, now, &tracks[1]);
            }
        }
        player.stop_all(&mut sender);
        texts.extend(sender.lines);
    }
    // The live edits play a copy of the set of their own, so that each song's edits start from the set as its file holds it.
    for name in setlist.song_names() {
        texts.push(format!("live {name}"));
        texts.extend(live_edit_lines(setlist, name)?);
    }
    Ok(texts
        .join("\n")
        .trim_end_matches(characters::NEWLINE)
        .to_string())
}

/// What a player hands its sender for a song played from the top and edited while it plays, each edit's score rendered
/// afresh with the play's seed and taken at a live response of its own: two seconds in, the tempo set to LIVE_EDIT_TEMPO
/// at once; a second later a scene inserted at the top, at the next bar; a second later the last track removed, where
/// there are two or more, at the clip's restart; then two seconds more.
pub(super) fn live_edit_lines(
    setlist: &llamatron_model::objects::setlist::Setlist,
    name: &str,
) -> llamatron_engine::error::Rendered<Vec<String>> {
    use file_format::SetSectionWords;
    use llamatron_tracker::playback::realtime::player::{PlayableSongUpdate, Player};
    use llamatron_tracker::playback::realtime::score::PlayableSong;
    let mut document = llamatron_tracker::document::Document::new(setlist.clone(), None);
    document.select_song(name);
    let mut sender = RecordingSender { lines: Vec::new() };
    if document.song().scenes().is_empty() {
        return Ok(sender.lines);
    }
    let score_now = |document: &llamatron_tracker::document::Document| {
        let routes = made_up_routes(&document.song().track_names());
        PlayableSong::new(
            document.setlist(),
            document.song(),
            &routes,
            Some(COMPARISON_SEED),
        )
    };
    let mut player = Player::new(score_now(&document)?, 0.0);
    let mut now = 0.0;
    player.play_song(&mut sender, now);
    let run = |player: &mut Player, sender: &mut RecordingSender, now: &mut f64, seconds: f64| {
        for _ in 0..(seconds / PLAYER_STEP).round() as usize {
            *now += PLAYER_STEP;
            player.tick(sender, *now);
        }
    };
    run(&mut player, &mut sender, &mut now, LIVE_EDIT_FIRST_SECONDS);
    let scenes = document.song().scenes().len();
    let tracks: Vec<String> = document
        .song()
        .track_names()
        .into_iter()
        .map(str::to_string)
        .collect();
    document.change_set(|setlist| {
        if let Some(song) = setlist.song_mut(name) {
            // The live edit's tempo is one the set takes.
            let _ = song.set(&song::TEMPO, Some(Rational::whole(LIVE_EDIT_TEMPO)));
        }
    });
    sender.lines.push("edit asap".to_string());
    player.update_score(
        &mut sender,
        now,
        PlayableSongUpdate {
            score: score_now(&document)?,
            responsiveness: file_format::LiveResponsivenessWords::ASAP,
            scene_map: &|old| Some(old),
            track_map: &|old| Some(old.to_string()),
        },
    );
    run(&mut player, &mut sender, &mut now, LIVE_EDIT_GAP_SECONDS);
    // Both programs check the edits as a person makes them; a refusal would show as a difference.
    let _ = document.add_scene(0, LIVE_EDIT_SCENE);
    sender.lines.push("edit next_bar".to_string());
    player.update_score(
        &mut sender,
        now,
        PlayableSongUpdate {
            score: score_now(&document)?,
            responsiveness: file_format::LiveResponsivenessWords::NEXT_BAR,
            scene_map: &|old| (old < scenes).then_some(old + 1),
            track_map: &|old| Some(old.to_string()),
        },
    );
    run(&mut player, &mut sender, &mut now, LIVE_EDIT_GAP_SECONDS);
    if tracks.len() > 1 {
        let last = tracks[tracks.len() - 1].clone();
        let _ = document.delete_named(SetSectionWords::TRACKS, &last);
        sender.lines.push("edit clip_restart".to_string());
        let gone = |old: &str| (old != last).then(|| old.to_string());
        player.update_score(
            &mut sender,
            now,
            PlayableSongUpdate {
                score: score_now(&document)?,
                responsiveness: file_format::LiveResponsivenessWords::CLIP_RESTART,
                scene_map: &|old| Some(old),
                track_map: &gone,
            },
        );
    }
    run(&mut player, &mut sender, &mut now, LIVE_EDIT_LAST_SECONDS);
    player.stop_all(&mut sender);
    Ok(sender.lines)
}

pub(super) const LIVE_EDIT_TEMPO: i128 = 150;
/// The scene the live edit step plays and edits.
pub(super) const LIVE_EDIT_SCENE: &str = commands::LIVE_EDIT;
pub(super) const LIVE_EDIT_FIRST_SECONDS: f64 = 2.0;
pub(super) const LIVE_EDIT_GAP_SECONDS: f64 = 1.0;
pub(super) const LIVE_EDIT_LAST_SECONDS: f64 = 2.0;
