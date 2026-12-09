# Recording

Record a video of llamatron playing a set, with its sound, for sharing. One
command plays the song on Arrange and records the terminal window. Recording
works on a Mac only.

Batch recording, staged visualizer videos, scrolling words and scene
announcements are coming back in a later version.

## Requirements

Set up BlackHole, Screen Recording permission and Xcode's command line tools
first. Playing through a DAW also needs a MIDI port and a Multi-Output Device.
See [Recording](INSTALLING_RECORDING.md), under Installing.

## Takes

Make the terminal window the shape the video should be, which is 16 by 9 for
video sites. Every take records sound. `--sound` chooses what plays the
notes. `--sound own` plays each track's own instrument, as the tracker does.
`--sound daw` sends the notes to a DAW over MIDI, and the DAW plays them.

From the project folder:

```
make record SET=examples/learning/01_hello_world.yml OPTIONS="--sound own"
```

Choose the clips or a visualizer when asked. A visualizer fills the whole
window. Cycle alternates 15 seconds of Arrange with 15 seconds of each
visualizer in turn. `01_hello_world.yml` lasts three seconds, so try it first.
Leave the window alone until llamatron quits.

The video is `output/recordings/<set>.mov`, which YouTube accepts. Recording
the same set again replaces it. Recording does not change the set's file.

### Hearing a Take

With `--sound own`, the take plays to the Multi-Output Device when the Mac has
one, so it is heard as it records. The Multi-Output Device must hold BlackHole
as well as the speakers. Without one, the sound goes to BlackHole alone and is
not heard. To play to another output, name it:

```
make record SET=examples/learning/01_hello_world.yml OPTIONS='--sound own --sound-output "Studio Speakers and BlackHole"'
```

### Takes Through a DAW

```
make record SET=examples/learning/01_hello_world.yml OPTIONS="--sound daw"
```

Before the take, the recorder shows which MIDI channel each track plays on:

```
sound is recorded from (BlackHole 2ch)
MIDI goes out of (IAC Driver Bus 1)
  track (lead) plays through (RECORDER 1) on channel 1
  track (bass) plays through (RECORDER 2) on channel 2
recording window 72 for up to 900 s
```

Give each channel a MIDI track in the DAW, armed to record from that port and
channel.

### Performed Takes

To launch scenes and edit during the video, add `--interactive`:

```
make record SET=examples/learning/01_hello_world.yml OPTIONS="--sound own --interactive"
```

Press `Space` on `▶ song` to begin. Press `Space` on the corner again, or
`ESC` on Arrange, to finish. A song whose clips all loop can be recorded this
way.

### Options

| Option | What it does |
| --- | --- |
| `--use-driver TEXT` | Uses the MIDI port whose name contains the text. The default is `IAC`. |
| `--track-assign-auto` | Puts the first track on channel 1, the second on 2 and so on. This is the default. |
| `--track-assign 1,1,2` | With `--sound daw`, chooses a channel for each track, in order. Every track plays through the DAW. |
| `--audio-device TEXT` | Records from the audio input whose name contains the text. The default is `BlackHole`. |
| `--max-seconds N` | Stops after this many seconds. The default is fifteen minutes. |
| `--window-id N` | Records that window, for terminals other than Terminal and iTerm2 |
| `--visualizer NAME` | Records a visualizer ([Visualizers](VISUALIZERS.md)) |
| `--clips` | Records the clips without asking |
| `--detail` | Records the clips with [Details View](ARRANGE.md#details-view) open |

## Tracker Launch Options

`llamatron` can also play a set by itself. These do not work with `--to`.

| Option | What it does |
| --- | --- |
| `--autoplay` | Opens on Arrange and plays the song |
| `--autoplay-quit-when-finished` | Also quits after the song ends |
| `--launch-for-recording` | Shows the splash before and after, and refuses a song that never ends |
| `--interactive` | With `--launch-for-recording`, waits for the song to be started by hand |
| `--max-seconds N` | Quits after this many seconds |
| `--details` | Opens Arrange with Details View |
| `--visualizer NAME` | Opens Arrange with a visualizer, playing |
| `--midi-port TEXT` | Plays every track out of the MIDI port whose name contains the text, the first track on channel 1, the second on 2 and so on |
| `--track-assign 1,1,2` | With `--midi-port`, chooses a channel for each track, in order |
| `--list-routes` | With `--midi-port`, prints what each track plays through, and quits |
| `--sound-output NAME` | Sends the set's own sound to the audio output of that name |

The routing options change only what plays, never the set's file.

## Troubleshooting

| What happens | What to do |
| --- | --- |
| The video has no sound, but Live played. | Choose the Multi-Output Device as Live's output, and check that BlackHole is in it. |
| The wrong window is recorded. | Run the recorder from the window to record, or use `--window-id`. |
| The take stops at once with a permission dialog. | Quit and reopen the terminal, so that the new permission is used. |
| A dialog shows and nothing plays. | Read the dialog. Usually no track can sound, or the MIDI port is not connected. |
