# Hardware Synths

A track can play a hardware synth over MIDI, and bring the synth's sound back
into llamatron through an audio input. The synth then goes through the track's
effects and its submixer, in time with the built-in synths, and is part of a
WAV export.

Save each synth once, as a device: its MIDI port and channel, and the audio
input that it is plugged into. Every set can then use it by its name. Hardware
synths work on a Mac only.

## Setting Up a Synth

1. Connect the synth to the computer by MIDI, and plug its audio output into an
   input of your audio interface.
2. On Arrange, press `ENTER` on a track's header, then click the instrument on
   the line over the page to open the Instrument page.
3. Set **Engine** to MIDI.
4. In the MIDI block, choose the **MIDI device** and the **MIDI channel** that
   the synth listens on. The track plays the synth from now on.
5. Choose the **Audio input**, the interface that the synth is plugged into. Set
   **Inputs** to Mono or Stereo, and **Input** to the one, or the two, that the
   synth uses.
6. Press `L`, or click Play at the top. The synth plays a short pattern,
   and the **Level** bars under Gain show its sound arriving.
7. Click **Measure Latency** to set the **Latency**.
8. Give the synth a **Name**, such as `Bass synth`, and click **Save**.

The device is now in the Device list of every track, in every set. To use it on
another track, choose it there under **Device**.

## Changing a Device

A setting that you change is heard at once, on this track only, and is saved
with the song. The other tracks play the device as it was last saved.

| To | Do this |
| --- | --- |
| Give every track the change | Click **Save**. It can be clicked only while something is changed. |
| Drop your changes | Choose the device again under **Device**. |
| Save your changes as another device | Change the **Name** and click **Save**. This track then plays the new device. The old one stays as it was saved, and the other tracks still play it. |
| Rename the device | Save it under the new name. Then choose the old device again and click **Delete**, and choose the new one on this track and on the others that played the old one. |
| Set up another synth | Click **New Device**. It clears the block, and changes no saved device. |
| Delete the device | Click **Delete**, and **Delete** again in the question. Device is then `(none)` on every track of the open set that used it, in all of its songs. |

A name that another device has is refused. A name that
differs only in capitals, such as `bass synth` for `Bass synth`, is the same
device, which Save then spells as you typed it.

A set that is not open while you delete a device still has its name, and shows
it as `Bass synth (not set up)`. Choose another device there.

When you delete a device, a song that is playing continues without its tracks,
from the moment that its [Live response](PLAYING_LIVE.md#live-editing) says. Undo
gives the tracks their Device back, but not the device itself: it is not set up
until you fill in its settings and click **Save**.

> [!NOTE]
> The first time an audio input is used, macOS asks whether llamatron may use
> the microphone. This includes every audio input. If you said no, turn it on
> in System Settings, under Privacy & Security, Microphone, and start llamatron
> again. If you start llamatron from a terminal, macOS asks for the terminal's
> app instead, and that app, such as Terminal, is the one to turn on in the
> list. macOS asks only once for each app.

## Device Settings

| Setting | What it does |
| --- | --- |
| Device | The device that the track plays, one of those that you have saved. Choosing one loads its settings. With `(none)`, the track plays the settings that the block shows. |
| Name | What the device is called in the Device list. Save requires one. |
| MIDI device | The MIDI port that notes are sent to. |
| MIDI channel | The MIDI channel, from 1 to 16. |
| Latency | How many milliseconds early notes are sent, from 0 to 500, so that the synth is heard in time. The default is 0. |
| Audio input | The interface that the synth is plugged into. It can be another interface than the one that llamatron plays through. With `(none)`, only MIDI is sent, and you hear the synth outside llamatron. |
| Inputs | Mono for a synth on one input, which plays in the center, or Stereo for a synth on two. |
| Input | The input that the synth is plugged into, such as `3`, or the two inputs, such as `1 & 2`. |
| Gain | How much louder or quieter the synth plays, from -24 dB to +24 dB. The default is 0 dB. |
| Level | A bar for each input, by its number, which shows how loud the synth arrives, Gain included. |

Keyswitch lead and Glide, in the same block, belong to the track and are not
saved with the device ([Instruments](INSTRUMENTS.md#midi)).

Several synths can share one interface, each on its own inputs.

## Measuring the Latency

A hardware synth sounds a little after its note is sent, and its sound takes a
little longer to come back through the interface. **Measure Latency** plays five
short notes on the synth, times how late they arrive, and fills in Latency.

Turn the synth up, and choose a sound that starts at once, before you measure.
A slow attack measures as latency. Measure again after you change the interface
that the synth is plugged into, or the one that llamatron plays through. A song
that is playing stops. If nothing is heard, a message says
`No sound at the audio input`, and Latency does not change.

Measure Latency requires an audio input. Without one, set Latency by ear, by playing
the synth with a built-in drum track.

## Playing

With an audio input, the track's Instrument page has four effect slots and an
Output tile, as a [FluidSynth](FLUIDSYNTH.md) track has. The effects can be
built-in ones or VST3 plugins ([Effects](synths/EFFECTS.md)). Without one, the
page shows the MIDI block only.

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
| Device reads `Bass synth (not set up)`. | This computer has no device of that name. Choose its MIDI device and its other settings and click **Save** to set it up, or choose another Device. The other tracks still play. |
| A dialog says that an audio input is not connected. | Plug the interface in. MIDI is still sent to the synth, and WAV export is refused until the input is back. |
| A dialog says that a MIDI device is not connected. | Plug it in, or choose another **MIDI device** and click **Save**. |
| A message says that a device is already in use, naming a track. | Choose **Use from other track** on this track, or another Device. |
| The synth is not heard, and its MIDI light blinks. | Check the Input number, the synth's volume, and that llamatron, or the terminal that you start it from, may use the microphone. |
| The synth is heard twice. | Turn off the interface's own path from its inputs to its outputs. |
| The synth is late or early. | Click **Measure Latency** again. |

Devices are saved in `~/.llamatron/devices.yml`, on this computer. A set saves
the device's name and the settings that you changed without Save, so on another
computer, set up a device of the same name there.
