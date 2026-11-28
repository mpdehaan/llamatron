# MIDI Setup

This page covers getting llamatron's real-time playback into a synthesizer or
a DAW on a Mac, and finding out what is wrong when nothing sounds. [Playing
Live](PLAYING_LIVE.md) covers the tracker's side; this page covers everything
outside the tracker: the MIDI ports, Ableton Live's settings, and the test
tool. With no synthesizer or DAW of your own, an instrument whose Engine is
LlamaSynth plays on the built-in synths, and one whose Engine is Sampled
(FluidSynth) plays through FluidSynth, with none of this setup, as
[Synths](SYNTHS.md) and [FluidSynth](FLUIDSYNTH.md) describe.

## IAC Driver

A MIDI port is where messages leave one program and enter another. A Mac has
none until one is turned on, and the built-in one is the IAC driver, Apple's
"Inter-Application Communication" bus: a cable with both ends inside the
computer, so that one program can play another.

1. Open **Audio MIDI Setup**, in Applications, Utilities.
2. In the **Window** menu choose **Show MIDI Studio**.
3. Double-click the **IAC Driver** icon.
4. Tick **Device is online**. The list of ports holds **Bus 1**; add more with
   `+` if you want one cable per instrument. Each bus is one port, named `IAC
   Driver Bus 1` and so on.

Every program that opens the bus sees the bus by that name. A hardware MIDI
interface or a USB synthesizer shows up the same way under its own name, and
everything below works the same for it.

## llamatron Setup

On the main screen, `I` opens **Instruments**. Open the instrument of the
track to play, set its **Engine** to MIDI, and pick the **Device** to send
to: a hardware synthesizer's port, or, to play a DAW on this Mac, an IAC
Driver bus such as `IAC Driver Bus 1`, once the bus is turned on as
[IAC Driver](#iac-driver) above describes. Set **Channel** to the channel
the synthesizer or the DAW's track listens on, 1 unless you have set
another.

On Arrange, `ENTER` on a track's name opens the track editor, whose
**Instrument** field picks the instrument for that track; a track with no
instrument is silent in real time. Then, with the cursor on the `▶ song`
corner over the scene names, `Space` plays the song from the top. While the
song plays, the corner reads `■ song`, a playing clip shows a red `■`, and a
green `●` follows a track's name while a note sounds on the track. `Space` on
the corner again stops everything.

`./llamatron.sh --list-midi-ports` prints the MIDI output ports this computer
has now, a line each, by the names the Device field offers.

## Ableton Live Setup

Three settings decide whether MIDI that reaches Live also reaches an
instrument. The lights that show MIDI arriving come before all three, so a
track's meter can blink while the track stays silent. The first setting is the
one that catches almost everybody.

1. **The track's Monitor switch**, under MIDI From, with **In**, **Auto** and
   **Off**. A new MIDI track is on **Auto**, which passes live input to the
   instrument only while the track is record-armed. Clips in the track still
   play, since clips don't go through monitoring, and the input meter still
   blinks, since the meter sits before the switch, which is what makes this
   setting hard to spot. Set Monitor to **In**, or arm the track with the
   record button at the bottom of its strip; either is enough.
2. **The track's input.** Set **MIDI From** to `IAC Driver Bus 1` rather than
   `All Ins`, so that nothing else joins in, and the channel chooser under it
   to `All Channels` or the instrument's channel.
3. **The port's Track switch.** In Live's Preferences, under **Link, Tempo &
   MIDI**, the **MIDI Ports** list has an input row for `IAC Driver Bus 1`
   with **Track** and **Remote** switches. A track only receives from a port
   whose Track switch is on. When MIDI From offers the bus by name, the switch
   is on already.

## Test Tool

The test tool is coming back to llamatron, which is now written in Rust.

## Symptoms and Causes

- **The tracker says a device isn't connected**: the instrument's Device names
  a port the Mac doesn't list now. Open the Instruments page and pick the port
  again, under the name it has today.
- **Live's lights blink but nothing sounds**: the track's Monitor switch is on
  Auto and the track isn't armed, as above. Set Monitor to In.
- **Notes sound but late or uneven**: look at Live's audio buffer size in its
  Audio preferences.
- **Notes hang after stopping**: `Ctrl+T` on any page of the tracker sends
  note offs, all notes off and all sound off on every channel the instruments
  use.
