# Hardware Synths

A track can play a hardware synth over MIDI, and bring the synth's sound back
into llamatron through an audio input. The synth then goes through the track's
effects and its submixer, in time with the built-in synths, and is part of a
WAV export.

Describe each synth once, as a device: its MIDI port and channel, and the
audio input that it is plugged into. Every set can then use it by its name.

## Setting Up a Synth

1. Connect the synth to the computer by MIDI, and plug its audio output into an
   input of your audio interface.
2. On Arrange, press `ENTER` on the lower half of a track's header to open its
   Instrument page.
3. Set **Engine** to MIDI.
4. Click **New…**, beside Device.
5. Give the synth a **Name**, such as `Bass synth`.
6. Under **MIDI**, choose the **MIDI device** and the **MIDI channel** that the
   synth listens on.
7. Under **AUDIO**, choose the **Audio input**, the interface that the synth is
   plugged into. Set **Inputs** to Mono or Stereo, and the input beside it to
   the one, or the two, that the synth uses.
8. Click **Measure** to set the **Latency**.
9. Click **Save**. The track now plays the synth.

The device is now in the Device list of every track, in every set. **Edit…**
opens the device of the track again, to change or delete it.

**Delete**, in that dialog, takes the device out of the list and sets Device to
`(none)` on every track of the open set that uses it, in all of the set's songs.
A song that is playing continues without those tracks, from the moment that its
[Live response](PLAYING_LIVE.md#live-editing) says. Undo gives the tracks their
Device back, but not the device itself: it reads `Bass synth (not set up)` until
you click **New…** and set it up again under the same name.

> [!NOTE]
> The first time an audio input is used, macOS asks whether llamatron may use
> the microphone. This includes every audio input. If you said no, turn it on
> in System Settings, under Privacy & Security, Microphone, and start llamatron
> again.

## Device Settings

| Setting | What it does |
| --- | --- |
| Name | What the device is called in the Device list. Renaming a device changes the name in the open set too. Another set that uses the old name shows it as not set up: choose the device again there. |
| MIDI device | The MIDI port that notes are sent to. A device requires one. |
| MIDI channel | The MIDI channel, from 1 to 16. |
| Latency | How many milliseconds early notes are sent, from 0 to 500, so that the synth is heard in time. The default is 0. |
| Audio input | The interface that the synth is plugged into. It can be another interface than the one that llamatron plays through. With `(none)`, only MIDI is sent, and you hear the synth outside llamatron. |
| Inputs | Mono for a synth on one input, which plays in the center, or Stereo for a synth on two. The field beside it chooses the input, such as `3`, or the two inputs, such as `1 & 2`. |
| Gain | How much louder or quieter the synth plays, from -24 dB to +24 dB. The default is 0 dB. |

Several synths can share one interface, each on its own inputs.

## Measuring the Latency

A hardware synth sounds a little after its note is sent, and its sound takes a
little longer to come back through the interface. **Measure** plays five short
notes on the synth, times how late they arrive, and fills in Latency.

Turn the synth up, and choose a sound that starts at once, before you measure.
A slow attack measures as latency. Measure again after you change the interface
that the synth is plugged into, or the one that llamatron plays through. A song that is playing stops. If nothing is
heard, a message says `No sound at the audio input`, and Latency does not
change.

Measure requires an audio input. Without one, set Latency by ear, by playing
the synth with a built-in drum track.

## Playing

With an audio input, the track's Instrument page has four effect slots and an
Output tile, as a [FluidSynth](FLUIDSYNTH.md) track has. The effects can be
built-in ones or VST3 plugins ([Effects](synths/EFFECTS.md)). Without one, the
page shows the MIDI settings only.

The synth is heard whenever the open song uses it, even while nothing plays, so
you can play its own keys and turn its knobs and hear them through the track's
effects.

> [!TIP]
> If your interface can send its inputs straight to its outputs, turn that off
> for the synth's inputs. The synth is otherwise heard twice.

One track plays a device. To play the same synth from a second track, set that
track's Engine to [Use from other track](INSTRUMENTS.md#use-from-other-track).

A track's mute, volume and submixer work on the synth's sound as on any other
track's. [Glide, Keyswitch lead](INSTRUMENTS.md#midi) and the
[Keyswitch Map](INSTRUMENTS.md#keyswitch-map) are settings of the track, not of
the device.

## Exporting to WAV

A song that uses an audio input is recorded as it plays, once, from the top. The
export waits for old notes to die away, then plays the whole song, and you hear
what the file will contain, effects included. A song of three minutes takes a
little over three minutes. A dialog shows which synths are being recorded and
how far the recording is. While it runs, keys do not play notes.

Press `ESC` or click Cancel to stop. No file is written, and stuck notes are
silenced.

If a piece of sound is lost on the way, the recording starts again by itself, up
to three times in all. If sound was lost each time, no file is written, and a
dialog says so. Closing other programs helps.

## When Something Is Missing

| What happens | What to do |
| --- | --- |
| Device reads `Bass synth (not set up)`. | This computer has no device of that name. Click **New…** to set it up, or choose another Device. The other tracks still play. |
| A dialog says that an audio input is not connected. | Plug the interface in. MIDI is still sent to the synth, and WAV export is refused until the input is back. |
| A dialog says that a MIDI device is not connected. | Plug it in, or choose another with **Edit…**. |
| A message says that a device is already in use, naming a track. | Choose **Use from other track** on this track, or another Device. |
| The synth is not heard, and its MIDI light blinks. | Check the Input number, the synth's volume, and that llamatron may use the microphone. |
| The synth is heard twice. | Turn off the interface's own path from its inputs to its outputs. |
| The synth is late or early. | Click **Measure** again. |

Devices are saved in `~/.llamatron/devices.yml`, on this computer. A set saves
only the device's name, so on another computer, set up a device of the same name
there.
