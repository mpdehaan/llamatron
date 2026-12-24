# Recording

This page covers what to install and set up before recording a first video.
[Recording](RECORDING.md) covers making the videos.

## Requirements

1. **A MIDI port the DAW listens on.** A take that plays only through
   FluidSynth does not need this. Set up the IAC bus first
   ([MIDI Output](MIDI_OUTPUT.md)). In Ableton Live, make a MIDI track for each
   channel, listening to `IAC Driver Bus 1`. The set's first track plays on
   channel 1, the second on channel 2, and so on. Set each Live track's
   Monitor switch to **In**. A take played through a DAW cannot be recorded
   yet ([Recording](RECORDING.md#takes)).
2. **A loopback audio device.** A Mac cannot record its own speakers, so the
   recorder uses BlackHole 2ch, a free audio driver. Install it from the
   project folder:

   ```
   make install-blackhole
   ```

   The script asks before installing. macOS asks for the password and restarts
   the audio. It may then ask to allow the driver in System Settings under
   Privacy & Security. BlackHole can also be installed by hand from
   https://existential.audio/blackhole/, using the 2-channel build.
3. **A Multi-Output Device.** This sends sound to the speakers and to the
   recorder together. In Audio MIDI Setup, press `+` at the bottom left and
   choose **Create Multi-Output Device**. Tick the speakers or headphones and
   **BlackHole 2ch**, and tick **Drift Correction** on BlackHole. Choose the
   Multi-Output Device as the output in the DAW's audio preferences.

   Use it only while recording. It can make the Mac much quieter, and the
   volume keys do not change its level. For composing, choose the speakers or
   headphones again in the menu bar's sound control and in the DAW.
4. **Screen Recording permission** for the terminal program. The first take
   asks for it. Allow it in System Settings under Privacy & Security, then
   quit and reopen the terminal.
5. **Xcode's command line tools:**

   ```
   xcode-select --install
   ```
