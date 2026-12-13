// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The routes of a recording's take, so that a DAW plays it: every track of the song plays out of one MIDI output port,
//! each on a MIDI channel, for the take alone; and the lines that say which channel each track plays on.

use std::path::Path;

use llamatron_core::editing::value_error::ValueError;
use llamatron_midi::{MAX_CHANNEL, MIN_CHANNEL};
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::song::Song;
use llamatron_session::document::Document;
use llamatron_session::playback::realtime::backend::device_port_names;
use llamatron_strings::{cli, errors};

use crate::main::launch::StartupOptions;
use crate::prelude::*;

/// What `--track-assign` writes between two tracks' channels.
const TRACK_SEPARATOR: &str = ",";

/// A track of the take and the channel it plays on.
#[derive(Clone, Debug, PartialEq)]
struct RoutedTrack {
    track: String,
    channel: i64,
}

impl RoutedTrack {
    /// The line that says which channel the track plays on.
    fn described(&self) -> String {
        let words =
            [(fill::TRACK, self.track.as_str().into()), (fill::NUMBER, self.channel.into())];
        named(cli::MSG_CLI_TRACK_ROUTED, &words)
    }
}

/// The port a take plays out of, and the channel each of the song's tracks plays on, in the song's order.
struct TakeRoutes {
    port: String,
    channels: Vec<i64>,
}

impl TakeRoutes {
    /// The routes a launch names for a song, out of the first port whose name holds `--midi-port`'s text: each track on
    /// a channel of its own in the song's order unless `--track-assign` lists them; None where the launch names no port.
    fn of_launch(launch: &StartupOptions, song: &Song) -> Result<Option<TakeRoutes>, String> {
        let Some(text) = &launch.midi_port else {
            return match launch.track_assign {
                Some(_) => Err(errors::ERR_ROUTES_NEED_PORT.to_string()),
                None => Ok(None),
            };
        };
        let tracks = song.track_names();
        let channels = match &launch.track_assign {
            Some(listed) => listed_channels(listed, &tracks)?,
            None => channels_in_order(tracks.len()),
        };
        let port = port_holding(text)?;
        Ok(Some(TakeRoutes { port, channels }))
    }

    /// Reroute a song for the take, every track out of the port on its channel; refused for a channel MIDI does not
    /// have.
    fn reroute(&self, song: &mut Song) -> Result<Vec<RoutedTrack>, String> {
        let names: Vec<String> = song.track_names().into_iter().map(str::to_string).collect();
        let mut routed = Vec::new();
        for (track, channel) in names.into_iter().zip(&self.channels) {
            let instrument =
                Instrument::through_port(&self.port, *channel).map_err(ValueError::into_message)?;
            song.change_instrument(&track, |own| {
                *own = instrument;
                Ok(())
            })?;
            routed.push(RoutedTrack { track, channel: *channel });
        }
        Ok(routed)
    }
}

/// The channels a list such as `1,1,2` names, one for each track.
fn listed_channels(listed: &str, tracks: &[&str]) -> Result<Vec<i64>, String> {
    let parts: Vec<&str> = listed.split(TRACK_SEPARATOR).map(str::trim).collect();
    if parts.len() != tracks.len() {
        let words = [
            (fill::COUNT, parts.len().into()),
            (fill::TOTAL, tracks.len().into()),
            (fill::NAMES, tracks.join(TRACK_SEPARATOR).as_str().into()),
        ];
        return Err(named(errors::ERR_TRACK_ASSIGN_COUNT, &words));
    }
    parts.into_iter().map(listed_channel).collect()
}

/// The channel one part of `--track-assign`'s list names; refused for anything but a whole number.
fn listed_channel(part: &str) -> Result<i64, String> {
    let not_channel =
        |_| named(errors::ERR_TRACK_ASSIGN_NOT_CHANNEL, &[(fill::VALUE, part.into())]);
    part.parse::<i64>().map_err(not_channel)
}

/// Each of a number of tracks on a channel of its own in order, the first on the lowest, going round after the last.
fn channels_in_order(track_count: usize) -> Vec<i64> {
    let channel_count = MAX_CHANNEL - MIN_CHANNEL + 1;
    (0..track_count as i64).map(|place| MIN_CHANNEL + place % channel_count).collect()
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
/// port it plays out of and which channel each track plays on; nothing where the launch names no port.
pub(crate) fn reroute_take(
    document: &mut Document,
    launch: &StartupOptions,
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

/// The lines `--list-routes` prints for the set at a path: the port the take a launch names plays out of, and which
/// channel each track plays on; refused where the launch names no port, or the take would be refused.
pub fn route_lines(path: &Path, launch: &StartupOptions) -> Result<Vec<String>, String> {
    let mut document = Document::open_with_note(path)?.document;
    let lines = reroute_take(&mut document, launch)?;
    lines.ok_or_else(|| errors::ERR_ROUTES_NEED_PORT.to_string())
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::described::HasSettings as _;
    use llamatron_model::objects::instrument::{CHANNEL, DEVICE};
    use llamatron_model::objects::setlist::Setlist;

    use super::*;
    use crate::testing::test_names::{BASS, LEAD};

    /// A set of one song whose bass plays a General MIDI bass through FluidSynth and whose lead has no instrument.
    const TWO_TRACK_SET: &str = include_str!("../../../tests/data/launch/two_track_take.yml");
    const PORT: &str = "made-up port";
    const BASS_CHANNEL: i64 = 3;
    const LEAD_CHANNEL: i64 = 2;
    const NO_SUCH_CHANNEL: i64 = 17;
    /// What once kept a track's own instrument, which every list now refuses.
    const DASH: &str = "-";

    /// The first song of a set's text.
    fn first_song(text: &str) -> Song {
        let setlist = Setlist::read_text(text).expect("the test set reads");
        let first = setlist.song_names()[0].to_string();
        setlist.song(&first).expect("its first song").clone()
    }

    fn routes(channels: Vec<i64>) -> TakeRoutes {
        TakeRoutes { port: PORT.to_string(), channels }
    }

    #[test]
    fn tracks_go_on_channels_in_order_unless_listed_and_a_wrong_list_is_refused() {
        let tracks = [BASS, LEAD];
        let first = MIN_CHANNEL;
        assert_eq!(channels_in_order(tracks.len()), [first, first + 1]);
        let listed = format!("{BASS_CHANNEL},{LEAD_CHANNEL}");
        assert_eq!(listed_channels(&listed, &tracks), Ok(vec![BASS_CHANNEL, LEAD_CHANNEL]));
        let one_channel = first.to_string();
        assert!(listed_channels(&one_channel, &tracks).is_err());
        let with_a_dash = format!("{DASH},{LEAD_CHANNEL}");
        assert!(listed_channels(&with_a_dash, &tracks).is_err());
    }

    #[test]
    fn a_take_sends_every_track_to_its_channel() {
        let mut song = first_song(TWO_TRACK_SET);
        let routed = routes(vec![BASS_CHANNEL, LEAD_CHANNEL]).reroute(&mut song);
        assert!(routed.is_ok(), "{routed:?}");
        for (track, channel) in [(BASS, BASS_CHANNEL), (LEAD, LEAD_CHANNEL)] {
            let instrument = song.track_instrument(track).expect("the track's instrument");
            let played = (instrument.own(&DEVICE), instrument.own(&CHANNEL));
            assert_eq!(played, (Some(PORT.to_string()), Some(channel)), "{track}");
        }
    }

    #[test]
    fn a_take_on_a_channel_midi_lacks_is_refused() {
        let mut song = first_song(TWO_TRACK_SET);
        assert!(routes(vec![LEAD_CHANNEL, NO_SUCH_CHANNEL]).reroute(&mut song).is_err());
    }
}
