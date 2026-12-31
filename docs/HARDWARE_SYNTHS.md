# Hardware Synths

For those with hardware synthesizers, llamatron can play them alongside its
built-in synths and treat them as part of the same song. A track sends its
notes to the synth over MIDI, and the synth's sound comes back into llamatron
through an input of the audio interface, so that it passes through the track's
effects and its mixer just as a built-in instrument does.

A bass line written for an analog monosynth can then have llamatron's tape and
reverb on it, be balanced against the drums in the mixer, and be exported with
the rest of the song as one WAV file, without a second program to record or
mix the hardware. llamatron measures how late the synth's sound arrives and
sends its notes early by that much, so the hardware stays in time with
everything else. The synth's own keys and knobs still work while the song
plays, and what they do is heard through the same effects.

Each synth is set up once, as a named device that remembers its MIDI port, its
channel and the inputs it is plugged into. After that, any track in any set
can choose it by name. Hardware synths work on a Mac only.

## Setting Up a Synth

1. Connect the synth to the computer by MIDI, and plug its audio output into an
   input of the audio interface.
2. On Arrange, double click a track's header to open its page.
3. Set **Engine** to MIDI.
4. Choose the **MIDI device** and the **MIDI channel** that the synth listens
   on. The track plays the synth from now on.
5. Choose the **Audio input**, the interface that the synth is plugged into.
   Set **Inputs** to Mono or Stereo, and **Input** to the one, or the two, that
   the synth uses.
6. Press `L`, or click Play. The synth plays a short phrase, and the **Level**
   bars show its sound arriving.
7. Click **Measure Latency**.
8. Give the synth a **Name**, such as `Bass synth`, and click **Save**.

The device is now in the Device list of every track, in every set.

> [!NOTE]
> The first time an audio input is used, macOS asks whether llamatron may use
> the microphone, which stands for every audio input. After a no, turn it
> on in System Settings, under Privacy & Security, Microphone, and start
> llamatron again. Where llamatron is started from a terminal, macOS asks for the
> terminal's app, and that app is the one to turn on in the list.

> [!TIP]
> If the interface can send its inputs straight to its outputs, turn that off
> for the synth's inputs. The synth is otherwise heard twice.

## Device Settings

| Setting | What it does |
| --- | --- |
| Device | The device that the track plays, one of the saved devices |
| Name | What the device is called in the Device list |
| MIDI device | The MIDI port that notes are sent to |
| MIDI channel | The MIDI channel, from 1 to 16 |
| Latency | How many milliseconds early notes are sent, so that the synth is heard in time |
| Audio input | The interface that the synth is plugged into. It can be another interface than the one that llamatron plays through. With `(none)`, only MIDI is sent, and the synth is heard outside llamatron. |
| Inputs | Mono for a synth on one input, which plays in the center, or Stereo for a synth on two |
| Input | The input that the synth is plugged into, such as `3`, or the two inputs, such as `1 & 2` |
| Gain | How much louder or quieter the synth plays, from -24 dB to +24 dB |
| Level | How loud the synth arrives, Gain included |

Several synths can share one interface, each on its own inputs, so an
interface with eight inputs can bring in four stereo synths or eight mono
ones.

Keyswitch lead and Glide are in the same block of the page, but they belong to
the track and are not saved with the device
([Instruments](INSTRUMENTS.md#midi)).

## Measuring the Latency

A hardware synth is always a little behind the built-in ones. It takes a
moment to respond to a note, and its sound takes a moment more to travel back
through the interface. The delay is small, but it is
enough to make a tight bass line sound sluggish
against the drums. llamatron makes up for the delay by sending the synth its
notes that much early, and **Measure Latency** finds out how much: it plays
five short notes on the synth, times how late they come back, and fills in
Latency.

The measurement is only as good as the sound it listens to, so turn the synth
up and choose a sound that starts at once, because a slow attack would be
measured as delay. Measure again after a change of the interface that the
synth is plugged into or the one that llamatron plays through, since each has
a delay of its own.

A synth with no audio input cannot be measured. Set its Latency by ear
instead, by playing it together with a built-in drum track and adjusting until
the two land together.

## Playing

Once the synth has an audio input, its track is like any other. The track's
page has four effect slots, which can hold built-in effects or VST3 plugins
([Effects](synths/EFFECTS.md)), and an Output tile, and the track's mute,
volume and submixer work on the synth's sound as they would on a built-in
instrument's.

The input stays open whenever the open song uses the synth, even while nothing
plays, so the synth can be played from its own keys at any time and heard
through the track's effects.

A device is played by one track at a time. For a second track on the
same synth, such as a part that is arranged separately, set that
track's Engine to [Use from other track](INSTRUMENTS.md#use-from-other-track).

## Exporting to WAV

A song with a hardware synth in it can still be exported as one WAV file, with
the synth and its effects in it. The difference is that llamatron cannot work
the hardware's sound out ahead of time, so it plays the song once from the
top, in real time, and records what comes back. A song of three minutes takes
a little over three minutes to export, and what plays is exactly what the file will
contain as it goes.

If any sound is lost on the way, which can happen when the computer is busy,
the recording starts again by itself, up to three times, and if sound was lost
every time, no file is written. Closing other programs usually helps.

## Changing a Device

A device is shared by every track and every set that uses it, so llamatron is
careful about changes to it. A changed setting is heard at once, but
on this track only, and is saved with the song. Every other track goes on
playing the device as it was last saved, until the change is saved or dropped:

| To | Do this |
| --- | --- |
| Give every track the change | Click **Save** |
| Drop the changes | Choose the device again under **Device** |
| Save the changes as another device | Change the **Name** and click **Save**. This track then plays the new device, and the old one is not changed. |
| Set up another synth | Click **New Device** |
| Delete the device | Click **Delete**. Device is then `(none)` on every track of the open set that used it. |

Devices are saved on this computer, in `~/.llamatron/devices.yml`, because
ports and inputs differ from one studio to the next. A set saves only the
device's name, along with any settings changed without Save. To play the
set on another computer, set up a device of the same name there, and the
set's tracks find it.

## When Something Is Missing

| What happens | What to do |
| --- | --- |
| Device reads `Bass synth (not set up)`. | This computer has no device of that name. Choose its MIDI device and its other settings and click **Save**, or choose another Device. |
| A dialog says that an audio input is not connected. | Plug the interface in. MIDI is still sent to the synth, and WAV export is refused until the input is back. |
| A dialog says that a MIDI device is not connected. | Plug it in, or choose another **MIDI device** and click **Save**. |
| A message says that a device is already in use, naming a track. | Choose **Use from other track** on this track, or another Device. |
| The synth is not heard, and its MIDI light blinks. | Check the Input number, the synth's volume, and that llamatron, or the terminal that starts it, may use the microphone. |
| The synth is heard twice. | Turn off the interface's own path from its inputs to its outputs. |
| The synth is late or early. | Click **Measure Latency** again. |
