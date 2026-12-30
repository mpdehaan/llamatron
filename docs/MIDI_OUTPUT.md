# MIDI Output

This page sets up playing through external MIDI synths, hardware and
software, chosen on the track's Instrument page, for a track that uses neither
[FluidSynth](FLUIDSYNTH.md) nor a [built-in synth](SYNTHS.md). Those two need
none of it. To bring a synth's sound back into llamatron through an audio
input, see [Hardware Synths](HARDWARE_SYNTHS.md). Playing external synths works
on a Mac only.

## IAC Driver

To play a DAW on the same Mac, turn on the Mac's own MIDI bus. Hardware
synthesizers have their own ports and do not need it.

1. Open **Audio MIDI Setup**, in Applications, Utilities.
2. In the **Window** menu, choose **Show MIDI Studio**.
3. Double-click the **IAC Driver** icon.
4. Tick **Device is online**.

The bus is named `IAC Driver Bus 1`. Add more with `+`.

## llamatron Setup

1. On Arrange, press `ENTER` on a track's header, then click the instrument on
   the line over the page to open the Instrument page.
2. Set **Engine** to MIDI.
3. Set **MIDI device** to the synthesizer's port, or to `IAC Driver Bus 1` for
   a DAW.
4. Set **MIDI channel** to the channel the synthesizer or the DAW's track
   listens on.
5. Press `L`, or click Play at the top, to hear the synthesizer play.
6. Type a **Name** for the synthesizer or the DAW's track, and click **Save**.
   Every track of every set can now choose it in its **Device** list.
7. On Arrange, put the cursor on the top left corner and press `Space`. The
   track's light is green while it plays.

To see the names of the MIDI ports, start llamatron with
`--list-midi-ports`. It prints each MIDI output port's name on a line of its
own and quits without opening llamatron.

```
./llamatron.sh --list-midi-ports
```

## Ableton Live Setup

1. **Set the track's Monitor switch to In.** It is under MIDI From. A new track
   is on **Auto**, which is silent unless the track is armed. The meter can
   blink even when the track is silent, so check this first.
2. **Set MIDI From to `IAC Driver Bus 1`.** Set the channel under it to `All
   Channels` or to the instrument's channel.
3. **Turn on the port's Track switch.** In Preferences, under **Link, Tempo &
   MIDI**, find the input row for `IAC Driver Bus 1` and turn on **Track**.

## Symptoms and Causes

| What happens | What to do |
| --- | --- |
| llamatron says a device is not connected. | The port's name has changed, or it is unplugged. Choose the MIDI device again on the track's Instrument page, and click Save. |
| Live's lights blink but nothing sounds. | Set the track's Monitor switch to In. |
| Notes are late or uneven. | Lower the buffer size in Live's Audio preferences. |
| Notes hang. | Press `Ctrl+T` in llamatron. |
