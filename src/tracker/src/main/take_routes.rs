// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The routes of a recording's take, so that a DAW plays it: which MIDI channel each track of the song plays on, out of
//! one MIDI output port; the song rerouted to them for the take alone; and what each track then plays through.

use std::path::Path;

use llamatron_description::refusal::Refusal;
use llamatron_midi::{MAX_CHANNEL, MIN_CHANNEL};
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::song::Song;
use llamatron_strings::{cli, errors};

use crate::document::Document;
use crate::main::launch::Launch;
use crate::playback::realtime::backend::device_port_names;
use crate::prelude::*;

/// What `--track-assign` writes for a track that keeps its own instrument, and between two tracks' channels.
const KEEP_OWN: &str = "-";
const TRACK_SEPARATOR: &str = ",";

/// What a track of a take plays on: a channel of the take's port, or the instrument it plays through.
#[derive(Clone, Copy, Debug, PartialEq)]
enum TakeRoute {
    Channel(i64),
    Own,
}

/// What a track plays through once the song is rerouted for the take.
#[derive(Clone, Debug, PartialEq)]
enum TakePlay {
    Channel(i64),
    Own(String),
    Silent,
}

/// A track of the take and what it plays through.
#[derive(Clone, Debug, PartialEq)]
struct RoutedTrack {
    track: String,
    plays: TakePlay,
}

impl RoutedTrack {
    /// The line that says what the track plays through.
    fn described(&self) -> String {
        let track = (fill::TRACK, self.track.as_str().into());
        match &self.plays {
            TakePlay::Channel(channel) => {
                named(cli::MSG_CLI_TRACK_ROUTED, &[track, (fill::NUMBER, (*channel).into())])
            }
            TakePlay::Own(device) => {
                named(cli::MSG_CLI_TRACK_KEPT, &[track, (fill::DEVICE, device.as_str().into())])
            }
            TakePlay::Silent => named(cli::MSG_CLI_TRACK_SILENT, &[track]),
        }
    }
}

/// A track as the take finds it: its route, and the instrument it plays through where that names a device.
struct TakeTrack {
    track: String,
    route: TakeRoute,
    kept: Option<Instrument>,
}

/// The port a take plays out of, and each of the song's tracks' route, in the song's order.
struct TakeRoutes {
    port: String,
    routes: Vec<TakeRoute>,
}

impl TakeRoutes {
    /// The routes a launch names for a song, out of the first port whose name holds `--midi-port`'s text: each track on
    /// a channel of its own in the song's order unless `--track-assign` lists them; None where the launch names no port.
    fn of_launch(launch: &Launch, song: &Song) -> Result<Option<TakeRoutes>, String> {
        let Some(text) = &launch.midi_port else {
            return match launch.track_assign {
                Some(_) => Err(errors::ERR_ROUTES_NEED_PORT.to_string()),
                None => Ok(None),
            };
        };
        let tracks = song.track_names();
        let routes = match &launch.track_assign {
            Some(listed) => listed_routes(listed, &tracks)?,
            None => routes_in_order(tracks.len()),
        };
        let port = port_holding(text)?;
        Ok(Some(TakeRoutes { port, routes }))
    }

    /// Reroute a song for the take: a track routed to a channel plays out of the port on it; any other keeps the
    /// instrument it plays through where that names a device, and stays silent otherwise. Refused for a channel MIDI
    /// does not have, and where nothing plays.
    fn reroute(&self, song: &mut Song) -> Result<Vec<RoutedTrack>, String> {
        let names: Vec<String> = song.track_names().into_iter().map(str::to_string).collect();
        let found: Vec<TakeTrack> = names
            .into_iter()
            .zip(&self.routes)
            .map(|(track, route)| TakeTrack {
                kept: kept_instrument(song, &track),
                track,
                route: *route,
            })
            .collect();
        let mut routed = Vec::new();
        for take in found {
            routed.push(self.rerouted(song, take)?);
        }
        if routed.iter().all(|track| track.plays == TakePlay::Silent) {
            return Err(errors::ERR_TAKE_PLAYS_NOTHING.to_string());
        }
        Ok(routed)
    }

    /// One track rerouted for the take, and what it then plays through.
    fn rerouted(&self, song: &mut Song, take: TakeTrack) -> Result<RoutedTrack, String> {
        let (plays, instrument) = match (take.route, take.kept) {
            (TakeRoute::Channel(channel), _) => {
                let through_port = Instrument::through_port(&self.port, channel);
                (TakePlay::Channel(channel), Some(through_port.map_err(Refusal::into_message)?))
            }
            (TakeRoute::Own, Some(kept)) => {
                (TakePlay::Own(kept.device().unwrap_or_default()), Some(kept))
            }
            (TakeRoute::Own, None) => (TakePlay::Silent, None),
        };
        let own = song.own_instrument_mut(&take.track);
        if let (Some(own), Some(instrument)) = (own, instrument) {
            *own = instrument;
        }
        Ok(RoutedTrack { track: take.track, plays })
    }
}

/// The instrument a track plays through, its own or another track's, where it names a device to play out of.
fn kept_instrument(song: &Song, track: &str) -> Option<Instrument> {
    song.track_instrument(track).filter(|instrument| instrument.device().is_some()).cloned()
}

/// The routes a list such as `1,1,2` or `1,-,3` names, one for each track, `-` keeping a track's own instrument.
fn listed_routes(listed: &str, tracks: &[&str]) -> Result<Vec<TakeRoute>, String> {
    let parts: Vec<&str> = listed.split(TRACK_SEPARATOR).map(str::trim).collect();
    if parts.len() != tracks.len() {
        let words = [
            (fill::COUNT, parts.len().into()),
            (fill::TOTAL, tracks.len().into()),
            (fill::NAMES, tracks.join(TRACK_SEPARATOR).as_str().into()),
        ];
        return Err(named(errors::ERR_TRACK_ASSIGN_COUNT, &words));
    }
    parts.into_iter().map(listed_route).collect()
}

/// The route one part of `--track-assign`'s list names.
fn listed_route(part: &str) -> Result<TakeRoute, String> {
    if part == KEEP_OWN {
        return Ok(TakeRoute::Own);
    }
    let not_channel =
        |_| named(errors::ERR_TRACK_ASSIGN_NOT_CHANNEL, &[(fill::VALUE, part.into())]);
    part.parse::<i64>().map(TakeRoute::Channel).map_err(not_channel)
}

/// Each of a number of tracks on a channel of its own in order, the first on the lowest, going round after the last.
fn routes_in_order(track_count: usize) -> Vec<TakeRoute> {
    let channel_count = MAX_CHANNEL - MIN_CHANNEL + 1;
    (0..track_count as i64)
        .map(|place| TakeRoute::Channel(MIN_CHANNEL + place % channel_count))
        .collect()
}

/// The first MIDI output port whose name holds a text, ignoring case; refused, listing the ports, where none does.
fn port_holding(text: &str) -> Result<String, String> {
    let ports = device_port_names();
    let wanted = text.to_lowercase();
    if let Some(port) = ports.iter().find(|port| port.to_lowercase().contains(&wanted)) {
        return Ok(port.clone());
    }
    let listed = if ports.is_empty() {
        marks::MSG_NONE_SHOWN.to_string()
    } else {
        ports.join(TRACK_SEPARATOR)
    };
    Err(named(
        errors::ERR_NO_PORT_HOLDS,
        &[(fill::TEXT, text.into()), (fill::NAMES, listed.as_str().into())],
    ))
}

/// Reroute a document's song for the take a launch names, for the take alone, handing back the lines that say which
/// port it plays out of and what each track plays through; nothing where the launch names no port.
pub fn reroute_take(
    document: &mut Document,
    launch: &Launch,
) -> Result<Option<Vec<String>>, String> {
    let Some(routes) = TakeRoutes::of_launch(launch, document.song())? else {
        return Ok(None);
    };
    let tracks = document.change_song_for_take(|song| routes.reroute(song))?;
    let port = named(cli::MSG_CLI_PORT_FOUND, &[(fill::DEVICE, routes.port.as_str().into())]);
    let mut lines = vec![port];
    lines.extend(tracks.iter().map(RoutedTrack::described));
    Ok(Some(lines))
}

/// The lines `--list-routes` prints for the set at a path: the port the take a launch names plays out of, and what each
/// track plays through; refused where the launch names no port, or the take would be refused.
pub fn route_lines(path: &Path, launch: &Launch) -> Result<Vec<String>, String> {
    let mut document = Document::open_corrected(path)?.document;
    let lines = reroute_take(&mut document, launch)?;
    lines.ok_or_else(|| errors::ERR_ROUTES_NEED_PORT.to_string())
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;

    use super::*;
    use crate::testing::test_names::{BASS, LEAD};

    /// A set of one song whose bass plays a General MIDI bass through FluidSynth and whose lead has no instrument.
    const TWO_TRACK_SET: &str = include_str!("../../../tests/data/launch/two_track_take.yml");
    /// A set of one song whose one track has no instrument.
    const SILENT_SET: &str = include_str!("../../../tests/data/launch/silent_take.yml");
    const PORT: &str = "made-up port";
    const LEAD_CHANNEL: i64 = 2;
    const NO_SUCH_CHANNEL: i64 = 17;

    /// The first song of a set's text.
    fn first_song(text: &str) -> Song {
        let setlist = Setlist::read_text(text).expect("the test set reads");
        let first = setlist.song_names()[0].to_string();
        setlist.song(&first).expect("its first song").clone()
    }

    fn routes(routes: Vec<TakeRoute>) -> TakeRoutes {
        TakeRoutes { port: PORT.to_string(), routes }
    }

    #[test]
    fn tracks_go_on_channels_in_order_unless_listed_and_a_wrong_list_is_refused() {
        let tracks = [BASS, LEAD];
        let first = MIN_CHANNEL;
        assert_eq!(
            routes_in_order(tracks.len()),
            [TakeRoute::Channel(first), TakeRoute::Channel(first + 1)]
        );
        let listed = format!("{KEEP_OWN},{LEAD_CHANNEL}");
        assert_eq!(
            listed_routes(&listed, &tracks),
            Ok(vec![TakeRoute::Own, TakeRoute::Channel(LEAD_CHANNEL)])
        );
        let one_channel = first.to_string();
        assert!(listed_routes(&one_channel, &tracks).is_err());
        let not_a_channel = format!("{first},{BASS}");
        assert!(listed_routes(&not_a_channel, &tracks).is_err());
    }

    #[test]
    fn a_take_sends_each_routed_track_to_its_channel_and_keeps_the_rest() {
        let mut song = first_song(TWO_TRACK_SET);
        let bass_before = song.track_instrument(BASS).cloned();
        let routed =
            routes(vec![TakeRoute::Own, TakeRoute::Channel(LEAD_CHANNEL)]).reroute(&mut song);
        assert!(routed.is_ok(), "{routed:?}");
        assert_eq!(song.track_instrument(BASS).cloned(), bass_before);
        let lead = song.track_instrument(LEAD).expect("the lead's instrument");
        assert_eq!((lead.device().as_deref(), lead.channel()), (Some(PORT), Some(LEAD_CHANNEL)));
    }

    #[test]
    fn a_take_where_nothing_plays_or_a_channel_midi_lacks_is_refused() {
        let mut silent_song = first_song(SILENT_SET);
        let refused = routes(vec![TakeRoute::Own]).reroute(&mut silent_song);
        assert_eq!(refused, Err(errors::ERR_TAKE_PLAYS_NOTHING.to_string()));
        let mut song = first_song(TWO_TRACK_SET);
        let past_midi = vec![TakeRoute::Own, TakeRoute::Channel(NO_SUCH_CHANNEL)];
        assert!(routes(past_midi).reroute(&mut song).is_err());
    }
}
