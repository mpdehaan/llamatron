# Recording

Single takes with `record.sh` work in llamatron's Rust version. Still to come
back: the staged visualizer takes, batch recording with `record_all.sh`, the
preview, the demo's name crossing the screen and the scene announcements.

This page covers making a video of the tracker playing a set, for YouTube and
similar sites, with the sound of synthesizers or FluidSynth. One command
records a take: the tracker opens on the splash, moves to Arrange, plays the
song from the top and quits when it ends, while the Mac records the terminal
window and the sound. The recorder works on a Mac alone, needing only one
audio driver, and builds on [MIDI Setup](MIDI_SETUP.md).

## Requirements

The recorder needs a MIDI port, a loopback audio device, a Multi-Output
Device, Screen Recording permission and Xcode's command line tools.
[Recording](INSTALLING_RECORDING.md), under Installing, sets each up and
explains why the Multi-Output Device is best kept for recording: it can make
the Mac's sound substantially quieter.

## Takes

Size the terminal window as the video should look, 16 by 9 for video sites,
and run from the project folder:

```
sh user_scripts/record.sh examples/learning/01_hello_world.yml
```

The recorder asks whether the take shows the clips on Arrange or a visualizer
mode over the clip area. `01_hello_world.yml`, three seconds of a C major
scale on two tracks, is the best set to record first. Any set can be
recorded, with the options below:

```
sh user_scripts/record.sh examples/learning/11_sailor_arpeggiator.yml
sh user_scripts/record.sh my_set.yml --track-assign 1,1,2
sh user_scripts/record.sh my_set.yml --use-driver "My Synth" --max-seconds 60
```

Leave the window alone until the tracker quits. After the song, the tracker
shows the splash again, as long as at the start, and holds it five more
seconds; the recorder then cuts the last four seconds off with the Mac's
`avconvert`, so the video ends on the splash rather than the terminal. Before
the take, the recorder prints what it set up:

```
MIDI goes out of (IAC Driver Bus 1)
sound is recorded from (BlackHole 2ch)
  track (lead) plays through (RECORDER 1) on channel 1
  track (bass) plays through (RECORDER 2) on channel 2
recording window 72 for up to 52 s: 6 s of splash, 1 s on Arrange, the song (42 s), 2 s to ring out
wrote output/recordings/sailor_arpeggiator.mov (18.3 MB)
```

The video is `output/recordings/<set>.mov` in the project folder, which git
ignores; a second take of the same set replaces the first. It is an H.264
QuickTime file, which YouTube accepts as it is.

### FluidSynth Takes

Every example plays through FluidSynth as it comes, so a take of an example
needs no DAW, MIDI port or Live set. With FluidSynth installed
([FluidSynth](FLUIDSYNTH.md)), it needs only BlackHole, Screen Recording
permission and Xcode's command line tools from the
[requirements](INSTALLING_RECORDING.md):

```
sh user_scripts/record.sh --sound fluidsynth examples/learning/01_hello_world.yml
```

`--sound fluidsynth`, or `--sound own`, plays the set's own instruments:
every instrument whose Engine is Sampled (FluidSynth) through FluidSynth, and
every built-in synth. The sound goes straight into BlackHole, which the
speakers don't play. To hear the take as it records, name the Multi-Output
Device of BlackHole and the speakers, from step 3 of the
[requirements](INSTALLING_RECORDING.md), with `--sound-output`:

```
sh user_scripts/record.sh --sound fluidsynth examples/learning/01_hello_world.yml --sound-output "Multi-Output Device"
```

Only the recorder sends llamatron's own sound anywhere but the Mac's usual
output, through the `LLAMATRON_AUDIO_DEVICE` environment variable it sets for
the take, so playing a set in the tracker never needs BlackHole.

### Performed Takes

To perform a take, launching scenes and clips, editing as the song plays, and
ending it at will, add `--interactive`:

```
sh user_scripts/record.sh --interactive examples/learning/01_hello_world.yml
sh user_scripts/record.sh --sound fluidsynth --interactive examples/learning/01_hello_world.yml
```

After the splash, Arrange waits with the cursor on the corner at the top
left, where `▶ song` shows, and nothing plays until `Space` there. Then
anything Arrange does can be used. To end the take, press `Space` on the
corner, which now shows `■ song`, or `ESC` anywhere on Arrange: what played
rings out, the splash shows again, and the tracker quits. A song whose every
clip loops, which an ordinary take refuses, can be performed. The take ends
by itself at `--max-seconds`, fifteen minutes unless set.

### Options

- **`--use-driver TEXT`** picks the MIDI output port: the first whose name
  holds the text, ignoring case; `IAC` by default. With no match, the
  recorder stops and names the Mac's ports.
- **`--track-assign-auto`**, the default, puts the song's first track on
  channel 1, the second on channel 2 and so on.
- **`--track-assign 1,1,2`** names a channel, 1 to 16, for each track in the
  song's order, so two tracks can share a synth. A `-` keeps a track's own
  instrument, and the count must match the song's tracks.
- **`--audio-device TEXT`** picks the audio input to record from, the first
  whose name holds the text; `BlackHole` by default. With no match, the
  recorder stops and says how to install BlackHole, so a silent take is never
  made by accident.
- **`--max-seconds N`** is the longest a take may run, fifteen minutes unless
  set; the tracker quits there, whatever is playing.
- **`--window-id N`** names the window to record when the recorder can't ask
  the terminal program, which it can for Terminal and iTerm2.
- **`--visualizer NAME`** records that visualizer mode over the clip area,
  and **`--clips`** the clips, without asking. **`--detail`** records the
  clips with Arrange's [Details View](ARRANGE.md#details-view) open, as `D`
  shows it.
- **`--plain`** records a visualizer take in the older style (Visualizer
  Takes, below).
- **`--batch`** records a batch video (Batch Recording, below).

The recorder uses one MIDI device per take, so tracks can't yet play on
different devices in one take.

## Visualizer Takes

A take can show a visualizer mode ([Visualizers](VISUALIZERS.md)) in place of
the clips, chosen when the take starts or named with `--visualizer NAME`.

Until the staging comes back, a visualizer take records the mode over
Arrange's clip area within the window. Once it is back, a visualizer take not
performed is staged like a batch video by default: it opens on the title on
black, shows Arrange with READY, then the clips and the visualizer take turns
filling the screen inside a frame whose pulse changes color at each scene,
ten seconds each with a fade through black between, starting on the clips,
recorded from the terminal's cells alone as
`output/recordings/<set>_<mode>.mov`. `--no-alternate` shows the visualizer
alone in the frame, and `--plain` records the older style. A take of the
clips always records the older style.

To watch a mode without recording:

```
internal_tools/preview_visualizer.sh examples/learning/01_hello_world.yml
```

The preview is still to come back; this is how it worked. It set up the set
as the recorder does, with one instrument per channel on the IAC bus, opened
the tracker on Arrange with the visualizer showing, played the song from the
top and quit at its end. It recorded no video and needed no BlackHole, so the
DAW played through the speakers. It asked which mode to show; its options
were the recorder's `--use-driver` and `--track-assign`, and `--visualizer
NAME`:

```
internal_tools/preview_visualizer.sh examples/by_genre/electronic/minimal_techno.yml --visualizer lava_lamp
```

## Batch Recording

Batch recording is still to come back; this is how it worked.
`sh user_scripts/record_all.sh` recorded every example through FluidSynth,
shortest first, each with the visualizer mode `visualizer_pairings.yml` gives
it, staged as Visualizer Takes describes and written as
`output/recordings/<set>_<mode>.mov`. A demo whose video was already in
`output/recordings/` was left out, so a rerun recorded only what was missing;
deleting a video recorded it again. It was set up as for `record.sh --sound
fluidsynth`, with Do Not Disturb on, since anything over the window is
recorded. `LLAMATRON_BATCH_RECORD_MAX=2` recorded only the two shortest, to
try it first.

## Recorder Changes to the Set

The recorder changes nothing on disk. In memory, the set gains one instrument
per channel used, `RECORDER 1`, `RECORDER 2` and so on, on the driver's port,
and each track is given its channel's instrument; the set's own instruments
are set aside unless a `-` in `--track-assign` keeps one. A FluidSynth take
keeps the set's own instruments. The file is never written, which is why the
header shows no save mark during a take.

## Tracker Launch Options

The recorder runs `llamatron` with options that make the tracker play a set by
itself. They can be used directly; none works with `--to`.

- **`--autoplay`** opens on Arrange and plays the song from the top, as
  `Space` on the `▶ song` corner does. The tracks need instruments that can
  sound.
- **`--autoplay-quit-when-finished`** does the same and quits two seconds
  after the song's last note.
- **`--launch-for-recording`** opens on the splash for six seconds, shows it
  again for six seconds after the song ends, leaves the save mark off the
  header, and refuses a song with a scene whose every clip loops, since
  real-time playback waits on such a scene and the recording would never end.
  Turn Loop off on one of its clips to record it; a looping clip beside one
  that ends is fine, since the scene below cuts the loop.
- **`--interactive`** is a launch for recording that plays nothing by itself:
  after the splash, Arrange waits for the song to be started, and the take
  ends when everything is stopped or Arrange is left; then the splash shows
  again and the tracker quits. A song whose every clip loops is fine here.
- **`--max-seconds N`** quits after that many seconds, whatever is playing.
- **`--details`** opens on Arrange with its details view, as `D` shows it.
- **`--visualizer NAME`** opens on Arrange with that visualizer mode over the
  clip area and plays the song from the top, as `--autoplay` does.
  [Visualizers](VISUALIZERS.md) lists the names.
- **`--batch-video`**, with `--visualizer`, plays the batch video.

A recording shows the set's name after the opening splash: `DEMO:` and the
file's name as words, such as `DEMO: HOCKET SHANTY` for
`17_hocket_shanty.yml`, in large light orange capitals crossing the screen
from right to left. `--scroll-text WORDS` on `record.sh` shows other words,
and `--no-scroll` none.

A recording that plays by itself draws a blue box around the playing scene's
name, to show it on a small screen, and no box around Arrange's cursor; an
`--interactive` take keeps the cursor's box and has no blue box.
`--announce`, on `record.sh` and `record_all.sh`, shows each scene's name as
it starts, such as `SCENE: verse`, in reverse video near the bottom for eight
seconds, where a visualizer mode's name otherwise shows; with `--announce`
the modes' names are not shown.

`demo_splash_screen.sh` shows the splash alone, and
`demo_splash_screen.sh --scroll-text 'DEMO: Hocket Shanty'` shows it and then
those words crossing the screen.

## Troubleshooting

- **No sound in the video, though Live played**: Live's output isn't the
  Multi-Output Device, or BlackHole isn't in it. Check the DAW's audio
  preferences and Audio MIDI Setup.
- **No picture, or the wrong window**: the recorder records the front window
  of the terminal program it runs in. Run it from the window to record, and
  pass `--window-id` if the program isn't Terminal or iTerm2.
- **The take stops at once with "bad value(s) in fds_to_keep" or a permission
  dialog**: Screen Recording permission was just granted; quit and reopen the
  terminal.
- **The tracker shows a dialog instead of playing**: the dialog gives the
  reason, usually that no track has an instrument, which `--track-assign-auto`
  provides, or that the driver's port isn't connected.
- **Asking Claude about a take**: save the recorder's output to a file and
  name it in the question, with what was seen and heard:

  ```
  sh user_scripts/record.sh examples/learning/01_hello_world.yml > /tmp/record.txt 2>&1
  ```
