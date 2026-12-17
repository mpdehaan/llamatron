#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: record a video of llamatron playing a set on Arrange, with its sound, into output/recordings/; docs/RECORDING.md explains it
#
# It works on a Mac alone, with the system's own screencapture, avconvert, expect and swift. llamatron itself plays the
# take (llamatron --launch-for-recording), on the set's instruments (--sound own) or through the MIDI port and channels
# the options name, into a DAW (--sound daw), and changes nothing in the set's file. This script starts llamatron, which
# opens on Arrange and waits; finds llamatron's window and the audio input; records the window with screencapture; then
# sends llamatron a line, on which it plays the song a second later and quits once the music has ended and rung out;
# and trims the video so that it opens on Arrange a moment before the song and ends as llamatron quits.

set -eu
# Plain sh. Run from the top folder, the one above this script's, wherever it is started from.
cd "$(dirname "$0")/.."

llamatron=src/target/release/llamatron
recordings=output/recordings
# How long llamatron's window has to appear, how long screencapture records before llamatron is told to begin, the
# seconds cut off the video's end, and how long screencapture has to write its file once told to stop.
window_timeout_seconds=30
settle_seconds=2
cut_from_end=0.5
stop_timeout_seconds=60

sound=
driver=IAC
audio_device=BlackHole
sound_output=
track_assign=
max_seconds=900
go=no
interactive=no

fail() {
    echo "record.sh: $1" >&2
    exit 1
}

usage() {
    echo "usage: sh user_scripts/record.sh SET --sound own|daw [--use-driver TEXT] [--track-assign 1,1,2 | --track-assign-auto] [--audio-device TEXT] [--sound-output NAME] [--max-seconds N] [--go] [--interactive]" >&2
    exit 2
}

set_path=
while [ $# -gt 0 ]; do
    case "$1" in
        --sound) sound=$2; shift 2 ;;
        --use-driver) driver=$2; shift 2 ;;
        --audio-device) audio_device=$2; shift 2 ;;
        --sound-output|--fluidsynth-output) sound_output=$2; shift 2 ;;
        --track-assign-auto) track_assign=; shift ;;
        --track-assign) track_assign=$2; shift 2 ;;
        --max-seconds) max_seconds=$2; shift 2 ;;
        --go) go=yes; shift ;;
        --interactive) interactive=yes; shift ;;
        --clips|--no-scroll) shift ;;
        --announce|--batch|--detail) echo "$1 is not back yet, so the take is recorded without it" >&2; shift ;;
        --scroll-text|--window-id) echo "$1 is not back yet, so the take is recorded without it" >&2; shift 2 ;;
        --help|-h) usage ;;
        -*) echo "record.sh: unknown option ($1)" >&2; usage ;;
        *) set_path=$1; shift ;;
    esac
done

[ -n "$set_path" ] || usage
[ "$(uname)" = Darwin ] || fail "recording works on a Mac only"
case "$sound" in
    daw) ;;
    own|fluidsynth) sound=own ;;
    '') fail "--sound is needed: own, for the set's instruments played by llamatron, or daw, for a DAW playing the notes llamatron sends it over MIDI" ;;
    *) fail "--sound must be own or daw, got $sound" ;;
esac
[ -x "$llamatron" ] || fail "llamatron is not built: run sh build.sh first"

# The audio input to record the sound from: the first whose name holds --audio-device's text, as an id and a name.
command -v swift > /dev/null || fail "the audio devices cannot be listed without the swift command: install Xcode's command line tools with xcode-select --install"
inputs=$(swift user_scripts/audio_inputs.swift)
device=$(printf '%s\n' "$inputs" | awk -F '\t' -v wanted="$audio_device" 'index(tolower($2), tolower(wanted)) { print; exit }')
if [ -z "$device" ]; then
    names=$(printf '%s\n' "$inputs" | cut -f 2 | paste -s -d , -)
    fail "no audio input device has ($audio_device) in its name, so there is nothing to record the sound from; the devices are: ${names:-(none)}. Install BlackHole with sh user_scripts/install_blackhole.sh, as docs/RECORDING.md says"
fi
device_id=$(printf '%s\n' "$device" | cut -f 1)
device_name=$(printf '%s\n' "$device" | cut -f 2)

# llamatron's own arguments for the take, gathered in the positional parameters.
set -- "$set_path" --launch-for-recording --max-seconds "$max_seconds"
[ "$interactive" = no ] || set -- "$@" --interactive

echo "sound is recorded from ($device_name)"
if [ "$sound" = own ]; then
    # A Multi-Output Device that llamatron can play to reaches the speakers as well as the recorded device, so the take
    # is heard as it records; the recorded device alone otherwise. A named output llamatron cannot play to is refused
    # here, before anything records.
    outputs=$("$llamatron" --list-audio-outputs)
    multi_output=$(printf '%s\n' "$outputs" | grep -m 1 "Multi-Output" || true)
    output=${sound_output:-${multi_output:-$device_name}}
    if ! printf '%s\n' "$outputs" | grep -qxF -- "$output"; then
        fail "no audio output called ($output); the outputs are: $(printf '%s\n' "$outputs" | paste -s -d , -)"
    fi
    set -- "$@" --sound-output "$output"
    echo "the set plays on its own instruments, its sound sent to ($output)"
else
    set -- "$@" --midi-port "$driver"
    [ -z "$track_assign" ] || set -- "$@" --track-assign "$track_assign"
    "$llamatron" "$@" --list-routes || exit 1
    echo "In the DAW, give each of those a MIDI track whose MIDI From is the port above on that channel, arm it with Monitor set to In, and set the audio output device to ($device_name), so that the sound comes back into the recording."
fi
if [ "$interactive" = yes ]; then
    echo "An interactive take: Arrange waits. Press Space on the corner to start the song, perform as you like, and stop everything, or leave Arrange, to end the take. It ends by itself after $max_seconds s."
fi
echo "recording llamatron's window for up to $max_seconds s"
if [ "$go" = no ]; then
    echo "Ready? Press ENTER to Start - DO NOT MOVE YOUR MOUSE CURSOR"
    read -r _
fi

mkdir -p "$recordings"
video="$recordings/$(basename "$set_path" .yml).mov"
[ ! -e "$video" ] || rm "$video"
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
# A write to a pipe after its reader has gone fails here, never ending the script without a word.
trap '' PIPE

# llamatron opens on Arrange and waits for a line on the cue pipe, which stays open until the take begins.
mkfifo "$work/cue" "$work/stop"
"$llamatron" "$@" < "$work/cue" 2> "$work/played" &
take=$!
exec 4> "$work/cue"

# llamatron's window, asked of the system by the program's name once it is on the screen.
window_id=
waited=0
while [ -z "$window_id" ] && [ "$waited" -lt "$window_timeout_seconds" ] && kill -0 "$take" 2> /dev/null; do
    sleep 1
    waited=$((waited + 1))
    window_id=$(swift user_scripts/window_id.swift "$(basename "$llamatron")")
done
if [ -z "$window_id" ]; then
    kill "$take" 2> /dev/null || true
    fail "llamatron's window did not open: $(cat "$work/played")"
fi

# screencapture records until a key is typed into its own terminal, so screen_recording.exp runs it in one, and stops
# it when a line arrives on the stop pipe, which stays open until the take ends.
expect user_scripts/screen_recording.exp "$window_id" "$device_id" "$video" < "$work/stop" > "$work/capture" 2>&1 &
capture=$!
exec 3> "$work/stop"
started=$(date +%s)
sleep "$settle_seconds"
if ! kill -0 "$capture" 2> /dev/null; then
    kill "$take" 2> /dev/null || true
    fail "screencapture stopped before the take began: $(tr -d '\r' < "$work/capture")"
fi

echo >&4 || true
exec 4>&-
played=0
wait "$take" || played=$?
ended=$(date +%s)

echo >&3 || true
exec 3>&-
waited=0
while kill -0 "$capture" 2> /dev/null && [ "$waited" -lt "$stop_timeout_seconds" ]; do
    sleep 1
    waited=$((waited + 1))
done
kill -0 "$capture" 2> /dev/null && kill "$capture"
captured=0
wait "$capture" || captured=$?

[ "$played" = 0 ] || echo "llamatron could not play the take: $(cat "$work/played")" >&2
[ "$captured" = 0 ] && [ -e "$video" ] || fail "no video was written: screencapture ended with $captured: $(tr -d '\r' < "$work/capture")"

# The video kept from the moment llamatron was told to begin to just before it quit, so that it opens on Arrange a
# moment before the song and shows nothing after the window closes.
kept=$(awk -v recorded="$((ended - started))" -v start="$settle_seconds" -v end="$cut_from_end" 'BEGIN { print recorded - start - end }')
if avconvert --source "$video" --output "$work/trimmed.mov" --preset PresetHighestQuality --start "$settle_seconds" --duration "$kept" --replace > "$work/trim" 2>&1; then
    mv "$work/trimmed.mov" "$video"
else
    echo "the video was left as it was: avconvert could not trim it ($(cat "$work/trim"))" >&2
fi
megabytes=$(awk -v bytes="$(stat -f %z "$video")" 'BEGIN { printf "%.1f", bytes / 1048576 }')
echo "wrote $video ($megabytes MB)"
