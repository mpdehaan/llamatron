# Recording

Record a video of llamatron playing a set, with its sound, for sharing.
Recording works on a Mac only.

## Requirements

Recording needs BlackHole, Screen Recording permission and Xcode's command
line tools. Playing through a DAW also needs a MIDI port and a Multi-Output
Device. See [Recording](INSTALLING_RECORDING.md), under Installing.

## Takes

`make record` records a take of a set playing on Arrange, into
`output/recordings/<set>.mov`, with the set's own instruments (`--sound own`,
which must be given).

```
make record SET=examples/learning/08_tie.yml OPTIONS="--sound own"
```

llamatron opens on Arrange, with no startup animation, and waits. Once the
recorder is running, the song plays from its first scene a second later, and
llamatron quits once the music has ended and rung out. The video runs from a
moment before the song to just before llamatron quits.

With `--interactive`, nothing plays by itself. Press Space on Arrange's corner
to start the song, and stop everything, or leave Arrange, to end the take.

These options of the take are taken but have no effect yet: the details view
(`--detail`), scrolling text (`--scroll-text`), naming each scene as it
starts (`--announce`) and recording a window chosen by its id
(`--window-id`). A take played through a DAW (`--sound daw`) stops before it
records. (not available in the application yet, porting in progress)

## Launch Options

llamatron's own command line takes these options with a set.

- `--autoplay` plays the song from its first scene as llamatron opens.
- `--autoplay-quit-when-finished` plays it, and quits once it has stopped and
  rung out.
- `--max-seconds N` quits after N seconds, whatever plays.
- `--launch-for-recording` opens on Arrange without the startup animation and
  waits for a line on its input, or ENTER when typed by hand. It then plays
  the song a second later and quits once the song has ended and rung out.
- `--interactive`, with `--launch-for-recording`, plays nothing by itself. It
  quits once the song has been played and stopped, or Arrange is left.

Routing every track to a MIDI port from the command line: (not available in
the application yet, porting in progress)
