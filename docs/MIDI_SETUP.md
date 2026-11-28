# MIDI Setup

This page covers getting llamatron's real-time playback into a synthesizer or
a DAW on a Mac: the MIDI ports, Ableton Live's settings, the test tool, and
what to check when nothing sounds. [Playing Live](PLAYING_LIVE.md) covers the
tracker's side. The [built-in synths](SYNTHS.md) and
[FluidSynth](FLUIDSYNTH.md) need none of this setup.

## IAC Driver

A MIDI port is where messages leave one program and enter another. A Mac's
built-in one is the IAC driver, Apple's "Inter-Application Communication"
bus, off until turned on.

1. Open **Audio MIDI Setup**, in Applications, Utilities.
2. In the **Window** menu choose **Show MIDI Studio**.
3. Double-click the **IAC Driver** icon.
4. Tick **Device is online**. The list of ports holds **Bus 1**; add more with
   `+` for one port per instrument. Each bus is one port, named `IAC
   Driver Bus 1` and so on.

Every program sees the bus by that name. A hardware MIDI interface or a USB
synthesizer shows up the same way under its own name.

## llamatron Setup

On the main screen, `I` opens **Instruments**. Open the instrument of the
track to play, set its **Engine** to MIDI, and pick the **Device** to send
to: a hardware synthesizer's port, or, to play a DAW on this Mac, an IAC
Driver bus such as `IAC Driver Bus 1` ([IAC Driver](#iac-driver)). Set
**Channel** to the channel the synthesizer or the DAW's track listens on.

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
track's meter can blink while the track stays silent. The first is the most
often missed.

1. **The track's Monitor switch**, under MIDI From, with **In**, **Auto** and
   **Off**. A new MIDI track is on **Auto**, which passes live input to the
   instrument only while the track is record-armed. Clips in the track still
   play, and the input meter still blinks, since it sits before the switch.
   Set Monitor to **In**, or arm the track with the record button at the
   bottom of its strip; either is enough.
2. **The track's input.** Set **MIDI From** to `IAC Driver Bus 1` rather than
   `All Ins`, so that nothing else joins in, and the channel chooser under it
   to `All Channels` or the instrument's channel.
3. **The port's Track switch.** In Live's Preferences, under **Link, Tempo &
   MIDI**, the **MIDI Ports** list has an input row for `IAC Driver Bus 1`
   with **Track** and **Remote** switches. A track only receives from a port
   whose Track switch is on. When MIDI From offers the bus by name, the switch
   is on already.

## Test Tool

The test tool is coming back in a later version.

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
