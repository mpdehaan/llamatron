# MIDI Output

A track does not have to make its sound inside llamatron. With its Engine set
to MIDI, it sends its notes out to something else that plays them, while
llamatron stays the place where the part is written and arranged. This works
on a Mac only.

The best use of this is a hardware synth whose sound comes back into llamatron
through an audio interface, because the synth then goes through llamatron's
effects and mixers and into its WAV exports like any other track. That has a
page of its own, [Hardware Synths](HARDWARE_SYNTHS.md), and it is the one to
read first where a synth and a spare input are at hand.

This page covers the two plainer cases: a hardware synth that is heard
through a mixer or speakers of its own, and a digital audio workstation (DAW)
or another program on the same Mac, so that llamatron's patterns and
generators play an instrument that is in that program. In both, llamatron
sends the notes and never hears the result, so the track has no effects and is
silent in a WAV export.

## llamatron Setup

The setup is the same for a synth and for a program: tell the track where to
send its notes, and save that as a device so that it never has to be done
again.

1. On Arrange, double click a track's header to open its page.
2. Set **Engine** to MIDI.
3. Set **MIDI device** to the synthesizer's port, or to `IAC Driver Bus 1` for
   a program on the same Mac ([IAC Driver](#iac-driver)).
4. Set **MIDI channel** to the channel that the synthesizer or the program's
   track listens on.
5. Press `L`, or click Play, to hear it.
6. Type a **Name** and click **Save**. Every track of every set can now choose
   it in its **Device** list.

To see the names of the MIDI ports without opening llamatron:

```
./llamatron.sh --list-midi-ports
```

## IAC Driver

A hardware synth shows up as a MIDI port of its own, but two programs on one
Mac need something to carry MIDI between them. The Mac has this built in,
under the name IAC Driver, and it only has to be turned on once:

1. Open **Audio MIDI Setup**, in Applications, Utilities.
2. In the **Window** menu, choose **Show MIDI Studio**.
3. Double-click the **IAC Driver** icon.
4. Tick **Device is online**.

The bus that appears is named `IAC Driver Bus 1`, and it is the one to choose as
the MIDI device in llamatron. More buses, added with `+`, keep
several programs apart.

## Setting Up a DAW

On the other side, the DAW has to listen to that bus and pass what arrives to
an instrument. Every DAW has its own names for this, but each needs the same
three things:

1. **A MIDI track that takes its input from `IAC Driver Bus 1`**, on all
   channels or on the channel of llamatron's track, with an instrument on it.
2. **Input monitoring turned on for that track.** Many DAWs let a track's
   input through only while the track is armed for recording. The meter can
   move even when the track is silent, so check this first.
3. **The port turned on as an input for tracks** in the DAW's MIDI settings.

## Symptoms and Causes

| What happens | What to do |
| --- | --- |
| llamatron says a device is not connected. | The port's name has changed, or it is unplugged. Choose the MIDI device again on the track's page, and click Save. |
| The DAW's meters move but nothing sounds. | Turn on input monitoring for the track. |
| Notes are late or uneven. | Lower the buffer size in the DAW's audio settings. For a hardware synth, set its [Latency](HARDWARE_SYNTHS.md#measuring-the-latency). |
| Notes hang. | Press `Ctrl+T` in llamatron. |
